# Panduan Kontribusi

Terima kasih sudah membantu mengembangkan materi Belajar Rust.

## Bahasa dan gaya penulisan

- Gunakan Bahasa Indonesia yang jelas dan mudah dipahami.
- Pertahankan istilah teknis Rust seperti ownership, borrowing, trait, lifetime, dan closure; jelaskan artinya saat pertama digunakan.
- Hindari paragraf terlalu panjang.
- Sertakan alasan mengapa sebuah konsep digunakan.
- Jangan menganggap pembaca sudah memahami materi berikutnya.

## Standar contoh kode

- Gunakan Rust stable.
- Contoh harus fokus pada satu konsep.
- Sertakan nama file dan perintah untuk menjalankan contoh.
- Pastikan kode lolos `cargo fmt --check` dan `cargo test`.
- Hindari dependency eksternal jika standard library sudah cukup.
- Jika dependency diperlukan, jelaskan alasan dan versinya.

## Standar latihan

Latihan sebaiknya memiliki:
1. Tujuan pembelajaran.
2. Deskripsi masalah.
3. Batasan atau petunjuk.
4. Kriteria hasil yang diharapkan.
5. Pembahasan terpisah agar pembaca bisa mencoba lebih dulu.

## Alur kontribusi

1. Buat branch dengan nama singkat, misalnya `docs/ownership-dasar` atau `feat/latihan-vector`.
2. Kerjakan satu topik yang terukur.
3. Jalankan format dan test.
4. Buat Pull Request ke branch `main`.
5. Jelaskan perubahan, alasan, dan cara memverifikasi hasilnya.

## Checklist sebelum mengirim PR

- [ ] Materi tidak menduplikasi topik yang sudah ada.
- [ ] Penjelasan menggunakan Bahasa Indonesia.
- [ ] Contoh kode dapat dijalankan.
- [ ] Perintah menjalankan dan menguji dicantumkan.
- [ ] Format kode sudah rapi.
- [ ] Tidak menyertakan file hasil build seperti `target/`.
- [ ] Tautan referensi resmi tersedia jika diperlukan.

Kontribusi kecil yang akurat lebih baik daripada perubahan besar yang sulit ditinjau.
