<p align="center">
  <img src="src-tauri/icons/icon.png" width="112" alt="">
</p>
<h1 align="center">Splitter Control</h1>
<p align="center">
  Control your PureTools HDMI splitter over USB from your Mac.<br>
  Check the signal, switch individual outputs, and set HDCP for Blackmagic gear.
</p>
<p align="center">
  <a href="#install-on-macos"><strong>Install on macOS</strong></a> ·
  <a href="https://github.com/valentinlehmann/splitter-config/releases">Releases</a> ·
  <a href="#connect-your-splitter">Quick start</a> ·
  <a href="https://github.com/valentinlehmann/splitter-config/issues">Report an issue</a>
</p>

![Splitter Control showing a synced input, displays on outputs 1 and 2, and HDCP off in User mode](docs/splitter-control.png)

<p align="center"><sub>App preview with simulated data from a 1 × 4 splitter.</sub></p>

## Install on macOS

The universal macOS package supports both Apple Silicon and Intel Macs.

**Direct download** — Get the `.dmg` from [GitHub Releases](https://github.com/valentinlehmann/splitter-config/releases), open it, and drag **Splitter Control** into **Applications**.

**Homebrew** — Run this command in Terminal.

```sh
brew install --cask valentinlehmann/tap/splitter-control
```

## Connect your splitter

1. Power on the splitter and connect its **SERVICE** port to your Mac with a USB data cable.
2. Open **Splitter Control**. If several splitters are connected, select the USB port for the one you want to control.
3. Check **IN 1** for sync and the numbered outputs for connected displays. Under **Output streams**, you can switch off one display while keeping the others live.

With **Auto-refresh** enabled, the app checks signal status, stream settings, and chip temperature every five seconds.

### Using Blackmagic equipment

If a Blackmagic monitor or converter flickers or shows a black screen, try **Off · User mode** under **Output HDCP**. This turns HDCP off for **all outputs** and leaves your EDID settings alone. Protected video may be unavailable in this mode.

Select **On · Factory** to restore HDCP. The app reads the setting back from the splitter after each change. The splitter remembers it across power cycles.

## Compatibility and troubleshooting

Tested on Apple Silicon with a **PureTools PT-SP-HD14-48G** running firmware **V1.10.35**. Other PT-SP-HDxx models, Intel Macs, and Windows builds are untested.

- **Splitter missing?** Try a USB-A port on your dock, close other serial tools, then click **Rescan USB**.
- **Need the device’s exact reply?** Open **Advanced & diagnostics** to view the command log, query the firmware, or check a stream.
- **Changing EDID?** Bypass and EDID support depend on firmware. EDID upload is experimental and can overwrite your custom EDID. Keep a backup.

<details>
<summary>Build from source</summary>

Install Node.js, rustup, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). From the repository root, run `npm ci`, then `npm run dev` to launch the app or `npm run build` to package it.

See [Release setup](RELEASING.md) for signing and publishing instructions.

</details>

---

By [Patrick Bassner](https://github.com/bassner), [Valentin Lehmann](https://github.com/valentinlehmann), and OpenAI Codex · [MIT license](LICENSE)
