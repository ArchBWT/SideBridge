<a href="README.md">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/Language-English-0A84FF?style=for-the-badge&amp;labelColor=27272A"/>
    <img src="https://img.shields.io/badge/Language-English-007AFF?style=for-the-badge" alt="English"/>
  </picture>
</a>
<a href="README_RU.md">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/Language-Русский-3B6EA5?style=for-the-badge&amp;labelColor=27272A"/>
    <img src="https://img.shields.io/badge/Language-Русский-3B6EA5?style=for-the-badge" alt="Русский"/>
  </picture>
</a>

<div align="center">
  <br/>
  <img src="assets/banner.png" alt="SideBridge made by TalArc Banner" width="100%"/>
</div>

<h1 align="center">SideBridge — made by TalArc</h1>

<p align="center"><i>One keyboard, one trackpad, one clipboard, and one Touch Bar across macOS and Arch Linux (Hyprland).</i></p>

<div align="center">

<a href="https://github.com/ArchBWT/SideBridge/releases/latest">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/v/release/ArchBWT/SideBridge?style=for-the-badge&amp;color=0A84FF&amp;labelColor=27272A"/>
    <img src="https://img.shields.io/github/v/release/ArchBWT/SideBridge?style=for-the-badge&amp;color=007AFF" alt="Latest Release"/>
  </picture>
</a>
<a href="https://github.com/ArchBWT/SideBridge/blob/main/LICENSE">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/license/ArchBWT/SideBridge?style=for-the-badge&amp;color=22C55E&amp;labelColor=27272A"/>
    <img src="https://img.shields.io/github/license/ArchBWT/SideBridge?style=for-the-badge&amp;color=16A34A" alt="License: MIT"/>
  </picture>
</a>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/macOS-ARM64%20%2B%20Intel-E4E4E7?style=for-the-badge&amp;labelColor=27272A"/>
  <img src="https://img.shields.io/badge/macOS-ARM64%20%2B%20Intel-18181B?style=for-the-badge" alt="macOS Universal"/>
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/Arch%20Linux-Hyprland-1793D1?style=for-the-badge&amp;labelColor=27272A"/>
  <img src="https://img.shields.io/badge/Arch%20Linux-Hyprland-1793D1?style=for-the-badge" alt="Arch Linux Hyprland"/>
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/Built%20with-Rust%20%2B%20CPUI-F97316?style=for-the-badge&amp;labelColor=27272A"/>
  <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20CPUI-EA580C?style=for-the-badge" alt="Rust + CPUI"/>
</picture>

</div>

---

