mod iour;

use crate::os::fs::{Metadata, MetadataFlags, Mode, OpenFlags, PathArgs};
use core::mem::MaybeUninit;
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

pub struct FileMetadata<F>
where
    F: AsFd,
{
    pub(crate) fd: F,
    pub(crate) flags: MetadataFlags,
    pub(crate) metadata: MaybeUninit<Metadata>,
}

impl<F> FileMetadata<F>
where
    F: AsFd,
{
    pub fn new(fd: F, flags: MetadataFlags) -> Self {
        Self {
            fd,
            flags,
            metadata: MaybeUninit::uninit(),
        }
    }

    pub fn into_inner(self) -> Metadata {
        unsafe { self.metadata.assume_init() }
    }
}

pub struct PathMetadata<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    pub(crate) dirfd: F,
    pub(crate) path: P,
    pub(crate) follow_symlink: bool,
    pub(crate) flags: MetadataFlags,
    pub(crate) metadata: MaybeUninit<Metadata>,
}

impl<F, P> PathMetadata<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    pub fn new(dirfd: F, path: P, follow_symlink: bool, flags: MetadataFlags) -> Self {
        Self {
            dirfd,
            path,
            follow_symlink,
            flags,
            metadata: MaybeUninit::uninit(),
        }
    }

    pub fn into_inner(self) -> Metadata {
        unsafe { self.metadata.assume_init() }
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

pub struct CreateDir<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    pub(crate) dirfd: F,
    pub(crate) path: P,
    pub(crate) mode: Mode,
}

impl<F, P> CreateDir<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    pub fn new(dirfd: F, path: P, mode: Mode) -> Self {
        Self { dirfd, path, mode }
    }
}

pub struct Remove<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    pub(crate) dirfd: F,
    pub(crate) path: P,
    pub(crate) dir: bool,
}

impl<F, P> Remove<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    pub fn new(dirfd: F, path: P, dir: bool) -> Self {
        Self { dirfd, path, dir }
    }
}

pub struct Rename<F1, F2, P1, P2>
where
    F1: AsFd,
    F2: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    pub(crate) old_dirfd: F1,
    pub(crate) old_path: P1,
    pub(crate) new_dirfd: F2,
    pub(crate) new_path: P2,
}

impl<F1, F2, P1, P2> Rename<F1, F2, P1, P2>
where
    F1: AsFd,
    F2: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    pub fn new(old_dirfd: F1, old_path: P1, new_dirfd: F2, new_path: P2) -> Self {
        Self {
            old_dirfd,
            old_path,
            new_dirfd,
            new_path,
        }
    }
}

pub struct Symlink<F, P1, P2>
where
    F: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    pub(crate) dirfd: F,
    pub(crate) source: P1,
    pub(crate) target: P2,
}

impl<F, P1, P2> Symlink<F, P1, P2>
where
    F: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    pub fn new(dirfd: F, source: P1, target: P2) -> Self {
        Self {
            dirfd,
            source,
            target,
        }
    }
}

pub struct HardLink<F1, F2, P1, P2>
where
    F1: AsFd,
    F2: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    pub(crate) source_dirfd: F1,
    pub(crate) source_path: P1,
    pub(crate) target_dirfd: F2,
    pub(crate) target_path: P2,
}

impl<F1, F2, P1, P2> HardLink<F1, F2, P1, P2>
where
    F1: AsFd,
    F2: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    pub fn new(source_dirfd: F1, source_path: P1, target_dirfd: F2, target_path: P2) -> Self {
        Self {
            source_dirfd,
            source_path,
            target_dirfd,
            target_path,
        }
    }
}
