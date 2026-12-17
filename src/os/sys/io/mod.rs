pub(crate) mod errno;
pub(crate) mod io_vec;

pub(crate) const O_CLOEXEC: i32 = 0x80000;

pub(crate) const STDIN_FILENO: i32 = 0;
pub(crate) const STDOUT_FILENO: i32 = 1;
pub(crate) const STDERR_FILENO: i32 = 2;
