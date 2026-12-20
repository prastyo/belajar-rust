# Audit unsafe dan keamanan memori

Unsafe Rust perlu diperlakukan sebagai area dengan tanggung jawab tambahan. Setiap penggunaan unsafe harus memiliki alasan dan invariant yang jelas.

## Inventarisasi

Cari seluruh blok unsafe dan deklarasi unsafe pada crate. Catat:
- Lokasi.
- Alasan penggunaan.
- Data atau pointer yang disentuh.
- Invariant yang harus dipenuhi.
- Pemilik review.

## Pertanyaan audit

- Apakah pointer null diperiksa?
- Apakah alignment benar?
- Apakah pointer masih menunjuk ke alokasi yang hidup?
- Apakah akses mutable tidak alias dengan reference lain?
- Apakah ukuran buffer benar?
- Apakah ABI FFI sesuai?
- Apakah resource dibebaskan tepat satu kali?

## Safe wrapper

Jika memungkinkan, bungkus operasi unsafe dalam fungsi aman yang menjaga invariant secara internal. Dokumentasikan syarat keselamatan pada API unsafe.

## Tool pendukung

Miri dapat membantu mendeteksi sejumlah perilaku tidak terdefinisi pada kode yang dapat dieksekusi dalam interpreter Miri. Tool ini tidak membuktikan seluruh kode aman, tetapi berguna sebagai pemeriksaan tambahan.

## Latihan

Buat contoh penggunaan raw pointer yang sangat kecil. Tulis invariant keselamatan, jalankan pemeriksaan yang tersedia, dan jelaskan keterbatasan hasilnya.
