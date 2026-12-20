# Memahami aturan borrowing

Borrow checker memastikan reference tidak digunakan di luar masa hidup data dan akses mutable tidak bertabrakan dengan akses lain.

## Banyak immutable borrow

Contoh berikut valid:

```rust
fn main() {
    let pesan = String::from("Rust");

    let a = &pesan;
    let b = &pesan;

    println!("{} {}", a, b);
}
```

Keduanya hanya membaca data.

## Satu mutable borrow

```rust
fn main() {
    let mut pesan = String::from("Rust");

    let a = &mut pesan;
    a.push_str(" aman");

    println!("{}", a);
}
```

Mutable reference memberi akses untuk mengubah nilai.

## Non-Lexical Lifetimes

Borrow checker memperhatikan penggunaan reference, bukan hanya batas kurung kurawal secara sederhana. Setelah reference tidak lagi digunakan, borrow dapat dianggap selesai.

```rust
fn main() {
    let mut pesan = String::from("Rust");

    let baca = &pesan;
    println!("{}", baca);

    let ubah = &mut pesan;
    ubah.push('!');
}
```

Contoh ini valid karena immutable borrow selesai sebelum mutable borrow dibuat.

## Cara membaca error borrow checker

Saat mendapat error borrowing:
1. Cari lokasi reference dibuat.
2. Cari lokasi reference terakhir digunakan.
3. Periksa apakah ada akses mutable yang bertabrakan.
4. Perpendek scope reference jika memungkinkan.
5. Pertimbangkan mengubah fungsi agar hanya menerima data yang benar-benar diperlukan.

Jangan langsung menambahkan `clone()` tanpa memahami penyebabnya. Clone dapat menyembunyikan desain ownership yang kurang tepat dan menambah biaya.

## Latihan

Buat contoh yang menghasilkan konflik mutable dan immutable borrow. Perbaiki dengan mengatur urutan penggunaan reference, lalu jelaskan mengapa versi perbaikan valid.
