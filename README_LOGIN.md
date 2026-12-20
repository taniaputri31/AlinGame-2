# README_LOGIN · Vector Valley (Starter 1–5)

Dokumen ini menjelaskan **alur login**, **cara menjalankan program**, dan **akun/konfigurasi uji coba**
untuk lima level Vector Valley (Rust + WebAssembly, Axum, SQLite). Ringkasan umum repositori ada di
[`README.md`](README.md).

## 1. Gambaran singkat

Setiap level (`starter1` sampai `starter5`) adalah aplikasi yang berdiri sendiri. Masing-masing punya:

- server Axum sendiri pada port sendiri,
- database SQLite sendiri (`starterN/server/game.db`),
- penyimpanan sesi login sendiri (di memori server),
- cookie sesi dengan nama berbeda.

Akibatnya, **akun dan progres tidak dibagi antar level**. Pemain berpindah level lewat portal, lalu
login lagi di level tujuan.

| Level | Folder | Materi | Port bawaan | Alamat | Cookie sesi |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Lantai 1 | `starter1/` | Bab 3 · Vektor Euclidean | 3001 | http://localhost:3001 | `vector_valley_session_starter1` |
| Lantai 2 | `starter2/` | Bab 4 · Basis & ruang vektor | 3002 | http://localhost:3002 | `vector_valley_session` |
| Lantai 3 | `starter3/` | Bab 5 · Rantai Markov | 3003 | http://localhost:3003 | `vector_valley_session_sprint03_student` |
| Lantai 4 | `starter4/` | Pelataran & Laboratorium Matriks (basement) | 3004 | http://localhost:3004 | `vector_valley_session_sprint04` |
| Lantai 5 | `starter5/` | Puncak Menara (subruang, transformasi linear, nilai eigen) | 3005 | http://localhost:3005 | `vector_valley_session_sprint05_student` |

> Port bawaan di atas berasal dari kode server dan `run_all.ps1`. Sebagian `README.md` di dalam
> folder starter menyebut port lain (misalnya 43104, 43106, 43108) untuk paket mahasiswa yang berdiri
> sendiri. Port apa pun bisa diubah dengan variabel lingkungan `VECTOR_VALLEY_PORT` (lihat bagian 3).

## 2. Alur login

Alur ini sama untuk kelima level.

```
Peramban                                   Server level (Axum)                 SQLite (game.db)
   |  isi nama pengguna + kata sandi            |                                     |
   |  muat WASM (game_wasm.js)                  |                                     |
   |-- POST /api/login {username,password} ---->|                                     |
   |                                            |-- cari username di tabel users ---->|
   |                                            |<-- ada / tidak ada -----------------|
   |                                            |  tidak ada: buat akun baru          |
   |                                            |  (hash Argon2 disimpan)             |
   |                                            |  ada: verifikasi kata sandi Argon2  |
   |                                            |-- baca/buat baris player_saves ---->|
   |<-- 200 + progres + Set-Cookie (sesi 8 jam) |                                     |
   |  tampilkan game                            |                                     |
   |-- panggilan berikutnya (/api/progress,     |                                     |
   |   /api/lab, /api/tower, ...) + cookie ---->|  cek token sesi di memori           |
```

Langkah demi langkah:

1. **Form login.** Pemain mengisi *Nama pengguna* dan *Kata sandi*. Keduanya wajib diisi. Nama pengguna
   dipangkas spasi di kedua ujungnya (`trim`).
2. **Muat mesin game.** Peramban memuat modul WASM lebih dulu, lalu mengirim `POST /api/login` berisi
   JSON `{ "username": "...", "password": "..." }`.
3. **Daftar otomatis.** Jika nama pengguna belum ada di tabel `users`, server **membuat akun baru**
   dengan kata sandi yang diketik. Jadi *login pertama dengan nama baru = registrasi*.
4. **Verifikasi.** Kata sandi tidak disimpan polos. Server menyimpan hash **Argon2** (kolom
   `password_hash`) dan membandingkan hash saat login berikutnya.
5. **Muat progres.** Server memastikan ada baris `player_saves` untuk akun itu, lalu mengirim progres
   terakhir (posisi, penanda ruangan/tingkat yang sudah selesai, slime, dan seterusnya) ke peramban.
6. **Sesi.** Server membuat token acak 32 byte dan mengirimnya sebagai cookie:
   `HttpOnly`, `SameSite=Strict`, `Path=/`, berlaku **8 jam** (`Max-Age=28800`). Token dan masa
   berlakunya disimpan di **memori server**.
