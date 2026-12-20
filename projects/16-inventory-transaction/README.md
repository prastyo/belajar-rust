# Proyek 16: Transaksi stok inventaris

Proyek ini fokus pada konsistensi data saat stok masuk, keluar, dan berpindah lokasi.

## Model data

- Produk.
- Lokasi.
- Saldo stok.
- Mutasi stok.
- Request ID transaksi.

## Use case penerimaan

1. Validasi produk dan lokasi.
2. Mulai transaksi database.
3. Tambahkan saldo.
4. Catat mutasi masuk.
5. Simpan audit.
6. Commit.

## Use case pengeluaran

1. Validasi request.
2. Periksa idempotency key.
3. Mulai transaksi.
4. Pastikan saldo cukup.
5. Kurangi saldo.
6. Catat mutasi keluar.
7. Simpan hasil request.
8. Commit.

## Concurrency

Dua request dapat mencoba mengurangi saldo yang sama secara bersamaan. Gunakan strategi locking atau update atomik dengan kondisi stok cukup. Jangan hanya membaca saldo lalu menulis hasil tanpa perlindungan concurrency.

## Latihan

Implementasikan service stok dengan storage in-memory terlebih dahulu. Setelah itu gunakan database transaction dan test concurrent withdrawal.
