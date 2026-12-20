# CLI interaktif dan pengalaman pengguna terminal

Aplikasi CLI yang baik perlu memiliki bantuan, pesan error, exit code, dan output yang mudah dibaca.

## Help dan usage

Pengguna harus dapat mengetahui perintah yang tersedia melalui opsi help. Library seperti Clap dapat menghasilkan help dari definisi argument.

## Standard output dan standard error

- stdout untuk hasil normal.
- stderr untuk peringatan dan error.

Pemisahan ini memudahkan output dialihkan ke file atau pipeline shell.

## Exit code

Gunakan exit code 0 untuk keberhasilan dan nilai non-zero untuk kegagalan. Jangan selalu mengembalikan sukses ketika operasi gagal.

## Konfirmasi tindakan berisiko

Perintah yang menghapus atau menimpa data sebaiknya meminta konfirmasi atau menyediakan mode dry-run.

## Output terstruktur

Sediakan opsi JSON atau format mesin jika CLI akan dipakai oleh script lain. Hindari mencampur pesan status manusia ke output JSON.

## Latihan

Tingkatkan aplikasi inventaris CLI dengan help, exit code yang benar, pesan error ke stderr, dan opsi output JSON.
