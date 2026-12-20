use std::collections::HashSet;
use std::error::Error;

#[derive(Debug)]
struct Ringkasan {
    dibaca: usize,
    valid: usize,
    ditolak: usize,
}

fn validasi(path: &str) -> Result<Ringkasan, Box<dyn Error>> {
    let mut reader = csv::Reader::from_path(path)?;
    let headers = reader.headers()?.clone();

    let kode_index = headers.iter().position(|h| h == "kode")
        .ok_or("Kolom kode tidak ditemukan")?;
    let stok_index = headers.iter().position(|h| h == "stok")
        .ok_or("Kolom stok tidak ditemukan")?;

    let mut kode_unik = HashSet::new();
    let mut hasil = Ringkasan { dibaca: 0, valid: 0, ditolak: 0 };

    for record in reader.records() {
        hasil.dibaca += 1;
        let record = record?;

        let kode = record.get(kode_index).unwrap_or("").trim();
        let stok = record.get(stok_index).unwrap_or("").trim().parse::<u32>();

        let kode_valid = !kode.is_empty() && kode_unik.insert(kode.to_string());
        let stok_valid = stok.is_ok();

        if kode_valid && stok_valid {
            hasil.valid += 1;
        } else {
            hasil.ditolak += 1;
        }
    }

    Ok(hasil)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).ok_or("Penggunaan: csv-dry-run <file.csv>")?;
    let hasil = validasi(&path)?;

    println!("Baris dibaca : {}", hasil.dibaca);
    println!("Valid        : {}", hasil.valid);
    println!("Ditolak      : {}", hasil.ditolak);
    println!("Mode dry-run: tidak ada data yang disimpan.");

    Ok(())
}
