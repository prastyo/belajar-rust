# Contract testing antar layanan

Contract testing memeriksa kesesuaian komunikasi antara producer dan consumer layanan.

## Mengapa penting?

Dalam arsitektur service, producer dapat mengubah response tanpa mengetahui bahwa consumer masih bergantung pada field lama.

## Isi kontrak

- Path dan method.
- Header.
- Request schema.
- Response schema.
- Status HTTP.
- Error format.
- Semantik field.
- Versi API.

## Consumer-driven contract

Consumer mendefinisikan kebutuhan kontrak yang digunakan. Producer menjalankan verifikasi untuk memastikan implementasinya tetap memenuhi kebutuhan consumer.

## Test schema

Schema JSON dapat membantu memeriksa struktur, tetapi tidak selalu menangkap seluruh aturan bisnis. Tambahkan test semantik untuk nilai dan perilaku.

## Latihan

Buat kontrak API produk antara aplikasi PHP sebagai consumer dan service Rust sebagai producer. Tambahkan test untuk response sukses, not found, dan validation error.
