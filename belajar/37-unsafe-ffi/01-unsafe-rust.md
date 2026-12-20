# Unsafe Rust

Rust aman secara default, tetapi ada operasi tingkat rendah yang tidak dapat diverifikasi sepenuhnya oleh compiler. Operasi tersebut dapat dilakukan dalam blok unsafe.

## Apa yang tidak dilakukan unsafe?

Unsafe tidak menonaktifkan seluruh pemeriksaan Rust. Unsafe hanya mengizinkan operasi tertentu yang memerlukan tanggung jawab tambahan dari programmer.

Contohnya:
- Dereference raw pointer.
- Memanggil unsafe function.
- Mengakses atau mengubah static mutable tertentu.
- Mengimplementasikan unsafe trait.
- Mengakses union field.

## Raw pointer

```rust
fn main() {
    let nilai = 10;
    let pointer = &nilai as *const i32;

    unsafe {
        println!("{}", *pointer);
    }
}
```

Dereference pointer memerlukan unsafe. Programmer harus memastikan pointer valid, aligned, dan menunjuk ke data yang masih hidup.

## Safe abstraction

Jika unsafe diperlukan di dalam library, usahakan bungkus operasi tersebut dengan API aman yang menjamin invariannya bagi pemanggil.

## Prinsip audit unsafe

1. Batasi blok unsafe.
2. Jelaskan invariant yang harus dipenuhi.
3. Jangan membuat asumsi tentang validitas pointer tanpa bukti.
4. Uji semua jalur penggunaan.
5. Minta review tambahan untuk kode yang menyentuh memori mentah.

## Latihan

Baca contoh raw pointer dan tulis daftar syarat yang membuat dereference tersebut valid. Jangan menambah unsafe ke proyek biasa jika tidak diperlukan.
