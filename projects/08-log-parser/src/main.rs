use std::env;
use std::fs;
use std::process;

#[derive(Debug)]
struct Ringkasan {
    total: usize,
    error: usize,
    warning: usize,
    info: usize,
}

fn hitung(isi: &str) -> Ringkasan {
    let mut hasil = Ringkasan {
        total: 0,
        error: 0,
        warning: 0,
        info: 0,
    };

    for baris in isi.lines() {
        if baris.trim().is_empty() {
            continue;
        }

        hasil.total += 1;

        if baris.contains("ERROR") {
            hasil.error += 1;
        } else if baris.contains("WARN") {
            hasil.warning += 1;
        } else if baris.contains("INFO") {
            hasil.info += 1;
        }
    }

    hasil
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Penggunaan: log-parser <file.log>");
        process::exit(1);
    });

    let isi = fs::read_to_string(&path).unwrap_or_else(|error| {
        eprintln!("Gagal membaca {}: {}", path, error);
        process::exit(1);
    });

    let hasil = hitung(&isi);

    println!("Total: {}", hasil.total);
    println!("ERROR: {}", hasil.error);
    println!("WARN: {}", hasil.warning);
    println!("INFO: {}", hasil.info);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menghitung_level_log() {
        let isi = "INFO mulai\nWARN lambat\nERROR gagal\n";
        let hasil = hitung(isi);

        assert_eq!(hasil.total, 3);
        assert_eq!(hasil.info, 1);
        assert_eq!(hasil.warning, 1);
        assert_eq!(hasil.error, 1);
    }
}
