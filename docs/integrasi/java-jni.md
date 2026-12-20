# Integrasi Rust dengan Java melalui JNI

JNI memungkinkan aplikasi Java memanggil fungsi native. Rust dapat digunakan untuk menyediakan implementasi native tersebut.

## Kapan menggunakan JNI?

- Library native perlu digunakan dari Java.
- Komponen CPU-bound perlu ditulis dalam Rust.
- Ada integrasi dengan library C atau sistem native.

## Tantangan JNI

- Perbedaan model memory management.
- Konversi tipe Java dan Rust.
- Exception lintas batas.
- Thread attachment.
- Lifecycle object.
- Packaging library native untuk setiap OS dan arsitektur.

## Ownership

Jangan menyimpan pointer ke object Java atau data Rust tanpa memahami masa hidup dan aturan JNI. Gunakan API JNI untuk mengelola reference dengan benar.

## Alternatif

Jika kebutuhan hanya komunikasi antar layanan, HTTP atau message queue sering lebih sederhana daripada JNI.

## Latihan

Buat fungsi native sederhana yang dipanggil dari Java. Dokumentasikan proses build library Rust dan cara memuatnya dari JVM.