7. **Panggilan lanjutan.** Penyimpanan progres, pengiriman jawaban panel, dan pengambilan log duel
   memeriksa cookie tadi. Tanpa sesi yang valid, server membalas `401` dan halaman menampilkan pesan
   agar pemain memuat ulang halaman dan login lagi.

### Pesan galat yang mungkin muncul

| Respons | Pesan | Artinya |
| :--- | :--- | :--- |
| `400` | Nama pengguna dan kata sandi wajib diisi. | Salah satu kolom kosong. |
| `401` | Kata sandi untuk akun ini salah. | Nama pengguna sudah terdaftar, tetapi kata sandinya berbeda. |
| `503` | Server sedang sibuk. Coba login lagi. | Terlalu banyak proses login bersamaan. |
| `401` (setelah login) | Sesi berakhir. Muat ulang halaman dan login kembali. | Cookie sesi hilang, kedaluwarsa, atau server dimulai ulang. |

### Apa yang bertahan dan apa yang hilang saat server dimulai ulang

| Data | Tempat | Setelah server dimulai ulang |
| :--- | :--- | :--- |
| Akun dan hash kata sandi | tabel `users` di `game.db` | **Tetap ada** |
| Progres game | tabel `player_saves` di `game.db` | **Tetap ada** |
| Sesi login | memori server | **Hilang**, login ulang dengan akun yang sama |

### Berpindah level (oper nama pengguna lewat URL)

Saat pemain masuk portal, peramban pindah ke level tujuan dengan alamat seperti
`http://localhost:3004/?user=<username>&from=<nomor-level-asal>`.

- Hanya **nama pengguna** yang dibawa (`?user=`). Kolom nama pengguna di halaman tujuan terisi otomatis
  dan fokus pindah ke kolom kata sandi.
- **Kata sandi tidak dikirim lewat URL** (demi keamanan). Pemain mengetik kata sandi lagi di level tujuan.
- Karena database tiap level terpisah, **akun harus ada di level tujuan**. Jika belum ada, login pertama
  di level itu membuatnya. Pakai nama dan kata sandi yang sama di semua level agar mudah diingat.
- Jalur portal: Lantai 1 ke Lantai 2; Lantai 2 ke Lantai 1 dan Lantai 3; Lantai 3 ke Lantai 2 (portal)
  serta pintasan ke Lantai 1 dan 4; Lantai 4 ke Lantai 3 (portal) dan pintasan ke Lantai 5 lewat tangga di
  kanan B4; Lantai 5 ke Lantai 4 dan pintasan ke Lantai 1.
- Naik dari Lantai 4 ke Lantai 5 hanya terbuka setelah keempat panel basement (B1 sampai B4)
  terverifikasi **dan** server Lantai 5 sedang berjalan di port 3005.

## 3. Cara menjalankan program

### Prasyarat

- Rust dan Cargo, ditambah target WebAssembly: `rustup target add wasm32-unknown-unknown`
- `wasm-pack`
- Perangkat build C/C++ untuk platform kamu

Panduan pemasangan lengkap: [`starter1/docs/PANDUAN_INSTALASI.md`](starter1/docs/PANDUAN_INSTALASI.md).

### Cara A: semua level sekaligus (Windows PowerShell)

Dari folder akar repo:

```powershell
.\run_all.ps1            # kompilasi WASM bila belum ada, lalu jalankan semua server
.\run_all.ps1 -Build     # paksa kompilasi ulang WASM semua level
.\run_all.ps1 -NoBrowser # jangan buka peramban otomatis
.\run_all.ps1 -Stop      # hentikan server di port 3001-3005
```

Tiap server dibuka di jendela PowerShell sendiri. Tunggu sampai semua jendela menampilkan
`Server berjalan di http://localhost:<port>`, lalu buka http://localhost:3001. Kompilasi pertama bisa
makan beberapa menit.

