use core::mem::ManuallyDrop;
use io_uring::{opcode, types};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};

use super::{
    CloseFile, CreateDir, FileMetadata, HardLink, OpenFile, PathMetadata, Remove, Rename, Symlink,
    Sync, TruncateFile,
};
use crate::{
    driver::{Extra, OpCode, OpEntry},
    io,
    os::fs::{OpenFlags, Path, PathArgs, sys},
};

const EMPTY_PATH: &[u8] = b"\0";

unsafe impl<F, P> OpCode for OpenFile<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    type Control = Option<Path>;

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        let path = self.path.as_maybe_path();
        if !path.check() {
            *ctr = Some(path.to_path())
        }
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let path = match ctr {
            Some(p) => p.as_path_bytes(),
            None => self.path.as_maybe_path().as_bytes(),
        };

        opcode::OpenAt::new(
            types::Fd(self.dirfd.as_fd().as_raw_fd()),
            path.as_ptr() as _,
        )
        .flags(self.flags.union(OpenFlags::CLOEXEC).bits() as _)
        .mode(self.mode.bits())
        .build()
        .into()
    }

    unsafe fn set_result(&mut self, _: &mut Self::Control, res: &io::Result<usize>, _: &Extra) {
        if let Ok(fd) = res {
            let fd = unsafe { OwnedFd::from_raw_fd(*fd as _) };
            self.opened_fd = Some(fd);
        }
    }
}

unsafe impl<F> OpCode for TruncateFile<F>
where
    F: AsFd,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        opcode::Ftruncate::new(types::Fd(self.fd.as_fd().as_raw_fd()), self.size)
            .build()
            .into()
    }
}

unsafe impl<F> OpCode for Sync<F>
where
    F: AsFd,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let flags = if self.datasync {
            types::FsyncFlags::DATASYNC
        } else {
            types::FsyncFlags::empty()
        };

        opcode::Fsync::new(types::Fd(self.fd.as_fd().as_raw_fd()))
            .flags(flags)
            .build()
            .into()
    }
}

unsafe impl<F> OpCode for FileMetadata<F>
where
    F: AsFd,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        opcode::Statx::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            EMPTY_PATH.as_ptr() as _,
            self.metadata.as_mut_ptr() as _,
        )
        .flags(sys::AT_EMPTY_PATH)
        .mask(self.flags.bits())
        .build()
        .into()
    }
}

unsafe impl<F, P> OpCode for PathMetadata<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    type Control = Option<Path>;

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        let path = self.path.as_maybe_path();
        if !path.check() {
            *ctr = Some(path.to_path())
        }
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let path = match ctr {
            Some(p) => p.as_path_bytes(),
            None => self.path.as_maybe_path().as_bytes(),
        };

        let flags = if self.follow_symlink {
            sys::AT_EMPTY_PATH
        } else {
            sys::AT_EMPTY_PATH | sys::AT_SYMLINK_NOFOLLOW
        };

        opcode::Statx::new(
            types::Fd(self.dirfd.as_fd().as_raw_fd()),
            path.as_ptr() as _,
            self.metadata.as_mut_ptr() as _,
        )
        .flags(flags)
        .mask(self.flags.bits())
        .build()
        .into()
    }
}

unsafe impl OpCode for CloseFile {
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let fd = match &self.fd {
            Some(v) => v.as_raw_fd(),
            None => unreachable!(),
        };
        opcode::Close::new(types::Fd(fd)).build().into()
    }

    unsafe fn set_result(&mut self, _: &mut Self::Control, res: &io::Result<usize>, _: &Extra) {
        let fd = self.fd.take().expect("fd is None");
        match res {
            Ok(_) => {
                let _ = ManuallyDrop::new(fd);
            }
            _ => (),
        };
    }
}

unsafe impl<F, P> OpCode for CreateDir<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    type Control = Option<Path>;

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        let path = self.path.as_maybe_path();
        if !path.check() {
            *ctr = Some(path.to_path())
        }
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let path = match ctr {
            Some(p) => p.as_path_bytes(),
            None => self.path.as_maybe_path().as_bytes(),
        };

        opcode::MkDirAt::new(
            types::Fd(self.dirfd.as_fd().as_raw_fd()),
            path.as_ptr() as _,
        )
        .mode(self.mode.bits())
        .build()
        .into()
    }
}

