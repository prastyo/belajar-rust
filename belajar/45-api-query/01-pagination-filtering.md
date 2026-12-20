# Pagination, filtering, dan sorting pada API

Endpoint daftar data perlu membatasi jumlah record yang dikirim agar penggunaan memori, jaringan, dan waktu respons tetap terkendali.

## Offset pagination

Contoh parameter:
- `page=1`
- `per_page=25`

Server menghitung offset berdasarkan halaman dan ukuran halaman. Validasi nilai minimum dan maksimum per_page agar client tidak meminta data tanpa batas.

## Cursor pagination

Cursor pagination menggunakan penanda posisi terakhir, misalnya ID atau kombinasi kolom yang terurut. Pendekatan ini sering lebih stabil untuk data yang terus bertambah dibanding offset yang besar.

Cursor harus memiliki urutan yang deterministik. Gunakan kolom tambahan sebagai tie-breaker jika nilai sort tidak unik.

## Filtering

Gunakan parameter yang diizinkan secara eksplisit, misalnya:
- `status=aktif`
- `buyer=JN`
- `tanggal_mulai=2026-01-01`

Jangan menerima nama kolom SQL mentah dari pengguna. Petakan parameter ke kolom yang sudah diizinkan.

## Sorting

Validasi field dan arah sorting menggunakan allowlist. Nilai sort tidak selalu dapat diperlakukan sebagai parameter SQL biasa, sehingga nama kolom harus dipilih dari daftar yang aman.

## Response metadata

Response daftar dapat menyertakan:
- data.
- page atau cursor.
- ukuran halaman.
- total jika memang diperlukan.
- indikator halaman berikutnya.

Menghitung total seluruh data dapat mahal pada tabel besar. Sertakan hanya jika dibutuhkan.

## Latihan

Rancang endpoint daftar produk dengan pagination, filter status, dan sorting nama. Tentukan batas maksimum per_page dan bentuk response.
