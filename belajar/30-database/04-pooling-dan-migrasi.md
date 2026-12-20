# Connection pool dan migrasi skema

## Connection pool

Membuka koneksi database untuk setiap request dapat menambah overhead. Connection pool menyimpan sejumlah koneksi yang dapat digunakan ulang.

Pool juga perlu batas:
- Jumlah koneksi maksimum.
- Waktu tunggu mendapatkan koneksi.
- Idle timeout.
- Connection timeout.
- Kebijakan retry.

Jangan memperbesar pool tanpa memperhatikan batas koneksi server database.

## Migrasi skema

Migrasi database mencatat perubahan struktur tabel secara terurut dan dapat diulang pada lingkungan yang berbeda.

Contoh perubahan skema:
- Membuat tabel.
- Menambah kolom.
- Membuat index.
- Mengubah constraint.
- Memindahkan atau mengisi data.

## Prinsip migrasi aman

1. Buat backup dan rencana pemulihan.
2. Pastikan perubahan kompatibel dengan versi aplikasi yang sedang berjalan.
3. Hindari perubahan besar yang mengunci tabel terlalu lama.
4. Pisahkan perubahan skema dari perubahan aplikasi bila perlu.
5. Uji pada salinan data yang representatif.
6. Catat versi migrasi yang sudah diterapkan.

## Kompatibilitas saat deploy bertahap

Pada rolling deployment, versi aplikasi lama dan baru mungkin berjalan bersamaan. Gunakan pola expand-and-contract:
- Tambahkan struktur baru tanpa menghapus yang lama.
- Deploy aplikasi yang dapat membaca struktur baru.
- Migrasikan data.
- Hapus struktur lama setelah seluruh instance tidak menggunakannya.

## Latihan

Buat rencana migrasi untuk menambahkan kolom kategori pada tabel produk tanpa menghentikan aplikasi lama.
