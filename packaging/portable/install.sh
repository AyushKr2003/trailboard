#!/usr/bin/env bash
# Install Trailboard for the current user, on any x86_64 Linux with glibc.
# No root, no compiler: it puts the prebuilt app in ~/.local/opt/trailboard,
# a `trailboard` command in ~/.local/bin and a launcher entry.
#
# From an unpacked release archive:
#   ./install.sh
# Or straight from the latest release:
#   curl -fsSL https://github.com/AyushKr2003/trailboard/releases/latest/download/install.sh | bash
#
# Options (after `bash -s --` in the curl form):
#   --standard   keep the bundled engine (no H.264/AAC/HEVC video)
#   --version V  install release V (e.g. 0.3.0) instead of the latest
#   --uninstall  remove the app (your boards and history stay)
#   --help
#
# Video: the archive carries Chromium's standard engine, which can't play
# H.264, AAC or HEVC (patent-licensed; most video outside YouTube). Unless
# --standard is given, this script then fetches the same engine version
# built with them (the project's `cef-156.0.26-media` release, checked by
# SHA-256) onto your machine and puts it in place of the bundled one, the
# same engine the Arch package uses.
set -euo pipefail

REPO="AyushKr2003/trailboard"
PREFIX="${TRAILBOARD_PREFIX:-$HOME/.local/opt/trailboard}"
BIN_DIR="$HOME/.local/bin"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/trailboard-install"
MEDIA=1
VERSION=""
UNINSTALL=0

die() { echo "install: $*" >&2; exit 1; }
say() { echo "==> $*"; }

while (($#)); do
    case "$1" in
        --standard) MEDIA=0 ;;
        --version) VERSION="${2:?--version needs a version}"; VERSION="${VERSION#v}"; shift ;;
        --uninstall) UNINSTALL=1 ;;
        -h | --help) sed -n '2,/^set -euo/p' "${BASH_SOURCE[0]:-$0}" 2>/dev/null | sed '$d; s/^# \{0,1\}//'; exit 0 ;;
        *) die "unknown option: $1 (try --help)" ;;
    esac
    shift
done

desktop="$DATA/applications/trailboard.desktop"
icons=(
    "$DATA/icons/hicolor/scalable/apps/trailboard.svg"
    "$DATA/icons/hicolor/symbolic/apps/trailboard-symbolic.svg"
)

refresh_menus() {
    command -v update-desktop-database >/dev/null && update-desktop-database -q "$DATA/applications" 2>/dev/null || true
    command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$DATA/icons/hicolor" 2>/dev/null || true
}

