# Menulis file

Module `std::fs` menyediakan beberapa fungsi untuk membuat dan menulis file.

## Menulis seluruh isi

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    fs::write("hasil.txt", "Belajar Rust\n")?;
    Ok(())
}
```

Jika file belum ada, `write` membuatnya. Jika file sudah ada, isi sebelumnya akan diganti.

## Menambahkan isi ke file

Gunakan OpenOptions dengan mode append:

```rust
use std::fs::OpenOptions;
use std::io::Write;

fn main() -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("log.txt")?;

    writeln!(file, "Aplikasi dijalankan")?;

    Ok(())
}
```

## Membuat direktori

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    fs::create_dir_all("data/arsip/2026")?;
    Ok(())
}
```

`create_dir_all` membuat seluruh direktori induk yang belum ada.

## Menangani kegagalan

Operasi file dapat gagal karena izin akses, ruang penyimpanan, path yang salah, atau kondisi sistem lainnya. Jangan mengabaikan Result.

## Latihan

Buat program yang:
1. Membuat folder data.
2. Menulis file ringkasan.txt.
3. Menambahkan satu baris log.
4. Membaca kembali isi file dan menampilkannya.
