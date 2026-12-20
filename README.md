# Belajar Rust

**Panduan belajar bahasa pemrograman Rust dari nol dalam Bahasa Indonesia.**

Repository ini disusun untuk membantu pemula memahami Rust secara bertahap melalui penjelasan sederhana, contoh kode yang dapat dijalankan, latihan, pembahasan kesalahan umum, dan proyek praktik.

> Tujuan utama: bukan menghafal sintaks, tetapi memahami cara berpikir Rust—terutama ownership, borrowing, keamanan memori, dan penanganan error.

## Siapa yang cocok belajar di sini?

- Pemula yang belum pernah menggunakan Rust.
- Programmer PHP, Python, JavaScript, Java, C#, atau C/C++ yang ingin mempelajari Rust.
- Developer yang ingin membangun CLI, layanan backend, atau aplikasi yang membutuhkan efisiensi dan keamanan memori.

Tidak perlu menguasai bahasa pemrograman lain. Dasar komputer dan kemauan mencoba kode sudah cukup.

## Cara menggunakan repository

1. Baca materi sesuai urutan pada [ROADMAP.md](ROADMAP.md).
2. Jalankan contoh kode, jangan hanya membaca.
3. Kerjakan latihan sebelum melihat pembahasan.
4. Jalankan pemeriksaan dengan `cargo fmt`, `cargo clippy`, dan `cargo test`.
5. Catat error compiler dan pahami pesan bantuannya.

## Persiapan

Pasang Rust menggunakan Rustup dari situs resmi: <https://rustup.rs/>.

Periksa instalasi:

```bash
rustc --version
cargo --version
rustup --version
```

Buat dan jalankan proyek pertama:

```bash
cargo new halo-rust
cd halo-rust
cargo run
```

## Struktur awal

```text
belajar-rust/
├── docs/                 # Panduan, tips, dan migrasi
├── latihan/              # Soal latihan dan pembahasan
├── projects/             # Proyek praktik bertahap
├── src/                  # Program contoh utama
├── tests/                # Pengujian integrasi
├── .github/workflows/    # Pemeriksaan otomatis
├── Cargo.toml
├── CONTRIBUTING.md
└── ROADMAP.md
```

Struktur akan berkembang seiring bertambahnya materi. Setiap contoh harus memiliki tujuan yang jelas dan cara menjalankannya.

## Prinsip materi

- Bahasa penjelasan utama adalah Bahasa Indonesia.
- Istilah teknis Rust tetap ditulis dalam istilah aslinya, lalu dijelaskan.
- Contoh dibuat kecil, fokus, dan bisa dijalankan.
- Materi menjelaskan alasan di balik kode, bukan hanya hasil akhirnya.
- Contoh yang relevan disertai latihan dan kasus kesalahan umum.
- Perintah dan fitur mengikuti Rust stable, kecuali dinyatakan lain.

## Roadmap

Lihat [ROADMAP.md](ROADMAP.md) untuk urutan pembelajaran dari instalasi sampai proyek nyata dan migrasi aplikasi.

## Berkontribusi

Baca [CONTRIBUTING.md](CONTRIBUTING.md) sebelum mengirim perubahan. Kontribusi berupa koreksi, contoh tambahan, latihan, terjemahan istilah, maupun perbaikan kode sangat dihargai.

## Referensi resmi

- [The Rust Programming Language (The Book)](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust Standard Library](https://doc.rust-lang.org/std/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)

## Lisensi

Repository ini menggunakan lisensi MIT. Lihat berkas [LICENSE](LICENSE).
