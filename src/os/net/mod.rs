mod constants;
mod send_recv;
mod sockaddr;

pub use constants::{AddressFamily, Protocol, RawSocketType, SocketType};
pub use send_recv::{RecvFlags, SendFlags, Shutdown};
pub use sockaddr::{EMPTY_SOCK_ADDR, SockAddr, SockAddrArgs, SockAddrArgsMut};

pub(crate) mod sys {
    use crate::os::sys;

    pub(crate) use sys::net::msghdr::Msghdr;

    pub(crate) const SOCK_CLOEXEC: i32 = sys::io::O_CLOEXEC;
}
