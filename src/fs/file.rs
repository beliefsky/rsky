use std::os::fd::OwnedFd;

use crate::{
    driver::{
        SharedFd,
        op::{
            CloseFile, OpenFile, Read, ReadAt, ReadVectored, ReadVectoredAt, Sync, TruncateFile,
            Write, WriteAt, WriteVectored, WriteVectoredAt,
        },
    },
    fs::general,
    io::{
        self, AsyncRead, AsyncWrite, BufResult, IoBuf, IoBufMut, IoVectoredBuf, IoVectoredBufMut,
    },
    os::fs::{CurrentDir, Metadata, MetadataFlags, Mode, OpenFlags, PathArgs},
    runtime::{self, Attacher},
};

#[derive(Clone)]
#[repr(transparent)]
pub struct File {
    fs: Attacher<OwnedFd>,
}

impl File {
    const DEFAULT: Mode = Mode::IRUSR
        .union(Mode::IWUSR)
        .union(Mode::IRGRP)
        .union(Mode::IWGRP)
        .union(Mode::IROTH)
        .union(Mode::IWOTH);

    #[inline]
    pub async fn open<P: PathArgs>(path: P) -> io::Result<Self> {
        Self::open_opts().open(path).await
    }

    #[inline]
    pub async fn create<P: PathArgs>(path: P) -> io::Result<Self> {
        Self::create_opts().open(path).await
    }

    #[inline]
    pub async fn create_new<P: PathArgs>(path: P) -> io::Result<Self> {
        Self::create_new_opts().open(path).await
    }

    #[inline]
    pub fn opts() -> FileOptions {
        FileOptions::default()
    }

    pub async fn set_len(&self, size: u64) -> io::Result<()> {
        runtime::submit(TruncateFile::new(self.shared_fd(), size))
            .await
            .into_res()
            .map(|_| ())
    }

    #[inline]
    pub async fn sync_all(&self) -> io::Result<()> {
        self.sync_impl(true).await
    }

    #[inline]
    pub async fn sync_data(&self) -> io::Result<()> {
        self.sync_impl(false).await
    }

    #[inline]
    pub async fn metadata(&self, flags: MetadataFlags) -> io::Result<Metadata> {
        Metadata::from_get(self, flags).await
    }

    pub fn close(self) -> impl Future<Output = io::Result<()>> {
        async move {
            let fd = self.fs.into_inner().take().await;
            if let Some(fd) = fd {
                runtime::submit(CloseFile::new(fd)).await.into_res()?;
            }
            Ok(())
        }
    }

    #[inline]
    pub async fn remove<P: PathArgs>(path: P) -> io::Result<()> {
        general::remove(path, false).await
    }

    pub async fn read<B: IoBufMut>(&self, mut buffer: B) -> BufResult<usize, B> {
        if !buffer.spare_is_empty() {
            runtime::submit(Read::new(self.shared_fd(), buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    pub async fn write<B: IoBuf>(&self, buffer: B) -> BufResult<usize, B> {
        if !buffer.pos_is_empty() {
            runtime::submit(Write::new(self.shared_fd(), buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    pub async fn read_vectored<V: IoVectoredBufMut>(&self, mut buffer: V) -> BufResult<usize, V> {
        if !buffer.spare_is_empty() {
            runtime::submit(ReadVectored::new(self.shared_fd(), buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    pub async fn write_vectored<V: IoVectoredBuf>(&self, buffer: V) -> BufResult<usize, V> {
        if !buffer.pos_is_empty() {
            runtime::submit(WriteVectored::new(self.shared_fd(), buffer))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    pub async fn read_at<B: IoBufMut>(&self, mut buffer: B, offset: u64) -> BufResult<usize, B> {
        if !buffer.spare_is_empty() {
            runtime::submit(ReadAt::new(self.shared_fd(), buffer, offset))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    pub async fn write_at<B: IoBuf>(&self, buffer: B, offset: u64) -> BufResult<usize, B> {
        if !buffer.pos_is_empty() {
            runtime::submit(WriteAt::new(self.shared_fd(), buffer, offset))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    pub async fn read_vectored_at<V: IoVectoredBufMut>(
        &self,
        mut buffer: V,
        offset: u64,
    ) -> BufResult<usize, V> {
        if !buffer.spare_is_empty() {
            runtime::submit(ReadVectoredAt::new(self.shared_fd(), buffer, offset))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    pub async fn write_vectored_at<V: IoVectoredBuf>(
        &self,
        buffer: V,
        offset: u64,
    ) -> BufResult<usize, V> {
        if !buffer.pos_is_empty() {
            runtime::submit(WriteVectoredAt::new(self.shared_fd(), buffer, offset))
                .await
                .map_buf(|b| b.into_inner())
        } else {
            BufResult::new(Ok(0), buffer)
        }
    }

    #[inline]
    pub(super) fn shared_fd(&self) -> SharedFd<OwnedFd> {
        self.fs.shared_fd()
    }

    pub(super) fn open_opts() -> FileOptions {
        let mut opts = Self::opts();

        opts.flags(OpenFlags::RDONLY);

        opts
    }

    pub(super) fn create_opts() -> FileOptions {
        let mut opts = Self::opts();

        opts.flags(
            OpenFlags::WRONLY
                .union(OpenFlags::CREATE)
                .union(OpenFlags::TRUNC),
        )
        .mode(Self::DEFAULT);

        opts
    }

    pub(super) fn create_new_opts() -> FileOptions {
        let mut opts = Self::opts();

        opts.flags(
            OpenFlags::WRONLY
                .union(OpenFlags::CREATE)
                .union(OpenFlags::EXCL),
        )
        .mode(Self::DEFAULT);

        opts
    }

    #[inline]
    fn from_fd(fd: OwnedFd) -> io::Result<Self> {
        Ok(Self {
            fs: Attacher::new(fd)?,
        })
    }

    async fn sync_impl(&self, datasync: bool) -> io::Result<()> {
        runtime::submit(Sync::new(self.shared_fd(), datasync))
            .await
            .into_res()
            .map(|_| ())
    }
}

impl AsyncRead for File {
    #[inline]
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

impl AsyncRead for &File {
    #[inline]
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

impl AsyncWrite for File {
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

impl AsyncWrite for &File {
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

pub struct FileOptions {
    flags: OpenFlags,
    mode: Mode,
}

impl FileOptions {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn flags(&mut self, flags: OpenFlags) -> &mut Self {
        self.flags = flags;
        self
    }

    #[inline]
    pub fn mode(&mut self, mode: Mode) -> &mut Self {
        self.mode = mode;
        self
    }

    pub async fn open<P: PathArgs>(&self, path: P) -> io::Result<File> {
        let (res, op) = runtime::submit(OpenFile::new(CurrentDir, path, self.flags, self.mode))
            .await
            .into();
        res?;
        File::from_fd(op.into_inner())
    }

    pub async fn open_at<P: PathArgs>(&self, dir: &File, path: P) -> io::Result<File> {
        let (res, op) =
            runtime::submit(OpenFile::new(dir.shared_fd(), path, self.flags, self.mode))
                .await
                .into();
        res?;
        File::from_fd(op.into_inner())
    }
}

impl Default for FileOptions {
    fn default() -> Self {
        Self {
            flags: OpenFlags::new(),
            mode: Mode::new(),
        }
    }
}