> **What you can install:** Grab prebuilt binaries for **macOS Universal (Apple Silicon ARM64 + Intel x86_64 `.dmg`)** and **Arch Linux (`x86_64` tarball + `PKGBUILD` + Ryoku QS Bar plugin)** from the [latest GitHub Release](https://github.com/ArchBWT/SideBridge/releases/latest). Built as a single native Rust executable using [CPUI](https://github.com/DEEIX-AI/cpui) — no Electron, no WebView, no GPU context overhead.

## Interface

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/overview.png" alt="SideBridge Overview and Interactive Desk Map" width="100%"/><br/>
      <sub><b>Overview</b> — Interactive Desk Map, live RTT ping, Lan Mouse service &amp; peer config</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/touchbar.png" alt="SideBridge Live OLED Touch Bar Preview" width="100%"/><br/>
      <sub><b>Touch Bar</b> — Live OLED strip preview with red MIC status and one-click MTMR export</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="docs/screenshots/clipboard.png" alt="SideBridge LAN Clipboard Sync for Text, Files and Folders" width="68%"/><br/>
      <sub><b>Clipboard</b> — LAN sync for text, files, and nested folders up to 256 MB (<code>⌘C</code> → <code>⌘V</code> across machines)</sub>
    </td>
  </tr>
</table>

---

## Capabilities

| Subsystem | What SideBridge handles |
| --- | --- |
| **Desk KVM (`lan-mouse`)** | Manages `~/.config/lan-mouse/config.toml`, crossing edge (`Left / Right / Top / Bottom`), SHA-256 fingerprint copy, and daemon lifecycle (`systemctl --user` on Arch, `Lan Mouse.app` on macOS). |
| **Clipboard Sync (Text + Files & Folders)** | Built-in LAN-only HTTP transfer server (`:14244`). Copy text, files, or folders on one machine and paste natively on the other via `wl-copy` (`text/uri-list`) on Wayland or `NSPasteboard` on macOS. |
| **Touch Bar (MTMR)** | Live OLED strip designer with per-group switches (workspaces `1–4`, terminal, screenshot, language, window controls, media, live red `MIC` indicator, volume) and one-click `items.json` export. |
| **Layout & Scroll Fixes** | Pairs cleanly with `fcitx5` layout toggling (immune to `wlroots` `group=0` resets on modifier release) and monitors patched `wlroots` scroll-sign fixes. |
| **Top Bar Integration** | Native `NSStatusItem` on macOS menu bar, `StatusNotifierItem` on Linux, plus an included **Ryoku QS Bar plugin** (`extras/ryoku-plugin/`) with left-click launch and right-click quick status panel. |
| **Network Diagnostics** | Live ICMP latency readout (`tabular-nums`), Wi-Fi `power_save` spike detector, and low-latency direct Ethernet guidance. |

---

## Quick Start

### Arch Linux (`x86_64`)

**Option A — Prebuilt release archive:**
```bash
tar -xzf SideBridge-*-arch-x86_64.tar.gz
install -Dm755 sidebridge ~/.local/bin/sidebridge
install -Dm644 sidebridge.desktop ~/.local/share/applications/sidebridge.desktop
```

**Option B — Build & install via `PKGBUILD`:**
```bash
git clone https://github.com/ArchBWT/SideBridge.git
cd SideBridge
makepkg -si
```

**Optional — Install the Ryoku QS Bar top-bar plugin:**
```bash
ryoku plugin add ./extras/ryoku-plugin --bar --yes
ryoku-shell bar move sidebridge --section left --after volume
```

### macOS 13+ Ventura (Apple Silicon ARM64 + Intel x86_64)

**Option A — Universal `.dmg`:**
1. Download `SideBridge-0.1.0-universal.dmg` from [Releases](https://github.com/ArchBWT/SideBridge/releases/latest).
2. Drag **SideBridge.app** to `/Applications`.
3. If macOS flags the ad-hoc signed bundle, run:
   ```bash
   xattr -rd com.apple.quarantine "/Applications/SideBridge.app"
   ```

**Option B — Build Universal binary locally on macOS:**
```bash
git clone https://github.com/ArchBWT/SideBridge.git
cd SideBridge
./scripts/build-macos-universal.sh
```
Produces `dist/macos/SideBridge.app` and `dist/macos/SideBridge-0.1.0-universal.dmg` (both `arm64` and `x86_64` combined via `lipo`).

---

## Architecture & Ports

| Port | Protocol | Purpose | Access |
| --- | --- | --- | --- |
| `4242` | UDP (DTLS) | `lan-mouse` pointer & keyboard transport | LAN (`192.168.1.*`) |
| `14243` | TCP (HTTP) | PipeWire microphone mute bridge for MTMR Touch Bar | LAN (`192.168.1.*`, `127.0.0.1`) |
| `14244` | TCP (HTTP) | SideBridge clipboard sync (text & `.tar` file/folder transfers up to 256 MB) | LAN (`192.168.1.*`, `127.0.0.1`) |

---

## Development & Tests

```bash
cargo test            # Unit tests + cpui-test headless UI suite
cargo build --release # Optimized LTO native binary
```

## License

Released under the [MIT License](LICENSE) — © 2026 Maxim Kuznetsov (**TalArc**).
