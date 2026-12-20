# Konfigurasi aplikasi yang terstruktur

Ketika jumlah konfigurasi bertambah, kumpulkan nilainya dalam satu struct agar mudah divalidasi dan diteruskan ke bagian aplikasi lain.

## Struct konfigurasi

```rust
use std::env;

struct Konfigurasi {
    lingkungan: String,
    port: u16,
}

impl Konfigurasi {
    fn dari_env() -> Result<Self, String> {
        let lingkungan = env::var("APP_ENV")
            .unwrap_or_else(|_| String::from("development"));

        let port = env::var("APP_PORT")
            .unwrap_or_else(|_| String::from("8080"))
            .parse::<u16>()
            .map_err(|_| String::from("APP_PORT harus berupa angka 0 sampai 65535"))?;

        Ok(Self { lingkungan, port })
    }
}

fn main() {
    match Konfigurasi::dari_env() {
        Ok(config) => println!("{}:{}", config.lingkungan, config.port),
        Err(error) => eprintln!("Konfigurasi tidak valid: {}", error),
    }
}
```

## Validasi konfigurasi

Tipe data membantu validasi dasar, tetapi aturan aplikasi perlu diperiksa secara eksplisit. Contohnya, port 0 mungkin valid untuk kebutuhan tertentu tetapi tidak sesuai dengan aturan deployment aplikasi.

## Prinsip pemeliharaan

- Baca konfigurasi pada satu tempat.
- Validasi sebelum aplikasi mulai bekerja.
- Jangan mencetak secret ke log.
- Berikan pesan error yang menyebut nama konfigurasi, bukan nilainya jika nilainya sensitif.
- Pisahkan konfigurasi wajib dan opsional.

## Latihan

Tambahkan konfigurasi APP_DATA_DIR yang wajib tersedia. Jika tidak diatur, kembalikan error yang menjelaskan cara memperbaikinya.
