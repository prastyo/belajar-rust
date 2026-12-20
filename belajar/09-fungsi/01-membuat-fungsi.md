# Membuat fungsi

Fungsi membagi program menjadi bagian-bagian kecil yang memiliki tanggung jawab jelas.

## Mendefinisikan fungsi

```rust
fn sapa() {
    println!("Selamat belajar Rust!");
}

fn main() {
    sapa();
}
```

Kata kunci `fn` digunakan untuk membuat fungsi. Fungsi dapat dipanggil dari fungsi lain.

## Parameter

Setiap parameter harus memiliki tipe:

```rust
fn sapa_nama(nama: &str) {
    println!("Halo, {}!", nama);
}

fn main() {
    sapa_nama("Budi");
}
```

Berbeda dari beberapa bahasa dinamis, Rust mengharuskan tipe parameter diketahui compiler.

## Beberapa parameter

```rust
fn hitung_luas(panjang: u32, lebar: u32) -> u32 {
    panjang * lebar
}

fn main() {
    let luas = hitung_luas(10, 5);
    println!("Luas: {}", luas);
}
```

Parameter dipisahkan dengan koma. Tipe return ditulis setelah tanda panah.

## Return value

Fungsi dapat mengembalikan nilai menggunakan expression terakhir tanpa titik koma:

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", tambah(10, 20));
}
```

Expression terakhir menjadi nilai kembalian.

Kamu juga dapat menggunakan `return` secara eksplisit, terutama untuk keluar lebih awal:

```rust
fn nilai_positif(angka: i32) -> i32 {
    if angka < 0 {
        return 0;
    }

    angka
}
```

## Unit return

Jika fungsi tidak mengembalikan nilai bermakna, tipe return-nya adalah unit `()`. Penulisan `()` biasanya dapat dihilangkan.

## Latihan

1. Buat fungsi untuk menyapa pengguna.
2. Buat fungsi yang menerima dua angka dan mengembalikan hasil perkalian.
3. Buat fungsi untuk menghitung luas persegi panjang.
4. Panggil seluruh fungsi dari `main`.
