# Proyek 6: Membaca dan memproses CSV

Program membaca CSV dengan header `kode,nama,stok`, lalu menampilkan baris dan total stok.

## Contoh file stok.csv

```csv
kode,nama,stok
TAS-01,Tas Ransel,25
TAS-02,Tas Selempang,10
```

## Menjalankan

```bash
cargo run -- stok.csv
```

## Konsep yang dipraktikkan

- Membaca file CSV.
- Deserialisasi record ke struct.
- Error propagation.
- Iterator dan sum.
- Test sederhana.

## Catatan

Contoh memuat seluruh record ke Vec. Untuk file sangat besar, pertimbangkan pemrosesan streaming per record agar penggunaan memori lebih terkendali.

## Latihan

Tambahkan validasi kode kosong, hitung jumlah produk dengan stok nol, dan ekspor hasil ringkasan ke CSV baru.
