# Channel asynchronous Tokio

Tokio menyediakan channel asynchronous untuk komunikasi antar task.

## mpsc channel

    use tokio::sync::mpsc;

    #[tokio::main]
    async fn main() {
        let (tx, mut rx) = mpsc::channel(10);

        tokio::spawn(async move {
            tx.send(String::from("pesan pertama")).await.unwrap();
        });

        if let Some(pesan) = rx.recv().await {
            println!("{}", pesan);
        }
    }

Kapasitas channel pada contoh adalah 10. Channel bounded memberi backpressure ketika buffer penuh.

## Bounded vs unbounded

- Bounded channel membatasi jumlah pesan yang menunggu.
- Unbounded channel dapat tumbuh tanpa batas jika producer lebih cepat daripada consumer.

Untuk aplikasi server, bounded channel sering lebih aman karena memberi batas penggunaan memori.

## oneshot

Oneshot channel digunakan untuk mengirim satu hasil dari satu pengirim ke satu penerima.

## watch dan broadcast

Tokio juga menyediakan channel watch untuk nilai terbaru dan broadcast untuk mengirim pesan ke beberapa receiver.

## Latihan

Buat producer dan consumer async. Batasi kapasitas antrean, catat jumlah pesan, dan amati backpressure ketika consumer sengaja diperlambat.
