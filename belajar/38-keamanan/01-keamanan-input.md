# Keamanan input pada aplikasi Rust

Rust membantu mencegah banyak kesalahan memori, tetapi tidak otomatis membuat aplikasi bebas dari seluruh kerentanan. Validasi input, otorisasi, dan desain sistem tetap menjadi tanggung jawab developer.

## Validasi input

Validasi format dan rentang data sebelum digunakan:

```rust
fn validasi_jumlah(input: &str) -> Result<u32, String> {
    let jumlah = input
        .parse::<u32>()
        .map_err(|_| String::from("Jumlah harus berupa angka positif"))?;

    if jumlah == 0 {
        return Err(String::from("Jumlah harus lebih dari nol"));
    }

    Ok(jumlah)
}
```

Validasi tipe saja belum cukup. Aturan bisnis tetap harus diterapkan.

## SQL injection

Gunakan parameter binding dari library database. Jangan menggabungkan input pengguna ke string query.

## Path traversal

Jika aplikasi menerima nama file dari pengguna, jangan langsung menggabungkannya ke direktori tanpa validasi. Batasi direktori dasar dan pastikan path hasil resolusi tetap berada dalam lokasi yang diizinkan.

## Rahasia dan credential

- Jangan commit password, token, private key, atau connection string sensitif.
- Jangan mencetak secret ke log.
- Batasi hak akses credential.
- Rotasi secret jika terlanjur terpapar.

## Batas ukuran input

Batasi ukuran request, file upload, dan jumlah elemen agar aplikasi tidak mudah kehabisan memori atau resource.

## Latihan

Buat fungsi validasi kode produk dan jumlah pesanan. Uji input kosong, format salah, angka nol, dan nilai yang melebihi batas bisnis.
