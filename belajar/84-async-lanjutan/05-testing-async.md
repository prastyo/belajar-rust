# Testing kode asynchronous

Kode async perlu diuji untuk hasil, timeout, error, dan interaksi task.

## Test Tokio

Tambahkan dependency dev Tokio dengan fitur macro dan runtime yang sesuai. Test dapat menggunakan atribut tokio::test.

    #[tokio::test]
    async fn hasil_async_benar() {
        let hasil = async { 2 + 3 }.await;
        assert_eq!(hasil, 5);
    }

## Hindari sleep panjang pada test

Test yang bergantung pada waktu nyata dapat lambat dan tidak stabil. Jika memungkinkan, gunakan abstraksi waktu yang dapat dikontrol atau pisahkan logika dari timer.

## Menguji timeout

Uji operasi yang selesai sebelum deadline dan operasi yang tidak selesai dalam batas waktu. Pastikan hasil timeout ditangani.

## Menguji cancellation

Pastikan task dapat dihentikan tanpa meninggalkan lock atau state yang tidak konsisten. Gunakan test untuk memeriksa resource dan status setelah cancellation.

## Race condition

Test concurrency perlu mencakup urutan eksekusi berbeda. Jangan mengandalkan satu urutan yang kebetulan terjadi pada mesin developer.

## Latihan

Buat async worker yang menerima pesan, lalu uji kondisi pesan normal, channel ditutup, dan shutdown diminta.
