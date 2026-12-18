#!/usr/bin/env bash
# Everyday tasks in one place.   Usage: scripts/dev.sh <command> [args]
#
#   setup               install tooling, create .env, install git hooks
#   build [cargo args]  build the web app (if any) and the firmware, e.g. build --release
#   flash [--release]   build, flash and open the serial monitor (port is auto-detected;
#                       ESPFLASH_PORT=COM3 pins one)
#   monitor             serial monitor only
#   ports               list the serial ports espflash recognises as ESP32 boards
#   ota [host]          build --release and update a running board over Wi-Fi (default host: <project>.local)
#   check               what CI runs: fmt, clippy -D warnings, release build
#   init <name> [owner/repo]   rename the template for your project
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FIRMWARE_DIR="$ROOT/firmware"
WEB_DIR="$ROOT/web"
PROJECT="$(sed -n 's/^name = "\(.*\)"/\1/p' "$FIRMWARE_DIR/Cargo.toml" | head -n1)"
TARGET_TRIPLE="xtensa-esp32-espidf"

# ── environment ─────────────────────────────────────────────────────────────────────────────
# Everything builds inside the project: firmware/target (Rust output) and firmware/.embuild
# (ESP-IDF + toolchains, see firmware/.cargo/config.toml). Both are git-ignored. Override with
# CARGO_TARGET_DIR / ESP_IDF_TOOLS_INSTALL_DIR if you want them elsewhere.
TARGET_DIR="${CARGO_TARGET_DIR:-$FIRMWARE_DIR/target}"

need() {
  command -v "$1" >/dev/null 2>&1 || { echo "❌ '$1' not found. $2" >&2; exit 1; }
}

# ── commands ────────────────────────────────────────────────────────────────────────────────
# Build the Svelte app that the firmware embeds (feature `web`). Skipped when web/ is absent.
build_web() {
  [ -f "$WEB_DIR/package.json" ] || return 0
  need bun "Install Bun: https://bun.sh (or delete web/ and the \`web\` feature)"
  echo "🌐 Building web app"
  (cd "$WEB_DIR" && bun install --frozen-lockfile && bun run build)
}

cmd_setup() {
  need rustup "Install Rust from https://rustup.rs"
  need cargo  "Install Rust from https://rustup.rs"
  local pair bin pkg token
  for pair in espup:espup ldproxy:ldproxy espflash:espflash cog:cocogitto; do
    bin="${pair%%:*}"; pkg="${pair##*:}"
    command -v "$bin" >/dev/null 2>&1 || { echo "📦 Installing $bin..."; cargo install "$pkg" --locked; }
  done
  if ! rustup toolchain list | grep -q '^esp'; then
    echo "📦 Installing the esp Rust toolchain (espup)..."
    espup install
    echo "ℹ️  On Linux/macOS run: source ~/export-esp.sh (add it to your shell profile)"
  fi
  command -v gitleaks >/dev/null 2>&1 || echo "⚠️  gitleaks not found (optional, used by pre-commit): winget install gitleaks | brew install gitleaks"
  if [ -d "$WEB_DIR" ] && ! command -v bun >/dev/null 2>&1; then echo "⚠️  bun not found (needed for web/): https://bun.sh"; fi
  if [ ! -f "$ROOT/.env" ]; then
    cp "$ROOT/.env.example" "$ROOT/.env"
    # Random per-project OTA secret instead of the public placeholder.
    token="$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
    sed -i "s/^OTA_TOKEN=change-me$/OTA_TOKEN=$token/" "$ROOT/.env"
    echo "📝 Created .env from .env.example (with a random OTA_TOKEN), edit the rest."
  fi
  echo "🪝 Installing git hooks (cargo-husky)..."
  (cd "$ROOT" && cargo test --quiet)
  echo "✅ Setup complete. Next: scripts/dev.sh flash"
}

cmd_build() {
  build_web
  cd "$FIRMWARE_DIR"
  echo "🔨 Building $PROJECT (target dir: $TARGET_DIR)"
  cargo build "$@"
}

cmd_flash() {
  need espflash "Run scripts/dev.sh setup"
  local profile=debug arg
  for arg in "$@"; do [ "$arg" = "--release" ] && profile=release; done
  cmd_build "$@"
  echo "⚡ Flashing to hardware..."
  # No --port: espflash picks the board by USB id (CP210x, CH340/CH9102, FTDI, native USB) and asks
  # if several are connected.
  espflash flash --monitor --partition-table "$FIRMWARE_DIR/partitions.csv" "$TARGET_DIR/$TARGET_TRIPLE/$profile/$PROJECT"
}

