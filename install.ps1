# Instala moka en Windows para tu usuario y lo arranca; repitelo para actualizar. En Linux y macOS: install.sh
# Sin acentos: Windows PowerShell 5 los leeria mal.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$bin = "$env:USERPROFILE\.cargo\bin\moka.exe"
$data = "$env:LOCALAPPDATA\moka"
# Windows no deja sustituir un programa en marcha.
Get-Process moka -ErrorAction SilentlyContinue | Where-Object Path -eq $bin | Stop-Process -Force -PassThru | Wait-Process
cargo install --locked --path . --root "$env:USERPROFILE\.cargo"
if ($LASTEXITCODE -ne 0) { throw 'cargo install ha fallado' }
New-Item -ItemType Directory -Force $data | Out-Null
Copy-Item assets\moka.ico $data

$shell = New-Object -ComObject WScript.Shell
function New-Link($folder, $arguments) {
    $link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath($folder)) 'moka.lnk'))
    $link.TargetPath = $bin
    $link.Arguments = $arguments
    $link.IconLocation = "$data\moka.ico"
    $link.Save()
}
New-Link Programs ''        # menu Inicio
New-Link Startup 'daemon'   # al iniciar sesion
Start-Process $bin daemon

Write-Host 'Done: look for the coffee pot next to the clock, maybe behind the hidden icons arrow.'
