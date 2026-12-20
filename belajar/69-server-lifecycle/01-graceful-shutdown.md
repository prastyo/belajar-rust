# Graceful shutdown pada server Rust

Graceful shutdown memungkinkan server berhenti menerima pekerjaan baru dan menyelesaikan pekerjaan yang sedang berjalan sesuai batas waktu.

## Mengapa diperlukan?

Shutdown mendadak dapat:
- Memutus request yang sedang diproses.
- Menghentikan job di tengah transaksi.
- Membuat log atau buffer belum tersimpan.
- Menyebabkan deployment mengalami error sementara.

## Urutan shutdown

1. Terima sinyal shutdown.
2. Tandai instance tidak siap menerima traffic baru.
3. Hentikan penerimaan koneksi baru.
4. Tunggu request aktif selesai dalam batas waktu.
5. Hentikan worker dan scheduler.
6. Tutup koneksi database dan resource.
7. Keluar dari proses.

## Timeout shutdown

Jangan menunggu tanpa batas. Tetapkan deadline dan kebijakan untuk pekerjaan yang belum selesai.

## Tokio dan Axum

Ekosistem Tokio menyediakan fasilitas untuk menangani signal dan cancellation. Axum dapat menerima future shutdown melalui mekanisme yang sesuai versi framework.

Periksa dokumentasi versi yang digunakan sebelum menyalin implementasi karena API server dapat berubah.

## Latihan

Tambahkan signal handler untuk Ctrl+C pada server latihan. Log tahap shutdown dan pastikan request yang sedang berjalan ditangani sesuai kebijakan.
