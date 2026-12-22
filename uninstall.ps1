# Quita moka de tu usuario en Windows.
$bin = "$env:USERPROFILE\.cargo\bin\moka.exe"
Get-Process moka -ErrorAction SilentlyContinue | Where-Object Path -eq $bin | Stop-Process -Force -PassThru | Wait-Process
foreach ($folder in 'Programs', 'Startup') {
    Remove-Item (Join-Path ([Environment]::GetFolderPath($folder)) 'moka.lnk') -ErrorAction SilentlyContinue
}
cargo uninstall --root "$env:USERPROFILE\.cargo" moka
Write-Host "moka desinstalado. Para borrar tambien sus datos: Remove-Item -Recurse $env:LOCALAPPDATA\moka"
