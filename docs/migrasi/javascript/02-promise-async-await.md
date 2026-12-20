# Migrasi JavaScript ke Rust: Promise dan async/await

JavaScript menggunakan Promise dan async/await untuk operasi asynchronous. Rust memiliki Future dan sintaks async/await, tetapi model eksekusinya berbeda.

## JavaScript

```javascript
async function ambilData() {
  const response = await fetch("/api/data");
  return await response.json();
}
```

## Rust

Contoh konseptual dengan Reqwest dan Tokio:

```rust
async fn ambil_data() -> Result<String, reqwest::Error> {
    let response = reqwest::get("https://httpbin.org/get")
        .await?
        .error_for_status()?;

    response.text().await
}
```

Fungsi async Rust menghasilkan Future. Future membutuhkan executor/runtime untuk dijalankan.

## Perbedaan penting

- Membuat Future tidak otomatis menjalankan operasi sampai executor mem-poll Future tersebut.
- `.await` hanya digunakan dalam konteks async yang sesuai.
- Runtime seperti Tokio menyediakan scheduler dan fasilitas I/O asynchronous.
- Error biasanya direpresentasikan menggunakan Result, bukan rejection yang tidak bertipe seperti pada banyak pola Promise JavaScript.

## Concurrency

Gunakan fasilitas seperti `tokio::join!` untuk menunggu beberapa Future. Jangan menganggap async selalu berarti pekerjaan CPU berjalan paralel.

## Latihan migrasi

Buat fungsi async yang mengambil JSON dari endpoint publik, mengubah respons menjadi struct, dan mengembalikan Result.
