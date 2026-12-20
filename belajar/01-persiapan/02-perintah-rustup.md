# Perintah dasar Rustup

Rustup mengelola toolchain Rust. Berikut perintah yang paling sering digunakan.

| Perintah | Kegunaan |
|---|---|
| `rustup show` | Menampilkan konfigurasi dan toolchain aktif |
| `rustup toolchain list` | Melihat toolchain yang terpasang |
| `rustup default stable` | Menjadikan stable sebagai default |
| `rustup update` | Memperbarui toolchain |
| `rustup component list --installed` | Melihat komponen yang terpasang |
| `rustup target list --installed` | Melihat target kompilasi terpasang |

## Komponen rustfmt dan Clippy

Pasang komponen yang berguna untuk menjaga kualitas kode:

```bash
rustup component add rustfmt
rustup component add clippy
```

Periksa komponen:

```bash
rustup component list --installed
```

- **rustfmt** merapikan format kode secara konsisten.
- **Clippy** memberi saran untuk menemukan pola kode yang berpotensi bermasalah atau kurang idiomatis.

## Latihan

Jalankan perintah untuk menampilkan toolchain, memasang rustfmt dan Clippy, lalu pastikan kedua komponen tercantum sebagai installed.
