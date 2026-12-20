# Otomasi release dan version tagging

Release automation membantu menghasilkan artifact secara konsisten dan mengurangi kesalahan manual.

## Tag versi

Gunakan tag versi yang konsisten, misalnya v1.2.0. Pastikan tag menunjuk pada commit yang sudah direview dan diuji.

## Pipeline release

Tahapan umum:
1. Validasi version.
2. Jalankan format, Clippy, dan test.
3. Build target yang didukung.
4. Buat artifact.
5. Generate changelog.
6. Buat GitHub Release.
7. Publikasikan package jika diperlukan.

## Secret release

Token publikasi harus disimpan sebagai repository atau environment secret dengan izin minimum. Jangan menulis token ke workflow log.

## Reproducibility

Simpan informasi toolchain dan target. Jika memungkinkan, hasilkan checksum artifact dan lampirkan pada release.

## Rollback

Release yang sudah digunakan tidak selalu dapat dihapus begitu saja. Siapkan versi perbaikan dan prosedur rollback deployment.

## Latihan

Rancang GitHub Actions workflow untuk build release CLI pada Windows dan Linux. Dokumentasikan artifact dan cara verifikasi checksum.
