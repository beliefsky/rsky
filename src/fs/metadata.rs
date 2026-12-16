use crate::{
    driver::op::{FileMetadata, PathMetadata},
    fs::File,
    io,
    os::fs::{CurrentDir, MetadataFlags, PathArgs},
    runtime,
};

pub use crate::os::fs::Metadata;

impl Metadata {
    pub async fn from_get(fs: &File, flags: MetadataFlags) -> io::Result<Self> {
        let (res, op) = runtime::submit(FileMetadata::new(fs.shared_fd(), flags))
            .await
            .into_parts();
        res?;
        Ok(op.into_inner())
    }

    pub async fn metadata<P: PathArgs>(path: P, flags: MetadataFlags) -> io::Result<Self> {
        Self::metadata_impl(path, flags, true).await
    }

    pub async fn symlink_metadata<P: PathArgs>(path: P, flags: MetadataFlags) -> io::Result<Self> {
        Self::metadata_impl(path, flags, false).await
    }

    pub async fn metadata_at<P: PathArgs>(
        dir: &File,
        path: P,
        flags: MetadataFlags,
    ) -> io::Result<Self> {
        Self::metadata_at_impl(dir, path, flags, true).await
    }

    pub async fn symlink_metadata_at<P: PathArgs>(
        dir: &File,
        path: P,
        flags: MetadataFlags,
    ) -> io::Result<Self> {
        Self::metadata_at_impl(dir, path, flags, false).await
    }

    async fn metadata_impl<P: PathArgs>(
        path: P,
        flags: MetadataFlags,
        follow_symlink: bool,
    ) -> io::Result<Self> {
        let (res, op) = runtime::submit(PathMetadata::new(CurrentDir, path, follow_symlink, flags))
            .await
            .into_parts();
        res?;
        Ok(op.into_inner())
    }

    async fn metadata_at_impl<P: PathArgs>(
        dir: &File,
        path: P,
        flags: MetadataFlags,
        follow_symlink: bool,
    ) -> io::Result<Self> {
        let (res, op) = runtime::submit(PathMetadata::new(
            dir.shared_fd(),
            path,
            follow_symlink,
            flags,
        ))
        .await
        .into_parts();
        res?;
        Ok(op.into_inner())
    }
}
