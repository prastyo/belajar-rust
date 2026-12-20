# Studi kasus: desain sistem inventaris

Studi kasus ini menggabungkan struct, enum, Result, ownership, database, dan REST API.

## Kebutuhan

Sistem perlu mengelola:
- Master produk.
- Lokasi penyimpanan.
- Saldo stok.
- Mutasi masuk dan keluar.
- Riwayat transaksi.
- Pengguna dan permission.

## Model domain

Pisahkan Produk, Lokasi, SaldoStok, dan Mutasi. Jangan menyimpan seluruh konsep ke satu struct besar.

## Aturan bisnis

- Stok tidak boleh negatif kecuali bisnis secara eksplisit mengizinkan backorder.
- Mutasi harus memiliki referensi sumber.
- Setiap perubahan saldo harus memiliki audit.
- Operasi pengeluaran harus idempotent terhadap request ID.
- Transaksi saldo dan mutasi harus konsisten.

## Use case

Mulai dengan:
1. Tambah produk.
2. Lihat saldo.
3. Penerimaan stok.
4. Pengeluaran stok.
5. Transfer antar lokasi.
6. Rekonsiliasi.

## Test

Uji stok cukup, stok tidak cukup, produk tidak ditemukan, lokasi tidak valid, dan request duplikat.

## Latihan

Buat domain model dan service untuk penerimaan serta pengeluaran stok. Implementasikan storage in-memory sebelum menghubungkan database.
