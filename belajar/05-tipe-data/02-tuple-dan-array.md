# Tuple dan array

Tuple dan array dapat menyimpan beberapa nilai, tetapi memiliki karakteristik berbeda.

## Tuple

Tuple mengelompokkan sejumlah nilai yang dapat memiliki tipe berbeda. Panjang tuple bersifat tetap.

```rust
fn main() {
    let produk: (&str, u32, bool) = ("Tas", 25, true);

    println!("Nama: {}", produk.0);
    println!("Stok: {}", produk.1);
    println!("Aktif: {}", produk.2);
}
```

Nilai tuple dapat diambil dengan destructuring:

```rust
fn main() {
    let koordinat = (10, 20);
    let (x, y) = koordinat;

    println!("x = {}, y = {}", x, y);
}
```

Tuple tanpa elemen disebut unit tuple dan ditulis `()`. Tipe ini sering muncul pada fungsi yang tidak mengembalikan nilai bermakna.

## Array

Array menyimpan elemen dengan tipe yang sama dan panjang tetap.

```rust
fn main() {
    let angka: [i32; 4] = [10, 20, 30, 40];

    println!("Elemen pertama: {}", angka[0]);
    println!("Panjang array: {}", angka.len());
}
```

Anotasi `[i32; 4]` berarti array berisi empat elemen bertipe i32.

Array dapat diinisialisasi dengan nilai yang sama:

```rust
fn main() {
    let nilai_awal = [0; 5];
    println!("{:?}", nilai_awal);
}
```

Hasilnya adalah lima elemen bernilai nol.

## Mengakses elemen

Index array dimulai dari nol. Akses indeks yang berada di luar batas menggunakan indexing biasa akan menyebabkan panic saat runtime.

Untuk akses yang lebih aman, gunakan method `get`:

```rust
fn main() {
    let angka = [10, 20, 30];

    match angka.get(5) {
        Some(nilai) => println!("Nilai: {}", nilai),
        None => println!("Indeks tidak tersedia"),
    }
}
```

Method `get` menghasilkan `Option`, yang akan dipelajari lebih lanjut pada materi error handling.

## Kapan memakai tuple atau array?

- Gunakan tuple untuk mengelompokkan beberapa nilai yang memiliki makna berbeda.
- Gunakan array untuk kumpulan nilai sejenis dengan jumlah elemen tetap.
- Gunakan Vec ketika jumlah elemen perlu bertambah atau berkurang.

## Latihan

1. Buat tuple yang menyimpan nama barang, harga, dan status tersedia.
2. Ambil nilai tuple menggunakan destructuring.
3. Buat array berisi lima angka.
4. Cetak panjang array dan akses satu elemen menggunakan `get`.
