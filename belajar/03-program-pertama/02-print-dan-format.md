# Menampilkan dan memformat output

Rust menyediakan macro `print!` dan `println!` untuk menampilkan teks ke standard output.

## print! dan println!

```rust
fn main() {
    print!("Halo ");
    print!("Rust");
    println!();
    println!("Belajar baris baru.");
}
```

`print!` tidak menambahkan baris baru. `println!` menambahkan baris baru setelah output.

## Placeholder {}

Nilai dapat dimasukkan ke dalam string format:

```rust
fn main() {
    let nama = "Budi";
    let umur = 30;

    println!("Nama: {}", nama);
    println!("Umur: {}", umur);
    println!("{} berusia {} tahun.", nama, umur);
}
```

Placeholder kosong `{}` menggunakan format Display untuk nilai yang mendukungnya.

## Positional argument

```rust
fn main() {
    println!("{1} sedang belajar {0}.", "Rust", "Budi");
}
```

Indeks dimulai dari nol. Contoh di atas menampilkan argumen kedua lebih dahulu.

## Named argument

```rust
fn main() {
    println!("{nama} belajar {bahasa}.", nama = "Budi", bahasa = "Rust");
}
```

## Debug format

Gunakan `{:?}` untuk tipe yang mendukung Debug:

```rust
fn main() {
    let angka = [10, 20, 30];
    println!("Isi array: {:?}", angka);
}
```

Untuk output debug yang lebih mudah dibaca pada struktur bertingkat, gunakan `{:#?}`.

## Latihan

Buat output profil sederhana yang memuat nama, kota, dan bahasa pemrograman yang sedang dipelajari. Gunakan placeholder dan named argument.
