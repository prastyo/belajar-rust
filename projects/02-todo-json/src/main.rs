use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::Path;

const FILE_NAME: &str = "todo.json";

#[derive(Debug, Serialize, Deserialize)]
struct Tugas {
    id: u64,
    judul: String,
    selesai: bool,
}

fn muat_tugas() -> Result<Vec<Tugas>, Box<dyn std::error::Error>> {
    if !Path::new(FILE_NAME).exists() {
        return Ok(Vec::new());
    }

    let isi = fs::read_to_string(FILE_NAME)?;
    let tugas = serde_json::from_str(&isi)?;
    Ok(tugas)
}

fn simpan_tugas(tugas: &[Tugas]) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(tugas)?;
    fs::write(FILE_NAME, json)?;
    Ok(())
}

fn tampilkan(tugas: &[Tugas]) {
    if tugas.is_empty() {
        println!("Belum ada tugas.");
        return;
    }

    for item in tugas {
        let status = if item.selesai { "[x]" } else { "[ ]" };
        println!("{} {} - {}", status, item.id, item.judul);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let perintah = args.next().unwrap_or_else(|| String::from("list"));
    let mut tugas = muat_tugas()?;

    match perintah.as_str() {
        "add" => {
            let judul = args.collect::<Vec<String>>().join(" ");
            if judul.trim().is_empty() {
                eprintln!("Judul tugas tidak boleh kosong.");
                std::process::exit(1);
            }

            let id = tugas.iter().map(|item| item.id).max().unwrap_or(0) + 1;
            tugas.push(Tugas {
                id,
                judul,
                selesai: false,
            });
            simpan_tugas(&tugas)?;
            println!("Tugas berhasil ditambahkan dengan ID {}.", id);
        }
        "list" => tampilkan(&tugas),
        "done" => {
            let id = args.next()
                .ok_or("Penggunaan: todo-json done <id>")?
                .parse::<u64>()?;

            let item = tugas.iter_mut().find(|item| item.id == id)
                .ok_or("Tugas tidak ditemukan")?;
            item.selesai = true;
            simpan_tugas(&tugas)?;
            println!("Tugas {} ditandai selesai.", id);
        }
        _ => {
            eprintln!("Perintah: add <judul>, list, done <id>");
            std::process::exit(1);
        }
    }

    Ok(())
}
