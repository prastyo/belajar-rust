# Caching pada aplikasi Rust

Cache menyimpan hasil yang sering digunakan agar akses berikutnya lebih cepat atau mengurangi beban layanan utama.

## Cache-aside

Alur umum:
1. Aplikasi mencari data di cache.
2. Jika ditemukan, kembalikan hasil.
3. Jika tidak ditemukan, ambil dari database.
4. Simpan hasil ke cache dengan TTL.
5. Kembalikan hasil ke pemanggil.

## TTL

Time To Live menentukan berapa lama sebuah entry dianggap valid. TTL terlalu lama dapat membuat data usang, sedangkan TTL terlalu pendek dapat mengurangi manfaat cache.

## Cache invalidation

Ketika data berubah, tentukan kapan cache harus dihapus atau diperbarui. Strategi yang umum:
- Hapus key terkait setelah transaksi database berhasil.
- Gunakan versi key.
- Gunakan TTL sebagai batas maksimum usia data.
- Hindari invalidasi luas jika hanya satu item yang berubah.

## Cache stampede

Jika banyak request meminta key yang sama ketika cache kosong atau kedaluwarsa, semuanya dapat mengakses database bersamaan. Pertimbangkan single-flight, lock per key, atau refresh di latar belakang.

## Konsistensi

Cache bukan sumber kebenaran utama kecuali sistem memang dirancang demikian. Tentukan toleransi data stale dan perilaku ketika cache tidak tersedia.

## Latihan

Rancang cache untuk detail produk. Tentukan key, TTL, aturan invalidasi saat stok berubah, dan perilaku ketika Redis atau cache lokal gagal.