# Only a copy running from the install folder holds its files open.
for exe in /proc/[0-9]*/exe; do
    case "$(readlink "$exe" 2>/dev/null)" in
        "$PREFIX"/*) die "Trailboard is running from $PREFIX; quit it first." ;;
    esac
done

if ((UNINSTALL)); then
    rm -rf "$PREFIX" "$PREFIX.old"
    [[ -L "$BIN_DIR/trailboard" ]] && rm -f "$BIN_DIR/trailboard"
    rm -f "$desktop" "${icons[@]}"
    refresh_menus
    say "Removed Trailboard. Your boards and history are still in $DATA/trailboard (delete that folder to remove them too)."
    exit 0
fi

[[ "$(uname -s)" == Linux ]] || die "Trailboard runs on Linux only."
[[ "$(uname -m)" == x86_64 ]] || die "the release is for x86_64 only (this machine is $(uname -m))."
if ! ldd --version 2>&1 | grep -qiE 'glibc|gnu libc'; then
    die "this system doesn't use glibc (musl?), which Chromium needs."
fi
for t in tar xz sha256sum; do command -v "$t" >/dev/null || die "missing tool: $t (install it with your package manager)."; done

# ---- the app: from beside this script, or downloaded -------------------------

HERE=""
if [[ -n "${BASH_SOURCE[0]:-}" && -f "${BASH_SOURCE[0]}" ]]; then
    HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fi
mkdir -p "$CACHE"
WORK="$(mktemp -d "$CACHE/work.XXXXXX")"
NEW="$PREFIX.new"
trap 'rm -rf "$WORK" "$NEW"' EXIT

if [[ -n "$HERE" && -x "$HERE/trailboard" && -f "$HERE/libcef.so" && -z "$VERSION" ]]; then
    SRC="$HERE"
else
    command -v curl >/dev/null || die "missing tool: curl"
    if [[ -n "$VERSION" ]]; then
        base="https://github.com/$REPO/releases/download/v$VERSION"
    else
        base="https://github.com/$REPO/releases/latest/download"
    fi
    say "Downloading Trailboard${VERSION:+ $VERSION} (about 150 MB)…"
    curl -fL --retry 3 --progress-bar -o "$WORK/trailboard.tar.xz" "$base/trailboard-x86_64.tar.xz" ||
        die "download failed: $base/trailboard-x86_64.tar.xz"
    curl -fsSL --retry 3 -o "$WORK/trailboard.tar.xz.sha256" "$base/trailboard-x86_64.tar.xz.sha256" ||
        die "download failed: $base/trailboard-x86_64.tar.xz.sha256"
    want="$(cut -d' ' -f1 "$WORK/trailboard.tar.xz.sha256")"
    echo "$want  $WORK/trailboard.tar.xz" | sha256sum -c --status - ||
        die "the download doesn't match its SHA-256; try again."
    say "Checksum OK"
    mkdir -p "$WORK/x"
    tar -xJf "$WORK/trailboard.tar.xz" -C "$WORK/x"
    rm -f "$WORK/trailboard.tar.xz"
    SRC="$(find "$WORK/x" -mindepth 1 -maxdepth 1 -type d -name 'trailboard-*' | head -n1)"
    [[ -n "$SRC" && -x "$SRC/trailboard" ]] || die "the archive doesn't have the expected layout."
fi

# Build the new copy beside the old one, then swap.
mkdir -p "$(dirname "$PREFIX")"
rm -rf "$NEW"
cp -a "$SRC" "$NEW"

if ((MEDIA)); then
    say "Fetching the media engine (H.264, AAC, HEVC; about 170 MB)…"
    [[ -x "$NEW/scripts/install-cef.sh" ]] || die "this archive has no scripts/install-cef.sh; use --standard."
    CEF_PATH="$WORK/media-cef" "$NEW/scripts/install-cef.sh" --codecs --force >/dev/null ||
        die "couldn't fetch the media engine; run again, or use --standard."
    for f in "$WORK/media-cef"/*; do
        case "$(basename "$f")" in
            include | cmake | libcef_dll | CMakeLists.txt) ;;
            CREDITS.html) mv -f "$f" "$NEW/CEF-CREDITS.html" ;;
            *) rm -rf "$NEW/$(basename "$f")"; mv "$f" "$NEW/" ;;
        esac
    done
    command -v strip >/dev/null && strip --strip-unneeded "$NEW/libcef.so" 2>/dev/null || true
fi

"$NEW/trailboard" --version >/dev/null 2>&1 || {
    echo "install: the app doesn't start here. Missing libraries:" >&2
    ldd "$NEW/trailboard" "$NEW/libcef.so" 2>/dev/null | grep 'not found' | sort -u >&2 || true
    rm -rf "$NEW"
    die "install the libraries above with your package manager (Chromium's usual ones: nss, atk, cups, alsa, gbm, cairo, xkbcommon) and run this again."
}

rm -rf "$PREFIX.old"
[[ -e "$PREFIX" ]] && mv "$PREFIX" "$PREFIX.old"
mv "$NEW" "$PREFIX"
rm -rf "$PREFIX.old"

# ---- command, launcher entry, icons ------------------------------------------

mkdir -p "$BIN_DIR" "$DATA/applications" "$DATA/icons/hicolor/scalable/apps" "$DATA/icons/hicolor/symbolic/apps"
ln -sfn "$PREFIX/trailboard" "$BIN_DIR/trailboard"
sed "s|^Exec=trailboard|Exec=$PREFIX/trailboard|" "$PREFIX/share/applications/trailboard.desktop" >"$desktop"
cp -f "$PREFIX/share/icons/hicolor/scalable/apps/trailboard.svg" "${icons[0]}"
cp -f "$PREFIX/share/icons/hicolor/symbolic/apps/trailboard-symbolic.svg" "${icons[1]}"
refresh_menus

say "Installed $("$PREFIX/trailboard" --version 2>/dev/null | head -n1) in $PREFIX"
echo "    Start it from your app launcher, or run: trailboard"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "    ($BIN_DIR isn't on your PATH; add it, or run $PREFIX/trailboard)" ;;
esac
echo "    Update: run this again. Remove: install.sh --uninstall"
