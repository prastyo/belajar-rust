# Builder pattern

Builder pattern membantu membuat object dengan banyak parameter opsional tanpa constructor yang memiliki terlalu banyak argumen.

## Contoh kebutuhan

Konfigurasi server mungkin memiliki host, port, timeout, jumlah worker, dan opsi logging. Mengirim semua nilai melalui satu fungsi dapat membuat pemanggilan sulit dibaca.

## Bentuk builder

    struct Konfigurasi {
        host: String,
        port: u16,
    }

    struct KonfigurasiBuilder {
        host: String,
        port: u16,
    }

    impl KonfigurasiBuilder {
        fn baru() -> Self {
            Self {
                host: String::from("127.0.0.1"),
                port: 3000,
            }
        }

        fn port(mut self, port: u16) -> Self {
            self.port = port;
            self
        }

        fn build(self) -> Konfigurasi {
            Konfigurasi {
                host: self.host,
                port: self.port,
            }
        }
    }

## Validasi pada build

Method build dapat mengembalikan Result jika kombinasi konfigurasi tidak valid.

## Kapan digunakan?

Builder berguna untuk object kompleks dengan banyak opsi. Untuk struct sederhana, literal struct biasanya lebih ringkas.

## Latihan

Buat builder untuk konfigurasi koneksi database dengan host, port, database name, dan timeout. Validasi nilai wajib sebelum build.
