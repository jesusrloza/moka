# moka

Mantiene despierto el equipo desde una cafetera en la barra: Linux con GNOME, Windows y macOS. Como Caffeine, o el modo
Awake de PowerToys, escrita en Rust.

![Ventana de Moka, en claro y oscuro](assets/screenshot.png)

| Modo | Qué hace | Cafetera |
|---|---|---|
| Apagado | Manda la configuración del sistema | Vacía |
| Siempre activo | No suspende por inactividad | Llena, con vapor |
| Por tiempo | Igual, de 1 minuto a 24 horas; luego se apaga solo | Base llena |

«Mantener pantalla encendida» evita además que se atenúe y se bloquee. Sin esa opción, la pantalla se apaga como siempre
pero el equipo sigue trabajando. Se recuerda; el modo no: Moka siempre arranca apagada.

Moka no cambia tus ajustes de energía: le pide al sistema que no suspenda, y el sistema lo retira si Moka se cierra o
falla. Cerrar la tapa, o suspender a mano, sigue suspendiendo el equipo.

| | Cómo lo pide | Dónde guarda su ajuste |
|---|---|---|
| Linux | Inhibidor de sesión de GNOME | `~/.config/moka/config` |
| Windows | `SetThreadExecutionState` | `%LOCALAPPDATA%\moka\config` |
| macOS | `caffeinate`, que viene con el sistema | `~/Library/Application Support/moka/config` |

Se desarrolla y se usa a diario en Ubuntu con GNOME. En Windows y macOS se compila y se prueba de forma automática en cada
cambio, pero está mucho menos usado: si algo falla, abre un issue.

## Instalar

Se compila desde el código, así que hace falta [Rust](https://rustup.rs) en una versión reciente (`rustup update`). Para
actualizar, `git pull` y repite el instalador.

### Linux

| Dependencia | Para qué | Ubuntu y Debian | Fedora |
|---|---|---|---|
| Compilador de C | Compilar | `sudo apt install build-essential` | `sudo dnf install gcc` |
| GNOME | No suspender | Ya viene | Ya viene |
| X11 o XWayland | La ventana | Ya viene | Ya viene |
| Extensión AppIndicator | Icono en la barra | Ubuntu la trae; en Debian, `gnome-shell-extension-appindicator` | `gnome-shell-extension-appindicator` |

```bash
git clone https://github.com/jesusrloza/moka
cd moka
./install.sh
```

Instala el ejecutable en `~/.cargo/bin`, el icono, la entrada del menú de aplicaciones y un servicio de systemd que
arranca la cafetera en cada sesión. En KDE y otros escritorios que no usan la sesión de GNOME el icono sale, pero al
activarla avisa de que el sistema no aceptó el cambio.

### Windows

En PowerShell. Las herramientas de C++ son lo que Rust usa para enlazar:

```powershell
winget install Git.Git Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Abre otra terminal, para que encuentre lo recién instalado:

```powershell
git clone https://github.com/jesusrloza/moka
cd moka
powershell -ExecutionPolicy Bypass -File install.ps1
```

Instala el ejecutable en `%USERPROFILE%\.cargo\bin`, la entrada del menú Inicio y otra en la carpeta de Inicio, que la
arranca en cada sesión. Windows suele esconder los iconos nuevos tras la flecha junto al reloj; arrástralo fuera para
verlo siempre.

### macOS

```bash
xcode-select --install    # compilador y git
git clone https://github.com/jesusrloza/moka
cd moka
./install.sh
```

Instala el ejecutable en `~/.cargo/bin` y un LaunchAgent que la arranca en cada sesión. No crea una app en Aplicaciones: se
maneja desde la barra de menús.

## Controlarla

| Quiero… | Linux | Windows | macOS |
|---|---|---|---|
| Que no arranque con la sesión | `systemctl --user disable moka` | Configuración → Aplicaciones → Inicio | `launchctl disable gui/$UID/lab.moka` |
| Volver a ponerla tras «Salir» | Abrir Moka | Abrir Moka | `moka` en la terminal |
| Ver sus mensajes | `journalctl --user -u moka` | «Salir», y `moka daemon` en la terminal | «Salir», y `moka daemon` en la terminal |
| Desinstalarla | `./uninstall.sh` | `powershell -ExecutionPolicy Bypass -File uninstall.ps1` | `./uninstall.sh` |

Moka no necesita atajo de teclado, porque se maneja desde el icono. Si quieres uno para abrir la ventana:

- **Linux (GNOME)**: Configuración → Teclado → Ver y personalizar atajos → Atajos personalizados, con la orden
  `/home/TU_USUARIO/.cargo/bin/moka`.
- **Windows**: en el menú Inicio, clic derecho en moka → Abrir ubicación del archivo; clic derecho en el acceso directo →
  Propiedades → Tecla de método abreviado.
- **macOS**: en la app Atajos, crea uno con «Ejecutar script de shell» y `~/.cargo/bin/moka`, y asígnale una tecla en sus
  detalles.

## Desarrollo

Son dos piezas del mismo ejecutable: `moka daemon` pone la cafetera y habla con el sistema; `moka` abre la ventana, que le
da órdenes por D-Bus y lo arranca si hace falta. En Windows y macOS no hay bus de la sesión, y el mismo protocolo va por un
socket en la carpeta de Moka.

```bash
cargo test
cargo run              # ventana (y daemon)
```

Para ver qué impide suspender ahora: `gnome-session-inhibit --list` (Linux), `powercfg /requests` como administrador
(Windows) o `pmset -g assertions` (macOS).

Lo propio de cada sistema está en `power.rs`, `tray_linux.rs` y `tray_desktop.rs` (Windows y macOS). Desde Linux se puede
comprobar que compila para los otros dos, sin ejecutarlo:

```bash
rustup target add x86_64-pc-windows-gnu aarch64-apple-darwin
cargo check --target x86_64-pc-windows-gnu
cargo check --target aarch64-apple-darwin
```

En Linux la ventana usa X11 (XWayland) a propósito: así GNOME le pone su propia barra de título. En Wayland tendría que dibujarla
egui, con botones que no son los del sistema.

Los iconos de la barra (`assets/moka-*-symbolic.svg`) solo llevan rellenos: GNOME los recolorea y no respeta los trazos.

Créditos: Atkinson Hyperlegible Next (SIL OFL, `assets/LICENSE-OFL.txt`). Los iconos son propios.

## Licencia

[MIT](LICENSE). La letra incluida tiene la suya: SIL OFL (`assets/LICENSE-OFL.txt`).
