use crate::{
    driver::op::{HardLink, Remove, Rename, Symlink},
    fs::File,
    io,
    os::fs::{CurrentDir, PathArgs},
    runtime,
};

pub async fn remove<P: PathArgs>(path: P, dir: bool) -> io::Result<()> {
    runtime::submit(Remove::new(CurrentDir, path, dir))
        .await
        .into_res()
        .map(|_| ())
}

pub async fn remove_at<P: PathArgs>(fs: &File, path: P, dir: bool) -> io::Result<()> {
    runtime::submit(Remove::new(fs.shared_fd(), path, dir))
        .await
        .into_res()
        .map(|_| ())
}

pub async fn rename<P1: PathArgs, P2: PathArgs>(from: P1, to: P2) -> io::Result<()> {
    runtime::submit(Rename::new(CurrentDir, from, CurrentDir, to))
        .await
        .into_res()
        .map(|_| ())
}

pub async fn rename2<P1: PathArgs, P2: PathArgs>(
    from: P1,
    to_dir: &File,
    to: P2,
) -> io::Result<()> {
    runtime::submit(Rename::new(CurrentDir, from, to_dir.shared_fd(), to))
        .await
        .into_res()
        .map(|_| ())
}

pub async fn rename_at<P1: PathArgs, P2: PathArgs>(
    from_dir: &File,
    from: P1,
    to: P2,
) -> io::Result<()> {
    runtime::submit(Rename::new(from_dir.shared_fd(), from, CurrentDir, to))
        .await
        .into_res()
        .map(|_| ())
}

pub async fn rename_at2<P1: PathArgs, P2: PathArgs>(
    from_dir: &File,
    from: P1,
    to_dir: &File,
    to: P2,
) -> io::Result<()> {
    runtime::submit(Rename::new(
        from_dir.shared_fd(),
        from,
        to_dir.shared_fd(),
        to,
    ))
    .await
    .into_res()
    .map(|_| ())
}

pub async fn symlink<P1: PathArgs, P2: PathArgs>(source: P1, target: P2) -> io::Result<()> {
    runtime::submit(Symlink::new(CurrentDir, source, target))
        .await
        .into_res()
        .map(|_| ())
}

pub async fn symlink_at<P1: PathArgs, P2: PathArgs>(
    dir: &File,
    source: P1,
    target: P2,
) -> io::Result<()> {
    runtime::submit(Symlink::new(dir.shared_fd(), source, target))
        .await
        .into_res()
        .map(|_| ())
}

pub async fn hard_link<P1: PathArgs, P2: PathArgs>(source: P1, target: P2) -> io::Result<()> {
    runtime::submit(HardLink::new(CurrentDir, source, CurrentDir, target))
        .await
        .into_res()
        .map(|_| ())
}

pub async fn hard_link2<P1: PathArgs, P2: PathArgs>(
    source: P1,
    target_dir: &File,
    target_path: P2,
) -> io::Result<()> {
    runtime::submit(HardLink::new(
        CurrentDir,
        source,
        target_dir.shared_fd(),
        target_path,
    ))
    .await
    .into_res()
    .map(|_| ())
}

pub async fn hard_link_at<P1: PathArgs, P2: PathArgs>(
    source_dir: &File,
    source_path: P1,
    target: P2,
) -> io::Result<()> {
    runtime::submit(HardLink::new(
        source_dir.shared_fd(),
        source_path,
        CurrentDir,
        target,
    ))
    .await
    .into_res()
    .map(|_| ())
}

pub async fn hard_link_at2<P1: PathArgs, P2: PathArgs>(
    source_dir: &File,
    source_path: P1,
    target_dir: &File,
    target_path: P2,
) -> io::Result<()> {
    runtime::submit(HardLink::new(
        source_dir.shared_fd(),
        source_path,
        target_dir.shared_fd(),
        target_path,
    ))
    .await
    .into_res()
    .map(|_| ())
}
