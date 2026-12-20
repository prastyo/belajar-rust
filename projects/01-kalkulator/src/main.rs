use std::env;
use std::process;

fn hitung(operator: &str, a: f64, b: f64) -> Result<f64, String> {
    match operator {
        "+" => Ok(a + b),
        "-" => Ok(a - b),
        "*" => Ok(a * b),
        "/" if b != 0.0 => Ok(a / b),
        "/" => Err(String::from("Pembagian dengan nol tidak diperbolehkan")),
        _ => Err(String::from("Operator tidak dikenal. Gunakan +, -, *, atau /")),
    }
}

fn parse_angka(teks: &str) -> Result<f64, String> {
    teks.parse::<f64>()
        .map_err(|_| format!("'{}' bukan angka yang valid", teks))
}

fn main() {
    let mut args = env::args().skip(1);

    let operator = match args.next() {
        Some(nilai) => nilai,
        None => {
            eprintln!("Penggunaan: kalkulator-cli <operator> <angka1> <angka2>");
            process::exit(1);
        }
    };

    let a = match args.next().as_deref().map(parse_angka) {
        Some(Ok(nilai)) => nilai,
        _ => {
            eprintln!("Argumen angka pertama tidak valid");
            process::exit(1);
        }
    };

    let b = match args.next().as_deref().map(parse_angka) {
        Some(Ok(nilai)) => nilai,
        _ => {
            eprintln!("Argumen angka kedua tidak valid");
            process::exit(1);
        }
    };

    if args.next().is_some() {
        eprintln!("Terlalu banyak argumen");
        process::exit(1);
    }

    match hitung(&operator, a, b) {
        Ok(hasil) => println!("Hasil: {}", hasil),
        Err(error) => {
            eprintln!("Error: {}", error);
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn penjumlahan() {
        assert_eq!(hitung("+", 10.0, 5.0).unwrap(), 15.0);
    }

    #[test]
    fn pembagian_dengan_nol_ditolak() {
        assert!(hitung("/", 10.0, 0.0).is_err());
    }
}
