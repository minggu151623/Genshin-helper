//! The app as macOS sees it: Dock icon, Quit command, dialogs. AppKit owns the main thread, so the
//! real work runs on another one.

use crate::app_text::{Texts, is_translocated};
use crate::permission::{self, Access};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSApplication, NSApplicationActivationPolicy,
    NSApplicationDelegate, NSApplicationTerminateReply, NSMenu, NSMenuItem,
};
use objc2_foundation::{
    NSActivityOptions, NSObject, NSObjectProtocol, NSProcessInfo, NSString, ns_string,
};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

const SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";
const PERMISSION_CHECK: Duration = Duration::from_secs(10);
/// The core's futures are large; the main thread it normally runs on has 8 MiB.
const CORE_STACK: usize = 16 << 20;

define_class!(
    // SAFETY: `NSObject` has no subclassing requirements and the type does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenshinHelperAppDelegate"]
    struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        /// Quit and log out: ask the core to shut down cleanly; its end ends the process.
        #[unsafe(method(applicationShouldTerminate:))]
        fn should_terminate(&self, _app: &NSApplication) -> NSApplicationTerminateReply {
            stop_core();
            NSApplicationTerminateReply::TerminateLater
        }
    }
);

/// The core treats this like Ctrl+C in a terminal and limits its own shutdown time.
fn stop_core() {
    // SAFETY: sends a signal to this very process.
    unsafe { libc::kill(libc::getpid(), libc::SIGINT) };
}

fn texts() -> Texts {
    Texts::for_language(&crate::locale::detect_windows_locale_name().unwrap_or_default())
}

/// Shows a dialog and returns whether its first button was chosen.
fn ask(mtm: MainThreadMarker, message: &str, buttons: &[&str]) -> bool {
    let app = NSApplication::sharedApplication(mtm);
    #[allow(deprecated, reason = "the replacement may leave the dialog behind other windows")]
    app.activateIgnoringOtherApps(true);
    let alert = NSAlert::new(mtm);
    alert.setMessageText(ns_string!("Genshin Helper"));
    alert.setInformativeText(&NSString::from_str(message));
    for b in buttons {
        alert.addButtonWithTitle(&NSString::from_str(b));
    }
    alert.runModal() == NSAlertFirstButtonReturn
}

fn ask_for_permission(mtm: MainThreadMarker) {
    let t = texts();
    if ask(mtm, t.permission, &[t.open_settings, t.quit]) {
        // Puts the app on the list in Settings; without this there is nothing to turn on.
        permission::request();
        let _ = std::process::Command::new(gh_core::paths::SYSTEM_OPEN_COMMAND).arg(SETTINGS_URL).status();
    }
}

fn install_menu(app: &NSApplication, mtm: MainThreadMarker) {
    let quit = format!("{} Genshin Helper", texts().quit);
    // SAFETY: `terminate:` is an `NSApplication` action and takes any sender.
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(&quit),
            Some(sel!(terminate:)),
            ns_string!("q"),
        )
    };
    let app_menu = NSMenu::new(mtm);
    app_menu.addItem(&item);
    let holder = NSMenuItem::new(mtm);
    holder.setSubmenu(Some(&app_menu));
    let bar = NSMenu::new(mtm);
    bar.addItem(&holder);
    app.setMainMenu(Some(&bar));
}

/// Tells the browsers where the app is, on every start because the app may have been moved.
fn register_browsers() -> std::io::Result<()> {
    let host = std::env::current_exe()?.with_file_name("GenshinHelperHost");
    let home = std::env::home_dir().ok_or_else(|| std::io::Error::other("no home folder"))?;
    crate::browser_hosts::register(&home, &host).map(drop)
}

/// Permission can be taken away while the app runs; say so once instead of silently stopping.
fn watch_permission() {
    loop {
        std::thread::sleep(PERMISSION_CHECK);
        if permission::screen_capture_access() == Access::Missing {
            dispatch2::DispatchQueue::main().exec_async(|| {
                if let Some(mtm) = MainThreadMarker::new() {
                    ask_for_permission(mtm);
                    stop_core();
                }
            });
            return;
        }
    }
}

/// Runs the app; `start_core` runs on its own thread and the process ends when it returns.
pub fn run(start_core: impl FnOnce() + Send + 'static) -> ! {
    let mtm = MainThreadMarker::new().expect("must run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    install_menu(&app, mtm);

    let t = texts();
    if std::env::current_exe().is_ok_and(|exe| is_translocated(&exe)) {
        ask(mtm, t.move_app, &[t.quit]);
        std::process::exit(0);
    }
    if permission::screen_capture_access() == Access::Missing {
        ask_for_permission(mtm);
        std::process::exit(0);
    }
    if let Err(e) = register_browsers() {
        ask(mtm, &format!("{}\n\n{e}", t.browser_failed), &["OK"]);
    }

    // SAFETY: plain `NSObject` initialiser.
    let delegate: Retained<AppDelegate> = unsafe { msg_send![AppDelegate::alloc(mtm), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    // Keeps macOS from slowing the app down while the game or the browser is in front.
    let _activity = NSProcessInfo::processInfo().beginActivityWithOptions_reason(
        NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
        ns_string!("Tracking the game's minimap"),
    );

    std::thread::Builder::new()
        .name("gh-core-main".to_owned())
        .stack_size(CORE_STACK)
        .spawn(move || {
            let result = catch_unwind(AssertUnwindSafe(start_core));
            std::process::exit(if result.is_ok() { 0 } else { 101 });
        })
        .expect("start the core thread");
    std::thread::spawn(watch_permission);
    app.run();
    std::process::exit(0)
}
