#!/usr/bin/env bash
# Quita moka de tu usuario en Linux o macOS, con sus ajustes.
set -euo pipefail
if [[ "$(uname)" == Darwin ]]; then
  launchctl bootout "gui/$UID/lab.moka" 2>/dev/null || true
  pkill -U "$UID" -f "^$HOME/.cargo/bin/moka daemon$" || true
  rm -f "$HOME/Library/LaunchAgents/lab.moka.plist"
  rm -rf "$HOME/Library/Application Support/moka"
else
  data="${XDG_DATA_HOME:-$HOME/.local/share}"
  systemctl --user disable --now moka || true
  rm -f "$HOME/.config/systemd/user/moka.service" "$data/applications/moka.desktop"
  rm -f "$data/icons/hicolor/scalable/apps/moka.svg"
  rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/moka"
  systemctl --user daemon-reload
fi
cargo uninstall --root "$HOME/.cargo" moka || true
echo "moka is uninstalled."
