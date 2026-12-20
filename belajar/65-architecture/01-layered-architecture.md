# Arsitektur berlapis pada aplikasi Rust

Arsitektur berlapis memisahkan tanggung jawab agar aplikasi lebih mudah diuji dan dipelihara.

## Lapisan umum

- Presentation: HTTP handler atau CLI.
- Application: use case dan orkestrasi proses.
- Domain: aturan dan model bisnis.
- Infrastructure: database, file, jaringan, dan integrasi eksternal.

## Alur request

Contoh alur pembuatan produk:

1. Handler menerima request.
2. Input diubah menjadi command aplikasi.
3. Service memvalidasi aturan bisnis.
4. Repository menyimpan data.
5. Handler membentuk response.

## Hindari abstraksi berlebihan

Untuk aplikasi kecil, beberapa lapisan dapat digabung. Tambahkan interface atau trait ketika ada kebutuhan testability, variasi implementasi, atau batas modul yang jelas.

## Ownership antar lapisan

Tentukan apakah data dipinjam atau dipindahkan antar fungsi. Hindari clone berulang hanya karena desain parameter belum jelas.

## Error antar lapisan

Domain error sebaiknya tidak bergantung pada status HTTP. Handler dapat memetakan domain error menjadi status response.

## Latihan

Pisahkan aplikasi inventaris CLI menjadi module domain, service, dan storage. Pastikan aturan stok tidak berada di handler.
