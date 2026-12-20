# Studi kasus: aplikasi batch importer

Aplikasi ini dirancang untuk mengimpor CSV atau spreadsheet ke database secara terkontrol.

## Fitur

- Memilih file sumber.
- Validasi header.
- Validasi record.
- Mode dry-run.
- Import bertahap.
- Laporan record invalid.
- Checkpoint dan resume.
- Audit trail.

## Mode dry-run

Dry-run menjalankan parsing dan validasi tanpa menyimpan perubahan ke database. Tampilkan perkiraan jumlah record valid dan invalid.

## Tahapan proses

1. Buat import run.
2. Baca file.
3. Validasi struktur.
4. Normalisasi record.
5. Validasi bisnis.
6. Simpan ke staging.
7. Rekonsiliasi.
8. Commit ke tabel utama.
9. Tandai run selesai.

## Ketentuan

Jangan menampilkan status Completed sebelum seluruh tahap penyimpanan dan rekonsiliasi berhasil.

## Latihan

Implementasikan versi awal yang membaca CSV dan menghasilkan laporan dry-run. Setelah itu tambahkan staging database dan checkpoint.
