# Tokio task dan JoinHandle

Tokio menyediakan runtime untuk menjalankan Future dan mengelola task asynchronous.

## Spawn task

    #[tokio::main]
    async fn main() {
        let task = tokio::spawn(async {
            println!("Task berjalan");
            42
        });

        let hasil = task.await.expect("task gagal");
        println!("Hasil: {}", hasil);
    }

tokio::spawn menjadwalkan Future sebagai task dan mengembalikan JoinHandle.

## Task bukan thread

Task adalah unit pekerjaan asynchronous yang dijadwalkan runtime. Banyak task dapat berjalan pada sejumlah thread runtime.

## Error task

Await JoinHandle dapat menghasilkan error jika task panic atau dibatalkan. Tangani hasilnya jika kegagalan task memengaruhi proses.

## Spawn blocking

Pekerjaan blocking atau CPU-bound yang lama tidak boleh menahan thread executor async. Tokio menyediakan fasilitas spawn_blocking untuk pekerjaan blocking tertentu.

## Ownership

Data yang ditangkap task perlu memenuhi aturan Send jika task dapat dijalankan lintas thread. Gunakan move untuk memindahkan data ke closure async jika diperlukan.

## Latihan

Buat beberapa task untuk memproses data independen. Tunggu seluruh JoinHandle dan gabungkan hasilnya.
