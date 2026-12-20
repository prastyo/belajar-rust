# Dasar asynchronous Rust

Asynchronous programming membantu program menangani operasi yang menunggu, seperti jaringan atau disk, tanpa harus memblokir thread selama menunggu.

## Future

Di Rust, blok `async` menghasilkan nilai yang mengimplementasikan trait Future. Membuat Future belum tentu langsung menjalankan pekerjaannya sampai Future tersebut dipoll oleh executor.

## Contoh async function

```rust
async fn sapa() -> String {
    String::from("Halo dari async")
}
```

Fungsi async mengembalikan Future yang ketika dijalankan menghasilkan String.

## async dan await

```rust
async fn nama_pengguna() -> String {
    String::from("Budi")
}

async fn pesan() -> String {
    let nama = nama_pengguna().await;
    format!("Halo, {}", nama)
}
```

`.await` menunggu hasil Future dalam konteks async. Ini bukan berarti thread OS selalu berhenti atau membuat thread baru.

## Mengapa butuh runtime?

Standard library menyediakan abstraksi Future, tetapi tidak menyediakan executor umum untuk menjalankan aplikasi async. Aplikasi biasanya memakai runtime seperti Tokio atau async-std.

## Menambahkan Tokio

Contoh dependency:

```toml
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
```

## Contoh program

```rust
#[tokio::main]
async fn main() {
    println!("Mulai");
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    println!("Selesai menunggu");
}
```

## Latihan

Buat dua async function sederhana. Jalankan keduanya dengan runtime Tokio dan amati perbedaan pemanggilan fungsi biasa dengan Future.
