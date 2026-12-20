# Instalasi Rust, Rustup, dan Cargo

## Tujuan

Setelah menyelesaikan materi ini, kamu dapat memasang toolchain Rust, memilih toolchain stable, dan memastikan compiler serta Cargo siap digunakan.

## Apa yang perlu dipasang?

- **Rustup**: alat resmi untuk memasang dan mengelola toolchain Rust.
- **rustc**: compiler yang menerjemahkan kode Rust menjadi program.
- **Cargo**: alat untuk membuat proyek, mengelola dependency, membangun, menjalankan, dan menguji proyek.

Rustup biasanya memasang rustc dan Cargo sekaligus. Kamu tidak perlu mengunduh compiler secara terpisah.

## Windows

1. Buka <https://rustup.rs/>.
2. Unduh dan jalankan installer untuk Windows.
3. Ikuti instruksi installer. Jika diminta memasang Visual Studio C++ Build Tools, ikuti petunjuk resmi sesuai kebutuhan target Windows.
4. Tutup lalu buka kembali terminal agar PATH diperbarui.

## Linux dan macOS

Buka <https://rustup.rs/> dan ikuti instruksi untuk sistem operasi yang digunakan. Installer resmi akan menampilkan perintah yang sesuai.

Jangan menyalin perintah instalasi dari sumber yang tidak dikenal. Gunakan dokumentasi resmi Rust.

## Verifikasi instalasi

Jalankan perintah berikut di terminal:

```bash
rustc --version
cargo --version
rustup --version
```

Ketiganya harus menampilkan nomor versi. Nomor versi dapat berbeda antar komputer.

Periksa toolchain aktif:

```bash
rustup show
rustup toolchain list
```

## Memilih toolchain stable

Untuk pemula, gunakan kanal stable:

```bash
rustup toolchain install stable
rustup default stable
rustup update stable
```

Toolchain stable direkomendasikan untuk mengikuti materi repository ini. Versi nightly tidak diperlukan untuk latihan dasar.

## Editor

Kamu dapat menggunakan editor teks apa pun. Visual Studio Code dengan ekstensi Rust Analyzer merupakan pilihan yang nyaman, tetapi bukan syarat untuk menjalankan Rust.

Pastikan ekstensi Rust Analyzer menggunakan toolchain yang sama dengan terminal.

## Masalah umum

### Perintah rustc atau cargo tidak ditemukan

Terminal mungkin belum memuat PATH terbaru. Tutup terminal, buka kembali, lalu jalankan perintah verifikasi. Jika masih gagal, periksa petunjuk instalasi Rustup untuk sistem operasi tersebut.

### Kompilasi di Windows meminta linker atau toolchain C++

Pasang komponen build tools yang diminta oleh target Windows sesuai dokumentasi resmi. Kebutuhan toolchain dapat berbeda berdasarkan target dan lingkungan.

### Versi Rust berbeda dengan tutorial

Periksa dengan `rustc --version`. Materi ini menggunakan Rust stable. Perbarui toolchain dengan `rustup update stable` jika diperlukan.

## Latihan

1. Pasang Rust menggunakan Rustup.
2. Tampilkan versi rustc, Cargo, dan Rustup.
3. Tampilkan toolchain yang aktif.
4. Pastikan kanal stable menjadi toolchain default.

## Kriteria berhasil

Kamu dapat menjalankan `rustc --version`, `cargo --version`, dan `rustup show` tanpa error.

## Referensi resmi

- <https://rustup.rs/>
- <https://doc.rust-lang.org/book/ch01-01-installation.html>
- <https://doc.rust-lang.org/cargo/getting-started/installation.html>
