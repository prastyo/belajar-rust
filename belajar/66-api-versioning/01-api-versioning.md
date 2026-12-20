# Versioning REST API dan kompatibilitas

API berkembang seiring kebutuhan aplikasi. Versioning membantu perubahan kontrak dilakukan tanpa merusak seluruh client.

## Kapan perlu versi?

Perubahan yang menambah field opsional biasanya lebih mudah dibuat kompatibel. Perubahan nama field, tipe data, atau makna response dapat menjadi breaking change.

## Strategi versioning

Beberapa pendekatan:
- Path: /api/v1/products.
- Header version.
- Media type versioning.

Pilih satu strategi dan dokumentasikan. Jangan mencampur pendekatan tanpa alasan yang jelas.

## Perubahan kompatibel

Umumnya lebih aman:
- Menambah field response opsional.
- Menambah endpoint baru.
- Menambah filter opsional dengan default yang jelas.

Perlu kehati-hatian:
- Menghapus field.
- Mengubah tipe field.
- Mengubah arti status.
- Mengubah aturan autentikasi.
- Mengubah format tanggal atau angka.

## Deprecation

Jika versi lama akan dihentikan:
1. Umumkan jadwal penghentian.
2. Sediakan dokumentasi migrasi.
3. Pantau penggunaan versi lama.
4. Beri waktu bagi client untuk berpindah.
5. Hentikan hanya setelah kebijakan dipenuhi.

## Latihan

Rancang perubahan API produk dari v1 ke v2 ketika field stok diubah menjadi struktur yang lebih rinci. Buat contoh request dan response kedua versi.
