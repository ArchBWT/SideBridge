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

<p align="center"><i>Одна клавиатура, один трекпад, общий буфер обмена для файлов и папок и единый Touch Bar для macOS и Arch Linux (Hyprland).</i></p>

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

> **Готовые сборки:** В [разделе релизов](https://github.com/ArchBWT/SideBridge/releases/latest) доступны нативные сборки под **macOS Universal (Apple Silicon ARM64 + Intel x86_64 `.dmg`)** и **Arch Linux (`x86_64` архив + `PKGBUILD` + плагин для топ-бара Ryoku)**. Приложение написано на **Rust + [CPUI](https://github.com/DEEIX-AI/cpui)** — один лёгкий бинарник без Electron и WebView.

## Интерфейс

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/overview.png" alt="SideBridge Overview" width="100%"/><br/>
      <sub><b>Overview</b> — Интерактивная схема стола, живой пинг, управление Lan Mouse и настройка пира</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/touchbar.png" alt="SideBridge Touch Bar" width="100%"/><br/>
      <sub><b>Touch Bar</b> — Живое OLED-превью с красным индикатором микрофона и экспортом в MTMR</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="docs/screenshots/clipboard.png" alt="SideBridge Clipboard Sync" width="68%"/><br/>
      <sub><b>Clipboard</b> — Синхронизация текста, файлов и папок до 256 МБ по LAN (<code>⌘C</code> → <code>⌘V</code> между системами)</sub>
    </td>
  </tr>
</table>

---

## Возможности

| Модуль | Что делает SideBridge |
| --- | --- |
| **KVM (`lan-mouse`)** | Управляет `~/.config/lan-mouse/config.toml`, гранью перехода (`Left / Right / Top / Bottom`), копированием SHA-256 отпечатка и сервисом (`systemctl --user` на Arch / `Lan Mouse.app` на macOS). |
| **Буфер обмена (текст + файлы и папки)** | Встроенный LAN-сервер (`:14244`). Копируешь текст, файл или папку на одном ПК — они передаются в `.tar` по локальной сети и сразу попадают в системный буфер второго ПК (`wl-copy --type text/uri-list` на Wayland / `NSPasteboard` на macOS). |
| **Touch Bar (MTMR)** | Визуальный редактор кнопок с живым OLED-превью (воркспейсы `1–4`, терминал, скриншот, язык, окна, медиа, живой красный `MIC`, громкость) и сохранением `items.json` в один клик. |
| **Раскладка и скролл** | Контроль раскладки `fcitx5` (без сброса при отпускании `Command`/`Shift` на `wlroots`) и статуса патча инверсии скролла трекпада. |
| **Топ-бар** | Нативный `NSStatusItem` на macOS, `StatusNotifierItem` на Linux + готовый плагин для **Ryoku QS Bar** (`extras/ryoku-plugin/`). |
| **Сеть и задержки** | Живой ICMP-пинг (`tabular-nums`), проверка Wi-Fi `power_save` и советы по прямому Ethernet-линку. |

---

## Быстрая установка

### Arch Linux (`x86_64`)

**Из готового архива релиза:**
```bash
tar -xzf SideBridge-*-arch-x86_64.tar.gz
install -Dm755 sidebridge ~/.local/bin/sidebridge
install -Dm644 sidebridge.desktop ~/.local/share/applications/sidebridge.desktop
```

**Сборка системного пакета (`PKGBUILD`):**
```bash
git clone https://github.com/ArchBWT/SideBridge.git
cd SideBridge
makepkg -si
```

**Плагин на топ-бар Ryoku (опционально):**
```bash
ryoku plugin add ./extras/ryoku-plugin --bar --yes
ryoku-shell bar move sidebridge --section left --after volume
```

### macOS 13+ Ventura (Apple Silicon ARM64 + Intel x86_64)

**Готовый Universal `.dmg`:**
1. Скачай `SideBridge-0.1.0-universal.dmg` из [Releases](https://github.com/ArchBWT/SideBridge/releases/latest).
2. Перетащи **SideBridge.app** в `/Applications`.
3. Сними карантин для локально подписанного приложения:
   ```bash
   xattr -rd com.apple.quarantine "/Applications/SideBridge.app"
   ```

**Локальная сборка Universal-версии на Mac:**
```bash
git clone https://github.com/ArchBWT/SideBridge.git
cd SideBridge
./scripts/build-macos-universal.sh
```

---

## Лицензия

[MIT License](LICENSE) — © 2026 Maxim Kuznetsov (**TalArc**).
