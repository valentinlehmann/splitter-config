#!/usr/bin/env bash
set -euo pipefail

version=${1:?expected a version}
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 1
sha=$(shasum -a 256 "${2:?expected a DMG path}" | cut -d' ' -f1)

cat <<RUBY
cask "splitter-control" do
  version "$version"
  sha256 "$sha"

  url "https://github.com/valentinlehmann/splitter-config/releases/download/v#{version}/Splitter-Control_#{version}_universal.dmg"
  name "Splitter Control"
  desc "Control PureTools HDMI splitters over USB"
  homepage "https://github.com/valentinlehmann/splitter-config"

  depends_on :macos

  app "Splitter Control.app"
end
RUBY
