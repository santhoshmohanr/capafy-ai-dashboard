#!/usr/bin/env bash
set -euo pipefail

# Run as your normal user from the Rust backend directory.
[[ $EUID -ne 0 ]] || { echo 'Run without sudo; the script requests sudo when needed.'; exit 1; }
[[ -f Cargo.toml && -f .env ]] || { echo 'Run from the backend directory containing Cargo.toml and .env'; exit 1; }
command -v cargo >/dev/null
APP_DIR=/opt/capafy
SERVICE=capafy
RUN_USER=$(id -un)
RUN_GROUP=$(id -gn)

# Override BIN_NAME if Cargo.toml uses a different binary name.
BIN_NAME=${BIN_NAME:-$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; d=json.load(sys.stdin); p=[p for p in d["packages"] if p["id"] in d["workspace_default_members"]]; b=[t["name"] for x in p for t in x["targets"] if "bin" in t["kind"]]; sys.exit("Set BIN_NAME explicitly: multiple or no binaries") if len(b)!=1 else print(b[0])')}
TARGET_DIR=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
cargo build --release --bin "$BIN_NAME"
[[ -x "$TARGET_DIR/release/$BIN_NAME" ]]

sudo install -d -m 0755 "$APP_DIR"
sudo install -d -m 0700 -o "$RUN_USER" -g "$RUN_GROUP" "$APP_DIR/data"
# Stop the installed service before replacing its executable.
if sudo systemctl is-active --quiet "$SERVICE.service"; then
  sudo systemctl stop "$SERVICE.service"
fi
sudo install -m 0755 "$TARGET_DIR/release/$BIN_NAME" "$APP_DIR/capafy-server"
# Keep existing installed state; seed it only on first installation.
if [[ -f data/state.json ]] && ! sudo test -e "$APP_DIR/data/state.json"; then
  sudo install -m 0600 -o "$RUN_USER" -g "$RUN_GROUP" data/state.json "$APP_DIR/data/state.json"
fi
# systemd reads this file directly; do not source it as shell code.
sudo install -d -m 0700 /etc/capafy
sudo install -m 0600 .env /etc/capafy/capafy.env

sudo tee /etc/systemd/system/capafy.service >/dev/null <<UNIT
[Unit]
Description=Capafy Rust AI Dashboard Backend
Wants=network-online.target
After=network-online.target

[Service]
Type=simple
User=$RUN_USER
Group=$RUN_GROUP
WorkingDirectory=$APP_DIR
EnvironmentFile=/etc/capafy/capafy.env
ExecStart=$APP_DIR/capafy-server
Restart=on-failure
RestartSec=5
UMask=0077
NoNewPrivileges=true

[Install]
WantedBy=multi-user.target
UNIT

sudo systemctl daemon-reload
sudo systemctl enable --now capafy.service
sudo systemctl status capafy.service --no-pager
