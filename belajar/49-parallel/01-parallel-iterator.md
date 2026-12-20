# Pemrosesan data paralel

Pemrosesan paralel dapat membantu pekerjaan CPU-bound ketika data dapat dibagi menjadi bagian independen.

## Bedakan I/O-bound dan CPU-bound

- I/O-bound: waktu banyak dihabiskan menunggu jaringan, disk, atau layanan lain.
- CPU-bound: waktu banyak dihabiskan melakukan perhitungan.

Async sering cocok untuk I/O-bound. Pemrosesan CPU-bound dapat memanfaatkan thread atau library parallel iterator.

## Rayon

Rayon menyediakan parallel iterator dengan API yang mirip iterator standar.

Dependency:

    [dependencies]
    rayon = "1"

Contoh:

    use rayon::prelude::*;

    fn main() {
        let angka: Vec<u64> = (1..=1_000_000).collect();
        let total: u64 = angka.par_iter().map(|nilai| nilai * 2).sum();
        println!("{}", total);
    }

## Kapan paralel lebih cepat?

Tidak semua pekerjaan menjadi lebih cepat. Ada overhead pembagian kerja, sinkronisasi, dan penggabungan hasil. Untuk input kecil, iterator biasa dapat lebih efisien.

## Data race

Rust membatasi akses data antar thread melalui aturan ownership dan trait Send/Sync. Library parallel seperti Rayon memanfaatkan batasan tersebut.

## Latihan

Bandingkan penjumlahan data besar secara serial dan paralel menggunakan benchmark. Catat ukuran data saat pendekatan paralel mulai menguntungkan.
