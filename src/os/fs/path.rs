use alloc::{alloc::Allocator, boxed::Box, rc::Rc, string::String, sync::Arc, vec::Vec};

#[repr(transparent)]
pub struct MaybePath {
    inner: [u8],
}

impl MaybePath {
    pub fn from_str(s: &str) -> &MaybePath {
        Self::from_bytes(s.as_bytes())
    }

    pub fn from_bytes(bytes: &[u8]) -> &MaybePath {
        unsafe { &*(bytes as *const [u8] as *const MaybePath) }
    }

    pub fn check(&self) -> bool {
        self.inner.is_empty() || self.inner[self.inner.len() - 1] == 0
    }

    pub fn to_path(&self) -> Path {
        unsafe { Path::from_bytes_unchecked(&self.inner, self.check()) }
    }

    pub fn as_bytes(&self) -> &[u8] {
        if self.inner.is_empty() {
            b"\0"
        } else {
            &self.inner
        }
    }
}

#[repr(transparent)]
pub struct Path {
    inner: Box<[u8]>,
}

impl Path {
    pub fn as_path_bytes(&self) -> &[u8] {
        &self.inner
    }

    pub unsafe fn from_bytes_unchecked(bytes: &[u8], with_null: bool) -> Self {
        if with_null {
            Self {
                inner: bytes.to_vec().into_boxed_slice(),
            }
        } else {
            let mut vec = Vec::with_capacity(bytes.len() + 1);
            vec.extend_from_slice(bytes);
            vec.push(0);
            Self {
                inner: vec.into_boxed_slice(),
            }
        }
    }
}

pub trait PathArgs: 'static {
    fn as_maybe_path(&self) -> &MaybePath;
}

impl<T> PathArgs for &'static T
where
    T: PathArgs + ?Sized,
{
    #[inline]
    fn as_maybe_path(&self) -> &MaybePath {
        (**self).as_maybe_path()
    }
}

impl<T> PathArgs for &'static mut T
where
    T: PathArgs + ?Sized,
{
    #[inline]
    fn as_maybe_path(&self) -> &MaybePath {
        (**self).as_maybe_path()
    }
}

impl<T, A> PathArgs for Box<T, A>
where
    T: PathArgs + ?Sized + 'static,
    A: Allocator + 'static,
{
    #[inline]
    fn as_maybe_path(&self) -> &MaybePath {
        (**self).as_maybe_path()
    }
}

impl<T> PathArgs for Rc<T>
where
    T: PathArgs + ?Sized + 'static,
{
    #[inline]
    fn as_maybe_path(&self) -> &MaybePath {
        (**self).as_maybe_path()
    }
}

impl<T> PathArgs for Arc<T>
where
    T: PathArgs + ?Sized + 'static,
{
    #[inline]
    fn as_maybe_path(&self) -> &MaybePath {
        (**self).as_maybe_path()
    }
}

impl PathArgs for MaybePath {
    fn as_maybe_path(&self) -> &MaybePath {
        self
    }
}

impl PathArgs for Path {
    fn as_maybe_path(&self) -> &MaybePath {
        MaybePath::from_bytes(self.as_path_bytes())
    }
}

impl PathArgs for str {
    fn as_maybe_path(&self) -> &MaybePath {
        MaybePath::from_str(self)
    }
}

impl PathArgs for [u8] {
    fn as_maybe_path(&self) -> &MaybePath {
        MaybePath::from_bytes(self)
    }
}

impl<const N: usize> PathArgs for [u8; N] {
    fn as_maybe_path(&self) -> &MaybePath {
        MaybePath::from_bytes(self)
    }
}

impl PathArgs for String {
    fn as_maybe_path(&self) -> &MaybePath {
        MaybePath::from_bytes(self.as_bytes())
    }
}

impl PathArgs for Vec<u8> {
    fn as_maybe_path(&self) -> &MaybePath {
        MaybePath::from_bytes(self.as_ref())
    }
}
