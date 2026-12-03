#!/usr/bin/env bash
set -euo pipefail

APP_ID="io.github.resume_pipeline"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

UNINSTALL=0
for arg in "$@"; do
  case "$arg" in
    --uninstall|-u)
      UNINSTALL=1
      ;;
    --help|-h)
      cat <<'EOF'
Usage: ./install.sh [--uninstall]

Installs resume-pipeline, its .desktop launcher, AppStream metainfo, and hicolor icons.

Environment variables:
  PREFIX         Binary prefix (default: $HOME/.local)
  XDG_DATA_HOME  Desktop/icon base dir (default: $HOME/.local/share, or $PREFIX/share when PREFIX is set)
EOF
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      exit 2
      ;;
  esac
done

USER_SET_PREFIX=0
if [ -n "${PREFIX:-}" ]; then
  USER_SET_PREFIX=1
fi
PREFIX="${PREFIX:-$HOME/.local}"
BIN_DIR="$PREFIX/bin"

if [ -n "${XDG_DATA_HOME:-}" ]; then
  DATA_DIR="$XDG_DATA_HOME"
elif [ "$USER_SET_PREFIX" -eq 1 ]; then
  DATA_DIR="$PREFIX/share"
else
  DATA_DIR="$HOME/.local/share"
fi

refresh_caches() {
  if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" >/dev/null 2>&1 || true
  fi
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$DATA_DIR/applications" >/dev/null 2>&1 || true
  fi
}

if [ "$UNINSTALL" -eq 1 ]; then
  rm -f \
    "$BIN_DIR/resume-pipeline" \
    "$DATA_DIR/applications/${APP_ID}.desktop" \
    "$DATA_DIR/metainfo/${APP_ID}.metainfo.xml" \
    "$DATA_DIR/icons/hicolor/scalable/apps/${APP_ID}.svg" \
    "$DATA_DIR/icons/hicolor/128x128/apps/${APP_ID}.png" \
    "$DATA_DIR/icons/hicolor/256x256/apps/${APP_ID}.png"
  refresh_caches
  echo "Uninstalled resume-pipeline from $BIN_DIR and $DATA_DIR"
  exit 0
fi

find_first() {
  for candidate in "$@"; do
    if [ -f "$candidate" ]; then
      printf '%s\n' "$candidate"
      return 0
    fi
  done
  return 1
}

BIN_SRC="$(find_first \
  "$SCRIPT_DIR/resume-pipeline" \
  "$SCRIPT_DIR/target/release/resume-pipeline")" || {
  echo "Error: resume-pipeline binary not found. Run 'cargo build --release' first or run from a release tarball." >&2
  exit 1
}

DESKTOP_SRC="$(find_first \
  "$SCRIPT_DIR/${APP_ID}.desktop" \
  "$SCRIPT_DIR/assets/${APP_ID}.desktop")" || {
  echo "Error: ${APP_ID}.desktop not found." >&2
  exit 1
}

METAINFO_SRC="$(find_first \
  "$SCRIPT_DIR/${APP_ID}.metainfo.xml" \
  "$SCRIPT_DIR/assets/${APP_ID}.metainfo.xml")" || {
  echo "Error: ${APP_ID}.metainfo.xml not found." >&2
  exit 1
}

SVG_SRC="$(find_first \
  "$SCRIPT_DIR/resume-pipeline.svg" \
  "$SCRIPT_DIR/assets/resume-pipeline.svg")" || {
  echo "Error: resume-pipeline.svg not found." >&2
  exit 1
}

PNG128_SRC="$(find_first \
  "$SCRIPT_DIR/resume-pipeline.png" \
  "$SCRIPT_DIR/assets/resume-pipeline.png")" || {
  echo "Error: resume-pipeline.png not found." >&2
  exit 1
}

PNG256_SRC="$(find_first \
  "$SCRIPT_DIR/icon-256.png" \
  "$SCRIPT_DIR/assets/icon-256.png")" || {
  echo "Error: icon-256.png not found." >&2
  exit 1
}

install -Dm755 "$BIN_SRC" "$BIN_DIR/resume-pipeline"
install -Dm644 "$DESKTOP_SRC" "$DATA_DIR/applications/${APP_ID}.desktop"
install -Dm644 "$METAINFO_SRC" "$DATA_DIR/metainfo/${APP_ID}.metainfo.xml"
install -Dm644 "$SVG_SRC" "$DATA_DIR/icons/hicolor/scalable/apps/${APP_ID}.svg"
install -Dm644 "$PNG128_SRC" "$DATA_DIR/icons/hicolor/128x128/apps/${APP_ID}.png"
install -Dm644 "$PNG256_SRC" "$DATA_DIR/icons/hicolor/256x256/apps/${APP_ID}.png"

if command -v resume-pipeline >/dev/null 2>&1; then
  RESOLVED_EXEC="resume-pipeline"
else
  RESOLVED_EXEC="$BIN_DIR/resume-pipeline"
fi
sed -i "s|^Exec=.*|Exec=${RESOLVED_EXEC} --window|" "$DATA_DIR/applications/${APP_ID}.desktop"

if [ -d "$SCRIPT_DIR/data" ]; then
  DATA_WORKDIR="$SCRIPT_DIR"
elif [ -d "$PWD/data" ]; then
  DATA_WORKDIR="$PWD"
else
  DATA_WORKDIR=""
fi

if [ -n "$DATA_WORKDIR" ]; then
  printf 'Path=%s\n' "$DATA_WORKDIR" >> "$DATA_DIR/applications/${APP_ID}.desktop"
fi

refresh_caches

echo "Installed binary:  $BIN_DIR/resume-pipeline"
echo "Installed desktop: $DATA_DIR/applications/${APP_ID}.desktop"
echo "Installed icons:   $DATA_DIR/icons/hicolor/{scalable,128x128,256x256}/apps/${APP_ID}.{svg,png}"
