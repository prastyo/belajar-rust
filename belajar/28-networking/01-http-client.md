# Mengakses HTTP API dari Rust

Aplikasi sering perlu mengambil data dari layanan lain melalui HTTP. Crate reqwest menyediakan HTTP client yang populer.

## Dependency

Untuk contoh asynchronous dengan JSON:

```toml
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1", features = ["derive"] }
```

Versi minor dapat berkembang. Periksa dokumentasi crate dan kompatibilitas toolchain saat memasang dependency.

## GET request

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let response = reqwest::get("https://httpbin.org/get").await?;

    println!("Status: {}", response.status());

    let body = response.text().await?;
    println!("{}", body);

    Ok(())
}
```

Program ini mengirim GET request, memeriksa status, lalu membaca body sebagai teks.

## Periksa status HTTP

Respons HTTP dengan status 4xx atau 5xx tidak otomatis dianggap error oleh semua method client. Periksa status atau gunakan `error_for_status()` jika status non-success perlu menjadi error.

## Timeout dan retry

Pada aplikasi nyata:
- Atur timeout koneksi dan request.
- Tentukan kebijakan retry untuk error sementara.
- Hindari retry tanpa batas.
- Jangan mengulang request non-idempotent tanpa memahami dampaknya.
- Jangan mencetak token atau data sensitif ke log.

## Latihan

Buat program yang mengambil data dari endpoint publik, menampilkan status HTTP, dan menangani kegagalan jaringan dengan pesan yang jelas.
