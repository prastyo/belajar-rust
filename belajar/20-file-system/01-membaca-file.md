# Membaca file

Rust menyediakan module `std::fs` untuk operasi file dan `std::io` untuk operasi input/output.

## Membaca seluruh isi file

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    let isi = fs::read_to_string("catatan.txt")?;
    println!("{}", isi);

    Ok(())
}
```

`read_to_string` membaca file sebagai teks UTF-8. Jika file tidak ditemukan, tidak dapat dibaca, atau bukan UTF-8 yang valid, operasi dapat menghasilkan error.

## Membaca sebagai byte

Untuk file biner, gunakan `fs::read`:

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    let data = fs::read("gambar.bin")?;
    println!("Ukuran file: {} byte", data.len());

    Ok(())
}
```

Hasilnya adalah `Vec<u8>`.

## Menangani error

Contoh di atas mengembalikan `Result` dari main. Rust mengizinkan main mengembalikan tipe Result tertentu sehingga error dapat diteruskan ke runtime.

Untuk aplikasi yang lebih besar, tambahkan konteks error agar pengguna memahami file mana yang gagal dibaca.

## Latihan

1. Buat file teks bernama catatan.txt.
2. Baca isinya menggunakan read_to_string.
3. Tangani kondisi file tidak ditemukan dengan pesan yang mudah dipahami.
4. Coba baca file biner menggunakan fs::read.

## Catatan keamanan

Jangan menganggap file yang dibaca selalu memiliki format atau ukuran yang benar. Validasi isi file sebelum menggunakannya sebagai data aplikasi.
