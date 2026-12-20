# References dan borrowing

Borrowing berarti menggunakan nilai melalui reference tanpa mengambil alih ownership.

## Immutable reference

Gunakan `&` untuk meminjam nilai:

```rust
fn panjang(teks: &String) -> usize {
    teks.len()
}

fn main() {
    let pesan = String::from("Belajar Rust");
    let ukuran = panjang(&pesan);

    println!("{} memiliki {} byte", pesan, ukuran);
}
```

Fungsi `panjang` hanya meminjam String. Ownership tetap dimiliki variabel `pesan`.

Untuk parameter yang hanya membaca teks, sering kali `&str` lebih fleksibel daripada `&String`.

## Mutable reference

Gunakan `&mut` untuk meminjam nilai agar dapat diubah:

```rust
fn tambah_tanda(teks: &mut String) {
    teks.push('!');
}

fn main() {
    let mut pesan = String::from("Halo");
    tambah_tanda(&mut pesan);

    println!("{}", pesan);
}
```

Binding pemilik harus mutable agar mutable reference dapat dibuat.

## Aturan reference

Pada satu waktu, nilai dapat memiliki:
- Banyak immutable reference (`&T`), atau
- Satu mutable reference (`&mut T`).

Keduanya tidak dapat digunakan secara bersamaan pada bagian data yang sama jika melanggar aturan aliasing dan mutability.

Aturan ini mencegah data race pada akses memori yang aman.

## Contoh yang tidak valid

```rust
fn main() {
    let mut nilai = String::from("Rust");

    let r1 = &nilai;
    let r2 = &mut nilai;

    // println!("{} {}", r1, r2);
}
```

Kode tersebut tidak dapat dikompilasi karena mutable reference dibuat saat immutable borrow masih digunakan.

## Latihan

Buat fungsi yang menerima `&String` untuk menghitung panjang dan fungsi lain yang menerima `&mut String` untuk menambahkan teks. Pastikan ownership tetap berada pada pemanggil.

## Referensi

- <https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html>
