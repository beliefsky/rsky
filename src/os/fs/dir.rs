use std::os::fd::{AsFd, BorrowedFd};

use crate::os::sys::fs;

pub struct CurrentDir;

impl AsFd for CurrentDir {
    fn as_fd(&self) -> BorrowedFd<'_> {
        unsafe { BorrowedFd::borrow_raw(fs::AT_FDCWD) }
    }
}
