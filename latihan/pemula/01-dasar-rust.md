# Paket latihan pemula: dasar Rust

Kerjakan latihan secara berurutan. Buat satu proyek Cargo untuk mencoba semua soal, atau pisahkan setiap latihan menjadi proyek kecil.

## Latihan 1 — Profil sederhana

Buat program yang menampilkan nama, kota, dan tujuan belajar Rust.

Kriteria:
- Gunakan variabel dengan tipe yang sesuai.
- Gunakan println! dengan placeholder.
- Output terdiri dari minimal tiga baris.

## Latihan 2 — Konversi suhu

Buat fungsi yang mengubah Celsius menjadi Fahrenheit.

Rumus:
F = C × 9 / 5 + 32

Kriteria:
- Fungsi menerima f64.
- Fungsi mengembalikan f64.
- Uji nilai 0, 25, dan 100 derajat Celsius.

## Latihan 3 — Kategori stok

Buat program yang mengelompokkan stok:
- Nol: Habis.
- 1 sampai 5: Menipis.
- Lebih dari 5: Aman.

Kriteria:
- Gunakan if, else if, dan else.
- Uji nilai batas 0, 1, 5, dan 6.

## Latihan 4 — Total belanja

Buat fungsi yang menerima harga dan jumlah, lalu mengembalikan subtotal.

Kriteria:
- Gunakan tipe integer.
- Perhatikan kemungkinan overflow.
- Tambahkan unit test.

## Latihan 5 — Daftar angka

Buat Vector berisi beberapa angka. Hitung jumlah angka genap dan total nilainya.

Kriteria:
- Gunakan iterasi.
- Gunakan filter atau loop.
- Tangani Vector kosong.

## Latihan 6 — Pencarian produk

Buat fungsi yang menerima daftar kode produk dan kode yang dicari. Kembalikan Option berisi posisi jika ditemukan.

Kriteria:
- Gunakan slice.
- Jangan menyebabkan panic ketika data kosong.
- Uji kondisi ditemukan dan tidak ditemukan.

## Latihan 7 — Parsing input

Buat fungsi yang mengubah teks menjadi integer dan mengembalikan Result.

Kriteria:
- Jangan gunakan unwrap untuk input pengguna.
- Tampilkan pesan error yang jelas.
- Uji teks valid dan tidak valid.

## Latihan 8 — Model produk

Buat struct Produk dengan kode, nama, harga, dan stok.

Kriteria:
- Tambahkan method untuk menghitung nilai stok.
- Tambahkan method untuk mengurangi stok.
- Tolak pengurangan jika stok tidak cukup.

## Latihan 9 — Status pesanan

Buat enum status pesanan dan gunakan match untuk menghasilkan pesan.

Kriteria:
- Semua varian harus ditangani.
- Salah satu varian membawa data pesan error.

## Latihan 10 — Refleksi ownership

Buat dua fungsi: satu menerima String dengan ownership, satu menerima string slice. Jelaskan perbedaan penggunaan variabel setelah fungsi dipanggil.

## Kriteria selesai

- Semua program dapat dikompilasi.
- Kasus batas diuji.
- Error ditangani sesuai kebutuhan.
- Kode diformat dengan cargo fmt.
- Solusi dapat dijelaskan dengan kata-kata sendiri.
