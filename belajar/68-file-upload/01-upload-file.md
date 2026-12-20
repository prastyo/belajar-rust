# Upload file dan validasi keamanan

Upload file membawa risiko keamanan dan penggunaan resource. Jangan mempercayai nama file, ekstensi, atau Content-Type dari client.

## Validasi dasar

- Batasi ukuran file.
- Batasi jenis file yang diterima.
- Periksa signature atau magic bytes jika relevan.
- Buat nama file internal yang aman.
- Simpan di lokasi yang tidak dapat dieksekusi sebagai script.
- Batasi jumlah upload per pengguna.
- Catat hasil upload tanpa menyimpan isi file sensitif ke log.

## Path traversal

Jangan menggunakan nama file dari client sebagai path penyimpanan secara langsung. Buat identifier internal dan simpan nama asli hanya sebagai metadata yang telah divalidasi.

## Streaming

Untuk file besar, gunakan streaming agar seluruh file tidak harus dimuat ke memori sekaligus.

## Penyimpanan

Tentukan apakah file disimpan di filesystem, object storage, atau database. Pertimbangkan backup, akses, enkripsi, retensi, dan penghapusan.

## Latihan

Rancang endpoint upload dokumen dengan batas ukuran, allowlist tipe file, nama file internal, dan aturan akses unduh.
