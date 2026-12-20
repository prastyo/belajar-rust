# Latihan menengah: ownership dan borrowing

Latihan ini membantu membangun intuisi tentang move, reference, mutable borrowing, dan lifetime.

## Soal 1 — Move

Buat String, pindahkan ke variabel lain, lalu coba gunakan variabel awal. Amati error compiler dan jelaskan penyebabnya.

## Soal 2 — Borrow

Ubah fungsi yang menerima String menjadi fungsi yang menerima &str jika fungsi hanya membaca teks. Pastikan pemanggil masih dapat menggunakan String.

## Soal 3 — Mutable borrow

Buat fungsi yang menerima &mut Vec<i32> dan menambahkan satu elemen. Pastikan pemilik dapat membaca hasil setelah fungsi selesai.

## Soal 4 — Borrow conflict

Buat contoh yang menghasilkan konflik antara immutable reference dan mutable reference. Perbaiki dengan mengatur masa penggunaan reference.

## Soal 5 — Lifetime

Buat fungsi yang mengembalikan string slice terpanjang dari dua input. Tambahkan lifetime yang diperlukan.

## Kriteria penilaian

- Tidak menggunakan clone untuk menutupi desain ownership yang salah.
- Fungsi memiliki parameter yang sesuai.
- Lifetime dijelaskan sebagai hubungan validitas reference.
- Semua contoh valid dapat dikompilasi.
