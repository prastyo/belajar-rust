# Menjalankan aplikasi Rust dengan Docker

Docker membantu mengemas binary dan lingkungan runtime agar aplikasi lebih konsisten saat dipindahkan.

## Contoh Dockerfile multi-stage

Contoh berikut mengasumsikan aplikasi binary bernama `belajar-rust` dan Cargo.lock tersedia:

```dockerfile
FROM rust:1 AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app

COPY --from=builder /app/target/release/belajar-rust /usr/local/bin/belajar-rust

CMD ["belajar-rust"]
```

Untuk proyek yang memiliki build script, file tambahan, atau asset runtime, sesuaikan langkah COPY. Untuk build yang reproducible, pin versi image builder dan runtime yang telah diuji.

## .dockerignore

Tambahkan file `.dockerignore`:

```text
target
.git
.github
.env
```

Jangan memasukkan file secret ke build context.

## Build dan run

```bash
docker build -t belajar-rust .
docker run --rm belajar-rust
```

## Binary dan dynamic library

Binary Rust dapat bergantung pada library sistem, tergantung target dan konfigurasi build. Pastikan image runtime menyediakan library yang diperlukan. Uji image akhir, bukan hanya tahap builder.

## Latihan

Containerize aplikasi CLI sederhana. Pastikan image dapat dijalankan tanpa memasukkan file konfigurasi rahasia ke dalam image.
