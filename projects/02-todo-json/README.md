# Proyek 2: Todo CLI dengan JSON

Aplikasi todo sederhana yang menyimpan daftar tugas ke file JSON.

## Menjalankan

Dari folder proyek:

```bash
cargo run -- add Belajar ownership Rust
cargo run -- list
cargo run -- done 1
cargo run -- list
```

File `todo.json` dibuat pada working directory saat aplikasi dijalankan.

## Menguji

```bash
cargo test
```

## Konsep yang dipraktikkan

- Struct dan field.
- Vec dan iterasi.
- Serde Serialize/Deserialize.
- Membaca dan menulis file.
- Result dan error propagation.
- Parsing argumen command line.

## Catatan pengembangan

Untuk penggunaan serius, tambahkan penulisan file secara atomik, validasi ID, penguncian file jika dipakai beberapa proses, dan test untuk penyimpanan.
