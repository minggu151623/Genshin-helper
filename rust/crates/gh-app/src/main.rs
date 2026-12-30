//! Main desktop GUI binary (`GenshinHelper.exe`); the app itself is `gh_app::app_main`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
fn main() {
    use clap::Parser;
    use gh_app::app_main::{CliArgs, RunOverrides, run};
    let args = CliArgs::parse();
    gh_core::config::mark_overlays_and_sound_unavailable();
    // Command-line and test runs have no Dock icon and must never wait for a dialog.
    if args.sync_data || args.no_tray || gh_macos::runtime::is_desktop_sandbox_env() {
        run(args, RunOverrides::default());
    } else {
        gh_macos::app_shell::run(move || run(args, RunOverrides::default()));
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    gh_app::app_main::run_from_cli();
}
