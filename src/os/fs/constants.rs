use crate::os::sys::{fs, io};

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct OpenFlags(u32);

impl OpenFlags {
    pub const CREATE: Self = Self(fs::O_CREAT); // 文件不存时自动创建
    pub const EXCL: Self = Self(fs::O_EXCL); // 文件已存在则返回错误，与CREATE合用实现CREATE_NEW
    pub const TRUNC: Self = Self(fs::O_TRUNC); // 文件存在且以写方式打开时，长度截断为 0
    pub const APPEND: Self = Self(fs::O_APPEND); // 自动把文件偏移定位到末尾，实现追加写
    pub const DIRECTORY: Self = Self(fs::O_DIRECTORY); // 文件夹

    pub const RDONLY: Self = Self(fs::O_RDONLY); // 只读模式
    pub const WRONLY: Self = Self(fs::O_WRONLY); // 只写模式
    pub const RDWR: Self = Self(fs::O_RDWR); // 可读可写

    pub(crate) const CLOEXEC: Self = Self(io::O_CLOEXEC as _);

    pub fn new() -> Self {
        Self(0)
    }

    #[inline]
    pub fn insert(&mut self, flag: Self) {
        self.0 |= flag.0
    }

    #[inline]
    pub fn remove(&mut self, flag: Self) {
        self.0 &= !flag.0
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

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Mode(u32);

impl Mode {
    pub const IXUSR: Self = Self(fs::S_IXUSR);
    pub const IWUSR: Self = Self(fs::S_IWUSR);
    pub const IRUSR: Self = Self(fs::S_IRUSR);
    pub const IXGRP: Self = Self(fs::S_IXGRP);
    pub const IWGRP: Self = Self(fs::S_IWGRP);
    pub const IRGRP: Self = Self(fs::S_IRGRP);
    pub const IXOTH: Self = Self(fs::S_IXOTH);
    pub const IWOTH: Self = Self(fs::S_IWOTH);
    pub const IROTH: Self = Self(fs::S_IROTH);

    pub fn new() -> Self {
        Self(0)
    }

    #[inline]
    pub fn insert(&mut self, flag: Self) {
        self.0 |= flag.0
    }

    #[inline]
    pub fn remove(&mut self, flag: Self) {
        self.0 &= !flag.0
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
