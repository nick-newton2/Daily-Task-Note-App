#!/bin/bash
set -e

APP_NAME="Daily Hero"
APP_DIR="$APP_NAME.app"
ICON_SOURCE="assets/icon.png"

echo "Building release binary..."
cargo build --release

echo "Creating App Bundle structure..."
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS"
mkdir -p "$APP_DIR/Contents/Resources"

echo "Copying binary..."
cp target/release/daily_hero "$APP_DIR/Contents/MacOS/$APP_NAME"

echo "Creating Info.plist..."
cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key>
    <string>$APP_NAME</string>
    <key>CFBundleIdentifier</key>
    <string>com.example.dailyhero</string>
    <key>CFBundleName</key>
    <string>$APP_NAME</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>LSMinimumSystemVersion</key>
    <string>10.15</string>
    <key>LSUIElement</key>
    <false/>
</dict>
</plist>
EOF

if [ -f "$ICON_SOURCE" ]; then
    echo "Generating icons with Python..."
    # This script generates daily_hero.iconset with all sizes/masks
    python3 mask_icon.py
    
    # Create icns
    iconutil -c icns daily_hero.iconset
    mv daily_hero.icns "$APP_DIR/Contents/Resources/AppIcon.icns"
    
    # Cleanup
    rm -rf daily_hero.iconset
else
    echo "Warning: No icon found at $ICON_SOURCE"
fi

echo "Done! $APP_DIR created."
