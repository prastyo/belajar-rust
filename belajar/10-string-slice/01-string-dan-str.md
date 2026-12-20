# String dan &str

Rust memiliki dua tipe teks yang sering digunakan: `String` dan `&str`.

## String

`String` adalah string yang dimiliki (owned), dapat tumbuh, dan disimpan pada heap.

```rust
fn main() {
    let mut pesan = String::from("Halo");
    pesan.push_str(", Rust!");
    pesan.push('!');

    println!("{}", pesan);
}
```

Method yang sering digunakan:
- `String::from`: membuat String dari string slice.
- `push_str`: menambahkan string slice.
- `push`: menambahkan satu karakter.
- `len`: mengembalikan panjang dalam byte.
- `is_empty`: memeriksa apakah string kosong.

## &str

`&str` adalah string slice, yaitu referensi ke rentang teks UTF-8.

```rust
fn cetak_pesan(pesan: &str) {
    println!("{}", pesan);
}

fn main() {
    let literal = "Belajar Rust";
    let milik_sendiri = String::from("Belajar ownership");

    cetak_pesan(literal);
    cetak_pesan(&milik_sendiri);
}
```

Fungsi yang hanya perlu membaca teks biasanya lebih fleksibel jika menerima `&str`.

## Perbedaan penting

- String literal seperti `"Rust"` memiliki tipe `&'static str`.
- `String` memiliki data teks sendiri dan dapat dimodifikasi.
- `&str` meminjam bagian teks dan tidak dapat dimodifikasi melalui referensi biasa.
- `len()` menghitung byte, bukan jumlah karakter yang terlihat.

## UTF-8 dan panjang teks

```rust
fn main() {
    let teks = "Rust 🦀";

    println!("Jumlah byte: {}", teks.len());
    println!("Jumlah karakter Unicode: {}", teks.chars().count());
}
```

Nilai `len` dan jumlah karakter dapat berbeda karena satu karakter Unicode dapat menggunakan beberapa byte UTF-8.

## Latihan

Buat String nama barang, tambahkan kode barang menggunakan `push_str`, lalu buat fungsi yang menerima `&str` untuk menampilkan nama lengkap.
