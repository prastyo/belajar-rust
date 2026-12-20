# Lifetime dan validitas reference

Lifetime menjelaskan berapa lama sebuah reference valid. Compiler menggunakan lifetime untuk memastikan reference tidak menunjuk ke data yang sudah tidak berlaku.

## Masalah reference yang tidak valid

Kode berikut tidak dapat dikompilasi:

```rust
fn buat_reference() -> &String {
    let pesan = String::from("Rust");
    &pesan
}
```

Variabel `pesan` akan dihancurkan saat fungsi selesai. Mengembalikan reference ke data lokal tersebut akan menghasilkan reference yang tidak valid.

## Lifetime pada parameter

```rust
fn lebih_panjang<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}
```

`'a` adalah lifetime parameter. Signature menyatakan bahwa reference hasil terhubung dengan lifetime input yang ditentukan.

Lifetime tidak memperpanjang umur data. Lifetime hanya menjelaskan hubungan validitas reference kepada compiler.

## Lifetime elision

Pada banyak fungsi sederhana, compiler dapat menyimpulkan lifetime sehingga tidak perlu ditulis secara eksplisit.

```rust
fn panjang(teks: &str) -> usize {
    teks.len()
}
```

## Latihan

Buat fungsi yang menerima dua string slice dan mengembalikan slice yang lebih pendek. Tuliskan lifetime eksplisit, lalu bandingkan dengan aturan elision pada fungsi sederhana.
