# Integrasi Rust dengan PHP melalui HTTP dan CLI

Untuk aplikasi PHP yang sudah berjalan, Rust dapat diperkenalkan tanpa harus membuat extension PHP.

## Integrasi melalui HTTP

PHP memanggil service Rust melalui HTTP dengan request dan response JSON. Ini cocok ketika komponen Rust perlu berjalan sebagai proses layanan terpisah.

Keuntungan:
- Batas proses jelas.
- Bahasa dan runtime dapat dideploy terpisah.
- Kontrak dapat diuji secara independen.

Hal yang perlu disiapkan:
- Autentikasi antar service.
- Timeout.
- Retry yang aman.
- Idempotency.
- Logging dan correlation ID.
- Monitoring dan rollback.

## Integrasi melalui CLI

PHP dapat menjalankan binary Rust untuk pekerjaan batch atau pemrosesan file. Gunakan argumen terpisah, bukan menyusun command shell dari input pengguna.

Pertimbangkan:
- Exit code.
- stdout dan stderr.
- Timeout proses.
- Penghentian child process.
- Format input-output.
- Batas ukuran data.

## Pilih batas yang tepat

HTTP cocok untuk layanan yang hidup terus-menerus dan melayani banyak request. CLI cocok untuk pekerjaan terjadwal atau batch yang memiliki awal dan akhir jelas.

## Hindari terlalu banyak proses kecil

Menjalankan binary baru untuk setiap operasi kecil dapat menambah overhead. Ukur frekuensi pemanggilan dan pertimbangkan service yang berjalan terus jika diperlukan.

## Latihan

Rancang satu proses import file pada aplikasi PHP yang akan dipindahkan ke binary Rust. Tentukan format input, output, exit code, timeout, dan mekanisme rollback.
