# Integrasi Rust dengan .NET melalui C ABI

Rust dapat menyediakan fungsi dengan C ABI agar dapat dipanggil dari bahasa lain, termasuk .NET melalui P/Invoke.

## C ABI

Gunakan atribut no_mangle atau mekanisme export yang sesuai dengan edisi Rust dan deklarasi extern C. Periksa dokumentasi compiler terbaru karena sintaks unsafe extern dapat berubah.

## Tanggung jawab FFI

- Samakan tipe data pada kedua sisi.
- Definisikan siapa yang memiliki buffer.
- Hindari mengirim pointer ke data yang sudah tidak hidup.
- Tentukan cara mengembalikan error.
- Pastikan calling convention sesuai.
- Dokumentasikan aturan alokasi dan pembebasan memori.

## Hindari tipe Rust langsung pada ABI

Tipe seperti String, Vec, dan struct Rust dengan layout default tidak boleh diasumsikan memiliki representasi C yang stabil. Gunakan tipe C-compatible dan wrapper yang dirancang khusus.

## P/Invoke

.NET dapat memanggil fungsi native melalui P/Invoke. Deklarasi managed harus sesuai dengan nama export, calling convention, dan tipe native.

## Latihan

Rancang fungsi Rust yang menerima dua integer dan mengembalikan hasil melalui C ABI. Dokumentasikan tipe dan aturan pemanggilan dari .NET.
