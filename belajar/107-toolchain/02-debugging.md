# Debugging Rust dengan debugger dan Rust Analyzer

Debugging membantu memahami alur program ketika output tidak sesuai harapan.

## Rust Analyzer

Rust Analyzer menyediakan:
- Autocomplete.
- Go to definition.
- Type hints.
- Inline diagnostics.
- Refactoring.
- Integrasi cargo check.

Pastikan editor menggunakan toolchain dan workspace yang benar.

## Debug build

Build debug mempertahankan informasi yang berguna untuk debugging. Gunakan cargo run atau cargo test saat mengembangkan.

## Breakpoint

Debugger seperti LLDB atau GDB dapat digunakan untuk:
- Menghentikan program pada baris tertentu.
- Memeriksa variabel.
- Melihat call stack.
- Melangkah ke fungsi.
- Melanjutkan eksekusi.

Dukungan debugger tergantung platform dan konfigurasi editor.

## Logging vs debugger

Logging membantu observasi proses yang berjalan di lingkungan lain. Debugger cocok untuk investigasi interaktif pada lingkungan yang dapat dikendalikan.

## Latihan

Buat program yang memiliki bug logika. Gunakan breakpoint untuk memeriksa nilai variabel dan jelaskan akar masalahnya.
