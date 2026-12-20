# Feature flags dan conditional compilation

Feature flags memungkinkan crate menyediakan fitur opsional tanpa selalu mengaktifkan seluruh dependency atau kemampuan.

## Feature pada Cargo.toml

    [features]
    default = ["format-json"]
    format-json = []
    format-yaml = []

Feature dapat mengaktifkan dependency opsional atau fitur lain.

## Dependency opsional

    [dependencies]
    serde_json = { version = "1", optional = true }

    [features]
    json = ["dep:serde_json"]

Dependency tersebut hanya diaktifkan ketika feature terkait digunakan.

## Conditional compilation

Atribut cfg dapat mengatur bagian kode yang dikompilasi berdasarkan feature atau target:

    #[cfg(feature = "json")]
    fn ekspor_json() {
        println!("Fitur JSON aktif");
    }

## Menguji feature

    cargo test
    cargo test --no-default-features
    cargo test --all-features

Pastikan kombinasi feature yang didukung diuji. Kombinasi yang tidak kompatibel perlu ditolak atau didokumentasikan.

## Jangan membuat feature berlebihan

Terlalu banyak kombinasi feature dapat meningkatkan kompleksitas build dan test. Tambahkan hanya jika ada kebutuhan nyata.

## Latihan

Buat feature opsional untuk output JSON pada aplikasi latihan dan pastikan build tetap berhasil tanpa default features.
