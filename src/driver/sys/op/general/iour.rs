use alloc::vec::Vec;
use io_uring::{opcode, types};
use std::os::fd::{AsFd, AsRawFd};

use super::{
    Read, ReadAt, ReadVectored, ReadVectoredAt, Write, WriteAt, WriteVectored, WriteVectoredAt,
};
use crate::{
    driver::{OpCode, OpEntry},
    io::{IoBuf, IoBufMut, IoVectoredBuf, IoVectoredBufMut},
    os::io::sys::IoVec,
};

unsafe impl<F, B> OpCode for Read<F, B>
where
    F: AsFd,
    B: IoBufMut,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let slice = self.buffer.spare_mut();

        opcode::Read::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            slice.as_mut_ptr() as _,
            slice.len().try_into().unwrap_or(u32::MAX),
        )
        .offset(u64::MAX)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for Write<F, B>
where
    F: AsFd,
    B: IoBuf,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let slice = self.buffer.pos_ref();

        opcode::Write::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            slice.as_ptr() as _,
            slice.len().try_into().unwrap_or(u32::MAX),
        )
        .offset(u64::MAX)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for ReadAt<F, B>
where
    F: AsFd,
    B: IoBufMut,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let slice = self.buffer.spare_mut();

        opcode::Read::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            slice.as_mut_ptr() as _,
            slice.len().try_into().unwrap_or(u32::MAX),
        )
        .offset(self.offset)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for WriteAt<F, B>
where
    F: AsFd,
    B: IoBuf,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let slice = self.buffer.pos_ref();

        opcode::Write::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            slice.as_ptr() as _,
            slice.len().try_into().unwrap_or(u32::MAX),
        )
        .offset(self.offset)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for ReadVectored<F, B>
where
    F: AsFd,
    B: IoVectoredBufMut,
{
    type Control = VectoredControl;

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        ctr.buf = Some(
            self.buffer
                .spare_mut()
                .filter(|v| !v.is_empty())
                .map(IoVec::from_uninit)
                .collect(),
        );
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let vec = match &ctr.buf {
            Some(v) => v,
            None => unreachable!(),
        };

        opcode::Readv::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            vec.as_ptr() as _,
            vec.len().try_into().unwrap_or(u32::MAX),
        )
        .offset(u64::MAX)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for WriteVectored<F, B>
where
    F: AsFd,
    B: IoVectoredBuf,
{
    type Control = VectoredControl;

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        ctr.buf = Some(
            self.buffer
                .pos_ref()
                .filter(|v| !v.is_empty())
                .map(IoVec::from_slice)
                .collect(),
        );
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let vec = match &ctr.buf {
            Some(v) => v,
            None => unreachable!(),
        };

        opcode::Writev::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            vec.as_ptr() as _,
            vec.len().try_into().unwrap_or(u32::MAX),
        )
        .offset(u64::MAX)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for ReadVectoredAt<F, B>
where
    F: AsFd,
    B: IoVectoredBufMut,
{
    type Control = VectoredControl;

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        ctr.buf = Some(
            self.buffer
                .spare_mut()
                .filter(|v| !v.is_empty())
                .map(IoVec::from_uninit)
                .collect(),
        );
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let vec = match &ctr.buf {
            Some(v) => v,
            None => unreachable!(),
        };

        opcode::Readv::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            vec.as_ptr() as _,
            vec.len().try_into().unwrap_or(u32::MAX),
        )
        .offset(self.offset)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for WriteVectoredAt<F, B>
where
    F: AsFd,
    B: IoVectoredBuf,
{
    type Control = VectoredControl;

    unsafe fn init(&mut self, ctr: &mut Self::Control) {
        ctr.buf = Some(
            self.buffer
                .pos_ref()
                .filter(|v| !v.is_empty())
                .map(IoVec::from_slice)
                .collect(),
        );
    }

    fn create_entry(&mut self, ctr: &mut Self::Control) -> OpEntry {
        let vec = match &ctr.buf {
            Some(v) => v,
            None => unreachable!(),
        };

        opcode::Writev::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            vec.as_ptr() as _,
            vec.len().try_into().unwrap_or(u32::MAX),
        )
        .offset(self.offset)
        .build()
        .into()
    }
}

#[repr(transparent)]
pub struct VectoredControl {
    pub(super) buf: Option<Vec<IoVec>>,
}

impl Default for VectoredControl {
    fn default() -> Self {
        Self { buf: None }
    }
}
