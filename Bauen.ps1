# Windows x64, PowerShell 7, Rust GNU 1.101.0, WiX 7.0.1 und WixToolset.UI.wixext
param([string]$Rustc="rustc.exe")
$ErrorActionPreference="Stop"
function Test-Bauschritt([string]$Name) {
    if ($LASTEXITCODE -ne 0) { throw "$Name fehlgeschlagen (Code $LASTEXITCODE)" }
}
$Rustc=(Get-Command $Rustc -CommandType Application).Source
$sysroot=(& $Rustc --print sysroot)
Test-Bauschritt "Rust"
$lld=Join-Path $sysroot "lib\rustlib\x86_64-pc-windows-gnu\bin\rust-lld.exe"
if (!(Test-Path -LiteralPath $lld)) {throw "Bitte die Rust-Toolchain x86_64-pc-windows-gnu verwenden."}
$ziel=Join-Path $PSScriptRoot ("Build-"+[guid]::NewGuid().ToString("N").Substring(0,8))
New-Item -ItemType Directory -Path $ziel | Out-Null
Get-ChildItem -LiteralPath $PSScriptRoot -File | Copy-Item -Destination $ziel
Push-Location $ziel
try {
    & $lld -flavor link /lib /def:gdiplus.def /machine:x64 /out:libgdiplus.a
    Test-Bauschritt "Windows-Importbibliothek"
    & $Rustc --edition=2021 -L . -C opt-level=2 resources.rs -o resources.exe
    Test-Bauschritt "Ressourcencompiler"
    .\resources.exe
    Test-Bauschritt "Ressourcen"
    & $Rustc --edition=2021 -L . --test -C link-arg=zeit.o main.rs -o Tests.exe
    Test-Bauschritt "Testbuild"
    .\Tests.exe --test-threads=1
    Test-Bauschritt "Funktionstests"
    & $Rustc --edition=2021 -L . -C opt-level=2 -C strip=symbols -C link-arg=zeit.o main.rs -o SaarOSS-Arbeitszeit.exe
    Test-Bauschritt "Programm"
    $msi="SaarOSS-Arbeitszeit-1.1.1-x64.msi"
    wix build -arch x64 -ext WixToolset.UI.wixext -culture de-DE -pdbtype none -o $msi setup.wxs
    Test-Bauschritt "MSI"
    wix msi decompile -x Kontrolle -o Kontrolle.wxs $msi
    Test-Bauschritt "MSI-Entpacken"
    $dateien=@{Exe="SaarOSS-Arbeitszeit.exe";Licence="COPYING.txt";Manual="Anleitung.txt";RustNotices="COPYRIGHT-library.html"}
    foreach ($id in $dateien.Keys){
        if ((Get-FileHash -LiteralPath "Kontrolle\File\$id").Hash -ne (Get-FileHash -LiteralPath $dateien[$id]).Hash){throw "MSI-Inhalt weicht ab: $id"}
    }
    $h=(Get-FileHash -LiteralPath $msi -Algorithm SHA256).Hash.ToLowerInvariant()
    "$h  $msi" | Set-Content -LiteralPath "$msi.sha256" -Encoding ascii
    Write-Output "Geprueft: $ziel\$msi"
} finally { Pop-Location }

