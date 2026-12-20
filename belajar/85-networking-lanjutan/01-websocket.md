# WebSocket dan komunikasi real-time

WebSocket menyediakan koneksi dua arah yang tetap terbuka antara client dan server. Ini berbeda dari pola HTTP request-response biasa.

## Kapan menggunakan WebSocket?

- Notifikasi real-time.
- Dashboard monitoring.
- Chat.
- Status pekerjaan yang berubah.
- Kolaborasi interaktif.

Untuk data yang hanya perlu dikirim dari server ke client, Server-Sent Events dapat menjadi pilihan yang lebih sederhana.

## Alur koneksi

1. Client memulai handshake HTTP.
2. Server menerima upgrade ke WebSocket.
3. Kedua pihak dapat mengirim dan menerima frame.
4. Koneksi ditutup secara terkontrol.

## Ekosistem Rust

Crate seperti tokio-tungstenite menyediakan WebSocket asynchronous. Framework web tertentu juga menyediakan integrasi WebSocket.

Periksa dukungan ping/pong, TLS, ukuran frame, dan batas koneksi pada library yang dipilih.

## Keamanan

- Autentikasi saat handshake.
- Otorisasi setiap channel atau room.
- Batasi ukuran pesan.
- Batasi jumlah koneksi.
- Validasi payload.
- Terapkan heartbeat dan idle timeout.
- Jangan mempercayai origin tanpa kebijakan yang jelas.

## Latihan

Rancang layanan notifikasi status pekerjaan. Tentukan format event, autentikasi, heartbeat, reconnect, dan batas jumlah koneksi.