Jika PowerShell menolak menjalankan skrip, izinkan sementara untuk sesi itu saja:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
```

### Cara B: satu level saja (semua sistem operasi)

Ulangi untuk level yang dibutuhkan, masing-masing di terminal sendiri. Contoh Lantai 4:

```bash
cd starter4/game_wasm
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
VECTOR_VALLEY_PORT=3004 cargo run --locked
```

Di PowerShell:

```powershell
cd starter4\game_wasm
wasm-pack build --target web --out-dir ..\public\pkg
cd ..\server
$env:VECTOR_VALLEY_PORT='3004'; cargo run --locked
```

Ganti `starter4` dan port untuk level lain. Starter 1 dijalankan dengan `cargo run` (tanpa `--locked`).
Biarkan proses server tetap berjalan selama bermain. Hentikan dengan `Ctrl + C`.

### Konfigurasi

| Pengaturan | Nilai bawaan | Cara mengubah |
| :--- | :--- | :--- |
| Port server | 3001 sampai 3005 sesuai level | Variabel lingkungan `VECTOR_VALLEY_PORT` |
| Database | `starterN/server/game.db` (dibuat otomatis saat server pertama jalan) | Hapus file ini untuk mengulang dari nol |
| Masa berlaku sesi | 8 jam | Konstanta `SESSION_TTL` di `server/src/main.rs` |
| Folder statis | `starterN/public` | Dilayani langsung dari disk, jadi mengubah HTML/JS cukup memuat ulang peramban |

Berkas `server/game.db` dan `public/pkg/` tidak ikut Git (lihat `.gitignore`).

## 4. Akun uji coba

Tidak ada akun yang sudah dibuat sebelumnya di database. Akun dibuat saat login pertama. Contoh akun uji
yang tercantum di README tiap level:

| Level | Nama pengguna | Kata sandi |
| :--- | :--- | :--- |
| Lantai 1 | `uji-vector` | `Vector-Uji-2026!` |
| Lantai 2 | `uji-sprint02` | `Vector-Uji-02!` |
| Lantai 3 | `uji-sprint03` | `Vector-Uji-03!` |
| Lantai 4 | `uji-sprint04` | `Vector-Uji-04!` |
| Lantai 5 | `uji-sprint05` | `Vector-Uji-05!` |

Catatan:

- Ini hanya contoh untuk pengujian lokal. Jangan memakai kata sandi akun pribadi.
- Jika nama contoh sudah terdaftar dengan kata sandi lain, pakai nama pengguna baru yang unik.
- Pakai nama pengguna dan kata sandi **yang sama** saat login ulang untuk memeriksa progres.
- Untuk menguji alur antar level, buat akun dengan nama yang sama di tiap level, misalnya NIM kamu.

## 5. Cara menguji bahwa login dan progres bekerja

1. Login dengan akun baru, lalu kerjakan sesuatu yang tersimpan (selesaikan panel basement di
   Lantai 4 atau tingkat menara di Lantai 5).
2. Catat indikatornya: `4/4 panel` di Lantai 4 atau `3/3 tingkat` di Lantai 5.
3. Hentikan server dengan `Ctrl + C`, lalu jalankan lagi (`cargo run --locked` dari folder `server`).
4. Muat ulang halaman, login dengan akun yang sama, dan periksa indikator tadi. Nilainya harus sama,
   karena progres dibaca dari `game.db`.

## 6. Pemecahan masalah

| Gejala | Penyebab / solusi |
| :--- | :--- |
| `AddrInUse` / "Gagal membuka port" saat `cargo run` | Port sudah dipakai server lain. Jalankan `.\run_all.ps1 -Stop`, tutup jendela server lama, atau ganti `VECTOR_VALLEY_PORT`. |
| Pesan galat saat menekan tombol login (WASM tidak termuat) | Folder `public/pkg` belum ada. Jalankan `wasm-pack build` di `game_wasm/` atau `.\run_all.ps1 -Build`. |
| "Kata sandi untuk akun ini salah." | Nama pengguna sudah terdaftar dengan kata sandi lain. Pakai kata sandi yang benar atau nama pengguna baru. |
| "Sesi berakhir. Muat ulang halaman dan login kembali." | Sesi 8 jam habis atau server dimulai ulang. Muat ulang halaman dan login lagi. |
| Diminta login ulang setelah pindah level | Normal. Hanya nama pengguna yang dibawa lewat URL. |
| Portal membuka halaman kosong | Server level tujuan belum berjalan di port-nya. |
| Tangga ke Lantai 5 tidak membawa ke menara | Pastikan keempat panel B1-B4 terverifikasi dan server Lantai 5 sudah berjalan di port 3005. |
| Progres hilang | Cek apakah `server/game.db` dihapus atau kamu login dengan nama pengguna yang berbeda. |