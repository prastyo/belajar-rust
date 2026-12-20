# Regular expression dengan Rust

Regular expression (regex) digunakan untuk mencari atau mencocokkan pola teks.

## Crate regex

Tambahkan dependency regex pada Cargo.toml:

    [dependencies]
    regex = "1"

Contoh:

    use regex::Regex;

    fn main() {
        let pola = Regex::new(r"^TAS-[0-9]{2}$").unwrap();
        println!("{}", pola.is_match("TAS-01"));
    }

## Validasi format

Regex dapat digunakan untuk memeriksa format kode, tetapi tidak selalu cukup untuk memvalidasi makna. Tanggal yang cocok dengan pola angka belum tentu tanggal kalender yang valid.

## Capture group

Capture group mengambil bagian tertentu dari teks. Gunakan named capture jika pola memiliki beberapa field agar kode lebih mudah dibaca.

## Hindari regex berlebihan

Untuk format sederhana, operasi string biasa lebih mudah dirawat. Regex kompleks juga dapat memiliki risiko performa jika polanya buruk.

## Latihan

Buat validator kode produk dengan pola huruf kapital, tanda hubung, dan angka. Tambahkan test untuk format benar dan salah.
