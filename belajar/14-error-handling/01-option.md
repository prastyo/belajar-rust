# Option untuk nilai yang mungkin tidak tersedia

Rust tidak menggunakan null sebagai nilai universal. Untuk menyatakan bahwa sebuah nilai mungkin tidak ada, Rust menyediakan enum `Option<T>`.

## Bentuk Option

Secara konseptual:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Enum ini sudah tersedia di standard library, sehingga tidak perlu didefinisikan sendiri.

## Contoh pencarian

```rust
fn cari_harga(kode: &str) -> Option<u64> {
    match kode {
        "TAS-01" => Some(150_000),
        "TAS-02" => Some(200_000),
        _ => None,
    }
}

fn main() {
    match cari_harga("TAS-01") {
        Some(harga) => println!("Harga: {}", harga),
        None => println!("Produk tidak ditemukan"),
    }
}
```

## if let

Jika hanya ingin menangani nilai Some:

```rust
fn main() {
    let stok = Some(15);

    if let Some(jumlah) = stok {
        println!("Stok tersedia: {}", jumlah);
    }
}
```

## unwrap_or dan map

```rust
fn main() {
    let input: Option<u32> = None;

    let jumlah = input.unwrap_or(0);
    println!("{}", jumlah);

    let hasil = Some(10).map(|nilai| nilai * 2);
    println!("{:?}", hasil);
}
```

`unwrap_or` memberikan nilai default. `map` mengubah nilai di dalam Some tanpa mengubah None.

## Hindari unwrap tanpa alasan

`unwrap()` akan menyebabkan panic jika nilainya None. Gunakan hanya ketika kondisi tersebut memang dijamin dan kegagalan layak menghentikan program. Untuk input atau data eksternal, tangani None secara eksplisit.

## Latihan

Buat fungsi pencarian pengguna yang mengembalikan `Option<String>`. Tampilkan nama jika ditemukan dan pesan yang jelas jika tidak ditemukan.
