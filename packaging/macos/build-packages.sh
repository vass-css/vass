#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 3 ]]; then
  echo "usage: $0 <macos-binary> <version> <output-directory>" >&2
  exit 2
fi

BINARY="$(realpath "$1")"
VERSION="$2"
OUT="$(mkdir -p "$3" && cd "$3" && pwd)"
[[ -x "$BINARY" ]] || { echo "missing executable: $BINARY" >&2; exit 2; }
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]] || {
  echo "invalid version: $VERSION" >&2; exit 2;
}
command -v pkgbuild >/dev/null
command -v hdiutil >/dev/null

ROOT="$(mktemp -d)"
trap 'rm -rf "$ROOT"' EXIT
PAYLOAD="$ROOT/payload"
install -D -m 0755 "$BINARY" "$PAYLOAD/usr/local/bin/vass"
install -D -m 0644 README.md "$PAYLOAD/usr/local/share/doc/vass/README.md"
install -D -m 0644 LICENSE "$PAYLOAD/usr/local/share/doc/vass/LICENSE"

pkgbuild \
  --root "$PAYLOAD" \
  --identifier "org.vass-css.vass" \
  --version "$VERSION" \
  --install-location "/" \
  "$OUT/VASS-$VERSION-macos.pkg"

DMGROOT="$ROOT/dmg"
mkdir -p "$DMGROOT"
install -m 0755 "$BINARY" "$DMGROOT/vass"
cp README.md LICENSE "$DMGROOT/"
hdiutil create -volname "VASS $VERSION" -srcfolder "$DMGROOT" \
  -ov -format UDZO "$OUT/VASS-$VERSION-macos.dmg"

(
  cd "$OUT"
  shasum -a 256 "VASS-$VERSION-macos.pkg" "VASS-$VERSION-macos.dmg" \
    > "VASS-$VERSION-macos.packages.sha256"
)
