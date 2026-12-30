//! macOS loopback socket ownership through `libproc` (Windows uses `GetExtendedTcpTable`, Linux
//! `/proc/net/tcp`).
//!
//! Only sockets of our own user are ever looked at: the system refuses the others without root.
//! Any failure means "unknown", which callers treat as "not allowed".

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

const TCP_LISTEN: i32 = 1;
const TCP_ESTABLISHED: i32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TcpSocket {
    state: i32,
    local: SocketAddr,
    remote: SocketAddr,
}

/// Reads the TCP part of a `struct socket_fdinfo` (`sys/proc_info.h`, 64-bit layout):
/// `proc_fileinfo` is 24 bytes, `socket_info.soi_kind` is at 232 and its protocol union at 240.
fn parse_tcp_socket(raw: &[u8]) -> Option<TcpSocket> {
    const KIND: usize = 24 + 232;
    const IN: usize = 24 + 240; // `struct in_sockinfo`, first member of `tcp_sockinfo`
    const SOCKINFO_TCP: i32 = 2;
    let int = |at: usize| Some(i32::from_ne_bytes(raw.get(at..at + 4)?.try_into().ok()?));
    let port = |at: usize| Some(u16::from_be_bytes(raw.get(at..at + 2)?.try_into().ok()?));
    if int(KIND)? != SOCKINFO_TCP {
        return None;
    }
    let state = int(IN + 80)?;
    let vflag = *raw.get(IN + 24)?;
    let ip = |at: usize| -> Option<IpAddr> {
        let bytes: [u8; 16] = raw.get(at..at + 16)?.try_into().ok()?;
        if vflag & 1 != 0 {
            let [.., a, b, c, d] = bytes;
            Some(Ipv4Addr::new(a, b, c, d).into())
        } else if vflag & 2 != 0 {
            Some(Ipv6Addr::from(bytes).to_canonical())
        } else {
            None
        }
    };
    Some(TcpSocket {
        state,
        local: SocketAddr::new(ip(IN + 48)?, port(IN + 4)?),
        remote: SocketAddr::new(ip(IN + 32)?, port(IN)?),
    })
}

/// PID of our process listening on `127.0.0.1:port`, the address the server binds.
#[cfg(target_os = "macos")]
pub fn loopback_listener_pid(port: u16) -> Option<u32> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    libproc::find_socket_owner(|s| s.state == TCP_LISTEN && s.local == address)
}

/// PID of the local process that opened the client end `peer_addr` of a connection to `server_port`.
#[cfg(target_os = "macos")]
pub fn resolve_loopback_peer_pid(peer_addr: SocketAddr, server_port: u16) -> Option<u32> {
    let peer = SocketAddr::new(peer_addr.ip().to_canonical(), peer_addr.port());
    libproc::find_socket_owner(|s| {
        s.state == TCP_ESTABLISHED
            && s.local == peer
            && (server_port == 0 || s.remote.port() == server_port)
    })
}

#[cfg(target_os = "macos")]
pub use libproc::process_exe_path;

#[cfg(target_os = "macos")]
mod libproc {
    use super::{TcpSocket, parse_tcp_socket};
    use libc::{c_int, c_void};
    use std::path::PathBuf;

    const PROC_UID_ONLY: u32 = 4;
    const PROX_FDTYPE_SOCKET: u32 = 2;
    const PROC_PIDFDSOCKETINFO: c_int = 3;

    /// Fills a growing buffer through `call(buffer, size_in_bytes)`, which returns the bytes used.
    fn read_list<T: Copy + Default>(call: impl Fn(*mut c_void, c_int) -> c_int) -> Vec<T> {
        let item = size_of::<T>();
        let mut buf = vec![T::default(); 256];
        loop {
            let bytes = c_int::try_from(buf.len() * item).unwrap_or(c_int::MAX);
            let used = usize::try_from(call(buf.as_mut_ptr().cast(), bytes)).unwrap_or(0) / item;
            // A full buffer may have been cut short.
            if used < buf.len() || buf.len() >= 1 << 18 {
                buf.truncate(used);
                return buf;
            }
            buf.resize(buf.len() * 4, T::default());
        }
    }

    #[derive(Clone, Copy, Default)]
    #[repr(C)]
    struct FdInfo {
        fd: i32,
        kind: u32,
    }

