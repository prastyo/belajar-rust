# Mengenal ownership

Ownership (kepemilikan) adalah aturan utama Rust untuk mengelola memori tanpa garbage collector.

Setiap nilai memiliki owner. Ketika owner keluar dari scope, nilai akan dibersihkan secara otomatis.

## Tiga aturan ownership

1. Setiap nilai di Rust memiliki satu owner.
2. Dalam satu waktu, hanya ada satu owner.
3. Ketika owner keluar dari scope, nilai akan di-drop.

Aturan ini diperiksa compiler.

## Contoh scope

```rust
fn main() {
    {
        let pesan = String::from("Halo Rust");
        println!("{}", pesan);
    }

    // println!("{}", pesan); // error: pesan sudah keluar dari scope
}
```

Variabel `pesan` hanya hidup di dalam blok. Saat blok selesai, nilai String dibersihkan.

## Mengapa String berbeda dari string literal?

String literal ditanamkan sebagai bagian dari program dan bertipe string slice statis. `String` dapat dialokasikan dan diubah ukurannya saat runtime.

```rust
fn main() {
    let literal = "Halo";
    let milik_sendiri = String::from("Halo");

    println!("{} {}", literal, milik_sendiri);
}
```

## Move

Saat nilai yang memiliki data heap dipindahkan ke binding lain, ownership berpindah:

```rust
fn main() {
    let nama_pertama = String::from("Rust");
    let nama_kedua = nama_pertama;

    println!("{}", nama_kedua);
    // println!("{}", nama_pertama); // error: ownership sudah dipindahkan
}
```

Ini disebut move, bukan penyalinan mendalam. Rust mencegah dua owner biasa membebaskan alokasi yang sama.

## Clone

Jika salinan data yang independen memang dibutuhkan, gunakan `clone`:

```rust
fn main() {
    let nama_pertama = String::from("Rust");
    let nama_kedua = nama_pertama.clone();

    println!("{} {}", nama_pertama, nama_kedua);
}
```

Clone dapat menyalin data heap dan memiliki biaya. Gunakan ketika memang diperlukan, bukan sebagai solusi otomatis setiap kali compiler menampilkan error.

## Latihan

1. Buat String lalu pindahkan ownership ke variabel baru.
2. Coba gunakan variabel lama dan baca pesan error compiler.
3. Ulangi dengan `clone()`.
4. Jelaskan mengapa kedua contoh memiliki perilaku berbeda.

## Referensi

- <https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html>
