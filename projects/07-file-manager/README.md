# Proyek 7: File manager sederhana

Aplikasi CLI untuk melihat isi folder dan menyalin file.

## Perintah

```bash
cargo run -- list .
cargo run -- list ./data
cargo run -- copy sumber.txt salinan.txt
```

## Konsep

- std::fs dan std::path.
- Path dan metadata.
- Result dan io::Error.
- Parsing argumen CLI.

## Catatan keamanan

Contoh ini hanya alat lokal sederhana. Jika dikembangkan menjadi layanan yang menerima path dari pengguna lain, batasi direktori yang boleh diakses, validasi symlink, dan cegah path traversal.

## Latihan

Tambahkan perintah untuk membuat folder dan menghapus file dengan konfirmasi sebelum tindakan.
