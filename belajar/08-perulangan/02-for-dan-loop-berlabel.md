# Perulangan for dan loop berlabel

## for untuk iterasi

`for` cocok digunakan untuk mengunjungi setiap elemen pada iterator.

```rust
fn main() {
    let angka = [10, 20, 30, 40];

    for nilai in angka {
        println!("{}", nilai);
    }
}
```

## Rentang angka

```rust
fn main() {
    for angka in 1..5 {
        println!("{}", angka);
    }
}
```

Rentang `1..5` menghasilkan 1, 2, 3, dan 4. Batas akhir tidak disertakan.

Gunakan `1..=5` jika angka 5 juga ingin disertakan.

## Iterasi dengan indeks

```rust
fn main() {
    let nama = ["Ani", "Budi", "Citra"];

    for (indeks, orang) in nama.iter().enumerate() {
        println!("{}: {}", indeks, orang);
    }
}
```

`enumerate` menambahkan indeks pada setiap item iterator.

## Loop berlabel

Jika terdapat perulangan bersarang, label dapat menentukan loop mana yang dihentikan.

```rust
fn main() {
    'luar: for baris in 0..3 {
        for kolom in 0..3 {
            if baris == 1 && kolom == 1 {
                break 'luar;
            }

            println!("baris {}, kolom {}", baris, kolom);
        }
    }
}
```

Label ditulis dengan apostrof, misalnya `'luar`.

## Latihan

1. Cetak angka 1 sampai 20 dengan `for`.
2. Cetak hanya angka genap.
3. Iterasi array nama dengan indeks.
4. Buat dua loop bersarang dan hentikan loop luar menggunakan label.
