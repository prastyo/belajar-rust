# Validasi data spreadsheet sebelum import

Spreadsheet sering menjadi sumber data operasional. Sebelum data disimpan, lakukan validasi struktur dan isi.

## Validasi struktur

- Nama worksheet.
- Header wajib.
- Kolom duplikat.
- Kolom yang tidak dikenal.
- Jumlah kolom.
- Baris kosong.

## Validasi tipe

Periksa:
- Teks yang seharusnya angka.
- Angka serial yang seharusnya tanggal.
- Nilai kosong pada kolom wajib.
- Format kode.
- Nilai boolean dan enum.

## Validasi bisnis

Contoh:
- Quantity tidak boleh negatif.
- Tanggal selesai tidak boleh sebelum tanggal mulai.
- Kode buyer harus dikenal.
- Kombinasi key harus unik sesuai aturan.

## Laporan error

Berikan nomor baris, nama kolom, nilai yang ditolak, dan alasan. Hindari menampilkan data sensitif.

## Import atomik

Untuk data yang harus konsisten, gunakan staging dan transaksi. Jangan menyimpan setengah file tanpa status proses yang jelas.

## Latihan

Buat validator CSV yang memeriksa header, kode kosong, angka negatif, tanggal invalid, dan duplikasi business key. Hasilkan laporan error per baris.
