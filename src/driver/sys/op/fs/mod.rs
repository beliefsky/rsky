mod iour;

use crate::os::fs::{Mode, OpenFlags, PathArgs};
use std::os::fd::{AsFd, OwnedFd};

pub struct OpenFile<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    pub(crate) dirfd: F,
    pub(crate) path: P,
    pub(crate) flags: OpenFlags,
    pub(crate) mode: Mode,
    pub(crate) opened_fd: Option<OwnedFd>,
}

impl<F, P> OpenFile<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    pub fn new(dirfd: F, path: P, flags: OpenFlags, mode: Mode) -> Self {
        Self {
            dirfd,
            path,
            flags,
            mode,
            opened_fd: None,
        }
    }

    pub fn into_inner(self) -> OwnedFd {
        self.opened_fd.expect("socket not created")
    }
}

pub struct TruncateFile<F>
where
    F: AsFd,
{
    pub(crate) fd: F,
    pub(crate) size: u64,
}

impl<F> TruncateFile<F>
where
    F: AsFd,
{
    pub fn new(fd: F, size: u64) -> Self {
        Self { fd, size }
    }
}

pub struct Sync<F>
where
    F: AsFd,
{
    pub(crate) fd: F,
    pub(crate) datasync: bool,
}

impl<F> Sync<F>
where
    F: AsFd,
{
    pub fn new(fd: F, datasync: bool) -> Self {
        Self { fd, datasync }
    }
}

pub struct CloseFile {
    pub(crate) fd: Option<OwnedFd>,
}

impl CloseFile {
    pub fn new(fd: OwnedFd) -> Self {
        Self { fd: Some(fd) }
    }
}
