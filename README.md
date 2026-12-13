# Vector Valley - Integrasi Starter 1, 2, dan 3

Repositori ini berisi tiga level game Vector Valley (Rust + WebAssembly, Axum, SQLite).
Setiap level berdiri sendiri dengan server, database `game.db`, dan sesi login sendiri.
Pemain berpindah antar level lewat **portal**.

| Level | Folder | Materi | Port | Alamat |
| :--- | :--- | :--- | :--- | :--- |
| Lantai 1 | `starter1/` | Bab 3 - Vektor Euclidean | **3001** | http://localhost:3001 |
| Lantai 2 | `starter2/` | Bab 4 - Basis & ruang vektor | **3002** | http://localhost:3002 |
| Lantai 3 | `starter3/` | Bab 5 - Rantai Markov | **3003** | http://localhost:3003 |

Detail tiap level ada di `starterN/README.md`. Prasyarat (Rust, target `wasm32-unknown-unknown`,
`wasm-pack`, C/C++ build tools) ada di [`starter1/docs/PANDUAN_INSTALASI.md`](starter1/docs/PANDUAN_INSTALASI.md).

---

## Cara menjalankan semua level (Windows)

Dari folder akar repo, di PowerShell:

```powershell
.\run_all.ps1            # kompilasi WASM bila belum ada, lalu jalankan 3 server
.\run_all.ps1 -Build     # paksa kompilasi ulang WASM semua level
.\run_all.ps1 -NoBrowser # jangan buka peramban otomatis
.\run_all.ps1 -Stop      # hentikan server di port 3001-3003
```

Jika PowerShell menolak menjalankan skrip, izinkan sementara untuk sesi ini:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
```

Kompilasi pertama bisa memakan beberapa menit. Tunggu sampai ketiga jendela server
menampilkan `Server berjalan di http://localhost:<port>`.

## Cara menjalankan manual (macOS / Linux / tanpa skrip)

Ulangi untuk tiap level, masing-masing di terminal sendiri:

```bash
cd starter1/game_wasm
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
VECTOR_VALLEY_PORT=3001 cargo run
```

Ganti `starter1` dan port untuk level lain (`starter2` -> 3002, `starter3` -> 3003).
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

  Jangan menyamakan nama ini; sesi level lain akan saling menimpa.
- Starter 1 sudah membaca `?user=` dan mengisi kolom nama pengguna otomatis. Agar hal yang sama
  berlaku di Starter 2 dan 3, `public/index.html` masing-masing perlu membaca parameter tersebut
  dengan cara yang sama (lihat `starter1/public/index.html`, bagian `userFromUrl`).

---

## Pemecahan masalah

| Gejala | Penyebab / solusi |
| :--- | :--- |
| `WASM belum dikompilasi` di halaman login | Jalankan `.\run_all.ps1 -Build` atau `wasm-pack build` manual di `game_wasm/`. |
| Server gagal start: port sudah dipakai | Jalankan `.\run_all.ps1 -Stop`, atau ubah `VECTOR_VALLEY_PORT`. |
| Tombol E tidak bereaksi | Pastikan pemain berada dalam radius 24 piksel dari portal dan progres berhasil disimpan (cek pesan di pojok kanan atas). |
| Portal membuka halaman kosong | Server Starter 2 belum berjalan di port 3002. |
| Diminta login ulang setelah pindah level | Normal: kata sandi tidak dibawa lewat URL. |

## Konvensi commit

`feat(starterN): ...` untuk fitur level, `fix(starterN): ...` untuk perbaikan, dan
`chore(root): ...` untuk berkas di akar repo (skrip, dokumentasi integrasi).