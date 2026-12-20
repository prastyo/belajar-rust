use serde::Deserialize;
use std::error::Error;

#[derive(Debug, Deserialize)]
struct BarisStok {
    kode: String,
    nama: String,
    stok: u32,
}

fn baca_csv(path: &str) -> Result<Vec<BarisStok>, Box<dyn Error>> {
    let mut reader = csv::Reader::from_path(path)?;
    let mut hasil = Vec::new();

    for record in reader.deserialize() {
        let baris: BarisStok = record?;
        hasil.push(baris);
    }

    Ok(hasil)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("stok.csv"));

    let data = baca_csv(&path)?;

    let total: u64 = data.iter().map(|baris| baris.stok as u64).sum();

    for baris in &data {
        println!("{} | {} | {}", baris.kode, baris.nama, baris.stok);
    }

    println!("Jumlah baris: {}", data.len());
    println!("Total stok: {}", total);

    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn total_stok_menggunakan_tipe_yang_cukup() {
        let stok = [10_u32, 20_u32, 30_u32];
        let total: u64 = stok.iter().map(|nilai| *nilai as u64).sum();

        assert_eq!(total, 60);
    }
}
