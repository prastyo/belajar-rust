# Unicode, UTF-8, dan pemrosesan teks

Rust String menyimpan teks dalam UTF-8. Satu karakter yang terlihat dapat terdiri dari beberapa byte.

## Panjang byte dan karakter

    fn main() {
        let teks = "Rust 🦀";

        println!("Byte: {}", teks.len());
        println!("Unicode scalar: {}", teks.chars().count());
    }

Hasil keduanya dapat berbeda.

## Indeks string

String Rust tidak mendukung indexing berdasarkan integer karena indeks byte dapat berada di tengah karakter UTF-8.

Gunakan:
- chars() untuk iterasi Unicode scalar value.
- char_indices() untuk posisi byte awal setiap karakter.
- grapheme segmentation dari crate unicode-segmentation jika perlu menghitung karakter yang terlihat oleh pengguna.

## Normalisasi Unicode

Dua teks dapat terlihat sama tetapi memiliki representasi code point berbeda. Untuk pencocokan yang benar pada beberapa bahasa, pertimbangkan normalisasi Unicode.

## Case folding

Lowercase sederhana tidak selalu sama dengan case folding Unicode. Periksa kebutuhan bahasa dan aturan pencocokan.

## Latihan

Buat program yang menghitung byte, scalar value, dan grapheme cluster untuk beberapa teks Indonesia dan emoji. Jelaskan perbedaannya.
