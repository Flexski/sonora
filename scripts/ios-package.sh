#!/usr/bin/env bash
# Wraps the sonora-ios executable into Sonora.app, and optionally into an unsigned .ipa.
#
#   scripts/ios-package.sh <executable> <out-dir> [--ipa]
#
# The .ipa is unsigned on purpose: Sideloadly or SideStore signs it with your own Apple ID when
# you install it.
set -euo pipefail

exe=${1:?usage: ios-package.sh <executable> <out-dir> [--ipa]}
out=${2:?usage: ios-package.sh <executable> <out-dir> [--ipa]}
root=$(cd "$(dirname "$0")/.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)

app="$out/Payload/Sonora.app"
rm -rf "$out/Payload" "$out/Sonora.ipa"
mkdir -p "$app"
cp "$exe" "$app/sonora-ios"
chmod +x "$app/sonora-ios"
sed "s/@VERSION@/$version/g" "$root/packaging/ios/Info.plist" > "$app/Info.plist"
printf 'APPL????' > "$app/PkgInfo"

if [ "${3:-}" = "--ipa" ]; then
  (cd "$out" && zip -qry Sonora.ipa Payload)
  echo "wrote $out/Sonora.ipa"
fi
