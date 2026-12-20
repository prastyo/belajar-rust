# Proyek 18: Pembanding hasil implementasi PHP dan Rust

Saat migrasi, hasil aplikasi baru perlu dibandingkan dengan implementasi lama agar aturan bisnis tidak berubah tanpa sengaja.

## Tujuan

Membaca input yang sama, menjalankan dua implementasi, lalu membandingkan output secara terstruktur.

## Data pembanding

- Input request.
- Output PHP.
- Output Rust.
- Status sukses atau gagal.
- Durasi.
- Kategori perbedaan.

## Normalisasi

Sebelum membandingkan, tentukan normalisasi untuk:
- Urutan field JSON.
- Format tanggal.
- Decimal dan pembulatan.
- Null dan field yang tidak tersedia.
- Urutan array jika tidak bermakna.

Jangan menghapus perbedaan yang sebenarnya penting secara bisnis.

## Shadow traffic

Pada lingkungan yang sesuai, request dapat diproses oleh implementasi lama dan baru tanpa menggunakan hasil Rust untuk mengubah data production. Pastikan proses pembanding tidak melakukan side effect ganda.

## Latihan

Buat tool yang membaca file JSON request dan dua file hasil. Laporkan field yang berbeda dan kelompokkan berdasarkan kategori.
