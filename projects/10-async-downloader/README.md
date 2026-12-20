# Proyek 10: Async downloader

Downloader sederhana yang membaca response secara streaming dan menulis chunk ke file.

## Menjalankan

    cargo run -- https://example.com/ file.html

Gunakan URL yang dapat diakses dan pastikan lokasi tujuan dapat ditulis.

## Konsep

- Tokio async runtime.
- Reqwest streaming response.
- Futures Stream.
- File asynchronous.
- Error propagation.

## Pengembangan penting

Tambahkan timeout, batas ukuran file, validasi URL, nama file aman, file sementara, checksum, dan batas concurrency sebelum digunakan untuk kebutuhan production.
