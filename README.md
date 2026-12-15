# Splitter Control

A Tauri desktop app for PureTools PT-SP-HDxx HDMI 2.1 splitters. Monitor input sync, output connections and temperature, toggle individual streams, and change HDCP across all outputs.

Connect the powered splitter’s **SERVICE** port with a USB data cable. If you use a dock, try a USB-A port. Select **Off · User mode** for Blackmagic equipment or **On · Factory** to restore HDCP. The app reads the setting back after each change.

Tested on Apple Silicon with a PT-SP-HD14-48G running V1.10.35. Windows is untested. Bypass and EDID support vary by firmware. **EDID upload is experimental** and can overwrite your custom EDID.

## Development

Install Node.js, rustup and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Run `npm ci`, then `npm run dev` to launch the app or `npm run build` to package it.

## Authors

- Patrick Bassner ([@bassner](https://github.com/bassner))
- Valentin Lehmann ([@valentinlehmann](https://github.com/valentinlehmann))
- OpenAI Codex

## Distribution

After the first signed macOS release, install with `brew install --cask valentinlehmann/tap/splitter-control`. See [Release setup](RELEASING.md) for signing and publishing instructions.

[MIT license](LICENSE)
