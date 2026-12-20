# Alokasi target produksi per hari

Alokasi target harian membagi kuantitas rencana ke dalam hari kerja pada rentang produksi.

## Input

- Total kuantitas.
- Tanggal mulai.
- Tanggal selesai.
- Kalender hari kerja.
- Kapasitas harian.
- Aturan pembulatan.

## Pembagian sederhana

Jika kapasitas dianggap merata, hitung jumlah hari kerja terlebih dahulu. Bagi total kuantitas berdasarkan hari kerja dan distribusikan sisa pembulatan secara konsisten.

## Batas kapasitas

Target harian tidak boleh melebihi kapasitas atau sisa kuantitas. Jika kapasitas total tidak cukup, sistem perlu menandai rencana tidak feasible, bukan diam-diam mengubah total.

## Validasi total

Jumlah target harian harus sama dengan total rencana jika seluruh kuantitas dapat dialokasikan. Jika tidak, laporkan sisa yang belum teralokasi.

## Tanggal selesai

Jangan menghasilkan target pada hari setelah tanggal selesai. Periksa batas tanggal setelah kalender kerja diterapkan.

## Latihan

Buat fungsi alokasi kuantitas 1.000 unit ke lima hari kerja dengan kapasitas berbeda. Pastikan total hasil tepat dan tidak ada hari yang melebihi kapasitas.
