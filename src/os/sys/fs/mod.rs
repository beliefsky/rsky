pub(crate) const AT_FDCWD: i32 = -100;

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

#[cfg(target_arch = "x86_64")]
pub(crate) use x86_64::*;

#[cfg(target_arch = "x86_64")]
mod x86_64 {
    pub(crate) const O_CREAT: u32 = 64;
    pub(crate) const O_EXCL: u32 = 128;
    pub(crate) const O_TRUNC: u32 = 512;
    pub(crate) const O_APPEND: u32 = 1024;
}
