# Batch processing asynchronous

Batch processing mengerjakan banyak record secara kelompok. Async dapat membantu ketika setiap batch banyak menunggu I/O.

## Batas concurrency

Jangan spawn task untuk seluruh record tanpa batas. Batasi jumlah pekerjaan aktif agar tidak menghabiskan koneksi, memori, atau kapasitas layanan tujuan.

## Buffer

Gunakan buffer bounded atau semaphore untuk mengontrol jumlah operasi bersamaan.

## Urutan hasil

Jika urutan input penting, simpan index atau key agar hasil dapat disusun kembali. Jangan mengandalkan urutan penyelesaian task.

## Error per batch

Tentukan apakah satu batch gagal menghentikan seluruh proses atau batch lain tetap dilanjutkan. Catat hasil tiap batch.

## Idempotency

Batch yang diulang harus aman. Gunakan batch ID atau record key dan simpan status proses.

## Latihan

Buat worker async yang memproses record dalam batch dengan maksimal lima operasi bersamaan. Catat jumlah sukses dan gagal.
