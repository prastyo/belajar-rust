# Trait Send dan Sync

Send dan Sync adalah auto trait yang berperan penting dalam keamanan concurrency Rust.

## Send

Tipe yang mengimplementasikan Send dapat dipindahkan antar thread dengan aman.

## Sync

Tipe T mengimplementasikan Sync jika reference immutable &T dapat dibagikan antar thread dengan aman. Secara konseptual, T: Sync berkaitan dengan &T: Send.

## Contoh

Tipe data sederhana seperti integer umumnya Send dan Sync. Rc tidak Send karena reference counting-nya tidak atomic. Arc dapat digunakan lintas thread jika tipe di dalamnya memenuhi syarat.

## Mengapa penting?

Thread dan task yang berjalan pada runtime multi-thread dapat berpindah antar thread. Compiler memeriksa batas Send/Sync agar akses data tetap aman.

## Unsafe impl

Programmer dapat mengimplementasikan Send atau Sync secara manual dengan unsafe, tetapi hanya jika seluruh invariant benar. Kesalahan dapat menyebabkan undefined behavior.

## Latihan

Bandingkan Rc dan Arc pada contoh thread. Jelaskan mengapa Rc tidak dapat dipindahkan ke thread lain dan bagaimana Arc menyelesaikan kebutuhan shared ownership.
