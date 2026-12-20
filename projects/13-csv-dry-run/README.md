# Proyek 13: CSV validator dry-run

Program membaca CSV dengan kolom kode dan stok, lalu menghitung record valid dan ditolak tanpa menyimpan perubahan.

## Contoh CSV

    kode,nama,stok
    TAS-01,Tas,25
    TAS-02,Tas Selempang,10

## Menjalankan

    cargo run -- stok.csv

## Konsep

- CSV reader.
- Header mapping.
- HashSet untuk duplikasi.
- Parsing integer.
- Error handling.
- Dry-run.

## Latihan

Tambahkan laporan baris yang ditolak, validasi kolom nama, dan ekspor hasil valid ke file baru.
