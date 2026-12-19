<#
.SYNOPSIS
  Menjalankan ketiga level Vector Valley sekaligus (Windows PowerShell).

.DESCRIPTION
  Starter 1 -> http://localhost:3001  (Lantai 1, Bab 3)
  Starter 2 -> http://localhost:3002  (Lantai 2, Bab 4)
  Starter 3 -> http://localhost:3003  (Lantai 3, Bab 5)
  Starter 4 -> http://localhost:3004  (Lantai 4, Laboratorium Matriks)
  Starter 5 -> http://localhost:3005  (Lantai 5, Puncak Menara)

  Setiap server dijalankan di jendela PowerShell sendiri. Port diatur lewat
  variabel lingkungan VECTOR_VALLEY_PORT.

.PARAMETER Build
  Paksa kompilasi ulang WASM (wasm-pack) untuk semua level.
  Tanpa opsi ini, WASM hanya dikompilasi jika folder public/pkg belum ada.

.PARAMETER NoBrowser
  Jangan membuka peramban otomatis.

.PARAMETER Stop
  Hentikan server yang sedang berjalan di port 3001-3005, lalu keluar.

.EXAMPLE
  .\run_all.ps1
  .\run_all.ps1 -Build
  .\run_all.ps1 -Stop
#>
param(
    [switch]$Build,
    [switch]$NoBrowser,
    [switch]$Stop
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot

$levels = @(
    @{ Name = 'starter1'; Port = 3001; CargoArgs = 'run' },
    @{ Name = 'starter2'; Port = 3002; CargoArgs = 'run --locked' },
    @{ Name = 'starter3'; Port = 3003; CargoArgs = 'run --locked' },
    @{ Name = 'starter4'; Port = 3004; CargoArgs = 'run --locked' },
    @{ Name = 'starter5'; Port = 3005; CargoArgs = 'run --locked' }
)

if ($Stop) {
    foreach ($level in $levels) {
        $conns = Get-NetTCPConnection -LocalPort $level.Port -State Listen -ErrorAction SilentlyContinue
        foreach ($conn in $conns) {
            Stop-Process -Id $conn.OwningProcess -Force -ErrorAction SilentlyContinue
            Write-Host "Berhenti: $($level.Name) (port $($level.Port), PID $($conn.OwningProcess))"
        }
    }
    return
}

foreach ($tool in @('cargo', 'wasm-pack')) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        throw "'$tool' tidak ditemukan. Pasang dulu sesuai starter1/docs/PANDUAN_INSTALASI.md."
    }
}

# 1) Kompilasi WASM bila perlu
foreach ($level in $levels) {
    $dir = Join-Path $root $level.Name
    $pkg = Join-Path $dir 'public\pkg'
    if ($Build -or -not (Test-Path $pkg)) {
        Write-Host "[$($level.Name)] wasm-pack build ..."
        Push-Location (Join-Path $dir 'game_wasm')
        try {
            wasm-pack build --target web --out-dir ../public/pkg
            if ($LASTEXITCODE -ne 0) { throw "wasm-pack gagal untuk $($level.Name)" }
        }
        finally {
            Pop-Location
        }
    }
    else {
        Write-Host "[$($level.Name)] public/pkg sudah ada, lewati build (pakai -Build untuk memaksa)."
    }
}

# 2) Jalankan tiap server di jendela PowerShell terpisah
foreach ($level in $levels) {
    $serverDir = Join-Path (Join-Path $root $level.Name) 'server'
    $cmd = "`$env:VECTOR_VALLEY_PORT='$($level.Port)'; `$Host.UI.RawUI.WindowTitle='$($level.Name) :$($level.Port)'; cargo $($level.CargoArgs)"
    Start-Process -FilePath 'powershell' -WorkingDirectory $serverDir -ArgumentList @('-NoExit', '-Command', $cmd)
    Write-Host "[$($level.Name)] server dijalankan di http://localhost:$($level.Port)"
}

Write-Host ''
Write-Host 'Kompilasi pertama bisa memakan beberapa menit. Tunggu sampai tiap jendela menampilkan "Server berjalan".'
Write-Host 'Mulai bermain di http://localhost:3001 . Hentikan semua server dengan: .\run_all.ps1 -Stop'

if (-not $NoBrowser) {
    Start-Sleep -Seconds 5
    Start-Process 'http://localhost:3001'
}