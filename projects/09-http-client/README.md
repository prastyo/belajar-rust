# Proyek 9: HTTP JSON client

Aplikasi CLI mengambil satu post dari endpoint JSON publik dan melakukan deserialisasi ke struct Rust.

## Menjalankan

    cargo run -- 1

Membutuhkan koneksi internet.

## Test

    cargo test

## Konsep

- Async/await dan Tokio.
- HTTP client Reqwest.
- JSON dan Serde.
- Result dan error propagation.
- Parsing argumen CLI.

## Latihan

Tambahkan timeout, validasi ID, penanganan status 404, dan test dengan HTTP mock server.
