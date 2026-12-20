# Representasi uang dan angka presisi

Tipe floating point seperti f32 dan f64 menyimpan angka dalam representasi biner. Sebagian nilai desimal tidak dapat direpresentasikan secara tepat.

## Hindari float untuk nilai uang yang harus presisi

    fn main() {
        let harga_rupiah: u64 = 150_000;
        let jumlah: u32 = 3;

        let subtotal = harga_rupiah * jumlah as u64;
        println!("Subtotal: {}", subtotal);
    }

Menyimpan rupiah sebagai integer dalam satuan terkecil dapat menghindari masalah representasi pecahan untuk banyak kasus.

## Jika ada pecahan

Tentukan skala yang eksplisit. Misalnya nilai disimpan dalam satuan sen atau pecahan terkecil yang digunakan bisnis. Dokumentasikan aturan pembulatan.

## Menggunakan tipe decimal

Untuk kebutuhan perhitungan desimal yang kompleks, pertimbangkan crate decimal seperti rust_decimal. Periksa dokumentasi, fitur, dan aturan rounding sebelum memilih.

## Overflow

Operasi perkalian harga dan jumlah dapat overflow. Gunakan checked arithmetic atau validasi batas nilai.

    fn subtotal(harga: u64, jumlah: u64) -> Option<u64> {
        harga.checked_mul(jumlah)
    }

## Latihan

Buat fungsi menghitung subtotal dan diskon dengan integer. Tentukan aturan pembulatan dan uji kasus nilai besar serta batas overflow.
