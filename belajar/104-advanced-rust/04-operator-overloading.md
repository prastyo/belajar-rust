# Operator overloading dengan traits

Rust memungkinkan tipe khusus mendefinisikan perilaku operator melalui trait seperti Add, Sub, dan Mul.

## Trait Add

    use std::ops::Add;

    #[derive(Debug, PartialEq)]
    struct Poin(i32);

    impl Add for Poin {
        type Output = Poin;

        fn add(self, other: Poin) -> Poin {
            Poin(self.0 + other.0)
        }
    }

    fn main() {
        let hasil = Poin(10) + Poin(5);
        println!("{:?}", hasil);
    }

## Associated type Output

Trait Add memiliki associated type Output untuk menentukan tipe hasil operasi.

## Gunakan secara bijak

Operator overloading sebaiknya mengikuti ekspektasi umum. Jangan menggunakan operator aritmatika untuk operasi yang efeknya tidak intuitif.

## Borrowed operands

Jika ingin mendukung operasi tanpa memindahkan operand, implementasikan trait untuk reference dengan desain yang tepat.

## Latihan

Buat tipe Uang dan implementasikan penjumlahan. Pastikan tipe hasil dan aturan overflow jelas.
