# Membaca file biner dan byte buffer

File biner berisi byte yang tidak harus merepresentasikan teks UTF-8.

## Membaca byte

    use std::fs;

    fn main() -> std::io::Result<()> {
        let data = fs::read("data.bin")?;
        println!("Jumlah byte: {}", data.len());

        Ok(())
    }

Hasil fs::read adalah Vec<u8>.

## Endianness

Saat membaca angka multi-byte dari format biner, perhatikan byte order:
- Little-endian.
- Big-endian.

Gunakan fungsi from_le_bytes atau from_be_bytes sesuai spesifikasi format.

## Validasi panjang buffer

Sebelum mengambil slice byte, pastikan buffer memiliki panjang yang cukup. Hindari indexing tanpa memeriksa batas.

## Format file

Jangan mengasumsikan file selalu mengikuti format yang diharapkan. Validasi magic bytes, versi format, panjang record, dan batas ukuran.

## Latihan

Buat parser header biner sederhana yang membaca empat byte sebagai magic number dan dua byte berikutnya sebagai versi big-endian.
