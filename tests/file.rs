use rsky::{fs::File, io, runtime};

#[test]
fn test_file() -> io::Result<()> {
    let runtime = runtime::Runtime::new()?;

    runtime.block_on(async {
        println!("main");

        if let Err(e) = test_file_create().await {
            println!("create file io error: {}", e);
        }
        if let Err(e) = test_file_read().await {
            println!("open file io error: {}", e);
        }
    });
    println!("exit");
    Ok(())
}

async fn test_file_create() -> io::Result<()> {
    let file = File::create("target/test_create.txt").await?;

    file.write("hello world!\r\n妮娃娃").await.into_res()?;

    let _ = file.close().await;

    Ok(())
}

async fn test_file_read() -> io::Result<()> {
    let file = File::open("target/test_create.txt").await?;
    let (res, mut res_buf) = file.read(Vec::with_capacity(32)).await.into_parts();
    let n = res?;
    unsafe { res_buf.set_len(n) };

    println!("=====> {}", unsafe {
        str::from_utf8_unchecked(&res_buf[..n])
    });

    let _ = file.close().await;
    Ok(())
}