unsafe impl<F, P> OpCode for Remove<F, P>
where
    F: AsFd,
    P: PathArgs,
{
    type Control = Option<Path>;

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        let path = self.path.as_maybe_path();
        if !path.check() {
            *ctr = Some(path.to_path())
        }
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let path = match ctr {
            Some(p) => p.as_path_bytes(),
            None => self.path.as_maybe_path().as_bytes(),
        };

        let flags = if self.dir { sys::AT_REMOVEDIR } else { 0 };

        opcode::UnlinkAt::new(
            types::Fd(self.dirfd.as_fd().as_raw_fd()),
            path.as_ptr() as _,
        )
        .flags(flags)
        .build()
        .into()
    }
}

unsafe impl<F1, F2, P1, P2> OpCode for Rename<F1, F2, P1, P2>
where
    F1: AsFd,
    F2: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    type Control = (Option<Path>, Option<Path>);

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        let path = self.old_path.as_maybe_path();
        if !path.check() {
            ctr.0 = Some(path.to_path())
        }

        let path = self.new_path.as_maybe_path();
        if !path.check() {
            ctr.1 = Some(path.to_path())
        }
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let old_path = match &ctr.0 {
            Some(p) => p.as_path_bytes(),
            None => self.old_path.as_maybe_path().as_bytes(),
        };

        let new_path = match &ctr.1 {
            Some(p) => p.as_path_bytes(),
            None => self.new_path.as_maybe_path().as_bytes(),
        };

        opcode::RenameAt::new(
            types::Fd(self.old_dirfd.as_fd().as_raw_fd()),
            old_path.as_ptr() as _,
            types::Fd(self.new_dirfd.as_fd().as_raw_fd()),
            new_path.as_ptr() as _,
        )
        .build()
        .into()
    }
}

unsafe impl<F, P1, P2> OpCode for Symlink<F, P1, P2>
where
    F: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    type Control = (Option<Path>, Option<Path>);

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        let path = self.source.as_maybe_path();
        if !path.check() {
            ctr.0 = Some(path.to_path())
        }

        let path = self.target.as_maybe_path();
        if !path.check() {
            ctr.1 = Some(path.to_path())
        }
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let source_path = match &ctr.0 {
            Some(p) => p.as_path_bytes(),
            None => self.source.as_maybe_path().as_bytes(),
        };

        let target_path = match &ctr.1 {
            Some(p) => p.as_path_bytes(),
            None => self.target.as_maybe_path().as_bytes(),
        };

        opcode::SymlinkAt::new(
            types::Fd(self.dirfd.as_fd().as_raw_fd()),
            source_path.as_ptr() as _,
            target_path.as_ptr() as _,
        )
        .build()
        .into()
    }
}

unsafe impl<F1, F2, P1, P2> OpCode for HardLink<F1, F2, P1, P2>
where
    F1: AsFd,
    F2: AsFd,
    P1: PathArgs,
    P2: PathArgs,
{
    type Control = (Option<Path>, Option<Path>);

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        let path = self.source_path.as_maybe_path();
        if !path.check() {
            ctr.0 = Some(path.to_path())
        }

        let path = self.target_path.as_maybe_path();
        if !path.check() {
            ctr.1 = Some(path.to_path())
        }
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let source_path = match &ctr.0 {
            Some(p) => p.as_path_bytes(),
            None => self.source_path.as_maybe_path().as_bytes(),
        };

        let target_path = match &ctr.1 {
            Some(p) => p.as_path_bytes(),
            None => self.target_path.as_maybe_path().as_bytes(),
        };

        opcode::LinkAt::new(
            types::Fd(self.source_dirfd.as_fd().as_raw_fd()),
            source_path.as_ptr() as _,
            types::Fd(self.target_dirfd.as_fd().as_raw_fd()),
            target_path.as_ptr() as _,
        )
        .build()
        .into()
    }
}
