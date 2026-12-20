# Pipeline ETL sederhana dengan Rust

ETL adalah proses Extract, Transform, Load:
- Extract: membaca data dari sumber.
- Transform: membersihkan dan mengubah data.
- Load: menyimpan hasil ke tujuan.

## Tahapan pipeline

Contoh alur pemrosesan file CSV:

1. Baca baris dari CSV.
2. Validasi format dan tipe data.
3. Normalisasi nilai.
4. Hitung agregasi.
5. Simpan hasil ke file keluaran.

Pisahkan setiap tahap ke fungsi agar mudah diuji.

## Validasi record

Jangan menganggap semua baris sumber valid. Tentukan kebijakan:
- Gagalkan seluruh proses ketika ada record invalid.
- Lewati record invalid dan catat alasannya.
- Simpan record invalid ke file karantina untuk diperiksa.

Pilih kebijakan sesuai kebutuhan bisnis dan jangan membuang data tanpa jejak.

## Streaming vs memuat seluruh data

Memuat seluruh data ke Vec mudah dipahami, tetapi penggunaan memori meningkat seiring ukuran file. Untuk file besar, proses record satu per satu dan tulis hasil secara bertahap.

## Idempotency

Jika pipeline dijalankan ulang, pastikan hasil tidak terduplikasi. Gunakan key bisnis, staging table, atau strategi upsert yang sesuai.

## Rekonsiliasi

Catat jumlah record dibaca, diterima, ditolak, dan dimuat. Jumlah tersebut membantu memastikan tidak ada data yang hilang tanpa diketahui.

## Latihan

Buat pipeline CSV yang membaca data stok, menolak record dengan kode kosong atau stok tidak valid, menghitung total stok valid, dan menghasilkan ringkasan jumlah record.
