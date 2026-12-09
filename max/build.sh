#!/bin/sh
# Build the Max external: chimera~.mxo for macOS (universal: Apple silicon and Intel) and, if
# mingw-w64 is installed (brew install mingw-w64), chimera~.mxe64 for 64-bit Windows.
# Needs the Rust targets: rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-gnu
#
#   max/build.sh [--install | --package]
#
# MAX_SDK points at a checkout of github.com/Cycling74/max-sdk-base (default: ~/Documents/max-sdk/max-sdk-base).
# --install copies the result into ~/Documents/Max 9/Packages/chimera/externals, on Max's search path.
# --package puts it in max/chimera/externals, the package folder that is committed for people who
#   don't build (run it before committing a change to the object); --install also installs the
#   rest of that folder (help, patchers, README).
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
SDK=${MAX_SDK:-$HOME/Documents/max-sdk/max-sdk-base}
C74="$SDK/c74support"
OUT="$ROOT/target/max"
BUNDLE="$OUT/chimera~.mxo"
# max/VERSION ("0.1 beta"): shown as v0.1 beta; its number (0.1) is the bundle's and the DLL's version
VERSION=$(head -1 "$ROOT/max/VERSION")
NUMBER=${VERSION%% *}
MAJOR=${NUMBER%%.*}
MINOR=${NUMBER#*.}

if [ ! -d "$C74/max-includes" ]; then
    echo "Max SDK not found at $SDK (set MAX_SDK)" >&2
    exit 1
fi

# panic = unwind (the plugin profile): the Rust side catches a panic instead of taking Max down
for T in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --manifest-path "$ROOT/Cargo.toml" -p chimera-max --profile plugin --target "$T"
done
mkdir -p "$OUT"
lipo -create "$ROOT/target/aarch64-apple-darwin/plugin/libchimera_max.a" "$ROOT/target/x86_64-apple-darwin/plugin/libchimera_max.a" \
    -output "$OUT/libchimera_max.a"

rm -rf "$BUNDLE"
mkdir -p "$BUNDLE/Contents/MacOS"
clang -O2 -bundle -arch arm64 -arch x86_64 -mmacosx-version-min=11.0 -DCHIMERA_MAX_VERSION="\"v$VERSION\"" \
    -I"$C74" -I"$C74/max-includes" -I"$C74/msp-includes" -I"$C74/jit-includes" \
    -F"$C74/max-includes" -F"$C74/msp-includes" -F"$C74/jit-includes" \
    -Wl,-undefined,dynamic_lookup -Wl,-exported_symbol,_ext_main -Wl,-dead_strip \
    "$ROOT/max/chimera~.c" "$OUT/libchimera_max.a" \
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
	<key>CFBundleVersion</key><string>$NUMBER</string>
	<key>CFBundleShortVersionString</key><string>$VERSION</string>
	<key>CSResourcesFileMapped</key><true/>
</dict>
</plist>
EOF
codesign -s - -f "$BUNDLE" >/dev/null 2>&1
echo "built $BUNDLE"

# Windows: a DLL named .mxe64, linked against the SDK's import libraries; mingw's runtime is
# linked in statically, so it needs nothing beyond Windows itself
WIN="$OUT/chimera~.mxe64"
rm -f "$WIN"
if command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
        cargo build --manifest-path "$ROOT/Cargo.toml" -p chimera-max --profile plugin --target x86_64-pc-windows-gnu
    # the SDK's headers warn about themselves under gcc (multi-character constants; C74DebugBreak redefined, which no flag silences)
    # the version in Properties → Details
    cat > "$OUT/chimera.rc" <<RC
1 VERSIONINFO
FILEVERSION $MAJOR,$MINOR,0,0
PRODUCTVERSION $MAJOR,$MINOR,0,0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "chimera~ for Max"
      VALUE "FileVersion", "$VERSION"
      VALUE "ProductName", "chimera~"
      VALUE "ProductVersion", "$VERSION"
      VALUE "LegalCopyright", "(c) 2026 Jameson Hodge, (c) 2026 Eric Singer. MIT License."
      VALUE "OriginalFilename", "chimera~.mxe64"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
RC
    x86_64-w64-mingw32-windres -O coff "$OUT/chimera.rc" -o "$OUT/chimera_rc.o"
    x86_64-w64-mingw32-gcc -O2 -shared -DWIN_VERSION -DWIN_EXT_VERSION -D_CRT_SECURE_NO_WARNINGS -DCHIMERA_MAX_VERSION="\"v$VERSION\"" \
        -Wno-multichar \
        -I"$C74" -I"$C74/max-includes" -I"$C74/msp-includes" -I"$C74/jit-includes" \
        "$ROOT/max/chimera~.c" "$OUT/chimera_rc.o" "$ROOT/target/x86_64-pc-windows-gnu/plugin/libchimera_max.a" \
        "$C74/max-includes/x64/MaxAPI.lib" "$C74/msp-includes/x64/MaxAudio.lib" "$C74/jit-includes/x64/jitlib.lib" \
        -static -static-libgcc -s \
        -lkernel32 -lntdll -luserenv -lws2_32 -ldbghelp -lsynchronization \
        -o "$WIN"
    echo "built $WIN"
else
    echo "no Windows build: install mingw-w64 (brew install mingw-w64)"
fi

PKG="$ROOT/max/chimera"
if [ "${1:-}" = "--package" ]; then
    mkdir -p "$PKG/externals"
    rm -rf "$PKG/externals/chimera~.mxo"
    cp -R "$BUNDLE" "$PKG/externals/"
    if [ -f "$WIN" ]; then
        cp "$WIN" "$PKG/externals/"
    fi
    echo "packaged in $PKG"
fi

if [ "${1:-}" = "--install" ]; then
    DEST="$HOME/Documents/Max 9/Packages/chimera"
    mkdir -p "$DEST/externals" "$DEST/help" "$DEST/patchers"
    rm -rf "$DEST/externals/chimera~.mxo"
    cp -R "$BUNDLE" "$DEST/externals/"
    cp "$PKG/help/"* "$DEST/help/"
    cp "$PKG/patchers/"* "$DEST/patchers/"
    cp "$PKG/README.md" "$PKG/LICENSE" "$PKG/package-info.json" "$DEST/"
    echo "installed in $DEST"
fi

# the workspace's test package (chimera-max-tests, beside this repository), if it's there: it
# builds chimera~ from music-xml and max-to-laser merged, so it runs in the background
SYNC="$ROOT/../chimera-max-tests/sync.sh"
if [ -x "$SYNC" ] && [ -z "${CHIMERA_MAX_TESTS_SYNC:-}" ]; then
    mkdir -p "$ROOT/../chimera-max-tests/.work"
    nohup "$SYNC" chimera >"$ROOT/../chimera-max-tests/.work/chimera-sync.log" 2>&1 &
    echo "chimera-max-tests: syncing chimera~ in the background (its .work/chimera-sync.log)"
fi
