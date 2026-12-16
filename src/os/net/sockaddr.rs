use alloc::{alloc::Allocator, boxed::Box, rc::Rc, sync::Arc};
use core::{
    mem::{self, MaybeUninit},
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6},
    ptr,
};

use super::{
    super::sys::net::{self, addr},
    AddressFamily,
};

pub const EMPTY_SOCK_ADDR: () = ();

#[derive(Clone)]
pub struct SockAddr {
    storage: addr::SocketAddrStorage,
    len: net::Socklen,
}

impl SockAddr {
    #[inline]
    pub fn family(&self) -> AddressFamily {
        AddressFamily::from_raw(self.storage.ss_family)
    }

    #[inline]
    pub fn len(&self) -> net::Socklen {
        self.len
    }

    pub fn as_addr(&self) -> Option<SocketAddr> {
        let addr = match self.family() {
            AddressFamily::INET => {
                let storage = unsafe { &(*self.as_ptr::<addr::SocketAddrIn>()) };

                SocketAddr::V4(SocketAddrV4::new(
                    Ipv4Addr::from(storage.sin_addr.s_addr.to_ne_bytes()),
                    storage.sin_port.to_be(),
                ))
            }
            AddressFamily::INET6 => {
                let storage = unsafe { &(*self.as_ptr::<addr::SocketAddrIn6>()) };
                SocketAddr::V6(SocketAddrV6::new(
                    Ipv6Addr::from(storage.sin6_addr.s6_addr),
                    storage.sin6_port.to_be(),
                    storage.sin6_flowinfo,
                    storage.sin6_scope_id,
                ))
            }
            _ => {
                return None;
            }
        };
        Some(addr)
    }

    fn as_ptr<T>(&self) -> *const T {
        &self.storage as *const addr::SocketAddrStorage as _
    }

    #[inline]
    fn as_len_ptr(&self) -> (*const addr::SocketAddrStorage, net::Socklen) {
        (&self.storage as *const addr::SocketAddrStorage, self.len)
    }

    #[inline]
    fn reset_len_mut_ptr(&mut self) -> (*mut addr::SocketAddrStorage, *mut net::Socklen) {
        self.len = mem::size_of::<addr::SocketAddrStorage>() as _;
        let addr = &mut self.storage as *mut addr::SocketAddrStorage;
        (addr, &mut self.len)
    }
}

impl Default for SockAddr {
    fn default() -> Self {
        SockAddr {
            storage: unsafe { mem::zeroed() },
            len: mem::size_of::<addr::SocketAddrStorage>() as _,
        }
    }
}

impl From<SocketAddr> for SockAddr {
    fn from(addr: SocketAddr) -> SockAddr {
        match addr {
            SocketAddr::V4(addr) => addr.into(),
            SocketAddr::V6(addr) => addr.into(),
        }
    }
}

impl From<SocketAddrV4> for SockAddr {
    fn from(addr: SocketAddrV4) -> Self {
        let mut storage = unsafe { mem::zeroed::<addr::SocketAddrStorage>() };
        let len = {
            let storage = unsafe { &mut *ptr::addr_of_mut!(storage).cast::<addr::SocketAddrIn>() };
            storage.sin_family = AddressFamily::INET.as_raw();
            storage.sin_port = addr.port().to_be();
            storage.sin_addr.s_addr = u32::from_ne_bytes(addr.ip().octets());

            mem::size_of::<addr::SocketAddrIn>() as _
        };

        SockAddr { storage, len }
    }
}

impl From<SocketAddrV6> for SockAddr {
    fn from(addr: SocketAddrV6) -> SockAddr {
        let mut storage = unsafe { mem::zeroed::<addr::SocketAddrStorage>() };
        let len = {
            let storage = unsafe { &mut *ptr::addr_of_mut!(storage).cast::<addr::SocketAddrIn6>() };
            storage.sin6_family = AddressFamily::INET6.as_raw();
            storage.sin6_port = addr.port().to_be();
            storage.sin6_addr.s6_addr = addr.ip().octets();
            storage.sin6_flowinfo = addr.flowinfo();
            storage.sin6_scope_id = addr.scope_id();

            mem::size_of::<addr::SocketAddrIn6>() as _
        };
        SockAddr { storage, len }
    }
}

