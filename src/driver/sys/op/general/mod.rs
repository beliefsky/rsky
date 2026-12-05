use std::os::fd::AsFd;

use crate::io::{IoBuf, IoBufMut, IoVectoredBuf, IoVectoredBufMut};

mod iour;

pub struct Read<F, B>
where
    F: AsFd,
    B: IoBufMut,
{
    pub(crate) fd: F,
    pub(crate) buffer: B,
}

impl<F, B> Read<F, B>
where
    F: AsFd,
    B: IoBufMut,
{
    pub fn new(fd: F, buffer: B) -> Self {
        Self { fd, buffer }
    }

    pub fn into_inner(self) -> B {
        self.buffer
    }
}

pub struct Write<F, B>
where
    F: AsFd,
    B: IoBuf,
{
    pub(crate) fd: F,
    pub(crate) buffer: B,
}

impl<F, B> Write<F, B>
where
    F: AsFd,
    B: IoBuf,
{
    pub fn new(fd: F, buffer: B) -> Self {
        Self { fd, buffer }
    }

    pub fn into_inner(self) -> B {
        self.buffer
    }
}

pub struct ReadAt<F, B>
where
    F: AsFd,
    B: IoBufMut,
{
    pub(crate) fd: F,
    pub(crate) offset: u64,
    pub(crate) buffer: B,
}

impl<F, B> ReadAt<F, B>
where
    F: AsFd,
    B: IoBufMut,
{
    pub fn new(fd: F, offset: u64, buffer: B) -> Self {
        Self { fd, offset, buffer }
    }

    pub fn into_inner(self) -> B {
        self.buffer
    }
}

pub struct WriteAt<F, B>
where
    F: AsFd,
    B: IoBuf,
{
    pub(crate) fd: F,
    pub(crate) offset: u64,
    pub(crate) buffer: B,
}

impl<F, B> WriteAt<F, B>
where
    F: AsFd,
    B: IoBuf,
{
    pub fn new(fd: F, offset: u64, buffer: B) -> Self {
        Self { fd, offset, buffer }
    }

    pub fn into_inner(self) -> B {
        self.buffer
    }
}

pub struct ReadVectored<F, B>
where
    F: AsFd,
    B: IoVectoredBufMut,
{
    pub(crate) fd: F,
    pub(crate) buffer: B,
}

impl<F, B> ReadVectored<F, B>
where
    F: AsFd,
    B: IoVectoredBufMut,
{
    pub fn new(fd: F, buffer: B) -> Self {
        Self { fd, buffer }
    }

    pub fn into_inner(self) -> B {
        self.buffer
    }
}

pub struct WriteVectored<F, B>
where
    F: AsFd,
    B: IoVectoredBuf,
{
    pub(crate) fd: F,
    pub(crate) buffer: B,
}

impl<F, B> WriteVectored<F, B>
where
    F: AsFd,
    B: IoVectoredBuf,
{
    pub fn new(fd: F, buffer: B) -> Self {
        Self { fd, buffer }
    }

    pub fn into_inner(self) -> B {
        self.buffer
    }
}

pub struct ReadVectoredAt<F, B>
where
    F: AsFd,
    B: IoVectoredBufMut,
{
    pub(crate) fd: F,
    pub(crate) offset: u64,
    pub(crate) buffer: B,
}

impl<F, B> ReadVectoredAt<F, B>
where
    F: AsFd,
    B: IoVectoredBufMut,
{
    pub fn new(fd: F, offset: u64, buffer: B) -> Self {
        Self { fd, offset, buffer }
    }

    pub fn into_inner(self) -> B {
        self.buffer
    }
}

pub struct WriteVectoredAt<F, B>
where
    F: AsFd,
    B: IoVectoredBuf,
{
    pub(crate) fd: F,
    pub(crate) offset: u64,
    pub(crate) buffer: B,
}

impl<F, B> WriteVectoredAt<F, B>
where
    F: AsFd,
    B: IoVectoredBuf,
{
    pub fn new(fd: F, offset: u64, buffer: B) -> Self {
        Self { fd, offset, buffer }
    }

    pub fn into_inner(self) -> B {
        self.buffer
    }
}
