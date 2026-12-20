# Playbook pilot migrasi ke Rust

Playbook ini digunakan untuk menjalankan pilot migrasi satu komponen aplikasi.

## Sebelum mulai

- Tentukan masalah yang ingin diselesaikan.
- Ukur baseline.
- Tetapkan owner teknis dan bisnis.
- Pilih satu komponen yang memiliki batas jelas.
- Tentukan indikator keberhasilan.
- Siapkan rollback.

## Selama implementasi

- Pertahankan kontrak input-output.
- Buat test karakteristik dari aplikasi lama.
- Implementasikan service Rust.
- Tambahkan logging dan metrics.
- Uji beban dan error.
- Review dependency dan keamanan.

## Uji berdampingan

Bandingkan hasil aplikasi lama dan Rust pada data yang sama di lingkungan aman. Jangan melakukan perubahan production ganda tanpa strategi konsistensi.

## Cutover

Alihkan traffic secara bertahap. Pantau:
- Error rate.
- Latency.
- CPU dan memori.
- Koneksi database.
- Hasil bisnis.
- Jumlah data yang diproses.

## Rollback

Rollback harus dapat dilakukan tanpa kehilangan data atau membuat dua implementasi memproses request yang sama secara bersamaan.

## Evaluasi

Setelah pilot, dokumentasikan hasil, biaya operasional, kompleksitas, dan apakah migrasi layak diperluas.
