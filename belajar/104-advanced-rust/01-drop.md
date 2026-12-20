# Trait Drop dan pengelolaan resource

Trait Drop memungkinkan tipe menjalankan cleanup ketika nilai dihancurkan.

## Implementasi Drop

    struct Koneksi {
        nama: String,
    }

    impl Drop for Koneksi {
        fn drop(&mut self) {
            println!("Menutup resource: {}", self.nama);
        }
    }

    fn main() {
        let _koneksi = Koneksi {
            nama: String::from("database"),
        };
    }

Method drop dipanggil ketika nilai keluar dari scope atau dihancurkan lebih awal.

## RAII

Rust menggunakan ownership dan Drop untuk mengelola resource seperti file, lock, dan koneksi. Pola ini dikenal sebagai RAII.

## Drop order

Nilai lokal umumnya dihancurkan dalam urutan kebalikan dari urutan deklarasi. Field struct dihancurkan setelah Drop pada struct selesai.

## Jangan mengandalkan Drop untuk operasi yang harus berhasil

Drop tidak dapat mengembalikan Result kepada pemanggil. Untuk operasi yang dapat gagal seperti commit transaksi, sediakan method eksplisit yang mengembalikan Result.

## Latihan

Buat struct resource yang mencatat lifecycle. Tambahkan method close eksplisit untuk operasi yang dapat gagal dan Drop sebagai fallback cleanup.
