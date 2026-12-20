# Dokumentasi proyek dan rustdoc

Dokumentasi yang baik menjelaskan kontrak API dan contoh pemakaian, bukan hanya mengulang nama fungsi.

## Komentar dokumentasi

Rust menggunakan tiga garis miring untuk dokumentasi item dan tanda seru tambahan untuk dokumentasi crate/module.

Contoh fungsi dokumentasi:

    /// Menghitung subtotal berdasarkan harga dan jumlah.
    ///
    /// # Contoh
    ///
    ///     assert_eq!(hitung_subtotal(100, 2), 200);
    ///
    pub fn hitung_subtotal(harga: u64, jumlah: u64) -> u64 {
        harga * jumlah
    }

## Bagian dokumentasi yang berguna

- Ringkasan perilaku.
- Arti parameter.
- Nilai return.
- Error yang mungkin terjadi.
- Batasan dan asumsi.
- Contoh penggunaan.
- Panics jika fungsi memang dapat panic.

## Dokumentasi crate

Tambahkan dokumentasi di lib.rs untuk menjelaskan tujuan crate dan contoh penggunaan tingkat tinggi.

## Doctest

Contoh kode dalam dokumentasi dapat dijalankan sebagai test. Pastikan contoh lengkap dan tidak bergantung pada state tersembunyi.

## Latihan

Tambahkan dokumentasi untuk API library produk. Sertakan contoh sukses, error, dan batasan input.
