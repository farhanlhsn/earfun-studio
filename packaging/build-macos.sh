#!/bin/sh
# Build "EarFun Studio.app" for macOS (native architecture) and a zipped copy in dist/.
# Usage: packaging/build-macos.sh [--install]   (--install copies the bundle to /Applications)
set -eu
umask 022
APP_DIR=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$APP_DIR"

if [ "$(uname -s)" != "Darwin" ]; then
    printf 'build-macos.sh chỉ chạy trên macOS.\n' >&2
    exit 1
fi

VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$VERSION" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *)
        printf 'Không đọc được phiên bản hợp lệ từ Cargo.toml: "%s"\n' "$VERSION" >&2
        exit 1
        ;;
esac
ARCH=$(uname -m)
APP_NAME="EarFun Studio"
BUNDLE_ID="vn.earfun.Studio"

cargo build --locked --release

STAGE="$APP_DIR/target/package-macos"
APP="$STAGE/$APP_NAME.app"
rm -rf "$STAGE"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/earfun-studio "$APP/Contents/MacOS/earfun-studio"
cp LICENSE "$APP/Contents/Resources/LICENSE"
cp assets/fonts/OFL.txt "$APP/Contents/Resources/OFL.txt"

# App icon: render the SVG with Quick Look, then build an .icns with sips/iconutil.
ICON_WORK="$STAGE/icon"
ICONSET="$ICON_WORK/AppIcon.iconset"
mkdir -p "$ICONSET"
# Quick Look draws an SVG at its intrinsic size, so enlarge width/height (viewBox stays 128).
sed 's/width="128" height="128" viewBox/width="1024" height="1024" viewBox/' \
    assets/earfun-studio.svg > "$ICON_WORK/AppIcon.svg"
if qlmanage -t -s 1024 -o "$ICON_WORK" "$ICON_WORK/AppIcon.svg" >/dev/null 2>&1 \
    && [ -f "$ICON_WORK/AppIcon.svg.png" ]; then
    SRC_PNG="$ICON_WORK/AppIcon.svg.png"
    for size in 16 32 128 256 512; do
        sips -z "$size" "$size" "$SRC_PNG" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
        double=$((size * 2))
        sips -z "$double" "$double" "$SRC_PNG" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
    done
    iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
else
    printf 'Cảnh báo: không tạo được biểu tượng .icns, bỏ qua.\n' >&2
fi
rm -rf "$ICON_WORK"

# NSBluetoothAlwaysUsageDescription is mandatory: without it macOS terminates the
# process the first time CoreBluetooth is touched.
cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>vi</string>
    <key>CFBundleExecutable</key>
    <string>earfun-studio</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.music</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSBluetoothAlwaysUsageDescription</key>
    <string>EarFun Studio dùng Bluetooth LE để điều khiển tai nghe EarFun Air Pro 4. / EarFun Studio uses Bluetooth LE to control your EarFun Air Pro 4 earbuds.</string>
</dict>
</plist>
EOF
plutil -lint "$APP/Contents/Info.plist" >/dev/null

# Ad-hoc signature so macOS ties the Bluetooth permission to a stable bundle identity.
codesign --force --deep --sign - --identifier "$BUNDLE_ID" "$APP"
codesign --verify --strict "$APP"

mkdir -p dist
ZIP_OUT="dist/EarFunStudio-macOS-${VERSION}-${ARCH}.zip"
rm -f "$ZIP_OUT"
ditto -c -k --keepParent "$APP" "$ZIP_OUT"
printf '%s\n' "$APP_DIR/$ZIP_OUT"

if [ "${1:-}" = "--install" ]; then
    DEST="/Applications/$APP_NAME.app"
    pkill -x earfun-studio 2>/dev/null || true
    rm -rf "$DEST"
    ditto "$APP" "$DEST"
    printf '%s\n' "$DEST"
fi
