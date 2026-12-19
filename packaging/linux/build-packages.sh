#!/usr/bin/env bash
# Build Linux packages from the release binary already produced by Cargo.
set -euo pipefail

if [[ $# -ne 3 ]]; then
  echo "usage: $0 <linux-binary> <version> <output-directory>" >&2
  exit 2
fi

BINARY="$(realpath "$1")"
VERSION="$2"
OUT="$(mkdir -p "$3" && cd "$3" && pwd)"

if [[ ! -x "$BINARY" ]]; then
  echo "release binary is missing or not executable: $BINARY" >&2
  exit 2
fi
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]]; then
  echo "invalid package version: $VERSION" >&2
  exit 2
fi
command -v dpkg-deb >/dev/null || { echo "dpkg-deb is required" >&2; exit 2; }
command -v rpmbuild >/dev/null || { echo "rpmbuild is required" >&2; exit 2; }

ROOT="$(mktemp -d)"
trap 'rm -rf "$ROOT"' EXIT

# Portable archive for distributions that do not use DEB or RPM.
PORTABLE="$ROOT/vass-$VERSION-linux-x64"
mkdir -p "$PORTABLE"
install -m 0755 "$BINARY" "$PORTABLE/vass"
install -m 0644 README.md LICENSE "$PORTABLE/"
tar -C "$ROOT" -czf "$OUT/vass-$VERSION-linux-x64.tar.gz" "vass-$VERSION-linux-x64"

# Debian package. The release binary is built for the musl x86_64 target,
# so it does not require a host-specific glibc runtime dependency.
DEBROOT="$ROOT/deb"
install -D -m 0755 "$BINARY" "$DEBROOT/usr/bin/vass"
install -D -m 0644 README.md "$DEBROOT/usr/share/doc/vass/README.md"
install -D -m 0644 LICENSE "$DEBROOT/usr/share/doc/vass/copyright"
mkdir -p "$DEBROOT/DEBIAN"
cat > "$DEBROOT/DEBIAN/control" <<CONTROL
Package: vass
Version: $VERSION
Section: devel
Priority: optional
Architecture: amd64
Maintainer: VASS Contributors
Description: VASS CSS preprocessor
 A Rust-powered CSS preprocessor for .vass and .vcss stylesheets.
CONTROL
dpkg-deb --root-owner-group --build "$DEBROOT" "$OUT/vass-$VERSION-linux-x64.deb"

# RPM package, built from the same static musl executable.
RPMTOP="$ROOT/rpmbuild"
mkdir -p "$RPMTOP"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
cat > "$RPMTOP/SPECS/vass.spec" <<SPEC
Name:           vass
Version:        $VERSION
Release:        1
Summary:        VASS CSS preprocessor
License:        Apache-2.0
BuildArch:      x86_64
Source0:        $BINARY

%description
A Rust-powered CSS preprocessor for .vass and .vcss stylesheets.

%prep

%build

%install
install -D -m 0755 %{SOURCE0} %{buildroot}/usr/bin/vass
install -D -m 0644 "$PWD/README.md" %{buildroot}/usr/share/doc/vass/README.md
install -D -m 0644 "$PWD/LICENSE" %{buildroot}/usr/share/doc/vass/LICENSE

%files
/usr/bin/vass
/usr/share/doc/vass/README.md
/usr/share/doc/vass/LICENSE
SPEC

rpmbuild --define "_topdir $RPMTOP" -bb "$RPMTOP/SPECS/vass.spec"
RPMFILE="$(find "$RPMTOP/RPMS" -type f -name 'vass-*.rpm' -print -quit)"
test -n "$RPMFILE"
cp "$RPMFILE" "$OUT/vass-$VERSION-linux-x64.rpm"

(
  cd "$OUT"
  sha256sum "vass-$VERSION-linux-x64.tar.gz" \
    "vass-$VERSION-linux-x64.deb" \
    "vass-$VERSION-linux-x64.rpm" > "vass-$VERSION-linux-x64.packages.sha256"
)

echo "Built Linux packages in $OUT"
