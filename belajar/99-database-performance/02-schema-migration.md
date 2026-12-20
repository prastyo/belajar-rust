# Migrasi skema SQL yang aman

Perubahan skema database perlu direncanakan agar aplikasi lama dan baru tetap dapat berjalan selama proses deployment.

## Expand-and-contract

1. Tambahkan kolom atau tabel baru tanpa menghapus struktur lama.
2. Deploy aplikasi yang dapat membaca struktur baru.
3. Isi atau migrasikan data.
4. Pindahkan seluruh pembacaan dan penulisan.
5. Hapus struktur lama setelah tidak digunakan.

## Backfill

Backfill data besar sebaiknya dilakukan bertahap. Batasi batch, pantau lock, dan simpan checkpoint agar proses dapat dilanjutkan.

## Lock dan downtime

DDL dapat mengunci tabel tergantung database dan operasi. Uji pada salinan data yang representatif dan periksa dokumentasi database target.

## Rollback

Tidak semua perubahan skema dapat dibalik dengan aman. Siapkan backup, strategi restore, dan rencana forward-fix.

## Kompatibilitas aplikasi

Selama rolling deployment, aplikasi versi lama dan baru dapat berjalan bersamaan. Hindari perubahan yang membuat salah satu versi tidak dapat membaca data.

## Latihan

Rancang migrasi penambahan kolom wajib pada tabel produk yang sudah berisi jutaan baris. Buat urutan deployment dan strategi backfill.
