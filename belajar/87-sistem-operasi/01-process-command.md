# Menjalankan proses eksternal

Rust dapat menjalankan program lain melalui std::process. Ini berguna untuk mengintegrasikan tool sistem, tetapi input dan exit status perlu ditangani dengan aman.

## Command

    use std::process::Command;

    fn main() -> std::io::Result<()> {
        let output = Command::new("rustc")
            .arg("--version")
            .output()?;

        println!("Status sukses: {}", output.status.success());
        println!("{}", String::from_utf8_lossy(&output.stdout));

        Ok(())
    }

Program di atas menjalankan rustc dan membaca output-nya.

## Hindari shell interpolation

Gunakan argumen terpisah melalui arg atau args. Jangan menyusun satu command shell dari input pengguna karena dapat membuka risiko command injection.

## Output dan exit status

Periksa:
- status exit.
- stdout.
- stderr.
- kemungkinan proses tidak ditemukan.
- timeout atau proses yang tidak selesai.

## Menjalankan proses panjang

Untuk proses panjang, pertimbangkan spawn dan pengelolaan Child. Pastikan child process ditunggu atau dihentikan sesuai kebijakan.

## Latihan

Buat CLI yang menjalankan tool eksternal dengan argumen terpisah. Tangani program tidak ditemukan dan exit status non-zero.
