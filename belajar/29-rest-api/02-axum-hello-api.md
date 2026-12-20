# REST API pertama dengan Axum

Axum adalah framework web untuk Rust yang dibangun di atas ekosistem Tokio dan Tower.

## Dependency

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
```

Periksa dokumentasi Axum untuk fitur dan perubahan API sesuai versi yang digunakan.

## Server sederhana

```rust
use axum::{routing::get, Router};

async fn halo() -> &'static str {
    "Halo dari Rust API"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(halo));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("gagal membuka port");

    println!("Server berjalan di http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("server gagal berjalan");
}
```

## Menjalankan dan menguji

Jalankan aplikasi dengan `cargo run`, lalu buka:

```text
http://127.0.0.1:3000
```

Atau gunakan curl:

```bash
curl http://127.0.0.1:3000
```

## Catatan deployment

Contoh ini hanya untuk pembelajaran lokal. Untuk production, pelajari konfigurasi bind address, graceful shutdown, logging, timeout, TLS termination, validasi request, autentikasi, dan observability.

## Latihan

Tambahkan endpoint GET `/health` yang mengembalikan status layanan dalam format JSON.
