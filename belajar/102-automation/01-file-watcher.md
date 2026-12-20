# Memantau perubahan file

File watcher memberi tahu aplikasi ketika file atau direktori berubah. Ini berguna untuk proses import otomatis dan sinkronisasi.

## Crate notify

Crate notify menyediakan API untuk memantau perubahan filesystem pada berbagai platform. Periksa dokumentasi versi yang digunakan dan batasan backend OS.

## Event filesystem

Event dapat berupa:
- Create.
- Modify.
- Remove.
- Rename.

Satu operasi simpan file dapat menghasilkan beberapa event. Jangan menganggap satu event selalu berarti satu perubahan bisnis.

## Debounce

Aplikasi dapat menunggu beberapa saat setelah event terakhir sebelum mulai memproses file. Ini membantu menghindari membaca file ketika aplikasi sumber masih menulis.

## Stabilitas file

Periksa ukuran dan modification time beberapa kali atau gunakan mekanisme atomic rename dari producer jika tersedia. Pastikan file sudah lengkap sebelum diproses.

## Latihan

Buat watcher untuk folder import. Ketika file CSV baru selesai ditulis, proses file tersebut sekali dan pindahkan ke folder arsip setelah sukses.
