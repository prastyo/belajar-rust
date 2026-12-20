# VecDeque dan antrean data

VecDeque adalah double-ended queue yang memungkinkan penambahan dan penghapusan elemen dari depan maupun belakang secara efisien.

## Membuat VecDeque

    use std::collections::VecDeque;

    fn main() {
        let mut antrean = VecDeque::new();

        antrean.push_back("Pesanan A");
        antrean.push_back("Pesanan B");
        antrean.push_front("Prioritas");

        println!("{:?}", antrean);
    }

## Mengambil elemen

- pop_front mengambil elemen dari depan.
- pop_back mengambil elemen dari belakang.
- front melihat elemen pertama.
- back melihat elemen terakhir.

Method pop mengembalikan Option karena antrean mungkin kosong.

## Kapan menggunakan VecDeque?

Contoh penggunaan:
- Antrean pekerjaan.
- Buffer data.
- Sliding window.
- Pemrosesan dari dua ujung.

## Latihan

Buat antrean pekerjaan. Tambahkan pekerjaan normal di belakang dan pekerjaan prioritas di depan. Proses pekerjaan satu per satu sampai antrean kosong.
