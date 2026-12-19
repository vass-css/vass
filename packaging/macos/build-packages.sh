#!/usr/bin/env bash
# Build native macOS PKG and DMG installers on an architecture-matched runner.
set -euo pipefail

if [[ $# -ne 3 ]]; then
  echo "usage: $0 <universal-macos-binary> <version> <output-directory>" >&2
  exit 2
fi

BINARY="$(realpath "$1")"
VERSION="$2"
OUT="$(mkdir -p "$3" && cd "$3" && pwd)"
REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"

[[ -x "$BINARY" ]] || { echo "missing executable: $BINARY" >&2; exit 2; }
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]] || {
  echo "invalid version: $VERSION" >&2
  exit 2
}
command -v pkgbuild >/dev/null
command -v hdiutil >/dev/null
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64)
    ARCH_LABEL="x64"
    TARGET_TRIPLE="x86_64-apple-darwin"
    ;;
  arm64)
    ARCH_LABEL="arm64"
    TARGET_TRIPLE="aarch64-apple-darwin"
    ;;
  *)
    echo "unsupported macOS architecture: $ARCH" >&2
    exit 2
    ;;
esac
"$BINARY" --version >/dev/null
install -m 0755 "$BINARY" "$OUT/vass-$TARGET_TRIPLE"

ROOT="$(mktemp -d)"
trap 'rm -rf "$ROOT"' EXIT

PAYLOAD="$ROOT/payload"
mkdir -p "$PAYLOAD/usr/local/bin" "$PAYLOAD/usr/local/share/doc/vass"
install -m 0755 "$BINARY" "$PAYLOAD/usr/local/bin/vass"
install -m 0644 "$REPO_ROOT/README.md" "$PAYLOAD/usr/local/share/doc/vass/README.md"
install -m 0644 "$REPO_ROOT/LICENSE" "$PAYLOAD/usr/local/share/doc/vass/LICENSE"

pkgbuild \
  --root "$PAYLOAD" \
  --identifier "org.vass-css.vass" \
  --version "$VERSION" \
  --install-location "/" \
  "$OUT/VASS-$VERSION-macos-$ARCH_LABEL.pkg"

DMGROOT="$ROOT/dmg"
mkdir -p "$DMGROOT"
install -m 0755 "$BINARY" "$DMGROOT/vass"
cp "$REPO_ROOT/README.md" "$REPO_ROOT/LICENSE" "$DMGROOT/"
hdiutil create -volname "VASS $VERSION" -srcfolder "$DMGROOT" \
  -ov -format UDZO "$OUT/VASS-$VERSION-macos-$ARCH_LABEL.dmg"

(
  cd "$OUT"
  shasum -a 256 "vass-$TARGET_TRIPLE" "VASS-$VERSION-macos-$ARCH_LABEL.pkg" \
    "VASS-$VERSION-macos-$ARCH_LABEL.dmg" > "SHA256SUMS-macos-$ARCH_LABEL.txt"
)
echo "PASS: macOS $ARCH_LABEL PKG and DMG created in $OUT"
