# Hash record untuk deteksi perubahan data

Hash record dapat digunakan untuk mengetahui apakah isi data berubah sejak sinkronisasi sebelumnya.

## Konsep

1. Pilih field yang relevan.
2. Normalisasi representasi data.
3. Serialisasikan field secara deterministik.
4. Hitung hash.
5. Bandingkan dengan hash tersimpan.

Jika hash berbeda, record perlu diperiksa atau diperbarui.

## Normalisasi wajib konsisten

Sebelum hashing, tentukan:
- Aturan trimming spasi.
- Kapitalisasi.
- Format tanggal.
- Representasi angka.
- Null dan string kosong.
- Urutan field.
- Encoding teks.

Jika normalisasi berbeda antar proses, data yang sama dapat menghasilkan hash berbeda.

## Hash bukan identitas

Hash mendeteksi perubahan isi, sedangkan UUID atau business key mengidentifikasi record. Jangan menggunakan hash sebagai satu-satunya identitas jika field data dapat berubah.

## Collision

Hash memiliki kemungkinan collision. Pilih algoritma yang sesuai dan jangan menganggap hash sebagai bukti matematis bahwa dua record pasti sama.

## Latihan

Buat fungsi yang menghasilkan hash dari record produk setelah normalisasi. Uji bahwa perubahan field yang relevan mengubah hash dan perubahan format yang dinormalisasi tidak mengubah hash.
