# Migrasi C++ ke Rust: pointer dan memory safety

Rust dan C++ sama-sama dapat digunakan untuk sistem yang membutuhkan performa tinggi. Perbedaan pentingnya adalah Rust memeriksa banyak aturan keamanan memori pada waktu kompilasi.

## Pointer dan reference

C++ memiliki pointer dan reference. Rust juga memiliki reference, tetapi reference aman harus memenuhi aturan lifetime dan borrowing.

```rust
fn panjang(teks: &String) -> usize {
    teks.len()
}

fn main() {
    let data = String::from("Rust");
    println!("{}", panjang(&data));
}
```

Reference tersebut tidak mengambil ownership String.

## Raw pointer

Rust menyediakan raw pointer `*const T` dan `*mut T`. Dereference raw pointer memerlukan blok unsafe karena compiler tidak dapat menjamin seluruh invariannya.

```rust
fn main() {
    let angka = 10;
    let pointer = &angka as *const i32;

    unsafe {
        println!("{}", *pointer);
    }
}
```

Contoh ini menunjukkan sintaks, bukan alasan untuk menggunakan raw pointer pada kode biasa. Gunakan reference aman selama memungkinkan.

## RAII dan Drop

C++ menggunakan RAII. Rust memiliki pola serupa melalui ownership dan trait Drop. Resource dibersihkan ketika owner keluar dari scope.

## unsafe bukan jalan pintas

Blok unsafe memindahkan sebagian tanggung jawab keamanan ke programmer. Batasi area unsafe sekecil mungkin, dokumentasikan invariannya, dan uji dengan cermat.

## Latihan migrasi

Ambil fungsi C++ yang hanya membaca data melalui pointer. Rancang ulang menggunakan reference Rust tanpa raw pointer.
