#!/usr/bin/env bash
# Build a portable Trailboard for any x86_64 distro: the release binary with
# the CEF runtime beside it (rpath $ORIGIN), plus the desktop entry, icon and
# docs, packed as target/bundle/trailboard-VERSION-ARCH.tar.xz (xz: every
# distro can unpack it). The release workflow publishes it.
#
#   scripts/bundle.sh            # CEF from $CEF_PATH (default ~/.local/share/cef)
#
# Unpack it anywhere and run ./trailboard URL, or ./install.sh to install it
# for the user (launcher entry, `trailboard` command, the media engine).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CEF="${CEF_PATH:-$HOME/.local/share/cef}"

if [[ ! -f "$CEF/libcef.so" ]]; then
    echo "No CEF at $CEF; run scripts/install-cef.sh or set CEF_PATH." >&2
    exit 1
fi

# A CEF with patent-licensed codecs (H.264/AAC) is for local use only; its
# archive.json says "codecs": true. Refuse to bundle it unless asked.
if grep -q '"codecs": *true' "$CEF/archive.json" 2>/dev/null && [[ "${ALLOW_CODECS:-}" != 1 ]]; then
    echo "The CEF at $CEF has proprietary codecs and isn't for publishing." >&2
    echo "Install the standard one somewhere (CEF_PATH=DIR scripts/install-cef.sh) and bundle with" >&2
    echo "CEF_PATH=DIR, or set ALLOW_CODECS=1 for a bundle you keep to yourself." >&2
    exit 1
fi

cd "$ROOT"
CEF_PATH="$CEF" cargo build --release -p trailboard
# The build only finds CEF beside itself ($ORIGIN) or through a developer
# rpath; point it at $CEF here.
VERSION="$(LD_LIBRARY_PATH="$CEF" ./target/release/trailboard --version | awk '{print $2}')"
NAME="trailboard-$VERSION-$(uname -m)"
OUT="$ROOT/target/bundle/$NAME"

rm -rf "$OUT"
mkdir -p "$OUT/share/applications" "$OUT/share/icons/hicolor/scalable/apps" \
    "$OUT/share/icons/hicolor/symbolic/apps"
install -m 755 target/release/trailboard "$OUT/trailboard"

# CEF's runtime: libraries, data files and locales. Not its headers, CMake
# files or wrapper sources. `chrome-sandbox` comes along but is only used
# where user namespaces are off, and only once made setuid root (see docs/GUIDE.md).
for f in "$CEF"/*; do
    case "$(basename "$f")" in
        include | cmake | libcef_dll | CMakeLists.txt) ;; # archive.json stays: it names the build
        *) cp -a "$f" "$OUT/" ;;
    esac
done
# The CEF distribution ships libcef.so with its symbols (~1.4 GB); strip them.
strip --strip-unneeded "$OUT/libcef.so" "$OUT"/libvk_swiftshader.so "$OUT"/libvulkan.so.1 2>/dev/null || true
[[ -f "$OUT/CREDITS.html" ]] && mv "$OUT/CREDITS.html" "$OUT/CEF-CREDITS.html"

install -m 644 share/trailboard.desktop "$OUT/share/applications/trailboard.desktop"
install -m 644 share/trailboard.svg "$OUT/share/icons/hicolor/scalable/apps/trailboard.svg"
install -m 644 share/trailboard-symbolic.svg \
    "$OUT/share/icons/hicolor/symbolic/apps/trailboard-symbolic.svg"
install -m 644 README.md CHANGELOG.md docs/GUIDE.md LICENSE-APACHE "$OUT/"
# The user installer, and the engine script it runs to fetch the media engine.
install -m 755 packaging/portable/install.sh "$OUT/install.sh"
install -Dm755 scripts/install-cef.sh "$OUT/scripts/install-cef.sh"

rm -f "$OUT.tar.xz"
XZ_OPT="-T0 -6" tar -C "$ROOT/target/bundle" -cJf "$OUT.tar.xz" "$NAME"
echo "Packed $OUT.tar.xz ($(du -sh "$OUT.tar.xz" | cut -f1))"
