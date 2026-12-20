# Tracing span dan correlation ID

Log menunjukkan kejadian, sedangkan span menggambarkan rentang pekerjaan yang sedang berlangsung.

## Membuat span

```rust
use tracing::{info, instrument};

#[instrument]
fn hitung_total(harga: u64, jumlah: u32) -> u64 {
    info!("Menghitung subtotal");
    harga * jumlah as u64
}

fn main() {
    tracing_subscriber::fmt().init();

    let total = hitung_total(100_000, 3);
    println!("Total: {}", total);
}
```

Macro instrument membuat span untuk fungsi dan dapat merekam parameter sesuai konfigurasi.

## Correlation ID

Dalam sistem yang terdiri dari beberapa layanan, satu request dapat melewati banyak komponen. Correlation ID membantu menghubungkan log dari seluruh komponen untuk request yang sama.

Jangan menggunakan data rahasia sebagai correlation ID. Buat identifier acak atau gunakan ID request yang aman.

## Metrics dan tracing

- Logging menjelaskan kejadian.
- Tracing menjelaskan alur dan durasi pekerjaan.
- Metrics mengukur nilai agregat seperti jumlah request, latency, dan error rate.

Ketiganya saling melengkapi.

## Latihan

Tambahkan request ID pada contoh API dan sertakan ID tersebut dalam log setiap handler.
