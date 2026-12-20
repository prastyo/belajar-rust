# Latihan menengah: error handling

## Soal 1 — Parsing input

Buat fungsi parse_stok yang menerima teks dan mengembalikan Result<u32, Error>.

## Soal 2 — Validasi bisnis

Tolak nilai stok nol dan nilai di atas batas maksimum. Bedakan parse error dan validation error.

## Soal 3 — Custom error

Buat enum error dengan varian InputInvalid, StokKosong, dan ProdukTidakDitemukan.

## Soal 4 — Propagasi

Buat fungsi yang membaca file, parse JSON, dan memvalidasi data. Gunakan operator ? untuk meneruskan error.

## Soal 5 — Error context

Tambahkan informasi nama file dan operasi yang gagal tanpa membocorkan data sensitif.

## Soal 6 — Panic vs Result

Tentukan kondisi yang layak menghasilkan panic dan kondisi yang harus dikembalikan sebagai Result. Jelaskan alasan pada setiap keputusan.

## Kriteria penilaian

- Input eksternal tidak menggunakan unwrap tanpa alasan.
- Error dapat dibedakan dan ditangani.
- Pesan error aman untuk pengguna.
- Test mencakup jalur sukses dan gagal.
