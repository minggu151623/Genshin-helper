//! Loopback peer identity through `libproc`: same-uid check, program path, start time.
//!
//! Like Linux, macOS has no integrity levels or AppContainers and this app never runs as root,
//! so those verdict fields are always false.

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopbackPeerInfo {
    pub pid: u32,
    pub same_user_sid: bool,
    pub is_app_container: bool,
    pub is_low_integrity: bool,
    pub is_elevated: bool,
    pub exe_path: Option<PathBuf>,
    pub creation_time_100ns: Option<u64>,
}

fn bsd_info(pid: u32) -> Option<libc::proc_bsdinfo> {
    let size = size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: a struct of integers, for which all zeroes is valid.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    // SAFETY: `info` is a valid buffer of `size` bytes.
    let got = unsafe {
        libc::proc_pidinfo(
            libc::c_int::try_from(pid).ok()?,
            libc::PROC_PIDTBSDINFO,
            0,
            (&raw mut info).cast(),
            size,
        )
    };
    (got == size).then_some(info)
}

fn start_time(info: &libc::proc_bsdinfo) -> u64 {
    (info.pbi_start_tvsec * 1_000_000 + info.pbi_start_tvusec) * 10
}

/// Start time since the Unix epoch. Used only as an opaque identity token to detect PID reuse.
pub fn query_process_creation_time(pid: u32) -> Option<u64> {
    bsd_info(pid).as_ref().map(start_time)
}

pub fn inspect_process_identity(pid: u32) -> Option<LoopbackPeerInfo> {
    let info = bsd_info(pid)?;
    // SAFETY: `geteuid` has no preconditions.
    let own_uid = unsafe { libc::geteuid() };
    Some(LoopbackPeerInfo {
        pid,
        same_user_sid: info.pbi_uid == own_uid,
        is_app_container: false,
        is_low_integrity: false,
        is_elevated: info.pbi_uid == 0,
        exe_path: gh_core::macos_procnet::process_exe_path(pid),
        creation_time_100ns: Some(start_time(&info)),
    })
}

/// Cross-account peers are not supported: the app never runs elevated here.
pub fn is_process_in_current_session(_pid: u32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspects_own_process() {
        let pid = std::process::id();
        let info = inspect_process_identity(pid).expect("own process");
        assert!(info.same_user_sid);
        let own_exe = std::env::current_exe().unwrap().canonicalize().unwrap();
        assert_eq!(info.exe_path.unwrap().canonicalize().unwrap(), own_exe);
        assert_eq!(info.creation_time_100ns, query_process_creation_time(pid));
        assert!(info.creation_time_100ns.is_some_and(|t| t > 0));
        assert_eq!(query_process_creation_time(u32::MAX), None);
    }
}
