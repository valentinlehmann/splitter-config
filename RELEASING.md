# Publishing Splitter Control

## One-time setup

1. Install Ruby 3.4 and Bundler, then run `bundle install`. The Matchfile uses the same signing repository as Pagrr. Check for an existing **Developer ID Application** certificate and private key first. If you have one, import it with `bundle exec fastlane match import --type developer_id --platform macos --skip_provisioning_profiles`. Otherwise the Apple Developer Account Holder can run `bundle exec fastlane match developer_id` locally. CI only reads Match. No provisioning profile or installer certificate is needed.
2. Add the following [Actions repository secrets](https://github.com/valentinlehmann/splitter-config/settings/secrets/actions). GitHub does not share repository secrets automatically. The first five use Pagrr’s names and formats.

| Secret | Value |
| --- | --- |
| `MATCH_PASSWORD` | Match encryption passphrase |
| `MATCH_PAT` | Base64-encoded Git Basic authorization, as in Pagrr. Read access to the Match repository is sufficient. |
| `APP_STORE_CONNECT_API_KEY_CONTENT` | Base64-encoded contents of the Apple team API key (.p8) |
| `APP_STORE_CONNECT_API_KEY_ISSUER_ID` | Issuer ID for that team key |
| `APP_STORE_CONNECT_API_KEY_KEY_ID` | Key ID for that team key |
| `TAP_PAT` | Raw fine-grained GitHub token restricted to valentinlehmann/homebrew-tap with Contents read and write |

## Release

Set the same stable version in `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`. Run `cargo check --manifest-path src-tauri/Cargo.toml` to refresh Cargo.lock. Commit and push the changes, then tag the reviewed commit. For example, for 0.1.0 run `git tag v0.1.0` and `git push origin v0.1.0`.

The [release workflow](.github/workflows/release.yml) tests the app, builds a universal macOS binary, signs and notarizes the app and DMG, and publishes the DMG on GitHub. The tap job downloads the published asset, verifies its SHA-256 and pushes the generated cask to [homebrew-tap](https://github.com/valentinlehmann/homebrew-tap). If only that job fails, fix the problem and rerun failed jobs. Avoid rerunning an older release after a newer version is live.

Verify with `brew install --cask valentinlehmann/tap/splitter-control`.
