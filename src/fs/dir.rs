use crate::{
    driver::op::CreateDir,
    fs::{File, FileOptions, general},
    io,
    os::fs::{CurrentDir, Metadata, MetadataFlags, Mode, OpenFlags, PathArgs},
    runtime,
};

#[derive(Clone)]
#[repr(transparent)]
pub struct Dir {
    inner: File,
}

impl Dir {
    const DIR_FLAGS: OpenFlags = OpenFlags::RDONLY.union(OpenFlags::DIRECTORY);
    const DIR_MODE: Mode = Mode::IRUSR
        .union(Mode::IWUSR)
        .union(Mode::IXUSR)
        .union(Mode::IRGRP)
        .union(Mode::IWGRP)
        .union(Mode::IROTH)
        .union(Mode::IWOTH);

    #[inline]
    pub unsafe fn from_file(file: File) -> Self {
        Self { inner: file }
    }

    pub async fn open<P: PathArgs>(path: P) -> io::Result<Self> {
        let file = File::opts().flags(Self::DIR_FLAGS).open(path).await?;
        Ok(Dir { inner: file })
    }

    pub async fn open_dir<P: PathArgs>(&self, path: P) -> io::Result<Self> {
        let file = File::opts()
            .flags(Self::DIR_FLAGS)
            .open_at(&self.inner, path)
            .await?;

        Ok(Dir { inner: file })
    }

    #[inline]
    pub async fn open_file<P: PathArgs>(&self, path: P) -> io::Result<File> {
        self.open_file_with(path, &File::open_opts()).await
    }

    #[inline]
    pub async fn create_file<P: PathArgs>(&self, path: P) -> io::Result<File> {
        self.open_file_with(path, &File::create_opts()).await
    }

    #[inline]
    pub async fn create_new_file<P: PathArgs>(&self, path: P) -> io::Result<File> {
        self.open_file_with(path, &File::create_new_opts()).await
    }

    #[inline]
    pub async fn open_file_with<P: PathArgs>(
        &self,
        path: P,
        options: &FileOptions,
    ) -> io::Result<File> {
        options.open_at(&self.inner, path).await
    }

    #[inline]
    pub fn opts() -> DirOptions {
        DirOptions::default()
    }

    pub async fn create<P: PathArgs>(path: P) -> io::Result<()> {
        Self::opts().mode(Self::DIR_MODE).create(path).await
    }

    pub async fn create_dir<P: PathArgs>(&self, path: P) -> io::Result<()> {
        self.create_dir_with(path, Self::opts().mode(Self::DIR_MODE))
            .await
    }

    #[inline]
    pub async fn create_dir_with<P: PathArgs>(
        &self,
        path: P,
        options: &DirOptions,
    ) -> io::Result<()> {
        options.create_at(&self.inner, path).await
    }

    #[inline]
    pub async fn metadata(&self, flags: MetadataFlags) -> io::Result<Metadata> {
        Metadata::from_get(&self.inner, flags).await
    }

    #[inline]
    pub async fn metadata2<P: PathArgs>(
        &self,
        path: P,
        flags: MetadataFlags,
    ) -> io::Result<Metadata> {
        Metadata::metadata_at(&self.inner, path, flags).await
    }

    #[inline]
    pub async fn symlink_metadata<P: PathArgs>(
        &self,
        path: P,
        flags: MetadataFlags,
    ) -> io::Result<Metadata> {
        Metadata::symlink_metadata_at(&self.inner, path, flags).await
    }

    #[inline]
    pub async fn rename<P1: PathArgs, P2: PathArgs>(&self, from: P1, to: P2) -> io::Result<()> {
        general::rename_at(&self.inner, from, to).await
    }

    #[inline]
    pub async fn rename2<P1: PathArgs, P2: PathArgs>(
        &self,
        from: P1,
        to_dir: &Self,
        to: P2,
    ) -> io::Result<()> {
        general::rename_at2(&self.inner, from, &to_dir.inner, to).await
    }

    #[inline]
    pub async fn rename_current<P1: PathArgs, P2: PathArgs>(
        &self,
        from: P1,
        to: P2,
    ) -> io::Result<()> {
        general::rename_at2(&self.inner, from, &self.inner, to).await
    }

    #[inline]
    pub async fn symlink<P1: PathArgs, P2: PathArgs>(
        &self,
        source: P1,
        target: P2,
    ) -> io::Result<()> {
        general::symlink_at(&self.inner, source, target).await
    }

    #[inline]
    pub async fn hard_link<P1: PathArgs, P2: PathArgs>(
        &self,
        source: P1,
        target: P2,
    ) -> io::Result<()> {
        general::hard_link_at(&self.inner, source, target).await
    }

    #[inline]
    pub async fn hard_link2<P1: PathArgs, P2: PathArgs>(
        &self,
        source: P1,
        target_dir: &Self,
        target: P2,
    ) -> io::Result<()> {
        general::hard_link_at2(&self.inner, source, &target_dir.inner, target).await
    }

    #[inline]
    pub async fn hard_link_current<P1: PathArgs, P2: PathArgs>(
        &self,
        source: P1,
        target: P2,
    ) -> io::Result<()> {
        general::hard_link_at2(&self.inner, source, &self.inner, target).await
    }

    #[inline]
    pub async fn remove<P: PathArgs>(path: P) -> io::Result<()> {
        general::remove(path, true).await
    }

    #[inline]
    pub async fn remove_dir<P: PathArgs>(&self, path: P) -> io::Result<()> {
        general::remove_at(&self.inner, path, true).await
    }

    #[inline]
    pub async fn remove_file<P: PathArgs>(&self, path: P) -> io::Result<()> {
        general::remove_at(&self.inner, path, false).await
    }

    #[inline]
    pub fn close(self) -> impl Future<Output = io::Result<()>> {
        self.inner.close()
    }

    #[inline]
    pub fn as_file_ref(&self) -> &File {
        &self.inner
    }

    #[inline]
    pub fn as_file_mut(&mut self) -> &mut File {
        &mut self.inner
    }

    #[inline]
    pub fn into_inner(self) -> File {
        self.inner
    }
}

#[repr(transparent)]
pub struct DirOptions {
    mode: Mode,
}

impl DirOptions {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn mode(&mut self, mode: Mode) -> &mut Self {
        self.mode = mode;
        self
    }

    pub async fn create<P: PathArgs>(&self, path: P) -> io::Result<()> {
        runtime::submit(CreateDir::new(CurrentDir, path, self.mode))
            .await
            .into_res()
            .map(|_| ())
    }

    pub async fn create_at<P: PathArgs>(&self, dir: &File, path: P) -> io::Result<()> {
        runtime::submit(CreateDir::new(dir.shared_fd(), path, self.mode))
            .await
            .into_res()
            .map(|_| ())
    }
}

impl Default for DirOptions {
    #[inline]
    fn default() -> Self {
        Self { mode: Mode::new() }
    }
}
