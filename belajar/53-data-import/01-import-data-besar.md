# Import data besar dan validasi bertahap

Import data besar perlu dirancang agar penggunaan memori, waktu proses, dan penanganan error tetap terkendali.

## Hindari memuat semua data tanpa batas

Memuat seluruh file ke Vec mudah untuk contoh kecil. Untuk file besar, proses record secara bertahap dan simpan hasil ke tujuan secara batch.

## Tahapan import

1. Baca sumber data.
2. Validasi struktur record.
3. Normalisasi nilai.
4. Validasi aturan bisnis.
5. Tulis ke staging atau tujuan.
6. Rekonsiliasi jumlah data.
7. Catat hasil proses.

## Batch size

Batch terlalu kecil dapat menambah overhead transaksi. Batch terlalu besar dapat meningkatkan penggunaan memori dan durasi lock. Ukur dengan data representatif.

## Data invalid

Pisahkan record valid dan invalid. Simpan nomor baris, field bermasalah, dan alasan penolakan. Hindari mencatat data sensitif secara penuh.

## Idempotency dan resume

Import dapat gagal di tengah proses. Tentukan apakah proses dapat diulang dari awal atau dilanjutkan dari checkpoint. Gunakan key unik dan strategi upsert agar data tidak terduplikasi.

## Rekonsiliasi

Catat:
- Total baris dibaca.
- Total baris valid.
- Total baris ditolak.
- Total baris berhasil disimpan.
- Total baris yang dilewati karena duplikat.

Jumlah tersebut harus dapat dijelaskan dan direkonsiliasi.

## Latihan

Buat import CSV dengan batch 500 record. Simpan record invalid ke file terpisah dan tampilkan ringkasan hasil import.
