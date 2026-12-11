# Łatka PL dla Arke (Krzysztof, 11.12.2026).
# Pilnuje, żeby zainstalowany Arke miał polski język i nasze zmiany menu, także po oficjalnej
# aktualizacji. Uruchamiane przez zadanie Harmonogramu "Arke - latka PL" (logowanie + co godzinę).
#
# Co robi:
#  1. Porównuje skrót zainstalowanego arke.exe ze stan.json. Ten sam = łatka jest, koniec.
#  2. Inny (przyszła aktualizacja Arke): bierze źródła tej wersji (git archive v<wersja>) do
#     zrodla-<wersja>, nakłada kod.patch, wstawia polskie teksty (wstaw-polski.py + pl.json),
#     buduje (cargo, wspólny katalog target repo) i podmienia arke.exe.
#  3. Działający Arke nie jest zamykany: stary plik dostaje nazwę arke.exe.stara, nowy działa
#     od następnego uruchomienia.
# Ustawienia Arke (%APPDATA%\Arke\settings.json) są poza programem, aktualizacje ich nie ruszają.
#
# -Wymus: buduje i instaluje nawet przy zgodnym skrócie. -Zrodla <folder>: buduje z gotowego
# folderu źródeł (np. repo), bez git archive i bez nakładania łatki.

param([switch]$Wymus, [string]$Zrodla)

# Continue: w PowerShell 5.1 stderr programów (cargo, rustup) przy Stop przerywałby skrypt.
# Błędy programów sprawdzamy po $LASTEXITCODE, polecenia plikowe mają -ErrorAction Stop.
$ErrorActionPreference = 'Continue'
$dir   = $PSScriptRoot
$repo  = (Resolve-Path (Join-Path $dir '..\..')).Path
$exe   = Join-Path $env:LOCALAPPDATA 'Programs\Arke\arke.exe'
$log   = Join-Path $dir 'latka.log'
$stan  = Join-Path $dir 'stan.json'
$lock  = Join-Path $dir 'trwa.lock'

function Log($m) { "$(Get-Date -Format s) $m" | Add-Content -Path $log -Encoding utf8 }

if (-not (Test-Path $exe)) { Log "brak $exe - Arke niezainstalowany"; exit 0 }
if ((Test-Path $lock) -and ((Get-Date) - (Get-Item $lock).LastWriteTime).TotalHours -lt 3) { exit 0 }

$sha = (Get-FileHash $exe -Algorithm SHA256).Hash
if (-not $Wymus -and (Test-Path $stan)) {
    $s = Get-Content $stan -Raw | ConvertFrom-Json
    if ($s.sha -eq $sha) { exit 0 }
}

$ver = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
        Where-Object DisplayName -eq 'Arke' | Select-Object -First 1).DisplayVersion
if (-not $ver) { Log 'nie znam wersji Arke (rejestr)'; exit 1 }

Set-Content -Path $lock -Value $PID
try {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    if ($Zrodla) {
        $src = (Resolve-Path $Zrodla).Path
        Log "buduje z $src (Arke $ver)"
    } else {
        $src = Join-Path $dir "zrodla-$ver"
        Log "Arke $ver bez latki - pobieram zrodla v$ver"
        git -C $repo fetch origin --tags --quiet
        if ($LASTEXITCODE -ne 0) { throw 'git fetch nie powiodl sie' }
        if (Test-Path $src) { throw "folder $src juz istnieje - usun go do kosza i ponow" }
        New-Item -ItemType Directory -Path $src -ErrorAction Stop | Out-Null
        $tar = Join-Path $dir "zrodla-$ver.tar"
        git -C $repo archive --format=tar -o $tar "v$ver"
        if ($LASTEXITCODE -ne 0) { throw "brak tagu v$ver" }
        tar -xf $tar -C $src
        Remove-Item -LiteralPath $tar
        Push-Location $src
        try {
            git apply --whitespace=nowarn (Join-Path $dir 'kod.patch')
            if ($LASTEXITCODE -ne 0) { throw 'kod.patch nie pasuje do nowej wersji - latke trzeba odswiezyc' }
            python (Join-Path $dir 'wstaw-polski.py') 2>&1 | Out-File -Append -FilePath $log -Encoding utf8
            if ($LASTEXITCODE -ne 0) { throw 'wstaw-polski.py nie powiodl sie' }
        } finally { Pop-Location }
    }

    $channel = (Select-String -Path (Join-Path $src 'rust-toolchain.toml') -Pattern '^channel\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
    $env:RUSTUP_TOOLCHAIN = "$channel-x86_64-pc-windows-msvc"
    rustup toolchain install $env:RUSTUP_TOOLCHAIN --profile minimal 2>&1 | Out-File -Append -FilePath $log -Encoding utf8
    if ($LASTEXITCODE -ne 0) { throw 'rustup nie powiodl sie' }
    $env:CARGO_TARGET_DIR = Join-Path $repo 'target'
    Log "cargo build ($env:RUSTUP_TOOLCHAIN)"
    Push-Location $src
    try {
        cargo build --release --bin arke 2>&1 | Out-File -Append -FilePath $log -Encoding utf8
        if ($LASTEXITCODE -ne 0) { throw 'cargo build nie powiodl sie (szczegoly wyzej w logu)' }
    } finally { Pop-Location }

    $built = Join-Path $env:CARGO_TARGET_DIR 'release\arke.exe'
    $old = "$exe.stara"
    if (Test-Path $old) { Remove-Item -LiteralPath $old -ErrorAction Stop }
    Rename-Item -LiteralPath $exe -NewName 'arke.exe.stara' -ErrorAction Stop
    Copy-Item -LiteralPath $built -Destination $exe -ErrorAction Stop
    $new = (Get-FileHash $exe -Algorithm SHA256).Hash
    @{ wersja = $ver; sha = $new; kiedy = (Get-Date -Format s); zrodla = $src } |
        ConvertTo-Json | Set-Content -Path $stan -Encoding utf8
    Log "zainstalowano latke PL na Arke $ver (sha $new); dziala od nastepnego uruchomienia Arke"
} catch {
    Log "BLAD: $_"
    exit 1
} finally {
    Remove-Item -LiteralPath $lock -ErrorAction SilentlyContinue
}
