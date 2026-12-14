use crate::os::sys::time::time;
use core::{ops::Deref, time::Duration};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SystemTime(time::SystemTime);

impl SystemTime {
    pub const UNIX_EPOCH: Self = Self(time::SystemTime::UNIX_EPOCH);

    pub fn sub_time(&self, other: impl SystemTimeArgs) -> Result<Duration, Duration> {
        let other = other.as_time_ref();
        self.0.sub_time(&(other.0))
    }
}

impl From<time::SystemTime> for SystemTime {
    #[inline]
    fn from(value: time::SystemTime) -> Self {
        Self(value)
    }
}

pub trait SystemTimeArgs {
    fn as_time_ref(&self) -> &SystemTime;
}

impl<S> SystemTimeArgs for &S
where
    S: SystemTimeArgs,
{
    #[inline]
    fn as_time_ref(&self) -> &SystemTime {
        (**self).as_time_ref()
    }
}

impl<S> SystemTimeArgs for &mut S
where
    S: SystemTimeArgs,
{
    #[inline]
    fn as_time_ref(&self) -> &SystemTime {
        (**self).as_time_ref()
    }
}

impl SystemTimeArgs for SystemTime {
    #[inline]
    fn as_time_ref(&self) -> &SystemTime {
        self
    }
}
