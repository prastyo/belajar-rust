# Build script build.rs

Build script adalah program yang dijalankan Cargo sebelum crate dikompilasi. File ini biasanya digunakan untuk konfigurasi build atau integrasi native library.

## Kegunaan

- Mendeteksi library sistem.
- Menghasilkan source code.
- Mengatur linker.
- Membaca environment build.
- Menjalankan proses konfigurasi.

## Lokasi

Build script berada pada root package dengan nama build.rs. Cargo menjalankannya sesuai aturan build script.

## Reproducibility

Build script harus deterministik sejauh mungkin. Hindari bergantung pada file lokal yang tidak terdokumentasi atau jaringan tanpa alasan.

## Output

Build script dapat memberi instruksi kepada Cargo melalui output stdout dengan format yang ditentukan Cargo. Periksa dokumentasi versi Cargo yang digunakan.

## Latihan

Buat build script yang menghasilkan file source sederhana berdasarkan environment variable yang disediakan saat build. Dokumentasikan cara menjalankan dan menguji hasilnya.
