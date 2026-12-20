# HashMap

HashMap menyimpan pasangan key dan value. Key digunakan untuk mencari value yang terkait.

## Membuat HashMap

```rust
use std::collections::HashMap;

fn main() {
    let mut stok = HashMap::new();

    stok.insert(String::from("TAS-01"), 10);
    stok.insert(String::from("TAS-02"), 25);

    println!("{:?}", stok);
}
```

HashMap perlu diimpor dari `std::collections`.

## Mengambil value

```rust
use std::collections::HashMap;

fn main() {
    let mut stok = HashMap::new();
    stok.insert("TAS-01", 10);

    match stok.get("TAS-01") {
        Some(jumlah) => println!("Stok: {}", jumlah),
        None => println!("Kode tidak ditemukan"),
    }
}
```

Method `get` mengembalikan Option karena key mungkin tidak tersedia.

## Memperbarui value

```rust
use std::collections::HashMap;

fn main() {
    let mut stok = HashMap::new();

    stok.insert("TAS-01", 10);
    stok.insert("TAS-01", 15);

    println!("{:?}", stok);
}
```

Memasukkan key yang sudah ada akan mengganti value sebelumnya.

## Entry API

Gunakan `entry` untuk mengisi nilai hanya jika key belum tersedia:

```rust
use std::collections::HashMap;

fn main() {
    let mut jumlah_kunjungan = HashMap::new();
    let nama = "Budi";

    let hitung = jumlah_kunjungan.entry(nama).or_insert(0);
    *hitung += 1;

    println!("{:?}", jumlah_kunjungan);
}
```

## Kepemilikan key dan value

Ketika memasukkan nilai owned seperti String ke HashMap, ownership dapat berpindah ke HashMap. Perhatikan aturan ownership saat menggunakan kembali variabel setelah `insert`.

## Latihan

Buat HashMap untuk menyimpan kode produk dan stok. Tambahkan dua produk, ubah stok salah satunya, dan tampilkan pesan jika kode tidak ditemukan.
