# Mem-parsing JSON dari HTTP API

Respons API sering berisi JSON. Dengan Serde dan Reqwest, respons dapat diubah langsung menjadi struct.

## Dependency

```toml
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1", features = ["derive"] }
```

## Struct respons

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Post {
    id: u32,
    title: String,
    body: String,
}
```

## Mengambil JSON

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Post {
    id: u32,
    title: String,
    body: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let post: Post = reqwest::get("https://jsonplaceholder.typicode.com/posts/1")
        .await?
        .error_for_status()?
        .json()
        .await?;

    println!("{}: {}", post.id, post.title);
    println!("{}", post.body);

    Ok(())
}
```

Method `json` membutuhkan fitur JSON pada Reqwest dan tipe tujuan yang mengimplementasikan Deserialize.

## Validasi respons

Struktur JSON yang berhasil di-deserialize belum tentu memenuhi aturan bisnis. Validasi nilai seperti rentang ID, string kosong, atau status harus dilakukan setelah parsing.

## Latihan

Ambil daftar data dari endpoint JSON publik, deserialize ke struct, lalu tampilkan beberapa field yang relevan.
