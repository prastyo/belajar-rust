# tokio::select! dan cancellation

Macro tokio::select! menunggu beberapa operasi asynchronous dan menjalankan cabang pertama yang selesai.

## Contoh timeout manual

    tokio::select! {
        hasil = operasi_jaringan() => {
            println!("Operasi selesai: {:?}", hasil);
        }
        _ = tokio::time::sleep(std::time::Duration::from_secs(3)) => {
            println!("Waktu habis");
        }
    }

Contoh tersebut bersifat ilustratif; fungsi operasi_jaringan perlu didefinisikan dan mengembalikan Future.

## Cancellation

Ketika salah satu cabang selesai, Future pada cabang lain dapat di-drop. Tidak semua operasi aman dibatalkan pada titik mana pun.

Periksa dokumentasi cancellation safety dari operasi yang digunakan, terutama ketika membaca stream, mengirim pesan, atau mengubah state.

## Timeout

Untuk operasi yang perlu batas waktu, Tokio menyediakan timeout helper. Timeout tidak otomatis membatalkan efek eksternal yang sudah terjadi di server tujuan.

## Shutdown token

Untuk aplikasi worker, gunakan sinyal shutdown yang dapat diterima oleh banyak task. Pastikan task berhenti pada titik aman dan resource dibersihkan.

## Latihan

Buat task yang menunggu pekerjaan atau sinyal shutdown. Pastikan worker berhenti secara terkontrol dan tidak meninggalkan pekerjaan setengah jadi.
