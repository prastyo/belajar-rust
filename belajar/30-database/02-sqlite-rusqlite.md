# SQLite dengan rusqlite

rusqlite adalah crate untuk mengakses SQLite dari Rust.

## Dependency

Tambahkan pada Cargo.toml:

```toml
[dependencies]
rusqlite = { version = "0.32", features = ["bundled"] }
```

Versi crate dapat berubah. Periksa versi terbaru dan dokumentasi rusqlite sebelum digunakan pada proyek baru.

## Membuka database dan membuat tabel

```rust
use rusqlite::{Connection, Result};

fn main() -> Result<()> {
    let conn = Connection::open("belajar.db")?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS produk (
            kode TEXT PRIMARY KEY,
            nama TEXT NOT NULL,
            stok INTEGER NOT NULL
        )",
        [],
    )?;

    Ok(())
}
```

## Insert dengan parameter binding

```rust
conn.execute(
    "INSERT INTO produk (kode, nama, stok) VALUES (?1, ?2, ?3)",
    ("TAS-01", "Tas", 25),
)?;
```

Parameter binding memisahkan query SQL dari nilai input dan membantu mencegah SQL injection.

## Membaca data

```rust
let mut statement = conn.prepare(
    "SELECT kode, nama, stok FROM produk ORDER BY kode"
)?;

let rows = statement.query_map([], |row| {
    Ok((
        row.get::<_, String>(0)?,
        row.get::<_, String>(1)?,
        row.get::<_, i64>(2)?,
    ))
})?;

for row in rows {
    let (kode, nama, stok) = row?;
    println!("{} {} {}", kode, nama, stok);
}
```

## Transaksi

Gunakan transaction ketika beberapa perubahan harus berhasil atau gagal bersama. Pastikan aturan commit dan rollback dipahami sebelum menyimpan data.

## Latihan

Buat aplikasi CLI sederhana yang dapat menambah produk dan menampilkan daftar produk dari SQLite.
