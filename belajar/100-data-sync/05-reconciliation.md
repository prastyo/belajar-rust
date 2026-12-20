# Rekonsiliasi data setelah sinkronisasi

Rekonsiliasi membandingkan sumber dan tujuan untuk memastikan hasil sinkronisasi sesuai.

## Metrik rekonsiliasi

- Jumlah record sumber.
- Jumlah record tujuan.
- Record baru.
- Record berubah.
- Record tidak ditemukan.
- Record duplikat.
- Record invalid.
- Total kuantitas atau nilai bisnis.

## Jangan hanya membandingkan jumlah baris

Dua sistem dapat memiliki jumlah baris sama tetapi isi berbeda. Gunakan identitas stabil dan field penting untuk membandingkan data.

## Toleransi dan aturan bisnis

Untuk nilai numerik, tentukan apakah harus sama persis atau boleh memiliki toleransi. Untuk tanggal dan timezone, tentukan normalisasi yang konsisten.

## Laporan selisih

Buat laporan yang menunjukkan:
- Key record.
- Field yang berbeda.
- Nilai sumber.
- Nilai tujuan.
- Alasan atau kategori mismatch.

Hindari memperbaiki mismatch secara otomatis jika aturan koreksi belum jelas.

## Audit dan pemulihan

Simpan ringkasan setiap run, checkpoint, dan error. Sediakan cara menjalankan ulang batch yang gagal.

## Latihan

Buat rekonsiliasi data stok antara file sumber dan database. Laporkan record hilang, duplikat, dan perbedaan total stok.
