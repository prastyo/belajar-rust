# Program Rust pertama: Hello World

Program pertama membantu mengenal fungsi `main`, macro `println!`, dan proses menjalankan kode.

## Membuat proyek

```bash
cargo new hello-rust
cd hello-rust
```

Buka file `src/main.rs`. Isinya secara default kurang lebih seperti ini:

```rust
fn main() {
    println!("Hello, world!");
}
```

## Memahami kode

- `fn` digunakan untuk mendefinisikan fungsi.
- `main` adalah titik awal program binary.
- Kurung kurawal menandai isi fungsi.
- `println!` adalah macro untuk menampilkan teks dan mengakhiri output dengan baris baru.
- Tanda titik koma mengakhiri statement.

## Menjalankan program

```bash
cargo run
```

Output:

```text
Hello, world!
```

Kamu juga dapat mengompilasi dan menjalankan program secara terpisah:

```bash
cargo build
```

Cargo akan menyimpan executable di dalam folder `target`.

## Mengubah pesan

Ganti teks menjadi:

```rust
fn main() {
    println!("Saya sedang belajar Rust.");
}
```

Jalankan kembali dengan `cargo run`.

## Latihan

1. Ubah pesan menjadi nama dan tujuan belajar.
2. Tampilkan dua baris teks menggunakan dua macro `println!`.
3. Jalankan program dan cocokkan output dengan kode.

## Kesalahan umum

- Menulis `println` tanpa tanda seru. `println!` adalah macro, sehingga tanda seru merupakan bagian dari pemanggilannya.
- Lupa tanda kutip pada string.
- Menghapus kurung kurawal fungsi `main`.

## Referensi

- <https://doc.rust-lang.org/book/ch01-02-hello-world.html>
- <https://doc.rust-lang.org/std/macro.println.html>
