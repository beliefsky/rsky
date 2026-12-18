use crate::{
    driver::op::{Read, ReadVectored, Write, WriteVectored},
    io::{
        self, AsyncRead, AsyncWrite, BufResult, IoBuf, IoBufMut, IoVectoredBuf, IoVectoredBufMut,
    },
    os::io::Stdio,
    runtime,
};

pub struct Stdin;

impl Stdin {
    pub async fn read<B: IoBufMut>(&self, mut buffer: B) -> BufResult<usize, B> {
        if !buffer.spare_is_empty() {
            runtime::submit(Read::new(Stdio::IN, buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    pub async fn read_vectored<V: IoVectoredBufMut>(&self, mut buffer: V) -> BufResult<usize, V> {
        if !buffer.spare_is_empty() {
            runtime::submit(ReadVectored::new(Stdio::IN, buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }
}

impl AsyncRead for Stdin {
    fn read<B: IoBufMut>(&mut self, buf: B) -> impl Future<Output = BufResult<usize, B>> {
        (&*self).read(buf)
    }
    fn read_vectored<B: IoVectoredBufMut>(
        &mut self,
        buf: B,
    ) -> impl Future<Output = BufResult<usize, B>> {
        (&*self).read_vectored(buf)
    }
}

impl AsyncRead for &Stdin {
    fn read<B: IoBufMut>(&mut self, buf: B) -> impl Future<Output = BufResult<usize, B>> {
        (*self).read(buf)
    }
    fn read_vectored<B: IoVectoredBufMut>(
        &mut self,
        buf: B,
    ) -> impl Future<Output = BufResult<usize, B>> {
        (*self).read_vectored(buf)
    }
}

pub struct Stdout;

impl Stdout {
    pub async fn write<B: IoBuf>(&self, buffer: B) -> BufResult<usize, B> {
        if !buffer.pos_is_empty() {
            runtime::submit(Write::new(Stdio::OUT, buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }
    pub async fn write_vectored<V: IoVectoredBuf>(&self, buffer: V) -> BufResult<usize, V> {
        if !buffer.pos_is_empty() {
            runtime::submit(WriteVectored::new(Stdio::OUT, buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }
}

impl AsyncWrite for Stdout {
    fn write<B: IoBuf>(&mut self, buf: B) -> impl Future<Output = BufResult<usize, B>> {
        (&*self).write(buf)
    }
    fn write_vectored<B: IoVectoredBuf>(
        &mut self,
        buf: B,
    ) -> impl Future<Output = BufResult<usize, B>> {
        (&*self).write_vectored(buf)
    }

    fn flush(&mut self) -> impl Future<Output = io::Result<()>> {
        async { Ok(()) }
    }
}

impl AsyncWrite for &Stdout {
    fn write<B: IoBuf>(&mut self, buf: B) -> impl Future<Output = BufResult<usize, B>> {
        (*self).write(buf)
    }
    fn write_vectored<B: IoVectoredBuf>(
        &mut self,
        buf: B,
    ) -> impl Future<Output = BufResult<usize, B>> {
        (*self).write_vectored(buf)
    }

    fn flush(&mut self) -> impl Future<Output = io::Result<()>> {
        async { Ok(()) }
    }
}

pub struct Stderr;

impl Stderr {
    pub async fn write<B: IoBuf>(&self, buffer: B) -> BufResult<usize, B> {
        if !buffer.pos_is_empty() {
            runtime::submit(Write::new(Stdio::ERR, buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }
    pub async fn write_vectored<V: IoVectoredBuf>(&self, buffer: V) -> BufResult<usize, V> {
        if !buffer.pos_is_empty() {
            runtime::submit(WriteVectored::new(Stdio::ERR, buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }
}

impl AsyncWrite for Stderr {
    fn write<B: IoBuf>(&mut self, buf: B) -> impl Future<Output = BufResult<usize, B>> {
        (&*self).write(buf)
    }
    fn write_vectored<B: IoVectoredBuf>(
        &mut self,
        buf: B,
    ) -> impl Future<Output = BufResult<usize, B>> {
        (&*self).write_vectored(buf)
    }

    fn flush(&mut self) -> impl Future<Output = io::Result<()>> {
        async { Ok(()) }
    }
}

impl AsyncWrite for &Stderr {
    fn write<B: IoBuf>(&mut self, buf: B) -> impl Future<Output = BufResult<usize, B>> {
        (*self).write(buf)
    }
    fn write_vectored<B: IoVectoredBuf>(
        &mut self,
        buf: B,
    ) -> impl Future<Output = BufResult<usize, B>> {
        (*self).write_vectored(buf)
    }

    fn flush(&mut self) -> impl Future<Output = io::Result<()>> {
        async { Ok(()) }
    }
}
