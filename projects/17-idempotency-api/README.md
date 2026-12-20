# Proyek 17: Idempotency key pada API

Idempotency key mencegah request yang dikirim ulang menghasilkan efek bisnis ganda.

## Skenario

Client mengirim request pembuatan transaksi. Server berhasil menyimpan transaksi, tetapi response hilang di jaringan. Client mengirim ulang request yang sama.

Tanpa idempotency, transaksi dapat tercatat dua kali.

## Desain

Simpan:
- Idempotency key.
- Identitas client atau pengguna.
- Hash request.
- Status proses.
- Response yang dapat dikembalikan.
- Waktu kedaluwarsa.

## Aturan

- Key yang sama dan payload sama mengembalikan hasil sebelumnya.
- Key sama dengan payload berbeda harus ditolak.
- Penyimpanan key dan efek bisnis harus konsisten dalam transaksi.
- Tentukan retensi key.

## Latihan

Buat endpoint transfer stok dengan idempotency key. Simulasikan response timeout dan request retry. Pastikan mutasi hanya terjadi satu kali.
