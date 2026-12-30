//! OCR is not available on macOS in version 1; construction fails and callers use their non-OCR
//! path.

use gh_core::frame::FrameView;
use gh_core::traits::OcrProvider;
use gh_core::{CoreError, CoreResult};

#[derive(Debug)]
pub struct WindowsOcrService {
    _private: (),
}

fn unsupported() -> CoreError {
    CoreError::Unimplemented("system OCR is not available on macOS yet")
}

impl WindowsOcrService {
    pub fn try_new() -> CoreResult<Self> {
        Err(unsupported())
    }
    pub fn new() -> CoreResult<Self> {
        Self::try_new()
    }
    pub fn try_with_language(_tag: &str) -> CoreResult<Self> {
        Self::try_new()
    }
    pub fn recognizer_language_tag(&self) -> &str {
        ""
    }
    pub const fn max_image_dimension(&self) -> u32 {
        0
    }
}

impl OcrProvider for WindowsOcrService {
    fn recognize_text(&self, _frame: FrameView<'_>) -> CoreResult<String> {
        Err(unsupported())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ocr_reports_unsupported() {
        assert!(super::WindowsOcrService::try_new().is_err());
    }
}
