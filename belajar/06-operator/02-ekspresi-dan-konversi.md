# Ekspresi dan konversi tipe

## Statement dan expression

Di Rust, expression menghasilkan nilai. Statement melakukan aksi dan umumnya tidak menghasilkan nilai.

```rust
fn main() {
    let angka = {
        let dasar = 10;
        dasar + 5
    };

    println!("Angka: {}", angka);
}
```

Blok di atas merupakan expression. Baris terakhir tidak memakai titik koma sehingga nilainya menjadi hasil blok.

Jika ditulis dengan titik koma, baris tersebut menjadi statement dan blok tidak mengembalikan nilai itu.

## if sebagai expression

```rust
fn main() {
    let stok = 7;

    let status = if stok > 0 {
        "Tersedia"
    } else {
        "Habis"
    };

    println!("{}", status);
}
```

Kedua cabang harus menghasilkan tipe yang kompatibel.

## Konversi tipe eksplisit

Rust tidak melakukan konversi numerik implisit secara bebas. Gunakan `as` untuk cast yang sesuai:

```rust
fn main() {
    let jumlah: u32 = 10;
    let jumlah_desimal: f64 = jumlah as f64;

    println!("{}", jumlah_desimal);
}
```

Cast dapat mengubah atau memotong nilai jika rentang tipe tujuan tidak cukup. Jangan menganggap setiap cast aman.

Untuk parsing teks, gunakan `parse`:

```rust
fn main() {
    let teks = "125";
    let angka: u32 = teks.parse().expect("teks harus berupa angka");

    println!("{}", angka);
}
```

Pada aplikasi nyata, hindari `expect` untuk input yang tidak tepercaya. Tangani hasil parsing yang berupa `Result`; pembahasannya ada pada bab error handling.

## Latihan

1. Buat blok expression yang menghasilkan luas persegi panjang.
2. Gunakan `if` untuk menghasilkan label status.
3. Konversikan integer menjadi floating point.
4. Parse string angka menjadi integer.
