use alloc::vec::Vec;
use core::mem::{self, ManuallyDrop};
use io_uring::{opcode, types};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};

use super::{
    Accept, Bind, CloseSocket, Connect, CreateSocket, Listen, Recv, RecvVectored, Send,
    SendVectored, ShutdownSocket,
};
use crate::{
    driver::{Extra, OpCode, OpEntry},
    io::{self, IoBuf, IoBufMut, IoVectoredBuf, IoVectoredBufMut},
    os::{
        io::sys::IoVec,
        net::{
            SockAddrArgs, SockAddrArgsMut,
            sys::{self, Msghdr},
        },
    },
};

unsafe impl OpCode for CreateSocket {
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        opcode::Socket::new(
            self.domain.as_raw() as _,
            self.socket_type.as_raw() as i32 | sys::SOCK_CLOEXEC,
            self.protocol.map(|p| p.as_raw().get()).unwrap_or_default() as _,
        )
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

unsafe impl<F, A> OpCode for Bind<F, A>
where
    F: AsFd,
    A: SockAddrArgs,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let (addr_ptr, addr_len) = self.addr.addr_len_ptr();
        opcode::Bind::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            addr_ptr as _,
            addr_len,
        )
        .build()
        .into()
    }
}

unsafe impl<F> OpCode for Listen<F>
where
    F: AsFd,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        opcode::Listen::new(types::Fd(self.fd.as_fd().as_raw_fd()), self.backlog)
            .build()
            .into()
    }
}

unsafe impl<F, A> OpCode for Accept<F, A>
where
    F: AsFd,
    A: SockAddrArgsMut,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let (addr_ptr, len_ptr) = self.addr.addr_reset_len_mut_ptr();

        let entry = opcode::Accept::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            addr_ptr as _,
            len_ptr,
        )
        .flags(sys::SOCK_CLOEXEC)
        .build();
        entry.into()
    }

    unsafe fn set_result(&mut self, _: &mut Self::Control, res: &io::Result<usize>, _: &Extra) {
        if let Ok(fd) = res {
            let fd = unsafe { OwnedFd::from_raw_fd(*fd as _) };
            self.accepted_fd = Some(fd);
        }
    }
}

unsafe impl<F, A> OpCode for Connect<F, A>
where
    F: AsFd,
    A: SockAddrArgs,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let (addr_ptr, addr_len) = self.addr.addr_len_ptr();
        opcode::Connect::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            addr_ptr as _,
            addr_len,
        )
        .build()
        .into()
    }
}

unsafe impl<F> OpCode for ShutdownSocket<F>
where
    F: AsFd,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        opcode::Shutdown::new(types::Fd(self.fd.as_fd().as_raw_fd()), self.how.how())
            .build()
            .into()
    }
}

unsafe impl OpCode for CloseSocket {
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

unsafe impl<F, B> OpCode for Recv<F, B>
where
    F: AsFd,
    B: IoBufMut,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let slice = self.buffer.spare_mut();

        opcode::Recv::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            slice.as_mut_ptr() as _,
            slice.len().try_into().unwrap_or(u32::MAX),
        )
        .flags(self.flags.flags() as _)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for Send<F, B>
where
    F: AsFd,
    B: IoBuf,
{
    type Control = ();

    fn create_entry(&mut self, _: &mut Self::Control) -> OpEntry {
        let slice = self.buffer.pos_ref();
        opcode::Send::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            slice.as_ptr(),
            slice.len().try_into().unwrap_or(u32::MAX),
        )
        .flags(self.flags.flags() as _)
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for RecvVectored<F, B>
where
    F: AsFd,
    B: IoVectoredBufMut,
{
    type Control = VectoredMsgControl;

    unsafe fn init(&mut self, msg: &mut Self::Control) {
        msg.buf = Some(
            self.buffer
                .spare_mut()
                .filter(|v| !v.is_empty())
                .map(IoVec::from_uninit)
                .collect(),
        );

        match &mut msg.buf {
            Some(b) => msg.msg_hdr.set_mut_vec(b.as_mut_slice()),
            None => unreachable!(),
        }
    }

    fn create_entry(&mut self, msg: &mut Self::Control) -> OpEntry {
        opcode::RecvMsg::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            msg.msg_hdr.as_mut_ptr() as _,
        )
        .flags(self.flags.flags())
        .build()
        .into()
    }
}

unsafe impl<F, B> OpCode for SendVectored<F, B>
where
    F: AsFd,
    B: IoVectoredBuf,
{
    type Control = VectoredMsgControl;

    unsafe fn init(&mut self, msg: &mut Self::Control) {
        msg.buf = Some(
            self.buffer
                .pos_ref()
                .filter(|v| !v.is_empty())
                .map(IoVec::from_slice)
                .collect(),
        );

        match &msg.buf {
            Some(b) => msg.msg_hdr.set_ref_vec(b.as_slice()),
            None => unreachable!(),
        }
    }

    fn create_entry(&mut self, msg: &mut Self::Control) -> OpEntry {
        opcode::SendMsg::new(
            types::Fd(self.fd.as_fd().as_raw_fd()),
            msg.msg_hdr.as_ptr() as _,
        )
        .flags(self.flags.flags())
        .build()
        .into()
    }
}

pub struct VectoredMsgControl {
    pub(super) msg_hdr: Msghdr,
    pub(super) buf: Option<Vec<IoVec>>,
}

impl Default for VectoredMsgControl {
    fn default() -> Self {
        Self {
            msg_hdr: unsafe { mem::zeroed() },
            buf: None,
        }
    }
}
