pub(crate) mod statx;

pub(crate) const AT_FDCWD: i32 = -100;
pub(crate) const AT_SYMLINK_NOFOLLOW: i32 = 0x100;
pub(crate) const AT_REMOVEDIR: i32 = 0x200;
pub(crate) const AT_EMPTY_PATH: i32 = 0x1000;

pub(crate) const O_RDONLY: u32 = 0;
pub(crate) const O_WRONLY: u32 = 1;
pub(crate) const O_RDWR: u32 = 2;

pub(crate) const S_IXUSR: u32 = 0o0100;
pub(crate) const S_IWUSR: u32 = 0o0200;
pub(crate) const S_IRUSR: u32 = 0o0400;
pub(crate) const S_IXGRP: u32 = 0o0010;
pub(crate) const S_IWGRP: u32 = 0o0020;
pub(crate) const S_IRGRP: u32 = 0o0040;
pub(crate) const S_IXOTH: u32 = 0o0001;
pub(crate) const S_IWOTH: u32 = 0o0002;
pub(crate) const S_IROTH: u32 = 0o0004;

pub(crate) const STATX_TYPE: u32 = 0x0001;
// pub(crate) const STATX_MODE: u32 = 0x0002;
// pub(crate) const STATX_NLINK: u32 = 0x0004;
// pub(crate) const STATX_UID: u32 = 0x0008;
// pub(crate) const STATX_GID: u32 = 0x0010;
pub(crate) const STATX_ATIME: u32 = 0x0020;
pub(crate) const STATX_MTIME: u32 = 0x0040;
pub(crate) const STATX_CTIME: u32 = 0x0080;
// pub(crate) const STATX_INO: u32 = 0x0100;
pub(crate) const STATX_SIZE: u32 = 0x0200;
// pub(crate) const STATX_BLOCKS: u32 = 0x0400;
// pub(crate) const STATX_BASIC_STATS: u32 = 0x07ff;
// pub(crate) const STATX_BTIME: u32 = 0x0800;
// pub(crate) const STATX_MNT_ID: u32 = 0x1000;
// pub(crate) const STATX_DIOALIGN: u32 = 0x2000;
// pub(crate) const STATX_ALL: u32 = 0x0fff;

#[cfg(target_arch = "x86_64")]
pub(crate) use x86_64::*;

#[cfg(target_arch = "x86_64")]
mod x86_64 {
    pub(crate) const O_CREAT: u32 = 64;
    pub(crate) const O_EXCL: u32 = 128;
    pub(crate) const O_TRUNC: u32 = 512;
    pub(crate) const O_APPEND: u32 = 1024;
    // pub(crate) const O_DIRECT: u32 = 0x4000;
    pub(crate) const O_DIRECTORY: u32 = 0x10000;
}
