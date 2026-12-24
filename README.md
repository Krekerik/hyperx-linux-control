# HyperX Control (Linux Desktop)

Native Linux desktop companion app for **HyperX wireless headsets** (**Rust + `hidapi` + Tauri v2 + React/TypeScript**) with a KDE/Wayland System Tray, 10-band onboard EQ with 18 built-in presets, JSON import/export compatible with `cloud3s-web-control` and the Android app, and modular support for 8 HyperX wireless headset families.

## Supported Headsets

| Model | USB VID:PID | Capabilities |
|---|---|---|
| **HyperX Cloud III S Wireless** | `03f0:06be`, `03f0:02cc` | 10-band EQ, battery (120 h 2.4G / 200 h BT), charging, auto-off, sidetone + level, mic mute, voice prompts, playback mute, EQ slot, SKU color, live events |
| **HyperX Cloud III Wireless** | `03f0:05b7`, `03f0:0c9d` | Battery (120 h), charging, mic mute, sidetone + level, auto-off, playback mute |
| **HyperX Cloud Alpha Wireless** | `03f0:098d`, `03f0:1743`, `03f0:1765` | Battery (300 h), charging, mic mute, sidetone, voice prompts, auto-off |
| **HyperX Cloud Alpha 2 Wireless** | `03f0:08be` | Battery + voltage (250 h), charging, sidetone + level (0–20), chat-mix, EQ preset slot (1–3) |
| **HyperX Cloud II Wireless (HP & DTS)** | `03f0:018b`, `03f0:0696`, `03f0:0d93` | Battery (30 h), charging, mic mute, sidetone, auto-off |
| **HyperX Cloud II Wireless (Kingston)** | `0951:1718` | Battery (30 h), charging, sidetone, auto-off |
| **HyperX Cloud II Core Wireless** | `03f0:069f`, `03f0:0995` | Battery (80 h), charging, mic mute, sidetone + level, auto-off, playback mute |
| **HyperX Cloud Flight Wireless** | `0951:16c4`, `0951:1723`, `0951:1749`, `03f0:0e90` | Battery (30 h via voltage curve), charging, mute events |

## Quick Start on CachyOS / Arch Linux

### One-line Install (prebuilt package, recommended)
```bash
sudo pacman -U https://github.com/Krekerik/hyperx-linux-control/releases/download/v1.0.0/hyperx-control-1.0.0-1-x86_64.pkg.tar.zst
```

### Build & Install via `makepkg`
```bash
git clone https://github.com/Krekerik/hyperx-linux-control.git
cd hyperx-linux-control/packaging/arch
makepkg -si
```

### AUR (`yay`, `paru`, `shelly`) — coming soon
The AUR package (`hyperx-control`) is prepared in [`packaging/arch/`](packaging/arch/) and will be published once AUR re-opens new account registrations. See [`packaging/arch/AUR_README.md`](packaging/arch/AUR_README.md).

### Build from Source (manual)
```bash
npm install
npm run build
cd src-tauri && cargo build --release --features custom-protocol
./target/release/hyperx-control
```

## Companion App

- **Android:** [Krekerik/cloud3s-android-control](https://github.com/Krekerik/cloud3s-android-control) — same EQ presets and JSON schema over USB-OTG on Android.

## udev Rules & Cloud III S Kernel Quirk

1. **udev rules:** Install `packaging/udev/99-hyperx-control.rules` to `/etc/udev/rules.d/` (or click **Install udev rules (pkexec)** inside the app).
2. **Cloud III S Wireless (`03f0:02cc` / `03f0:06be`) battery readout on Linux kernel >= 7.2:**
   Add `usbcore.quirks=03f0:02cc:r` (or `03f0:06be:r` for rev. 1) to your bootloader kernel parameters, or apply temporarily inside the app (**Apply runtime quirk**), then unplug the dongle for 5 seconds and plug it back in.

## Credits

- **[Tomlacko/cloud3s-web-control](https://github.com/Tomlacko/cloud3s-web-control)** — Cloud III S HID protocol, presets, and JSON schema (The Unlicense).
- **[LennardKittner/HyperHeadset](https://github.com/LennardKittner/HyperHeadset)** — Cloud III, Cloud Alpha, Cloud II, Cloud II Core, Cloud Flight drivers and Linux `usbcore.quirks` discovery.
- **[Sapd/HeadsetControl](https://github.com/Sapd/HeadsetControl)** — Cloud Alpha 2 Wireless & Kingston Cloud II protocol documentation.
- **[HeyOkay/HaloBattery](https://github.com/HeyOkay/HaloBattery)** — hardware verification for Cloud III S dongle PIDs and charging states.

*Not affiliated with HyperX or HP Inc. HyperX and NGENUITY are trademarks of HP Inc.*

## License

MIT License — see [LICENSE](LICENSE).