    /// First process of our user that has a TCP socket matching `want`.
    pub fn find_socket_owner(want: impl Fn(&TcpSocket) -> bool) -> Option<u32> {
        // SAFETY: `geteuid` has no preconditions.
        let uid = unsafe { libc::geteuid() };
        // SAFETY: `read_list` passes a buffer of exactly the size given.
        let pids = read_list::<c_int>(|p, n| unsafe { libc::proc_listpids(PROC_UID_ONLY, uid, p, n) });
        pids.into_iter().filter(|&pid| pid > 0).find_map(|pid| {
            // SAFETY: as above; `FdInfo` has the layout of `struct proc_fdinfo`.
            let fds = read_list::<FdInfo>(|p, n| unsafe {
                libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, p, n)
            });
            fds.iter()
                .filter(|f| f.kind == PROX_FDTYPE_SOCKET)
                .filter_map(|f| socket(pid, f.fd))
                .any(|s| want(&s))
                .then(|| u32::try_from(pid).ok())
                .flatten()
        })
    }

    fn socket(pid: c_int, fd: c_int) -> Option<TcpSocket> {
        let mut raw = [0u64; 128];
        let size = size_of_val(&raw) as c_int;
        // SAFETY: the buffer has `size` bytes and is larger than `struct socket_fdinfo`.
        let got = unsafe {
            libc::proc_pidfdinfo(pid, fd, PROC_PIDFDSOCKETINFO, raw.as_mut_ptr().cast(), size)
        };
        let got = usize::try_from(got).ok()?;
        // SAFETY: plain bytes of an initialised array.
        let bytes = unsafe { std::slice::from_raw_parts(raw.as_ptr().cast::<u8>(), size_of_val(&raw)) };
        parse_tcp_socket(bytes.get(..got)?)
    }

    /// Path of the program `pid` runs, with links resolved by the system.
    pub fn process_exe_path(pid: u32) -> Option<PathBuf> {
        use std::os::unix::ffi::OsStringExt;
        let mut buf = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        // SAFETY: the buffer has the size given.
        let len = unsafe {
            libc::proc_pidpath(c_int::try_from(pid).ok()?, buf.as_mut_ptr().cast(), buf.len() as u32)
        };
        buf.truncate(usize::try_from(len).ok().filter(|&n| n > 0)?);
        Some(PathBuf::from(std::ffi::OsString::from_vec(buf)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `socket_fdinfo` as the kernel fills it, at the offsets of `sys/proc_info.h`.
    fn record(kind: i32, state: i32, vflag: u8, local: (&[u8], u16), remote: (&[u8], u16)) -> Vec<u8> {
        let mut b = vec![0u8; 792];
        b[256..260].copy_from_slice(&kind.to_ne_bytes());
        // Ports are big-endian values in the low half of an `int`.
        b[264..266].copy_from_slice(&remote.1.to_be_bytes());
        b[268..270].copy_from_slice(&local.1.to_be_bytes());
        b[288] = vflag;
        b[296 + 16 - remote.0.len()..312].copy_from_slice(remote.0);
        b[312 + 16 - local.0.len()..328].copy_from_slice(local.0);
        b[344..348].copy_from_slice(&state.to_ne_bytes());
        b
    }

    #[test]
    fn parses_ipv4_and_ipv6_tcp_records() {
        let lo = [127u8, 0, 0, 1];
        let s = parse_tcp_socket(&record(2, 4, 1, (&lo, 54321), (&lo, 8765))).unwrap();
        assert_eq!(s.local, "127.0.0.1:54321".parse().unwrap());
        assert_eq!(s.remote, "127.0.0.1:8765".parse().unwrap());
        assert_eq!(s.state, TCP_ESTABLISHED);

        let lo6 = Ipv6Addr::LOCALHOST.octets();
        let s = parse_tcp_socket(&record(2, 1, 2, (&lo6, 8765), (&[0; 16], 0))).unwrap();
        assert_eq!(s.local, "[::1]:8765".parse().unwrap());
        assert_eq!(s.state, TCP_LISTEN);

        // An IPv4 connection on an IPv6 socket.
        let mapped = Ipv4Addr::LOCALHOST.to_ipv6_mapped().octets();
        let s = parse_tcp_socket(&record(2, 4, 2, (&mapped, 1), (&mapped, 2))).unwrap();
        assert_eq!(s.local, "127.0.0.1:1".parse().unwrap());
    }

    #[test]
    fn refuses_other_sockets_and_short_records() {
        let lo = [127u8, 0, 0, 1];
        let tcp = record(2, 4, 1, (&lo, 1), (&lo, 2));
        assert!(parse_tcp_socket(&tcp[..300]).is_none());
        assert!(parse_tcp_socket(&record(1, 4, 1, (&lo, 1), (&lo, 2))).is_none(), "not TCP");
        assert!(parse_tcp_socket(&record(2, 4, 0, (&lo, 1), (&lo, 2))).is_none(), "no IP version");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn resolves_own_pid_for_live_loopback_connection() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert_eq!(loopback_listener_pid(port), Some(std::process::id()));

        let client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let (_server_side, peer) = listener.accept().unwrap();
        assert_eq!(peer, client.local_addr().unwrap());
        assert_eq!(resolve_loopback_peer_pid(peer, port), Some(std::process::id()));
        assert_eq!(resolve_loopback_peer_pid(peer, port.wrapping_add(1)), None);
        let made_up = SocketAddr::new(peer.ip(), peer.port().wrapping_add(1));
        assert_eq!(resolve_loopback_peer_pid(made_up, port), None);

        drop(listener);
        assert_eq!(loopback_listener_pid(port), None);
    }

    /// The real case: the client is another process (the browser) of the same user.
    #[cfg(target_os = "macos")]
    #[test]
    fn resolves_the_pid_and_path_of_another_process() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut nc = std::process::Command::new("/usr/bin/nc")
            .args(["127.0.0.1", &port.to_string()])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let (_server_side, peer) = listener.accept().unwrap();
        let pid = resolve_loopback_peer_pid(peer, port);
        let path = process_exe_path(nc.id());
        let _ = nc.kill();
        let _ = nc.wait();
        assert_eq!(pid, Some(nc.id()));
        assert_eq!(path, Some(std::path::PathBuf::from("/usr/bin/nc")));
    }
}
