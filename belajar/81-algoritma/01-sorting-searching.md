# Sorting dan searching pada koleksi

Pengurutan dan pencarian adalah operasi dasar yang sering digunakan untuk mengolah data.

## Mengurutkan Vector

    fn main() {
        let mut angka = vec![5, 1, 4, 2, 3];
        angka.sort();

        println!("{:?}", angka);
    }

Untuk urutan terbalik:

    angka.sort_by(|a, b| b.cmp(a));

## Sorting struct

Gunakan sort_by_key jika ada field yang menjadi kunci pengurutan:

    #[derive(Debug)]
    struct Produk {
        kode: String,
        stok: u32,
    }

    fn main() {
        let mut produk = vec![
            Produk { kode: String::from("B"), stok: 10 },
            Produk { kode: String::from("A"), stok: 20 },
        ];

        produk.sort_by_key(|item| item.kode.clone());
        println!("{:?}", produk.len());
    }

Untuk menghindari clone yang tidak perlu pada data kompleks, pilih comparator yang sesuai.

## Binary search

Binary search membutuhkan data yang sudah terurut:

    let angka = [1, 3, 5, 7, 9];
    match angka.binary_search(&5) {
        Ok(index) => println!("Ditemukan pada {}", index),
        Err(posisi) => println!("Tidak ditemukan, posisi sisip {}", posisi),
    }

## Kompleksitas

Sorting umum biasanya membutuhkan O(n log n). Binary search pada data terurut membutuhkan O(log n), sedangkan pencarian linear O(n).

## Latihan

Urutkan daftar produk berdasarkan stok dan cari produk dengan kode tertentu. Bandingkan pencarian linear dan pencarian biner setelah data diurutkan.
