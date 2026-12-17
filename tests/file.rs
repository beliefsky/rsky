extern crate alloc;

use rsky::{
    fs::File,
    io::{self, AsyncWrite, IoBuf, IoBufExt, StdErr, StdOut},
    os::{fs::MetadataFlags, time::SystemTime},
    runtime,
};

#[test]
fn test_file() -> io::Result<()> {
    let runtime = runtime::Runtime::new()?;

    runtime.block_on(async {
        let _ = write_all(StdOut, "main\n").await;

        if let Err(e) = test_file_create().await {
            let _ = write_all(StdErr, format!("create file io error: {}\n", e)).await;
        }
        if let Err(e) = test_file_read().await {
            let _ = write_all(StdErr, format!("open file io error: {}\n", e)).await;
        }
    });
    Ok(())
}

async fn test_file_create() -> io::Result<()> {
    let file = File::create("target/test_create.txt").await?;

    write_all(&file, "hello world!\r\n妮娃娃").await?;

    let _ = file.close().await;

    Ok(())
}

async fn test_file_read() -> io::Result<()> {
    let file = File::open("target/test_create.txt").await?;
    let metadata = file
        .metadata(MetadataFlags::LEN.union(MetadataFlags::MODIFIED_TIME))
        .await?;

    if let Some(modified) = metadata.modified()
        && let Ok(modified) = modified.sub_time(SystemTime::UNIX_EPOCH)
    {
        let _ = write_all(StdOut, format!("modified time: {:?}\n", modified)).await;
    }
    if let Some(file_len) = metadata.len() {
        let _ = write_all(StdOut, format!("file size: {}\n", file_len)).await;
    }

    let (res, mut res_buf) = file.read(Vec::with_capacity(32)).await.into_parts();
    let n = res?;
    unsafe { res_buf.set_len(n) };

    let _ = write_all(
        StdOut,
        format!("{}=====> {}\n", n, unsafe {
            str::from_utf8_unchecked(&res_buf[..n])
        }),
    )
    .await;

    let _ = file.close().await;
    Ok(())
}

async fn write_all(mut out: impl AsyncWrite, buf: impl IoBuf) -> io::Result<()> {
    let total_size = buf.pos_len();
    let (res, res_buf) = out.write(buf).await.into_parts();
    let n = res?;
    if n < total_size {
        let mut buf = res_buf.slice(n..);
        loop {
            let (res, res_buf) = out.write(buf).await.into_parts();
            let n = res?;
            buf = res_buf;
            unsafe { buf.set_begin_unchecked(buf.begin() + n) };
            if buf.begin() >= total_size {
                break;
            }
        }
    }

    Ok(())
}
