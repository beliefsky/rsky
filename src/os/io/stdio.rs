use std::os::fd::{AsFd, BorrowedFd, RawFd};

use crate::os::sys::io;

pub struct Stdio(RawFd);

impl Stdio {
    pub const IN: Self = Self(io::STDIN_FILENO);
    pub const OUT: Self = Self(io::STDOUT_FILENO);
    pub const ERR: Self = Self(io::STDERR_FILENO);
}

impl AsFd for Stdio {
    fn as_fd(&self) -> BorrowedFd<'_> {
        unsafe { BorrowedFd::borrow_raw(self.0) }
    }
}
