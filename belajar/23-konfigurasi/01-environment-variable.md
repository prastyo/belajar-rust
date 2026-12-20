# Environment variable

Environment variable adalah konfigurasi yang disediakan oleh lingkungan tempat aplikasi berjalan.

Contohnya dapat berupa nama lingkungan, port server, atau lokasi direktori data.

## Membaca environment variable

```rust
use std::env;

fn main() {
    match env::var("APP_ENV") {
        Ok(nilai) => println!("Lingkungan: {}", nilai),
        Err(_) => println!("APP_ENV belum diatur"),
    }
}
```

Method `var` mengembalikan Result karena variabel dapat tidak tersedia atau tidak valid sebagai Unicode.

## Menggunakan nilai default

```rust
use std::env;

fn main() {
    let lingkungan = env::var("APP_ENV")
        .unwrap_or_else(|_| String::from("development"));

    println!("Lingkungan: {}", lingkungan);
}
```

Nilai default berguna untuk konfigurasi opsional. Untuk konfigurasi wajib seperti credential koneksi, lebih baik tampilkan error yang jelas daripada diam-diam memakai nilai yang tidak tepat.

## Mengatur environment variable

Linux/macOS:

```bash
APP_ENV=development cargo run
```

PowerShell:

```powershell
$env:APP_ENV = "development"
cargo run
```

Command dan cara pengaturan environment berbeda antar shell.

## Jangan menyimpan secret di repository

Password, token, dan credential tidak boleh ditulis langsung dalam source code atau file konfigurasi yang di-commit. Gunakan secret manager atau environment yang aman sesuai platform deployment.

## Latihan

Buat program yang membaca APP_ENV dan APP_PORT. Jika APP_PORT tersedia, parse menjadi angka dan tampilkan error yang jelas jika formatnya tidak valid.
