# Migrasi PHP ke Rust: ownership dan references

Salah satu perubahan pola pikir terbesar bagi programmer PHP adalah memahami ownership dan borrowing.

## PHP mengelola object melalui runtime

PHP memiliki model reference dan copy-on-write pada beberapa jenis nilai. Programmer umumnya tidak perlu menentukan kapan alokasi memori dibebaskan.

Rust menerapkan aturan ownership pada waktu kompilasi. Setiap nilai memiliki owner dan aturan pemindahan serta peminjaman diperiksa compiler.

## Move pada String

```rust
fn main() {
    let nama_a = String::from("Rust");
    let nama_b = nama_a;

    println!("{}", nama_b);
    // nama_a tidak dapat digunakan lagi setelah move
}
```

Jika salinan independen dibutuhkan, gunakan clone:

```rust
fn main() {
    let nama_a = String::from("Rust");
    let nama_b = nama_a.clone();

    println!("{} {}", nama_a, nama_b);
}
```

Clone memiliki biaya dan sebaiknya digunakan ketika salinan data memang diperlukan.

## Borrowing untuk fungsi pembaca

```rust
fn cetak_nama(nama: &str) {
    println!("{}", nama);
}

fn main() {
    let nama = String::from("Budi");
    cetak_nama(&nama);
    println!("{}", nama);
}
```

Fungsi menerima referensi sehingga tidak mengambil ownership String.

## Mutasi melalui mutable reference

```rust
fn tambah_suffix(teks: &mut String) {
    teks.push_str(" - Rust");
}

fn main() {
    let mut nama = String::from("Belajar");
    tambah_suffix(&mut nama);
    println!("{}", nama);
}
```

Compiler membatasi kombinasi reference mutable dan immutable untuk mencegah akses yang saling bertabrakan.

## Tips saat migrasi

1. Mulai dengan fungsi kecil yang menerima reference.
2. Tentukan siapa yang memiliki data.
3. Gunakan borrowing untuk membaca tanpa mengambil ownership.
4. Gunakan mutable borrowing untuk perubahan yang terkontrol.
5. Jangan menambahkan clone hanya untuk menghilangkan error compiler.

## Latihan migrasi

Buat fungsi yang menerima data produk sebagai reference, menghitung nilai stok, dan tidak mengambil ownership dari pemanggil.
