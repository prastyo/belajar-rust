use std::time::Duration;

async fn periksa(client: &reqwest::Client, url: &str) {
    let mulai = std::time::Instant::now();

    match client.get(url).send().await {
        Ok(response) => {
            println!("{} | {} | {} ms", url, response.status(), mulai.elapsed().as_millis());
        }
        Err(error) => {
            println!("{} | ERROR: {} | {} ms", url, error, mulai.elapsed().as_millis());
        }
    }
}

#[tokio::main]
async fn main() {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .expect("gagal membuat HTTP client");

    let urls = [
        "https://example.com",
        "https://httpbin.org/status/200",
        "https://httpbin.org/status/503",
    ];

    let mut tugas = Vec::new();

    for url in urls {
        let client_ref = &client;
        tugas.push(tokio::spawn(async move {
            periksa(client_ref, url).await;
        }));
    }

    for tugas_item in tugas {
        let _ = tugas_item.await;
    }
}
