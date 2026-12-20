# Tanggal, waktu, dan timezone

Tanggal dan waktu sering terlihat sederhana, tetapi penanganannya dapat menimbulkan bug ketika aplikasi berjalan lintas zona waktu.

## Tipe waktu di Rust

Standard library menyediakan Duration untuk merepresentasikan durasi dan Instant untuk pengukuran waktu monotonik. Untuk tanggal kalender dan timezone, aplikasi umumnya menggunakan crate eksternal.

## Menggunakan Chrono

Tambahkan dependency berikut pada Cargo.toml:

    [dependencies]
    chrono = { version = "0.4", features = ["serde"] }

Contoh:

    use chrono::{DateTime, Local, Utc};

    fn main() {
        let sekarang_utc: DateTime<Utc> = Utc::now();
        let sekarang_lokal: DateTime<Local> = Local::now();

        println!("UTC: {}", sekarang_utc);
        println!("Lokal: {}", sekarang_lokal);
    }

## Simpan waktu secara konsisten

Untuk sistem backend, menyimpan timestamp dalam UTC biasanya memudahkan integrasi antar layanan. Konversikan ke timezone pengguna hanya pada lapisan tampilan atau laporan.

## Parsing tanggal

    use chrono::NaiveDate;

    fn main() {
        let tanggal = NaiveDate::parse_from_str("2026-12-20", "%Y-%m-%d")
            .expect("format tanggal tidak valid");

        println!("{}", tanggal);
    }

Untuk input eksternal, tangani error parsing sebagai Result, jangan mengandalkan expect.

## Durasi vs tanggal kalender

Gunakan Instant untuk mengukur durasi proses. Jangan memakai timestamp kalender untuk benchmarking karena jam sistem dapat berubah.

## Latihan

Parse tanggal dari input pengguna, validasi formatnya, lalu tampilkan dalam format lain. Tambahkan test untuk tanggal valid dan tidak valid.
