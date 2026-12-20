use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Produk {
    kode: String,
    nama: String,
    stok: u32,
}

#[derive(Default)]
struct Inventaris {
    produk: HashMap<String, Produk>,
}

impl Inventaris {
    fn tambah(&mut self, kode: String, nama: String, stok: u32) -> Result<(), String> {
        if kode.trim().is_empty() || nama.trim().is_empty() {
            return Err(String::from("Kode dan nama wajib diisi"));
        }

        if self.produk.contains_key(&kode) {
            return Err(format!("Produk {} sudah terdaftar", kode));
        }

        self.produk.insert(kode.clone(), Produk { kode, nama, stok });
        Ok(())
    }

    fn ubah_stok(&mut self, kode: &str, stok_baru: u32) -> Result<(), String> {
        let item = self.produk.get_mut(kode)
            .ok_or_else(|| format!("Produk {} tidak ditemukan", kode))?;

        item.stok = stok_baru;
        Ok(())
    }

    fn tampilkan(&self) {
        if self.produk.is_empty() {
            println!("Inventaris masih kosong.");
            return;
        }

        let mut daftar: Vec<&Produk> = self.produk.values().collect();
        daftar.sort_by(|a, b| a.kode.cmp(&b.kode));

        for item in daftar {
            println!("{} | {} | stok: {}", item.kode, item.nama, item.stok);
        }
    }
}

fn main() {
    let mut inventaris = Inventaris::default();

    if let Err(error) = inventaris.tambah(
        String::from("TAS-01"),
        String::from("Tas Ransel"),
        25,
    ) {
        eprintln!("{}", error);
    }

    if let Err(error) = inventaris.tambah(
        String::from("TAS-02"),
        String::from("Tas Selempang"),
        10,
    ) {
        eprintln!("{}", error);
    }

    if let Err(error) = inventaris.ubah_stok("TAS-01", 30) {
        eprintln!("{}", error);
    }

    inventaris.tampilkan();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produk_baru_dapat_ditambahkan() {
        let mut inventaris = Inventaris::default();
        assert!(inventaris.tambah(
            String::from("TAS-01"),
            String::from("Tas"),
            10,
        ).is_ok());
    }

    #[test]
    fn kode_duplikat_ditolak() {
        let mut inventaris = Inventaris::default();
        inventaris.tambah(String::from("TAS-01"), String::from("Tas"), 10).unwrap();

        assert!(inventaris.tambah(
            String::from("TAS-01"),
            String::from("Tas lain"),
            5,
        ).is_err());
    }
}
