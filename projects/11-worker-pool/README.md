# Proyek 11: Worker pool thread

Contoh worker pool dengan jumlah thread tetap dan channel pekerjaan.

## Menjalankan

    cargo run

## Konsep

- Thread.
- mpsc channel.
- Arc dan Mutex.
- Box dan trait object FnOnce.
- Drop untuk shutdown.

## Catatan pembelajaran

Contoh ini menyederhanakan antrean dengan channel unbounded. Pada aplikasi production, gunakan antrean bounded, tangani kegagalan pengiriman, hindari unwrap pada jalur operasional, dan rancang shutdown serta panic worker dengan lebih lengkap.

## Latihan

Tambahkan hasil pekerjaan, penanganan panic, queue bounded, dan test untuk shutdown.
