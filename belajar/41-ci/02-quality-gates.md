# Quality gate untuk Pull Request

Quality gate adalah syarat yang harus dipenuhi sebelum perubahan dapat di-merge.

## Gate yang disarankan

1. Format kode konsisten.
2. Clippy lulus.
3. Unit dan integration test lulus.
4. Dokumentasi diperbarui jika API berubah.
5. Dependency baru memiliki alasan.
6. Perubahan memiliki cakupan yang jelas.
7. Tidak ada secret atau file hasil build yang masuk ke repository.

## Review manual tetap penting

CI tidak dapat menilai seluruh kualitas desain. Review manusia tetap perlu memeriksa:
- Apakah solusi sesuai kebutuhan?
- Apakah ownership dan lifetime dirancang dengan baik?
- Apakah error ditangani dengan benar?
- Apakah perubahan menambah kompleksitas yang tidak perlu?
- Apakah dokumentasi dapat diikuti pembaca pemula?

## Branch protection

Pada repository tim, pemilik repository dapat mengaktifkan branch protection atau ruleset agar merge membutuhkan status check dan review. Atur sesuai kebijakan proyek.

## Latihan

Buat checklist review untuk satu PR yang menambah fungsi publik pada library Rust.
