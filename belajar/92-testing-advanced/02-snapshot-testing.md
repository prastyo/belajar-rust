# Snapshot testing

Snapshot testing membandingkan output program dengan hasil referensi yang disimpan. Ini berguna untuk output teks, JSON, dan struktur kompleks.

## Kapan digunakan?

- Format laporan.
- Output serializer.
- Tampilan CLI.
- Error response.
- Struktur data yang besar.

## Insta

Insta adalah crate snapshot testing yang populer pada ekosistem Rust. Periksa dokumentasi versi terbaru untuk setup dan perintah review snapshot.

## Prinsip review

Snapshot yang berubah tidak otomatis berarti perubahan benar. Periksa diff snapshot dan pahami mengapa output berubah.

## Hindari snapshot terlalu luas

Jika snapshot mencakup timestamp, random ID, atau urutan yang tidak deterministik, normalisasi bagian tersebut agar test stabil.

## Latihan

Buat snapshot untuk output ringkasan inventaris. Ubah format output dan review perubahan snapshot sebelum memperbarui file referensi.
