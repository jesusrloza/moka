#!/usr/bin/env bash
# Instala Moka en Linux o macOS para tu usuario y la arranca; repítelo para actualizar. En Windows: install.ps1
set -euo pipefail
cd "$(dirname "$0")"
bin="$HOME/.cargo/bin/moka"
cargo install --locked --path . --root "$HOME/.cargo"

if [[ "$(uname)" == Darwin ]]; then
  agent="$HOME/Library/LaunchAgents/lab.moka.plist"
  mkdir -p "$(dirname "$agent")"
  cat > "$agent" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>lab.moka</string>
  <key>ProgramArguments</key><array><string>$bin</string><string>daemon</string></array>
  <key>RunAtLoad</key><true/>
  <key>LimitLoadToSessionType</key><string>Aqua</string>
</dict>
</plist>
PLIST
  launchctl bootout "gui/$UID/lab.moka" 2>/dev/null || true
  # También una arrancada a mano, que impediría arrancar esta.
  pkill -U "$UID" -f "^$bin daemon$" || true
  launchctl bootstrap "gui/$UID" "$agent"
  echo "Listo: busca la cafetera en la barra de menús."
  exit
fi

data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm644 assets/moka.svg "$data/icons/hicolor/scalable/apps/moka.svg"
# GNOME solo relee los iconos si cambia la fecha de esta carpeta.
touch "$data/icons/hicolor"
install -Dm644 moka.desktop "$data/applications/moka.desktop"
# La sesión gráfica no siempre tiene ~/.cargo/bin en el PATH.
sed -i "s|^Exec=.*|Exec=\"$bin\"|" "$data/applications/moka.desktop"
install -Dm644 moka.service "$HOME/.config/systemd/user/moka.service"
systemctl --user daemon-reload
systemctl --user enable moka
systemctl --user restart moka
echo "Listo: busca la cafetera en la barra superior."
