use crate::os::{
    sys::fs::{self, statx::Statx},
    time::SystemTime,
};
use core::mem;

#[repr(transparent)]
pub struct Metadata(Statx);

impl Metadata {
    pub fn flags(&self) -> MetadataFlags {
        MetadataFlags(self.0.flags())
    }

    pub fn len(&self) -> Option<u64> {
        if self.flags().contains(MetadataFlags::LEN) {
            Some(self.0.len())
        } else {
            None
        }
    }

    pub fn created(&self) -> Option<SystemTime> {
        if self.flags().contains(MetadataFlags::CREATE_TIME) {
            Some(self.0.created().into())
        } else {
            None
        }
    }

    pub fn accessed(&self) -> Option<SystemTime> {
        if self.flags().contains(MetadataFlags::ACCESS_TIME) {
            Some(self.0.accessed().into())
        } else {
            None
        }
    }

    pub fn modified(&self) -> Option<SystemTime> {
        if self.flags().contains(MetadataFlags::MODIFIED_TIME) {
            Some(self.0.modified().into())
        } else {
            None
        }
    }
}

impl Default for Metadata {
    fn default() -> Self {
        unsafe { mem::zeroed() }
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct MetadataFlags(u32);

impl MetadataFlags {
    pub const TYPE: Self = Self(fs::STATX_TYPE); // 文件类型
    pub const CREATE_TIME: Self = Self(fs::STATX_CTIME); // 文件创建时间
    pub const ACCESS_TIME: Self = Self(fs::STATX_ATIME); // 文件访问时间
    pub const MODIFIED_TIME: Self = Self(fs::STATX_MTIME); // 修改时间

    pub const LEN: Self = Self(fs::STATX_SIZE); // 文件大小

    #[inline]
    pub fn insert(&mut self, flag: Self) {
        self.0 |= flag.0
    }

    #[inline]
    pub fn remove(&mut self, flag: Self) {
        self.0 &= !flag.0
    }

    #[inline]
    pub fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    #[inline]
    pub const fn union(self, flag: Self) -> Self {
        Self(self.0 | flag.0)
    }

    #[inline]
    pub(crate) fn bits(self) -> u32 {
        self.0
    }
}
