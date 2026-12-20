# Laboratorium integration test REST API

Proyek kecil untuk mempelajari pengujian router Axum tanpa membuka port jaringan.

## Menjalankan

```bash
cargo run
```

## Menjalankan test

```bash
cargo test
```

## Konsep

- Memisahkan router ke library.
- Mengirim request menggunakan Tower ServiceExt.
- Memeriksa status HTTP.
- Membaca body response dan memeriksa JSON.

## Latihan

Tambahkan endpoint readiness, lalu buat test untuk status dan body JSON-nya. Tambahkan juga test untuk route yang tidak tersedia.
