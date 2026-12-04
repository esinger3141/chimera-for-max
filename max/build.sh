#!/bin/sh
# Build the Max external chimera~.mxo (macOS, this machine's architecture).
#
#   max/build.sh [--install | --package]
#
# MAX_SDK points at a checkout of github.com/Cycling74/max-sdk-base (default: ~/Documents/max-sdk/max-sdk-base).
# --install copies the result into ~/Documents/Max 9/Packages/chimera/externals, on Max's search path.
# --package puts it in max/chimera/externals, the package folder that is committed for people who
#   don't build (run it before committing a change to the object); --install also installs the
#   rest of that folder (help, README).
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
SDK=${MAX_SDK:-$HOME/Documents/max-sdk/max-sdk-base}
C74="$SDK/c74support"
OUT="$ROOT/target/max"
BUNDLE="$OUT/chimera~.mxo"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)

if [ ! -d "$C74/max-includes" ]; then
    echo "Max SDK not found at $SDK (set MAX_SDK)" >&2
    exit 1
fi

# panic = unwind (the plugin profile): the Rust side catches a panic instead of taking Max down
cargo build --manifest-path "$ROOT/Cargo.toml" -p chimera-max --profile plugin

rm -rf "$BUNDLE"
mkdir -p "$BUNDLE/Contents/MacOS"
clang -O2 -bundle -mmacosx-version-min=11.0 \
    -I"$C74" -I"$C74/max-includes" -I"$C74/msp-includes" -I"$C74/jit-includes" \
    -F"$C74/max-includes" -F"$C74/msp-includes" -F"$C74/jit-includes" \
    -Wl,-undefined,dynamic_lookup -Wl,-exported_symbol,_ext_main -Wl,-dead_strip \
    "$ROOT/max/chimera~.c" "$ROOT/target/plugin/libchimera_max.a" \
    -framework JitterAPI -lc -lm \
    -o "$BUNDLE/Contents/MacOS/chimera~"

printf 'iLaX????' > "$BUNDLE/Contents/PkgInfo"
cat > "$BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key><string>English</string>
	<key>CFBundleExecutable</key><string>chimera~</string>
	<key>CFBundleIdentifier</key><string>audio.chimera.max</string>
	<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
	<key>CFBundlePackageType</key><string>iLaX</string>
	<key>CFBundleSignature</key><string>max2</string>
	<key>CFBundleVersion</key><string>$VERSION</string>
	<key>CFBundleShortVersionString</key><string>$VERSION</string>
	<key>CSResourcesFileMapped</key><true/>
</dict>
</plist>
EOF
codesign -s - -f "$BUNDLE" >/dev/null 2>&1
echo "built $BUNDLE"

PKG="$ROOT/max/chimera"
if [ "${1:-}" = "--package" ]; then
    mkdir -p "$PKG/externals"
    rm -rf "$PKG/externals/chimera~.mxo"
    cp -R "$BUNDLE" "$PKG/externals/"
    echo "packaged in $PKG"
fi

if [ "${1:-}" = "--install" ]; then
    DEST="$HOME/Documents/Max 9/Packages/chimera"
    mkdir -p "$DEST/externals" "$DEST/help"
    rm -rf "$DEST/externals/chimera~.mxo"
    cp -R "$BUNDLE" "$DEST/externals/"
    cp "$PKG/help/"* "$DEST/help/"
    cp "$PKG/README.md" "$PKG/LICENSE" "$PKG/package-info.json" "$DEST/"
    echo "installed in $DEST"
fi
