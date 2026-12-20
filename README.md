# Vector Valley - Integrasi Starter 1 sampai 5

Repositori ini berisi lima level game Vector Valley (Rust + WebAssembly, Axum, SQLite).
Setiap level berdiri sendiri dengan server, database `game.db`, dan sesi login sendiri.
Pemain berpindah antar level lewat **portal**.

| Level | Folder | Materi | Port | Alamat |
| :--- | :--- | :--- | :--- | :--- |
| Lantai 1 | `starter1/` | Bab 3 - Vektor Euclidean | **3001** | http://localhost:3001 |
| Lantai 2 | `starter2/` | Bab 4 - Basis & ruang vektor | **3002** | http://localhost:3002 |
| Lantai 3 | `starter3/` | Bab 5 - Rantai Markov | **3003** | http://localhost:3003 |
| Lantai 4 | `starter4/` | Pelataran & Laboratorium Matriks (basement B1-B4) | **3004** | http://localhost:3004 |
| Lantai 5 | `starter5/` | Puncak Menara (subruang, transformasi linear, nilai eigen) | **3005** | http://localhost:3005 |

Detail tiap level ada di `starterN/README.md`. Prasyarat (Rust, target `wasm32-unknown-unknown`,
`wasm-pack`, C/C++ build tools) ada di [`starter1/docs/PANDUAN_INSTALASI.md`](starter1/docs/PANDUAN_INSTALASI.md).

**Penjelasan alur login, cara menjalankan, dan akun uji coba ada di [`README_LOGIN.md`](README_LOGIN.md).**

---

## Cara menjalankan semua level (Windows)

Dari folder akar repo, di PowerShell:

```powershell
.\run_all.ps1            # kompilasi WASM bila belum ada, lalu jalankan 5 server
.\run_all.ps1 -Build     # paksa kompilasi ulang WASM semua level
.\run_all.ps1 -NoBrowser # jangan buka peramban otomatis
.\run_all.ps1 -Stop      # hentikan server di port 3001-3005
```

Jika PowerShell menolak menjalankan skrip, izinkan sementara untuk sesi ini:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
```

Kompilasi pertama bisa memakan beberapa menit. Tunggu sampai kelima jendela server
menampilkan `Server berjalan di http://localhost:<port>`.

## Cara menjalankan manual (macOS / Linux / tanpa skrip)

Ulangi untuk tiap level, masing-masing di terminal sendiri:

```bash
cd starter1/game_wasm
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
VECTOR_VALLEY_PORT=3001 cargo run
```

Ganti `starter1` dan port untuk level lain (`starter2` -> 3002, `starter3` -> 3003,
`starter4` -> 3004, `starter5` -> 3005).
Di PowerShell, gunakan `$env:VECTOR_VALLEY_PORT='3002'; cargo run --locked`.

---

## Alur pindah level (Starter 1 -> Starter 2)

1. Buka http://localhost:3001, login, lalu jalan ke **portal bercahaya** di ujung kanan-bawah peta.
2. HUD menampilkan jarak ke portal secara real-time: `||p_portal - p_pemain||` (vektor posisi dan norma Euclidean, Bab 3).
3. Saat jaraknya <= 24 piksel muncul prompt **"Tekan E untuk masuk ke Menara Lantai 2"**.
   Di layar sentuh, gunakan tombol **E** di sisi kanan.
4. Progres disimpan otomatis ke `starter1/server/game.db`, lalu peramban berpindah ke
   `http://<host>:3002/?user=<username>`.

### Tentang "oper sesi" lewat URL

- Hanya **username** yang dibawa lewat parameter `?user=`. Kata sandi **tidak** dikirim lewat URL
  (demi keamanan), jadi pemain tetap mengetik kata sandi di level tujuan.
- Tiap level punya database dan penyimpanan sesi di memori sendiri, sehingga login satu level tidak
  otomatis berlaku di level lain.
- Cookie sesi dibagi antar port pada host yang sama, maka tiap level memakai nama cookie berbeda:

  | Level | Nama cookie |
  | :--- | :--- |
  | starter1 | `vector_valley_session_starter1` |
  | starter2 | `vector_valley_session` |
  | starter3 | `vector_valley_session_sprint03_student` |
  | starter4 | `vector_valley_session_sprint04` |
  | starter5 | `vector_valley_session_sprint05_student` |

  Jangan menyamakan nama ini; sesi level lain akan saling menimpa.
- Kelima level sudah membaca `?user=` dan mengisi kolom nama pengguna otomatis
  (lihat `public/index.html` tiap level, misalnya `userFromUrl` di `starter1` atau `urlUser` di `starter4`).
- Login pertama dengan nama pengguna baru otomatis membuat akun di level tersebut. Detail alur login,
  pesan galat, dan akun uji coba ada di [`README_LOGIN.md`](README_LOGIN.md).

## Alur pindah level lainnya

| Dari | Ke | Cara |
| :--- | :--- | :--- |
| Lantai 2 | Lantai 1 dan 3 | Portal L1 dan L3 di peta (portal L3 butuh jembatan selesai) |
| Lantai 3 | Lantai 2 | Portal, atau tombol pintasan ke Lantai 1, 2, dan 4 |
| Lantai 4 | Lantai 3 | Portal di pelataran |
| Lantai 4 | Lantai 5 | Selesaikan B1-B4, lalu tangga di kanan B4 (server Lantai 5 harus menyala) |
| Lantai 5 | Lantai 4 dan 1 | Tombol pintasan "Kembali ke Lantai 4" dan "Pintasan ke Lantai 1" |

---

## Pemecahan masalah

| Gejala | Penyebab / solusi |
| :--- | :--- |
| `WASM belum dikompilasi` di halaman login | Jalankan `.\run_all.ps1 -Build` atau `wasm-pack build` manual di `game_wasm/`. |
| Server gagal start: port sudah dipakai | Jalankan `.\run_all.ps1 -Stop`, atau ubah `VECTOR_VALLEY_PORT`. |
| Tombol E tidak bereaksi | Pastikan pemain berada dalam radius 24 piksel dari portal dan progres berhasil disimpan (cek pesan di pojok kanan atas). |
| Portal membuka halaman kosong | Server level tujuan belum berjalan di port-nya (3001-3005). |
| `AddrInUse` saat `cargo run` | Port masih dipakai server lama. Jalankan `.\run_all.ps1 -Stop` lalu ulangi. |
| Diminta login ulang setelah pindah level | Normal: kata sandi tidak dibawa lewat URL. |

## Konvensi commit

`feat(starterN): ...` untuk fitur level, `fix(starterN): ...` untuk perbaikan, dan
`chore(root): ...` untuk berkas di akar repo (skrip, dokumentasi integrasi).