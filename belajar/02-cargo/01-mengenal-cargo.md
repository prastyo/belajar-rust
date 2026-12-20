# Mengenal Cargo

## Apa itu Cargo?

Cargo adalah alat resmi untuk mengelola proyek Rust. Cargo membantu membuat proyek, mengunduh dependency, membangun program, menjalankan program, dan menjalankan test.

## Membuat proyek binary

```bash
cargo new aplikasi-pertama
cd aplikasi-pertama
```

Perintah tersebut membuat proyek executable. Struktur umumnya:

```text
aplikasi-pertama/
├── Cargo.toml
└── src/
    └── main.rs
```

## Mengenal Cargo.toml

`Cargo.toml` adalah manifest proyek. Contoh:

```toml
[package]
name = "aplikasi-pertama"
version = "0.1.0"
edition = "2021"

[dependencies]
```

- `name`: nama package.
- `version`: versi package.
- `edition`: edisi bahasa Rust yang digunakan.
- `dependencies`: daftar library eksternal.

Edisi 2021 digunakan pada contoh awal agar konsisten dengan proyek dasar repository. Edisi yang lebih baru dapat digunakan sesuai kebutuhan dan toolchain.

## Perintah Cargo yang sering digunakan

| Perintah | Kegunaan |
|---|---|
| `cargo new nama` | Membuat proyek baru |
| `cargo init` | Membuat proyek pada folder saat ini |
| `cargo check` | Memeriksa kode tanpa menghasilkan executable final |
| `cargo build` | Membangun proyek |
| `cargo run` | Membangun lalu menjalankan binary |
| `cargo test` | Menjalankan test |
| `cargo fmt` | Merapikan format kode |
| `cargo clippy` | Menjalankan pemeriksaan Clippy |
| `cargo clean` | Menghapus hasil build |

## Mode debug dan release

`cargo build` menggunakan profil dev yang cocok untuk pengembangan. Untuk build release yang dioptimalkan:

```bash
cargo build --release
```

Hasil build berada di folder `target/debug` atau `target/release`.

Jangan memasukkan folder `target` ke Git. Folder tersebut dapat dibuat ulang oleh Cargo.

## Cargo.lock

Cargo membuat `Cargo.lock` untuk mencatat versi dependency yang terpilih. Untuk aplikasi, file ini umumnya perlu disimpan di version control agar build lebih konsisten.

## Latihan

1. Buat proyek bernama `latihan-cargo`.
2. Jalankan `cargo check`.
3. Jalankan `cargo run`.
4. Jalankan `cargo build --release`.
5. Amati file dan folder yang dibuat Cargo.

## Referensi

- <https://doc.rust-lang.org/cargo/>
- <https://doc.rust-lang.org/book/ch01-03-hello-cargo.html>
