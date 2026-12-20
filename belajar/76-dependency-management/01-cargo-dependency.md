# Manajemen dependency dan Cargo.lock

Dependency adalah crate eksternal yang digunakan proyek. Pengelolaannya memengaruhi keamanan, reproducibility, ukuran binary, dan waktu build.

## Menambahkan dependency

Tambahkan crate pada bagian dependencies Cargo.toml. Cargo akan menyelesaikan versi yang memenuhi version requirement.

## Cargo.lock

Cargo.lock mencatat versi dependency yang terpilih beserta dependency transitifnya. Untuk aplikasi binary, file ini umumnya disimpan ke version control agar build dapat direproduksi.

## Memeriksa dependency

    cargo tree
    cargo tree -d
    cargo update --dry-run

Perintah dan opsi Cargo dapat berkembang; gunakan cargo help jika opsi berbeda pada versi toolchain.

## Memperbarui dependency

Lakukan pembaruan secara terencana:
1. Periksa changelog crate.
2. Review perubahan Cargo.lock.
3. Jalankan test.
4. Jalankan Clippy.
5. Uji fungsi yang bergantung pada crate tersebut.

## Dependency langsung dan transitif

Dependency langsung ditulis oleh proyek. Dependency transitif ditarik oleh dependency lain. Keduanya tetap dapat memengaruhi keamanan dan build.

## Latihan

Tambahkan satu dependency kecil pada proyek latihan. Periksa dependency tree sebelum dan sesudah penambahan, lalu jelaskan perubahan yang terjadi.
