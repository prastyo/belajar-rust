# Cargo profiles dan optimasi build

Cargo profiles mengatur bagaimana compiler membangun aplikasi untuk development, test, benchmark, dan release.

## Profile umum

- dev: untuk pengembangan.
- test: untuk test.
- release: untuk binary production.
- bench: untuk benchmark.

## Konfigurasi profile

Contoh:

    [profile.release]
    lto = true
    codegen-units = 1
    strip = true

Pengaturan tersebut dapat meningkatkan optimasi atau mengurangi ukuran binary, tetapi juga dapat menambah waktu build. Uji sesuai target.

## Panic strategy

Profile dapat mengatur strategi panic. Perubahan strategi dapat memengaruhi debugging dan perilaku runtime. Jangan mengubahnya tanpa memahami kebutuhan deployment.

## Build reproducibility

Catat toolchain, target, dependency, dan konfigurasi build. Untuk artifact production, gunakan pipeline yang konsisten.

## Latihan

Bandingkan ukuran binary dan waktu build antara konfigurasi release default dan konfigurasi yang dioptimasi. Catat hasil pada hardware yang sama.
