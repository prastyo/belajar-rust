# Perbedaan cargo check, build, dan run

Ketiga perintah ini memiliki tujuan yang saling berkaitan, tetapi tidak sama.

## cargo check

```bash
cargo check
```

Memeriksa apakah kode dapat dikompilasi tanpa melakukan proses linking untuk menghasilkan executable akhir. Karena pekerjaannya lebih sedikit, perintah ini biasanya lebih cepat saat pengembangan.

## cargo build

```bash
cargo build
```

Mengompilasi proyek dan menghasilkan executable pada direktori target.

## cargo run

```bash
cargo run
```

Membangun proyek jika diperlukan, kemudian menjalankan program.

## Urutan latihan

Ubah isi `src/main.rs`, lalu jalankan ketiga perintah secara berurutan. Perhatikan pesan yang ditampilkan dan file hasil build.

## Kapan digunakan?

- Gunakan `cargo check` saat sering mengubah kode dan ingin mendapat umpan balik cepat.
- Gunakan `cargo build` untuk memastikan executable berhasil dibuat.
- Gunakan `cargo run` saat ingin menjalankan program.
