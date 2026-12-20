# Arsitektur capstone inventaris

## Alur request

Client mengirim request ke API. Handler memvalidasi bentuk request dan meneruskan command ke application service. Service menjalankan aturan domain dan menggunakan repository untuk membaca atau menyimpan data.

## Batas tanggung jawab

- Handler tidak berisi aturan stok.
- Domain tidak bergantung pada Axum atau driver database.
- Repository menyembunyikan detail storage.
- Application service mengatur transaksi dan use case.
- Audit mencatat perubahan penting.

## Transaksi pengeluaran stok

1. Validasi request dan idempotency key.
2. Mulai transaksi database.
3. Kunci atau periksa saldo sesuai concurrency strategy.
4. Pastikan stok mencukupi.
5. Kurangi saldo.
6. Catat mutasi.
7. Simpan hasil idempotency key.
8. Commit transaksi.

Jika salah satu langkah gagal, transaksi dibatalkan.

## Konsistensi

Gunakan constraint database sebagai lapisan perlindungan tambahan. Jangan hanya mengandalkan validasi di aplikasi karena beberapa instance dapat mengubah data bersamaan.

## Observability

Setiap request memiliki correlation ID. Catat durasi, status, dan kategori error tanpa merekam secret atau payload sensitif.
