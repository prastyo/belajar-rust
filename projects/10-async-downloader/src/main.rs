use futures_util::StreamExt;
use std::error::Error;
use tokio::io::AsyncWriteExt;

async fn unduh(url: &str, path: &str) -> Result<(), Box<dyn Error>> {
    let response = reqwest::get(url).await?.error_for_status()?;
    let mut stream = response.bytes_stream();
    let mut file = tokio::fs::File::create(path).await?;

    while let Some(chunk) = stream.next().await {
        let data = chunk?;
        file.write_all(&data).await?;
    }

    file.flush().await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 3 {
        eprintln!("Penggunaan: async-downloader <url> <file-tujuan>");
        std::process::exit(1);
    }

    unduh(&args[1], &args[2]).await?;
    println!("Download selesai: {}", args[2]);

    Ok(())
}
