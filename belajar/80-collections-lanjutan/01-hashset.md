# HashSet dan operasi himpunan

HashSet menyimpan nilai unik. Koleksi ini berguna ketika aplikasi perlu memeriksa keberadaan nilai tanpa menyimpan duplikat.

## Membuat HashSet

    use std::collections::HashSet;

    fn main() {
        let mut kode = HashSet::new();
        kode.insert("TAS-01");
        kode.insert("TAS-02");
        kode.insert("TAS-01");

        println!("Jumlah kode unik: {}", kode.len());
    }

Memasukkan nilai yang sudah ada tidak menambah jumlah elemen.

## Memeriksa keberadaan

    if kode.contains("TAS-01") {
        println!("Kode tersedia");
    }

## Operasi himpunan

HashSet menyediakan operasi:
- union: gabungan.
- intersection: irisan.
- difference: selisih.
- symmetric_difference: elemen yang hanya ada pada salah satu set.

## Kapan menggunakan HashSet?

Gunakan ketika keunikan dan pemeriksaan membership menjadi kebutuhan utama. Jika urutan elemen penting, pertimbangkan struktur data lain.

## Latihan

Buat dua HashSet berisi kode produk dari dua gudang. Tampilkan kode yang ada di kedua gudang dan kode yang hanya ada di satu gudang.
