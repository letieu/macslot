#!/usr/bin/env bash
# Builds target/MacSlot.app. Run it from a terminal to see output:
#   ./bundle.sh && "$HOME/Applications/MacSlot.app/Contents/MacOS/macslot"
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release
APP="$HOME/Applications/MacSlot.app"
rm -rf "$APP" target/MacSlot.app
mkdir -p "$APP/Contents/MacOS"
cp target/release/macslot "$APP/Contents/MacOS/macslot"

cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleName</key>
	<string>MacSlot</string>
	<key>CFBundleDisplayName</key>
	<string>MacSlot</string>
	<key>CFBundleIdentifier</key>
	<string>com.banana.macslot</string>
	<key>CFBundleExecutable</key>
	<string>macslot</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>0.1.0</string>
	<key>CFBundleVersion</key>
	<string>1</string>
	<key>LSMinimumSystemVersion</key>
	<string>11.0</string>
	<key>LSUIElement</key>
	<true/>
</dict>
</plist>
PLIST

# Ad-hoc sign so the Accessibility grant sticks to this bundle id.
codesign --force --sign - --identifier com.banana.macslot "$APP"
echo "built $APP"
echo "run:  open --stdout /tmp/macslot.log --stderr /tmp/macslot.log $APP"
