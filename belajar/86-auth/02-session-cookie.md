# Session management dan cookie

Session menyimpan status autentikasi atau konteks pengguna antar request. Pada aplikasi web, session sering dihubungkan melalui cookie yang berisi identifier acak.

## Session server-side

Browser menyimpan session ID, sedangkan data session berada di server atau session store. Session ID harus sulit ditebak dan diperlakukan sebagai secret.

## Cookie flags

Pertimbangkan:
- Secure: cookie hanya dikirim melalui HTTPS.
- HttpOnly: JavaScript tidak dapat membaca cookie.
- SameSite: mengatur pengiriman cookie lintas situs.
- Path dan Domain: membatasi cakupan cookie.
- Max-Age atau Expires: mengatur masa berlaku.

## Session fixation

Regenerasi session ID setelah autentikasi atau perubahan privilege penting untuk mencegah session fixation.

## Logout

Logout harus mencabut atau menghapus session di server, bukan hanya menghapus tampilan client.

## CSRF

Jika autentikasi menggunakan cookie otomatis, pertimbangkan perlindungan CSRF sesuai pola request dan SameSite policy.

## Latihan

Rancang session lifecycle untuk aplikasi web: login, regenerasi ID, expiry, logout, dan pencabutan seluruh session pengguna.
