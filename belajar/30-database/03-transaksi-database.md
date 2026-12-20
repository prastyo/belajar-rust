# Transaksi database

Transaksi mengelompokkan beberapa operasi database menjadi satu unit kerja.

## Prinsip ACID

- Atomicity: seluruh operasi berhasil atau dibatalkan.
- Consistency: transaksi menjaga aturan data.
- Isolation: transaksi tidak saling mengganggu di luar tingkat isolasi yang ditentukan.
- Durability: perubahan yang telah commit bertahan sesuai jaminan database.

## Contoh transaksi dengan rusqlite

```rust
use rusqlite::{Connection, Result};

fn pindah_stok(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction()?;

    tx.execute(
        "UPDATE gudang SET stok = stok - ?1 WHERE kode = ?2",
        (5, "TAS-01"),
    )?;

    tx.execute(
        "INSERT INTO mutasi (kode, jumlah) VALUES (?1, ?2)",
        ("TAS-01", -5),
    )?;

    tx.commit()?;
    Ok(())
}
```

Contoh ini mengilustrasikan satu transaksi. Aplikasi nyata harus memvalidasi stok tersedia dan memastikan baris yang diperbarui sesuai ekspektasi sebelum commit.

## Rollback

Jika transaksi keluar tanpa commit, transaksi akan dibatalkan ketika objek transaksi di-drop. Jangan menganggap operasi berhasil hanya karena query pertama berhasil; seluruh rangkaian harus selesai.

## Idempotency

Untuk request yang dapat diulang, terutama transaksi dari jaringan, pertimbangkan idempotency key atau constraint unik agar request yang sama tidak membuat perubahan ganda.

## Latihan

Buat transaksi yang mengurangi stok dan mencatat mutasi. Uji bahwa kegagalan pada operasi kedua tidak meninggalkan perubahan parsial.
