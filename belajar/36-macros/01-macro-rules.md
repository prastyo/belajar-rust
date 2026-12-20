# Declarative macro dengan macro_rules!

Macro memungkinkan kode menghasilkan kode pada waktu kompilasi. Macro declarative menggunakan pola dan template.

## Macro sederhana

```rust
macro_rules! sapa {
    () => {
        println!("Halo dari macro!");
    };
}

fn main() {
    sapa!();
}
```

Macro dipanggil menggunakan tanda seru.

## Macro dengan parameter

```rust
macro_rules! tampilkan {
    ($nilai:expr) => {
        println!("Nilai: {}", $nilai);
    };
}

fn main() {
    tampilkan!(100);
    tampilkan!("Rust");
}
```

Fragment specifier `expr` menyatakan bahwa bagian yang dicocokkan adalah expression.

## Repetition

```rust
macro_rules! daftar {
    ($($nilai:expr),* $(,)?) => {
        {
            let mut hasil = Vec::new();
            $(
                hasil.push($nilai);
            )*
            hasil
        }
    };
}

fn main() {
    let angka = daftar![1, 2, 3];
    println!("{:?}", angka);
}
```

Contoh ini menunjukkan pengulangan token pada macro.

## Kapan membuat macro?

Gunakan macro ketika abstraksi fungsi atau generics tidak cukup, misalnya untuk mengurangi pola sintaks yang berulang. Macro dapat membuat error lebih sulit dibaca, jadi dokumentasikan dan uji dengan baik.

## Latihan

Buat macro sederhana yang menerima beberapa expression dan mencetak setiap nilainya.
