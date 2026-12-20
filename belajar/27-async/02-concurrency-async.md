# Menjalankan beberapa Future

Async runtime dapat menjadwalkan banyak Future pada sejumlah kecil thread. Ini berguna untuk pekerjaan I/O-bound.

## Menjalankan secara berurutan

```rust
async fn tugas(nomor: u32) {
    println!("Mulai {}", nomor);
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    println!("Selesai {}", nomor);
}
```

Jika dua fungsi dipanggil dan di-await satu per satu, keduanya berjalan berurutan.

## join!

Dengan Tokio:

```rust
#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(tugas(1), tugas(2));
    let _ = (a, b);
}
```

Macro join menunggu beberapa Future dan mengembalikan hasilnya setelah semuanya selesai. Future tersebut dapat membuat progres secara bersamaan ketika ada operasi yang pending.

## Concurrency bukan selalu parallelism

- Concurrency: beberapa pekerjaan memiliki progres dalam rentang waktu yang saling tumpang tindih.
- Parallelism: beberapa pekerjaan benar-benar dieksekusi pada waktu yang sama oleh core berbeda.

Async sangat berguna untuk I/O-bound workload. Untuk pekerjaan CPU-bound yang berat, gunakan strategi komputasi paralel yang sesuai agar executor tidak terblokir.

## Latihan

Buat tiga Future yang menunggu durasi berbeda. Jalankan dengan join! dan bandingkan dengan menjalankan satu per satu.
