# Proyek 14: Health monitor multi-endpoint

Program memeriksa beberapa endpoint HTTP dan menampilkan status serta latency.

## Menjalankan

    cargo run

Membutuhkan koneksi internet.

## Konsep

- HTTP client.
- Timeout.
- Async task.
- Instant untuk mengukur durasi.
- Error handling.

## Pengembangan

Tambahkan konfigurasi endpoint dari file, status threshold, output JSON, retry terbatas, metrics, dan scheduler periodik. Jangan gunakan contoh endpoint publik sebagai target monitoring production.