cmd_monitor() {
  need espflash "Run scripts/dev.sh setup"
  echo "🔍 Connecting to serial monitor (Ctrl+C to quit)..."
  espflash monitor
}

cmd_ports() {
  need espflash "Run scripts/dev.sh setup"
  espflash list-ports
}

# Over-the-air update: build, make an app-only image, POST it to the running board.
cmd_ota() {
  need espflash "Run scripts/dev.sh setup"
  need curl "Install curl"
  local host="${1:-$PROJECT.local}" token image
  token="${OTA_TOKEN:-$(sed -n 's/^OTA_TOKEN=//p' "$ROOT/.env" 2>/dev/null | head -n1 | tr -d "\"'\r")}"
  if [ -z "$token" ] || [ "$token" = "change-me" ]; then
    echo "❌ OTA_TOKEN is empty or the placeholder. Run scripts/dev.sh setup (or set it in .env), flash once over USB, then retry." >&2
    exit 1
  fi
  cmd_build --release
  image="$TARGET_DIR/$TARGET_TRIPLE/release/$PROJECT.ota.bin"
  espflash save-image --chip "${CHIP:-esp32}" --partition-table "$FIRMWARE_DIR/partitions.csv" \
    "$TARGET_DIR/$TARGET_TRIPLE/release/$PROJECT" "$image"
  echo "📡 Uploading $(wc -c < "$image") bytes to http://$host/api/ota"
  curl --fail-with-body -sS -X POST -H "X-OTA-Token: $token" -H "Content-Type: application/octet-stream" \
    --data-binary @"$image" "http://$host/api/ota"
  echo
  echo "✅ Board is rebooting into the new firmware."
}

cmd_check() {
  if [ -f "$WEB_DIR/package.json" ]; then
    need bun "Install Bun: https://bun.sh"
    echo "🌐 Type-checking web app"
    (cd "$WEB_DIR" && bun install --frozen-lockfile && bun run check)
  fi
  build_web
  cd "$FIRMWARE_DIR"
  echo "🧼 cargo fmt --check"
  cargo fmt --all -- --check
  echo "🧹 cargo clippy"
  cargo clippy --all-targets -- -D warnings
  echo "🔨 cargo build --release"
  cargo build --release
  echo "✅ All checks passed"
}

cmd_init() {
  local name="${1:?usage: scripts/dev.sh init <project-name> [owner/repo]}" repo="${2:-}"
  local old="iotemplate" old_repo="shba007/iotemplate" files f
  [[ "$name" =~ ^[a-z][a-z0-9-]*$ ]] || { echo "❌ name must be lowercase letters, digits or - (it becomes the mDNS hostname)" >&2; exit 1; }

  files=$(cd "$ROOT" && git ls-files 2>/dev/null | grep -vE '\.(png|webp|jpg|ico)$|(^|/)Cargo\.lock$' || true)
  [ -n "$files" ] || files=$(cd "$ROOT" && find . -type f -not -path './.git/*' -not -path '*/target/*' -not -path '*/node_modules/*' -not -path '*/dist/*' | sed 's|^\./||' | grep -vE '\.(png|webp|jpg|ico)$|(^|/)Cargo\.lock$')
  while IFS= read -r f; do
    [ -f "$ROOT/$f" ] || continue
    [ -n "$repo" ] && sed -i.bak "s|$old_repo|$repo|g" "$ROOT/$f"
    sed -i.bak "s|$old|$name|g" "$ROOT/$f"
    rm -f "$ROOT/$f.bak"
  done <<< "$files"
  # Lockfiles hold our own crate names too.
  for f in Cargo.lock firmware/Cargo.lock; do
    [ -f "$ROOT/$f" ] && sed -i.bak "s|\"$old|\"$name|g" "$ROOT/$f" && rm -f "$ROOT/$f.bak"
  done
  if [ -n "$repo" ]; then
    sed -i.bak "s|^owner = .*|owner = \"${repo%%/*}\"|; s|^repository = .*|repository = \"${repo##*/}\"|" "$ROOT/cog.toml"
    rm -f "$ROOT/cog.toml.bak"
  fi
  echo "✅ Renamed '$old' -> '$name'${repo:+ (repo: $repo)}"
  echo "   Next: scripts/dev.sh setup"
}

command="${1:-}"
[ $# -gt 0 ] && shift
case "$command" in
  setup|build|flash|monitor|ports|ota|check|init) "cmd_$command" "$@" ;;
  *) sed -n '2,16p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; [ -z "$command" ] || exit 1 ;;
esac