// trait SockAddrArgs
pub trait SockAddrArgs: 'static {
    fn addr_family(&self) -> AddressFamily;

    fn addr_len_ptr(&self) -> (*const addr::SocketAddrStorage, net::Socklen);
}

impl<S> SockAddrArgs for &'static S
where
    S: SockAddrArgs + ?Sized,
{
    #[inline]
    fn addr_family(&self) -> AddressFamily {
        (**self).addr_family()
    }

    #[inline]
    fn addr_len_ptr(&self) -> (*const addr::SocketAddrStorage, net::Socklen) {
        (**self).addr_len_ptr()
    }
}

impl<S> SockAddrArgs for &'static mut S
where
    S: SockAddrArgs + ?Sized,
{
    #[inline]
    fn addr_family(&self) -> AddressFamily {
        (**self).addr_family()
    }

    #[inline]
    fn addr_len_ptr(&self) -> (*const addr::SocketAddrStorage, net::Socklen) {
        (**self).addr_len_ptr()
    }
}

impl<S, A> SockAddrArgs for Box<S, A>
where
    S: SockAddrArgs + ?Sized + 'static,
    A: Allocator + 'static,
{
    #[inline]
    fn addr_family(&self) -> AddressFamily {
        (**self).addr_family()
    }

    #[inline]
    fn addr_len_ptr(&self) -> (*const addr::SocketAddrStorage, net::Socklen) {
        (**self).addr_len_ptr()
    }
}

impl<S> SockAddrArgs for Rc<S>
where
    S: SockAddrArgs + ?Sized + 'static,
{
    #[inline]
    fn addr_family(&self) -> AddressFamily {
        (**self).addr_family()
    }

    #[inline]
    fn addr_len_ptr(&self) -> (*const addr::SocketAddrStorage, net::Socklen) {
        (**self).addr_len_ptr()
    }
}

impl<S> SockAddrArgs for Arc<S>
where
    S: SockAddrArgs + ?Sized + 'static,
{
    #[inline]
    fn addr_family(&self) -> AddressFamily {
        (**self).addr_family()
    }

    #[inline]
    fn addr_len_ptr(&self) -> (*const addr::SocketAddrStorage, net::Socklen) {
        (**self).addr_len_ptr()
    }
}

impl SockAddrArgs for SockAddr {
    #[inline]
    fn addr_family(&self) -> AddressFamily {
        self.family()
    }

    #[inline]
    fn addr_len_ptr(&self) -> (*const addr::SocketAddrStorage, net::Socklen) {
        self.as_len_ptr()
    }
}

// trait SockAddrArgsMut
pub trait SockAddrArgsMut: 'static {
    fn addr_reset_len_mut_ptr(&mut self) -> (*mut addr::SocketAddrStorage, *mut net::Socklen);
}

impl<S> SockAddrArgsMut for &'static mut S
where
    S: SockAddrArgsMut + ?Sized,
{
    #[inline]
    fn addr_reset_len_mut_ptr(&mut self) -> (*mut addr::SocketAddrStorage, *mut net::Socklen) {
        (**self).addr_reset_len_mut_ptr()
    }
}

impl<S, A> SockAddrArgsMut for Box<S, A>
where
    S: SockAddrArgsMut + ?Sized + 'static,
    A: Allocator + 'static,
{
    #[inline]
    fn addr_reset_len_mut_ptr(&mut self) -> (*mut addr::SocketAddrStorage, *mut net::Socklen) {
        (**self).addr_reset_len_mut_ptr()
    }
}

impl SockAddrArgsMut for SockAddr {
    #[inline]
    fn addr_reset_len_mut_ptr(&mut self) -> (*mut addr::SocketAddrStorage, *mut net::Socklen) {
        self.reset_len_mut_ptr()
    }
}
impl SockAddrArgsMut for MaybeUninit<SockAddr> {
    #[inline]
    fn addr_reset_len_mut_ptr(&mut self) -> (*mut addr::SocketAddrStorage, *mut net::Socklen) {
        let addr = unsafe { self.assume_init_mut() };
        addr.reset_len_mut_ptr()
    }
}

impl SockAddrArgsMut for () {
    #[inline]
    fn addr_reset_len_mut_ptr(&mut self) -> (*mut addr::SocketAddrStorage, *mut net::Socklen) {
        (ptr::null_mut(), ptr::null_mut())
    }
}
