# Newtype pattern dan domain type

Newtype adalah teknik membungkus tipe yang sudah ada ke dalam struct baru. Teknik ini membantu memberi makna domain dan mencegah nilai yang berbeda tertukar.

## Contoh

    struct Rupiah(u64);
    struct JumlahUnit(u32);

    fn hitung_total(harga: Rupiah, jumlah: JumlahUnit) -> Rupiah {
        Rupiah(harga.0 * jumlah.0 as u64)
    }

Compiler tidak mengizinkan Rupiah tertukar dengan JumlahUnit karena keduanya tipe berbeda.

## Manfaat

- Memperjelas makna parameter.
- Mencegah kesalahan mencampur satuan.
- Menambahkan validasi saat konstruksi.
- Mengimplementasikan trait khusus untuk domain.

## Encapsulation

Field dapat dibuat private dan nilai hanya dibuat melalui constructor yang memvalidasi aturan bisnis.

## Latihan

Buat tipe baru untuk Email, KodeProduk, dan Rupiah. Tambahkan constructor yang menolak nilai kosong atau format yang tidak valid.
