use core::mem::ManuallyDrop;
use io_uring::{opcode, types};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};

use super::{CloseFile, FileStat, OpenFile, Sync, TruncateFile};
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
        let path = self.path.as_path();
        if !path.check() {
            *ctr = Some(path.to_path())
        }
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let path = match ctr {
            Some(p) => p.as_path_bytes(),
            None => self.path.as_path().as_maybe_path_bytes(),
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

unsafe impl<F> OpCode for FileStat<F>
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
