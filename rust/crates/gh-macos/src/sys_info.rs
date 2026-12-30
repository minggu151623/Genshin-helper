//! Operating system, memory, display and process facts for diagnostics reports.

use serde::{Deserialize, Serialize};
use std::ffi::CStr;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsEnvInfo {
    pub os_name: String,
    pub build_number: u32,
    pub ubr: u32,
    pub display_version: String,
    pub arch: String,
    pub logical_cores: usize,
    pub total_ram_gb: u32,
    pub gpu_adapters: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub index: usize,
    pub is_primary: bool,
    /// `[left, top, width, height]` in virtual screen pixels.
    pub bounds: [i32; 4],
    /// `[left, top, width, height]` work area.
    pub work_area: [i32; 4],
    pub dpi_x: u32,
    pub dpi_y: u32,
    pub scale_pct: u32,
    pub refresh_hz: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayTopology {
    pub monitor_count: usize,
    pub primary_screen: [i32; 2],
    pub monitors: Vec<MonitorInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessResourceDiag {
    pub gdi_objects: u32,
    pub user_objects: u32,
    pub handle_count: u32,
    pub thread_count: u32,
    pub system_ram_total_mb: Option<u64>,
    pub system_ram_avail_mb: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameWindowDiag {
    pub found: bool,
    pub is_foreground: bool,
    pub is_minimized: bool,
    pub is_borderless_guess: bool,
    pub client_rect: Option<[i32; 4]>,
    pub window_rect: Option<[i32; 4]>,
    pub monitor_index: Option<usize>,
    pub monitor_scale_pct: Option<u32>,
}

/// Raw value of a `sysctl`, up to `N` bytes.
fn sysctl<const N: usize>(name: &CStr) -> Option<([u8; N], usize)> {
    let mut buf = [0u8; N];
    let mut len = N;
    // SAFETY: `name` is NUL-terminated and `len` is the size of the buffer we own; the call writes
    // at most `len` bytes and stores the written length back.
    let rc = unsafe {
        libc::sysctlbyname(name.as_ptr(), buf.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0)
    };
    (rc == 0 && len <= N).then_some((buf, len))
}

fn sysctl_string(name: &CStr) -> Option<String> {
    let (buf, _) = sysctl::<128>(name)?;
    Some(CStr::from_bytes_until_nul(&buf).ok()?.to_string_lossy().into_owned())
}

fn total_memory_mb() -> Option<u64> {
    let (buf, len) = sysctl::<8>(c"hw.memsize")?;
    (len == 8).then(|| u64::from_ne_bytes(buf) / (1024 * 1024))
}

/// Available memory is not reported (macOS has no single equivalent figure).
pub fn collect_process_resources() -> ProcessResourceDiag {
    // SAFETY: `getpid` has no preconditions; the buffer is a zeroed `proc_taskinfo` of the size given.
    let threads = unsafe {
        let mut info: libc::proc_taskinfo = std::mem::zeroed();
        let size = std::mem::size_of::<libc::proc_taskinfo>() as libc::c_int;
        let got = libc::proc_pidinfo(
            libc::getpid(),
            libc::PROC_PIDTASKINFO,
            0,
            std::ptr::from_mut(&mut info).cast(),
            size,
        );
        if got == size { info.pti_threadnum } else { 0 }
    };
    let fds = std::fs::read_dir("/dev/fd").map(|d| d.count()).unwrap_or(0);
    ProcessResourceDiag {
        gdi_objects: 0,
        user_objects: 0,
        handle_count: u32::try_from(fds).unwrap_or(u32::MAX),
        thread_count: u32::try_from(threads).unwrap_or(0),
        system_ram_total_mb: total_memory_mb(),
        system_ram_avail_mb: None,
    }
}

pub fn collect_os_env_info() -> OsEnvInfo {
    let version = sysctl_string(c"kern.osproductversion").unwrap_or_default();
    OsEnvInfo {
        os_name: format!("macOS {version}").trim().to_owned(),
        build_number: 0,
        ubr: 0,
        display_version: sysctl_string(c"kern.osversion").unwrap_or_default(),
        arch: std::env::consts::ARCH.to_owned(),
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        total_ram_gb: total_memory_mb()
            .map_or(0, |total| u32::try_from(total.div_ceil(1024)).unwrap_or(u32::MAX)),
        gpu_adapters: sysctl_string(c"machdep.cpu.brand_string").into_iter().collect(),
    }
}

/// `capture::Monitor` rects are `(left, top, right, bottom)`; `MonitorInfo` wants `[left, top, width, height]`.
fn monitor_infos(monitors: &[crate::capture::Monitor]) -> Vec<MonitorInfo> {
    let rect = |(l, t, r, b): (i32, i32, i32, i32)| [l, t, (r - l).max(0), (b - t).max(0)];
    monitors
        .iter()
        .enumerate()
        .map(|(index, m)| MonitorInfo {
            index,
            is_primary: m.primary,
            bounds: rect(m.bounds),
            work_area: rect(m.work_area),
            dpi_x: 96,
            dpi_y: 96,
            scale_pct: 100,
            refresh_hz: 0,
        })
        .collect()
}

/// Active displays in physical pixels (see `capture::monitors`).
pub fn collect_display_topology() -> DisplayTopology {
    let monitors = monitor_infos(&crate::capture::monitors());
    DisplayTopology {
        monitor_count: monitors.len(),
        primary_screen: crate::capture::WindowFinder::get_screen_dimensions().into(),
        monitors,
    }
}

pub fn probe_game_window_diag(
    hwnd: Option<isize>,
    client_rect: Option<[i32; 4]>,
    _topology: &DisplayTopology,
) -> GameWindowDiag {
    GameWindowDiag {
        found: hwnd.is_some(),
        is_foreground: hwnd.is_some_and(crate::capture::WindowFinder::is_window_foreground),
        is_minimized: false,
        is_borderless_guess: false,
        client_rect,
        window_rect: client_rect,
        monitor_index: None,
        monitor_scale_pct: None,
    }
}

/// Shows `path` selected in Finder, or opens it if it is a folder.
pub fn reveal_path_in_explorer(path: &Path) -> bool {
    let mut cmd = std::process::Command::new(gh_core::paths::SYSTEM_OPEN_COMMAND);
    if !path.is_dir() {
        cmd.arg("-R");
    }
    cmd.arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_system_facts() {
        let os = collect_os_env_info();
        assert!(os.os_name.starts_with("macOS 1") || os.os_name.starts_with("macOS 2"), "{os:?}");
        assert!(os.total_ram_gb > 0);
        let r = collect_process_resources();
        assert!(r.thread_count >= 1 && r.handle_count >= 3, "{r:?}");
    }
}
