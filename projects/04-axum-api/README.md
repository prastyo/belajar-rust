# Proyek 4: REST API Produk dengan Axum

API CRUD produk sederhana menggunakan Axum. Data disimpan di HashMap dalam memori, sehingga data akan hilang ketika proses berhenti. Proyek ini untuk latihan routing dan handler, bukan penyimpanan production.

## Menjalankan

```bash
cargo run
```

## Endpoint

| Method | Endpoint | Fungsi |
|---|---|---|
| GET | /health | Pemeriksaan layanan |
| GET | /products | Daftar produk |
| GET | /products/{id} | Detail produk |
| POST | /products | Tambah produk |
| PUT | /products/{id} | Ubah produk |
| DELETE | /products/{id} | Hapus produk |

## Contoh request

```bash
curl http://127.0.0.1:3000/health
curl http://127.0.0.1:3000/products
```

Tambah produk:

```bash
curl -X POST http://127.0.0.1:3000/products \
  -H "Content-Type: application/json" \
  -d '{"kode":"TAS-01","nama":"Tas","stok":25}'
```

## Catatan penting

- Penyimpanan hanya di memori.
- Belum ada autentikasi dan otorisasi.
- Validasi input masih minimal.
- ID dibuat dari ID terbesar saat ini; untuk sistem multi-user atau database, gunakan strategi ID yang sesuai.
- Bind address hanya localhost untuk latihan.

## Latihan pengembangan

Tambahkan database, validasi request, error response JSON yang konsisten, logging, dan integration test.
