use crate::os::sys::{Padding, time::time::SystemTime};

#[repr(C)]
#[derive(Clone)]
pub struct Statx {
    pub(crate) stx_mask: u32,
    pub(crate) stx_blksize: u32,
    pub(crate) stx_attributes: u64,
    pub(crate) stx_nlink: u32,
    pub(crate) stx_uid: u32,
    pub(crate) stx_gid: u32,
    pub(crate) stx_mode: u16,
    __statx_pad1: Padding<[u16; 1]>,
    pub(crate) stx_ino: u64,
    pub(crate) stx_size: u64,
    pub(crate) stx_blocks: u64,
    pub(crate) stx_attributes_mask: u64,
    pub(crate) stx_atime: StatxTimestamp,
    pub(crate) stx_btime: StatxTimestamp,
    pub(crate) stx_ctime: StatxTimestamp,
    pub(crate) stx_mtime: StatxTimestamp,
    pub(crate) stx_rdev_major: u32,
    pub(crate) stx_rdev_minor: u32,
    pub(crate) stx_dev_major: u32,
    pub(crate) stx_dev_minor: u32,
    __statx_pad2: Padding<[u64; 14]>,
}

impl Statx {
    #[inline]
    pub fn flags(&self) -> u32 {
        self.stx_mask
    }

    #[inline]
    pub fn len(&self) -> u64 {
        self.stx_size
    }

    #[inline]
    pub fn created(&self) -> SystemTime {
        self.stx_ctime.value()
    }

    #[inline]
    pub fn accessed(&self) -> SystemTime {
        self.stx_atime.value()
    }

    #[inline]
    pub fn modified(&self) -> SystemTime {
        self.stx_mtime.value()
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct StatxTimestamp {
    pub(crate) tv_sec: i64,
    pub(crate) tv_nsec: u32,
    __reserved: Padding<[i32; 1]>,
}

impl StatxTimestamp {
    #[inline]
    pub fn value(&self) -> SystemTime {
        println!("{}.{}", self.tv_sec, self.tv_nsec);
        unsafe { SystemTime::from_unchecked(self.tv_sec, self.tv_nsec) }
    }
}
