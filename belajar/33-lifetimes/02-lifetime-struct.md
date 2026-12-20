# Lifetime pada struct

Struct yang menyimpan reference perlu menyatakan lifetime agar compiler mengetahui berapa lama reference tersebut harus valid.

## Struct dengan reference

```rust
struct Kutipan<'a> {
    teks: &'a str,
}

fn main() {
    let kalimat = String::from("Belajar Rust");
    let kutipan = Kutipan { teks: &kalimat };

    println!("{}", kutipan.teks);
}
```

Lifetime `'a` menyatakan bahwa reference di dalam Kutipan tidak boleh hidup melebihi data yang dipinjam.

## Struct tidak memiliki data yang dipinjam

Jika struct menyimpan String miliknya sendiri, lifetime parameter tidak diperlukan:

```rust
struct Pesan {
    teks: String,
}
```

## Lifetime bukan durasi runtime

Nama lifetime seperti `'a` bukan timer dan tidak mengukur detik. Lifetime adalah anotasi hubungan validitas reference yang diperiksa compiler.

## Static lifetime

String literal memiliki tipe `&'static str` karena data literal tersedia selama seluruh masa hidup program.

Jangan menggunakan `'static` hanya untuk menghilangkan error lifetime. Pastikan data memang memiliki masa hidup statis.

## Latihan

Buat struct yang menyimpan potongan nama dari String. Pastikan String sumber tetap hidup selama struct menggunakan reference tersebut.
