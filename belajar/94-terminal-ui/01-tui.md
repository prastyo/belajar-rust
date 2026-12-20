# Terminal UI dengan Rust

Terminal User Interface (TUI) memungkinkan aplikasi CLI menampilkan tampilan interaktif di terminal, seperti tabel, menu, grafik teks, dan status proses.

## Kapan menggunakan TUI?

- Monitoring proses.
- Dashboard lokal.
- Pengelola pekerjaan.
- Browser log.
- Tool administrasi.

## Ratatui

Ratatui adalah library TUI populer pada ekosistem Rust. Periksa dokumentasi versi yang digunakan untuk setup backend terminal dan event handling.

## Konsep dasar

- Terminal initialization.
- Layout.
- Widget.
- Event input.
- State aplikasi.
- Redraw.
- Restore terminal ketika aplikasi berhenti.

## Penanganan error

Pastikan terminal dikembalikan ke mode normal meskipun aplikasi mengalami error. Gunakan pola cleanup yang aman.

## Latihan

Buat dashboard terminal sederhana yang menampilkan daftar produk, stok, dan status. Tambahkan navigasi keyboard.
