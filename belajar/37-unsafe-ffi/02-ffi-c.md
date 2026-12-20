# Foreign Function Interface (FFI) dengan C

FFI memungkinkan Rust berinteraksi dengan fungsi atau library dari bahasa lain, misalnya C. FFI berguna untuk menggunakan library yang sudah tersedia, tetapi menambah batas keamanan yang perlu dijaga.

## Deklarasi fungsi eksternal

Contoh konseptual memanggil fungsi C:

```rust
unsafe extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    let hasil = unsafe {
        abs(-10)
    };

    println!("{}", hasil);
}
```

Sintaks deklarasi extern dapat bergantung pada edisi dan versi Rust yang digunakan. Periksa dokumentasi compiler stable yang menjadi target proyek.

## Mengapa pemanggilan unsafe?

Compiler Rust tidak dapat memeriksa seluruh kontrak ABI dan perilaku fungsi eksternal. Programmer harus memastikan:
- ABI sesuai.
- Tipe parameter dan return cocok.
- Pointer dan buffer valid.
- Aturan ownership dan lifetime lintas batas jelas.
- Fungsi eksternal tidak melanggar asumsi memori Rust.

## C string

String Rust menggunakan UTF-8 dan tidak otomatis sama dengan C string yang diakhiri null byte. Gunakan tipe dan API C string yang sesuai, jangan mengirim pointer String sembarangan ke fungsi C.

## Kapan menggunakan FFI?

Gunakan FFI jika ada kebutuhan integrasi yang jelas, misalnya library C yang matang atau driver yang belum tersedia dalam Rust. Jika HTTP atau proses terpisah sudah cukup, batas layanan sering lebih mudah diamankan dan dipelihara.

## Latihan

Rancang wrapper aman untuk satu fungsi C sederhana. Dokumentasikan kontrak pointer, panjang buffer, dan siapa yang bertanggung jawab membebaskan memori.
