# Checklist security review aplikasi Rust

Checklist ini digunakan sebelum aplikasi dirilis atau perubahan keamanan di-merge.

## Input dan parsing

- [ ] Semua input eksternal divalidasi.
- [ ] Ukuran request dan file dibatasi.
- [ ] Parsing gagal menghasilkan error yang aman.
- [ ] Path file tidak dapat keluar dari direktori yang diizinkan.
- [ ] Format tanggal dan angka dinormalisasi.

## Database

- [ ] Query menggunakan parameter binding.
- [ ] Akun database memiliki hak minimum.
- [ ] Transaksi menjaga konsistensi.
- [ ] Error database tidak membocorkan detail internal.
- [ ] Data tenant atau owner selalu difilter.

## Authentication dan authorization

- [ ] Token diverifikasi dengan algoritma yang diizinkan.
- [ ] Expiry, issuer, dan audience diperiksa.
- [ ] Permission diperiksa pada server.
- [ ] Session ID diregenerasi setelah login.
- [ ] Secret tidak dicatat di log.

## Dependency dan build

- [ ] Dependency ditinjau.
- [ ] Cargo.lock sesuai kebijakan.
- [ ] Advisory keamanan diperiksa.
- [ ] Unsafe block diaudit.
- [ ] Artifact dibangun dari pipeline tepercaya.

## Operasional

- [ ] TLS aktif dan sertifikat diverifikasi.
- [ ] Timeout dan rate limit diterapkan.
- [ ] Log dan metrics tersedia.
- [ ] Backup dan restore diuji.
- [ ] Prosedur rollback tersedia.

## Hasil review

Catat temuan, tingkat risiko, owner, dan status perbaikan. Checklist bukan pengganti threat modeling atau penetration test.
