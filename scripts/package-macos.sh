#!/usr/bin/env bash
set -euo pipefail

# Match runs in a temporary keychain on a fresh GitHub-hosted runner.
identity=$(security find-identity -v -p codesigning | awk -F '"' '/"Developer ID Application: / {print $2}')
if [[ -z "$identity" || "$identity" == *$'\n'* ]]; then
  echo "Expected exactly one Developer ID Application identity after Match." >&2
  exit 1
fi

key_dir=$(mktemp -d)
trap 'rm -f "$key_dir/key.p8"; rmdir "$key_dir"' EXIT
(umask 077; printf '%s' "$APP_STORE_CONNECT_API_KEY_CONTENT" | base64 -D > "$key_dir/key.p8")
unset APP_STORE_CONNECT_API_KEY_CONTENT
notarize() {
  xcrun notarytool submit "$1" --key "$key_dir/key.p8" \
    --key-id "$APP_STORE_CONNECT_API_KEY_KEY_ID" --issuer "$APP_STORE_CONNECT_API_KEY_ISSUER_ID" \
    --wait --timeout 30m
}

# Override local ad hoc signing only for the release build.
config=$(jq -cn --arg id "$identity" '{bundle:{macOS:{signingIdentity:$id,hardenedRuntime:true}}}')
npm run build -- --target universal-apple-darwin --bundles app --config "$config" -- --locked
app="src-tauri/target/universal-apple-darwin/release/bundle/macos/Splitter Control.app"
for arch in arm64 x86_64; do
  lipo "$app/Contents/MacOS/splitter" -verify_arch "$arch"
done
codesign --verify --deep --strict --verbose=2 "$app"
codesign -dv --verbose=4 "$app" 2>&1 | grep -F "Authority=$identity"
ditto -c -k --keepParent "$app" "$RUNNER_TEMP/app.zip"
notarize "$RUNNER_TEMP/app.zip"
xcrun stapler staple "$app"
xcrun stapler validate "$app"
spctl --assess --type execute --verbose "$app"

mkdir -p "$RUNNER_TEMP/image"
ditto "$app" "$RUNNER_TEMP/image/Splitter Control.app"
ln -s /Applications "$RUNNER_TEMP/image/Applications"
hdiutil create -volname "Splitter Control" -srcfolder "$RUNNER_TEMP/image" -format UDZO "$DMG"
codesign --timestamp --sign "$identity" "$DMG"
notarize "$DMG"
xcrun stapler staple "$DMG"
xcrun stapler validate "$DMG"
codesign --verify --verbose=2 "$DMG"
spctl --assess --type open --context context:primary-signature --verbose "$DMG"
