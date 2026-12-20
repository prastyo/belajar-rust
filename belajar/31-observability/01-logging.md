# Logging pada aplikasi Rust

Logging mencatat kejadian aplikasi untuk membantu debugging dan operasi.

## Level log

Level yang umum:
- ERROR: operasi gagal dan perlu perhatian.
- WARN: kondisi tidak ideal tetapi aplikasi masih dapat berjalan.
- INFO: kejadian penting.
- DEBUG: detail untuk proses debugging.
- TRACE: detail sangat rinci.

## Mengapa tidak cukup dengan println?

`println!` cocok untuk latihan awal. Aplikasi yang berjalan di server membutuhkan level log, timestamp, target, dan konfigurasi output.

## Menggunakan tracing

Tambahkan dependency:

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
```

Contoh:

```rust
use tracing::{info, warn};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    info!("Aplikasi dimulai");
    warn!("Contoh peringatan");
}
```

## Structured logging

Sertakan field terstruktur:

```rust
use tracing::info;

fn proses_order(order_id: u64, jumlah: u32) {
    info!(order_id, jumlah, "Memproses order");
}
```

Field terstruktur lebih mudah dicari dan dianalisis daripada pesan teks bebas.

## Jangan log data sensitif

Hindari mencatat password, token, secret, data pribadi, atau payload sensitif. Terapkan redaksi pada field yang berisiko.

## Latihan

Tambahkan tracing pada aplikasi CLI. Log awal program, hasil operasi, dan error dengan level yang sesuai.
