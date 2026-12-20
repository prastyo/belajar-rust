# Build release dan persiapan deployment

Program yang berjalan di komputer developer belum otomatis siap untuk production. Perlu dipastikan cara build, konfigurasi, logging, dan proses pemulihan.

## Build release

```bash
cargo build --release
```

Binary release berada di `target/release`.

Profil release biasanya mengaktifkan optimasi yang lebih tinggi dibanding profil dev. Build release dapat memerlukan waktu lebih lama.

## Memeriksa binary

Jalankan binary hasil build secara langsung untuk memastikan aplikasi tidak bergantung pada working directory yang kebetulan tersedia di komputer developer.

## Konfigurasi runtime

Simpan konfigurasi lingkungan di luar binary:
- Port.
- URL layanan.
- Lokasi file.
- Mode operasi.
- Credential melalui secret manager atau environment yang aman.

Jangan memasukkan secret ke source code atau image container.

## Checklist sebelum deploy

- [ ] Build release berhasil.
- [ ] Test lulus.
- [ ] Konfigurasi wajib divalidasi saat startup.
- [ ] Log tidak membocorkan secret.
- [ ] Timeout dan batas resource tersedia.
- [ ] Shutdown dapat dilakukan dengan aman.
- [ ] Ada prosedur rollback.

## Latihan

Build aplikasi contoh dalam mode release, jalankan binary secara langsung, lalu uji ketika satu konfigurasi wajib tidak tersedia.
