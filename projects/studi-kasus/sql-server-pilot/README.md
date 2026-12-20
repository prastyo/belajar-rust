# Studi kasus: pilot Rust dengan SQL Server

Studi kasus ini membantu menguji konektivitas Rust ke SQL Server sebelum memindahkan proses bisnis.

## Tujuan pilot

- Memastikan driver ODBC dapat digunakan.
- Memastikan autentikasi dan TLS berjalan.
- Memeriksa pemetaan tipe data.
- Menguji parameter binding.
- Mengukur latency query.
- Menguji transaksi dan rollback.

## Ruang lingkup

Mulai dari satu tabel non-kritis dan query sederhana. Jangan langsung memindahkan workflow production.

## Test matrix

Uji:
- Koneksi berhasil.
- Server tidak tersedia.
- Credential salah.
- Database tidak ditemukan.
- NULL dan Unicode.
- Decimal.
- Tanggal dan datetimeoffset.
- Query timeout.
- Transaksi rollback.

## Kriteria lanjut

Pilot dapat dilanjutkan jika koneksi stabil, tipe data sesuai, error dapat ditangani, dan hasil query dapat dibandingkan dengan aplikasi lama.

## Latihan

Buat dokumen hasil pilot dengan versi SQL Server, ODBC driver, versi crate, OS, latency, dan seluruh test matrix.
