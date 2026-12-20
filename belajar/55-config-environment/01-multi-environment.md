# Konfigurasi multi-environment

Aplikasi biasanya berjalan pada beberapa environment, misalnya development, testing, staging, dan production.

## Pisahkan konfigurasi dari kode

Konfigurasi seperti port, URL database, direktori file, dan level log sebaiknya tidak ditanam langsung pada source code.

## Sumber konfigurasi

Sumber yang umum:
- Environment variable.
- File konfigurasi.
- Secret manager.
- Parameter deployment.

Tetapkan prioritas jika beberapa sumber dapat mengisi key yang sama.

## Validasi saat startup

Baca seluruh konfigurasi pada awal aplikasi. Jika konfigurasi wajib tidak valid, hentikan startup dengan error yang jelas. Lebih baik gagal lebih awal daripada berjalan dengan konfigurasi yang salah.

## Jangan mencampur konfigurasi dan secret

Konfigurasi biasa seperti port dapat disimpan pada file deployment. Password dan token harus disimpan melalui mekanisme secret yang sesuai.

## Tipe konfigurasi

Ubah nilai teks dari environment menjadi tipe yang tepat, misalnya port menjadi u16 dan timeout menjadi Duration. Validasi rentang nilai setelah parsing.

## Latihan

Buat struct konfigurasi yang membaca APP_ENV, APP_PORT, dan APP_LOG_LEVEL. Berikan nilai default hanya untuk field yang memang opsional.
