use core::time::Duration;

const NSEC_PER_SEC: u32 = 1_000_000_000;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SystemTime {
    pub(crate) tv_sec: i64,
    pub(crate) tv_nsec: u32,
}

impl SystemTime {
    pub(crate) const UNIX_EPOCH: Self = unsafe { Self::from_unchecked(0, 0) };

    #[inline]
    pub(crate) const unsafe fn from_unchecked(tv_sec: i64, tv_nsec: u32) -> Self {
        Self { tv_sec, tv_nsec }
    }

    pub(crate) fn sub_time(&self, other: &Self) -> Result<Duration, Duration> {
        let sub_fn = |a: &Self, b: &Self| {
            if a.tv_nsec >= b.tv_nsec {
                (a.tv_sec - b.tv_sec, a.tv_nsec - b.tv_nsec)
            } else {
                (
                    a.tv_sec - 1 - b.tv_sec,
                    a.tv_nsec + (NSEC_PER_SEC - b.tv_nsec),
                )
            }
        };

        if self >= other {
            let (secs, nsec) = sub_fn(self, other);
            Ok(Duration::new(secs.cast_unsigned(), nsec))
        } else {
            let (secs, nsec) = sub_fn(other, self);
            Err(Duration::new(secs.cast_unsigned(), nsec))
        }
    }
}
