# Async trait dan abstraksi service

Trait dapat digunakan untuk mendefinisikan kontrak service. Pada kode asynchronous, ada pertimbangan tambahan karena method async menghasilkan Future.

## Async trait

Rust modern mendukung async fn dalam trait, tetapi penggunaan trait object dan batas kompatibilitas dapat memiliki aturan khusus. Periksa versi compiler yang menjadi target.

## Alternatif async-trait

Crate async-trait menyediakan macro untuk membantu pola async trait tertentu, termasuk kebutuhan trait object pada banyak kasus.

Tambahkan dependency sesuai dokumentasi crate sebelum mencoba contoh.

## Dependency inversion

Service sebaiknya bergantung pada kontrak yang diperlukan, bukan langsung pada implementasi database atau HTTP tertentu.

## Testing

Buat implementasi fake atau in-memory untuk menguji service tanpa mengakses database sungguhan. Tetap pertahankan integration test untuk implementasi storage nyata.

## Latihan

Definisikan trait repository asynchronous untuk mengambil produk. Buat implementasi in-memory dan gunakan untuk menguji service.
