//! One ScreenCaptureKit stream of the game window. The window is captured on its own, so other
//! windows covering it (the browser with the map) do not matter.
//!
//! Starting is asynchronous: `WindowStream::start` returns at once and pictures arrive later on a
//! dispatch queue. Only the newest picture is kept, as the system's own pixel buffer.

use crate::geometry::BgraView;
use crate::permission;
use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchRetained};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_core_foundation::CFRetained;
use objc2_core_media::{CMSampleBuffer, CMTime};
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow, CVPixelBufferGetHeight,
    CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress, kCVPixelFormatType_32BGRA,
};
use objc2_foundation::{NSError, NSObject, NSObjectProtocol};
use objc2_screen_capture_kit::{
    SCContentFilter, SCShareableContent, SCStream, SCStreamConfiguration, SCStreamDelegate,
    SCStreamOutput, SCStreamOutputType,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// Pictures per second at most; the tracker never uses more.
const MAX_FPS: i32 = 30;
/// Buffers ScreenCaptureKit may have in flight. One is held as the newest picture.
const QUEUE_DEPTH: isize = 4;

/// The newest picture.
#[derive(Clone)]
struct Picture(CFRetained<CVPixelBuffer>);
// SAFETY: Core Video pixel buffers are reference counted atomically and may be used from any
// thread; this module only ever reads the pixels, under `CVPixelBufferLockBaseAddress`.
unsafe impl Send for Picture {}

/// A stream and the object it reports to, kept alive together.
struct Running {
    stream: Retained<SCStream>,
    _output: Retained<StreamOutput>,
}
// SAFETY: `SCStream` is documented for use from any queue, and `StreamOutput` only holds an `Arc`
// of `Send + Sync` state.
unsafe impl Send for Running {}

struct Shared {
    /// Picture size in pixels asked of the stream.
    size: Mutex<(usize, usize)>,
    latest: Mutex<Option<Picture>>,
    running: Mutex<Option<Running>>,
    /// The stream failed to start or stopped; it never comes back.
    ended: AtomicBool,
    /// The owner is gone: a start still in progress must not go on.
    cancelled: AtomicBool,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shared {
    fn end(&self, what: &str, error: Option<&NSError>) {
        if let Some(e) = error {
            permission::note_capture_error(e.code());
            tracing::warn!("[Capture] {what}: {} ({})", e.localizedDescription(), e.code());
        } else {
            tracing::warn!("[Capture] {what}");
        }
        self.ended.store(true, Ordering::Release);
        *lock(&self.latest) = None;
    }
}

define_class!(
    // SAFETY: `NSObject` has no subclassing requirements and the type does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "GenshinHelperStreamOutput"]
    #[ivars = Arc<Shared>]
    struct StreamOutput;

    unsafe impl NSObjectProtocol for StreamOutput {}

    unsafe impl SCStreamOutput for StreamOutput {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn did_output(&self, _stream: &SCStream, sample: &CMSampleBuffer, kind: SCStreamOutputType) {
            if kind != SCStreamOutputType::Screen {
                return;
            }
            // Idle notifications carry no picture; the previous one is still current.
            // SAFETY: `sample` is valid for the duration of the callback.
            let Some(image) = (unsafe { sample.image_buffer() }) else { return };
            *lock(&self.ivars().latest) = Some(Picture(image));
        }
    }

    unsafe impl SCStreamDelegate for StreamOutput {
        #[unsafe(method(stream:didStopWithError:))]
        fn did_stop(&self, _stream: &SCStream, error: &NSError) {
            self.ivars().end("window capture stopped", Some(error));
        }
    }
);

impl StreamOutput {
    fn new(shared: Arc<Shared>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(shared);
        // SAFETY: plain `NSObject` initialiser.
        unsafe { msg_send![super(this), init] }
    }
}

fn configuration((width, height): (usize, usize)) -> Retained<SCStreamConfiguration> {
    // SAFETY: setters on a fresh configuration object with values in range.
    unsafe {
        let c = SCStreamConfiguration::new();
        c.setWidth(width);
        c.setHeight(height);
        c.setPixelFormat(kCVPixelFormatType_32BGRA);
        c.setShowsCursor(false);
        c.setScalesToFit(true);
        c.setIgnoreShadowsSingleWindow(true);
        c.setQueueDepth(QUEUE_DEPTH);
        c.setMinimumFrameInterval(CMTime::new(1, MAX_FPS));
        c
    }
}

/// Second half of the start, once the list of windows has arrived.
fn begin(shared: &Arc<Shared>, content: &SCShareableContent, window_id: u32) {
    // SAFETY: all objects are valid and retained for the calls; the completion block only touches
    // `Send + Sync` state.
    unsafe {
        // Held until the stream is stored: a resize meanwhile waits and then updates the stream.
        let mut running = lock(&shared.running);
        let Some(window) = content.windows().iter().find(|w| w.windowID() == window_id) else {
            return shared.end("the game window is gone", None);
        };
        let filter =
            SCContentFilter::initWithDesktopIndependentWindow(SCContentFilter::alloc(), &window);
        let output = StreamOutput::new(Arc::clone(shared));
        let size = *lock(&shared.size);
        let stream = SCStream::initWithFilter_configuration_delegate(
            SCStream::alloc(),
            &filter,
            &configuration(size),
            Some(ProtocolObject::from_ref(&*output)),
        );
        let queue: DispatchRetained<DispatchQueue> =
            DispatchQueue::new("com.genshinhelper.capture", None);
        if let Err(e) = stream.addStreamOutput_type_sampleHandlerQueue_error(
            ProtocolObject::from_ref(&*output),
            SCStreamOutputType::Screen,
            Some(&queue),
        ) {
            return shared.end("cannot receive window pictures", Some(&e));
        }
        if shared.cancelled.load(Ordering::Acquire) {
            return;
        }
        let on_started = Arc::clone(shared);
        stream.startCaptureWithCompletionHandler(Some(&RcBlock::new(move |error: *mut NSError| {
            if let Some(e) = error.as_ref() {
                on_started.end("window capture did not start", Some(e));
            }
        })));
        *running = Some(Running { stream, _output: output });
    }
}

pub(crate) struct WindowStream {
    pub window_id: u32,
    shared: Arc<Shared>,
}

impl WindowStream {
    /// Starts capturing `window_id` as pictures of `size` pixels.
    pub fn start(window_id: u32, size: (usize, usize)) -> Self {
        let shared = Arc::new(Shared {
            size: Mutex::new(size),
            latest: Mutex::default(),
            running: Mutex::default(),
            ended: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
        });
        let on_list = Arc::clone(&shared);
        let block = RcBlock::new(move |content: *mut SCShareableContent, error: *mut NSError| {
            // SAFETY: the system passes valid objects or null.
            match unsafe { (content.as_ref(), error.as_ref()) } {
                (Some(content), _) => begin(&on_list, content, window_id),
                (None, error) => on_list.end("cannot list windows", error),
            }
        });
        // SAFETY: the block is copied by the callee and only touches `Send + Sync` state.
        unsafe {
            SCShareableContent::getShareableContentExcludingDesktopWindows_onScreenWindowsOnly_completionHandler(
                true, false, &block,
            );
        }
        Self { window_id, shared }
    }

    pub fn has_ended(&self) -> bool {
        self.shared.ended.load(Ordering::Acquire)
    }

    /// Changes the picture size after the window was resized and forgets the old picture.
    pub fn resize(&self, size: (usize, usize)) {
        {
            let mut current = lock(&self.shared.size);
            if *current == size {
                return;
            }
            *current = size;
        }
        *lock(&self.shared.latest) = None;
        if let Some(r) = lock(&self.shared.running).as_ref() {
            // SAFETY: valid stream and configuration.
            unsafe { r.stream.updateConfiguration_completionHandler(&configuration(size), None) };
        }
    }

    /// Runs `f` on the newest picture; `None` until the first one arrives.
    pub fn with_latest<R>(&self, f: impl FnOnce(&BgraView<'_>) -> R) -> Option<R> {
        let picture = lock(&self.shared.latest).clone()?;
        let buf = &*picture.0;
        let flags = CVPixelBufferLockFlags::ReadOnly;
        // SAFETY: the buffer stays locked while its pixels are read, and `picture` keeps it alive;
        // a locked BGRA buffer has `bytes_per_row * height` readable bytes at its base address.
        unsafe {
            if CVPixelBufferLockBaseAddress(buf, flags) != 0 {
                return None;
            }
            let base = CVPixelBufferGetBaseAddress(buf).cast::<u8>();
            let (stride, height) = (CVPixelBufferGetBytesPerRow(buf), CVPixelBufferGetHeight(buf));
            let out = (!base.is_null()).then(|| {
                f(&BgraView {
                    data: std::slice::from_raw_parts(base, stride * height),
                    width: CVPixelBufferGetWidth(buf),
                    height,
                    stride,
                })
            });
            CVPixelBufferUnlockBaseAddress(buf, flags);
            out
        }
    }
}

impl Drop for WindowStream {
    fn drop(&mut self) {
        // Set under the `running` lock, so a start in progress either sees it or is stopped here.
        let mut running = lock(&self.shared.running);
        self.shared.cancelled.store(true, Ordering::Release);
        if let Some(r) = running.take() {
            // SAFETY: valid stream; stopping an already stopped stream only reports an error.
            unsafe { r.stream.stopCaptureWithCompletionHandler(None) };
        }
        *lock(&self.shared.latest) = None;
    }
}
