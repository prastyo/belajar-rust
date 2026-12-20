use std::env;
use std::fs;
use std::io;
use std::path::Path;

fn daftar(path: &Path) -> io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let jenis = if metadata.is_dir() { "DIR " } else { "FILE" };

        println!("{} {}", jenis, entry.file_name().to_string_lossy());
    }

    Ok(())
}

fn salin(sumber: &Path, tujuan: &Path) -> io::Result<u64> {
    if !sumber.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Sumber harus berupa file",
        ));
    }

    fs::copy(sumber, tujuan)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let perintah = args.next().unwrap_or_else(|| String::from("list"));

    match perintah.as_str() {
        "list" => {
            let path = args.next().unwrap_or_else(|| String::from("."));
            daftar(Path::new(&path))?;
        }
        "copy" => {
            let sumber = args.next().ok_or("Penggunaan: file-manager copy <sumber> <tujuan>")?;
            let tujuan = args.next().ok_or("Penggunaan: file-manager copy <sumber> <tujuan>")?;
            let ukuran = salin(Path::new(&sumber), Path::new(&tujuan))?;
            println!("Berhasil menyalin {} byte", ukuran);
        }
        _ => {
            eprintln!("Perintah: list [folder], copy <sumber> <tujuan>");
            std::process::exit(1);
        }
    }

    Ok(())
}
