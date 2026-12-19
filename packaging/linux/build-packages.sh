#!/usr/bin/env bash
# Build native Linux packages from a prebuilt VASS Linux binary.
# Requires nfpm v2.49.0 (pinned by the release workflow).
set -euo pipefail

if [[ $# -ne 4 ]]; then
  echo "usage: $0 <linux-binary> <version> <amd64|arm64> <output-directory>" >&2
  exit 2
fi

BINARY="$(realpath "$1")"
VERSION="$2"
ARCH="$3"
OUT="$(mkdir -p "$4" && cd "$4" && pwd)"
REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"

if [[ ! -x "$BINARY" ]]; then
  echo "release binary is missing or not executable: $BINARY" >&2
  exit 2
fi
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]]; then
  echo "invalid package version: $VERSION" >&2
  exit 2
fi
case "$ARCH" in
  amd64)
    TARGET_TRIPLE="x86_64-unknown-linux-musl"
    ;;
  arm64)
    TARGET_TRIPLE="aarch64-unknown-linux-musl"
    ;;
  *)
    echo "unsupported package architecture: $ARCH" >&2
    exit 2
    ;;
esac
command -v nfpm >/dev/null || { echo "nfpm is required (v2.49.0 in CI)" >&2; exit 2; }

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
install -m 0755 "$BINARY" "$STAGE/vass"
install -m 0644 "$REPO_ROOT/README.md" "$STAGE/README.md"
install -m 0644 "$REPO_ROOT/LICENSE" "$STAGE/LICENSE"
install -m 0755 "$BINARY" "$OUT/vass-$TARGET_TRIPLE"

(
  cd "$STAGE"
  export VERSION ARCH
  for format in deb rpm apk archlinux ipk; do
    echo "==> Building $format package for $ARCH"
    nfpm package --config "$REPO_ROOT/packaging/linux/nfpm.yaml" \
      --packager "$format" --target "$OUT"
  done
  tar -czf "$OUT/vass-$VERSION-linux-$ARCH.tar.gz" vass README.md LICENSE
)

# Verify package metadata before producing the per-target checksum manifest.
DEB="$(find "$OUT" -maxdepth 1 -type f -name "vass_*.deb" -print -quit)"
RPM="$(find "$OUT" -maxdepth 1 -type f -name "vass-*.rpm" -print -quit)"
APK="$(find "$OUT" -maxdepth 1 -type f -name "vass-*.apk" -print -quit)"
ARCHPKG="$(find "$OUT" -maxdepth 1 -type f -name "vass-*.pkg.tar.*" -print -quit)"
IPK="$(find "$OUT" -maxdepth 1 -type f -name "vass_*.ipk" -print -quit)"
for package in "$DEB" "$RPM" "$APK" "$ARCHPKG" "$IPK"; do
  [[ -n "$package" && -s "$package" ]] || {
    echo "expected Linux package missing or empty: $package" >&2
    exit 1
  }
done
tar -tzf "$OUT/vass-$VERSION-linux-$ARCH.tar.gz" >/dev/null

(
  cd "$OUT"
  find . -maxdepth 1 -type f ! -name "SHA256SUMS-*.txt" -print0 |
    sort -z |
    xargs -0 sha256sum > "SHA256SUMS-linux-$ARCH.txt"
)

echo "PASS: Linux packages created and structurally checked for $ARCH in $OUT"
