# Penilaian kesiapan migrasi ke Rust

Sebelum memulai migrasi, nilai kesiapan teknis, organisasi, dan operasional.

## Kesiapan teknis

- [ ] Tim memahami ownership dan borrowing.
- [ ] Toolchain dan CI tersedia.
- [ ] Pola error handling disepakati.
- [ ] Strategi database ditentukan.
- [ ] Observability tersedia.
- [ ] Build dan deployment dapat diulang.

## Kesiapan aplikasi

- [ ] Modul kandidat memiliki batas yang jelas.
- [ ] Kontrak input-output terdokumentasi.
- [ ] Test karakteristik aplikasi lama tersedia.
- [ ] Baseline performa diketahui.
- [ ] Ketergantungan session dan framework dipetakan.

## Kesiapan operasional

- [ ] Environment test tersedia.
- [ ] Secret management tersedia.
- [ ] Monitoring dan alert siap.
- [ ] Rollback dapat dilakukan.
- [ ] Pemilik layanan dan support jelas.

## Keputusan

Hasil penilaian dapat berupa:
- Siap pilot.
- Siap setelah prasyarat dipenuhi.
- Belum layak dimigrasikan.

Jangan memaksakan migrasi jika manfaat belum terukur atau risiko belum dapat dikendalikan.

## Latihan

Nilai satu modul aplikasi yang dikenal menggunakan checklist ini. Buat daftar gap dan rencana menutup gap sebelum pilot.
