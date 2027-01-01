<p align="center"><img src="docs/orla/banner.png" width="100%" alt="Orla · Windows 11"></p>
<p align="center">
  <a href="https://github.com/designstudio/Orla/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/designstudio/Orla?style=flat-square&color=178577"></a>
  <a href="https://github.com/designstudio/Orla/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/designstudio/Orla/total?style=flat-square&color=166477"></a>
  <a href="https://github.com/designstudio/Orla/actions/workflows/ci.yml"><img alt="Windows CI" src="https://img.shields.io/github/actions/workflow/status/designstudio/Orla/ci.yml?branch=main&style=flat-square&label=Windows"></a>
  <a href="LICENSE"><img alt="GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-344c64?style=flat-square"></a>
</p>
<h1 align="center">Orla · A floating taskbar for Windows 11</h1>
<p align="center">
  <a href="https://github.com/designstudio/Orla/releases/latest"><b>Download for Windows x64</b></a> ·
  <a href="CHANGELOG.md">What's new</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="https://github.com/designstudio/Orla/issues/new/choose">Feedback</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a>
</p>

Keep your apps in one glass island and your music, tray and clock in another. Orla centers your apps by default. Hover over a song and the playback buttons slide out to the left, keeping your apps where you put them.

> **Try it alongside Windows.** Download the portable [Orla.exe](https://github.com/designstudio/Orla/releases/latest/download/Orla.exe) and run `.\Orla.exe --try` in PowerShell. A normal launch hides the Windows taskbar until you quit. Explorer keeps running.

## Make it yours

Right-click an empty part of either island and open **Settings → Islands**. Drag the sliders to see the change on your desktop. Switch on **This monitor only** to adjust a second screen independently. Export your style as JSON before exploring the presets.

| Corners and shadows | Switching profiles |
|:--:|:--:|
| ![Live adjustment of the two corner radii and shadow](docs/orla/corners.gif) | ![Aurora, Grafite, Laguna and Smooth](docs/orla/profiles.gif) |

<details>
<summary>See the full settings window in light and dark mode</summary>

![Glass settings](docs/orla/studio.png)
![Island colours](docs/orla/studio-colours.png)

</details>

## From a song to the forecast

Click the cover to open the player. Drag the progress bar to seek when the app allows it. Click the title on the taskbar to pause. When playback stops, the forecast can take its place. Hover over the weather to see the next few hours.

<p align="center"><img src="docs/orla/player.gif" width="520" alt="Expanded player with playback progress"></p>

| Playback controls | Weather at rest |
|:--:|:--:|
| ![Previous, pause and next](docs/orla/islands-controls.png) | ![Current weather and daily range](docs/orla/islands-weather.png) |

Choose **General → Priority** to decide what happens when a notification arrives during playback. The default briefly shows volume, brightness and connected devices. Choose Music to keep the current track visible.

## A closer look

| Quick settings in light mode | Monochrome in dark mode |
|:--:|:--:|
| ![Light controls](docs/orla/islands-quick.png) | ![Neutral controls](docs/orla/quick-mono.png) |

Scroll over an app to change its volume. Click the clock or press **Win+N** to read notifications above the calendar. Use **Alt+Tab** to switch windows. In **Bar**, choose a preview size and hover delay, or turn on the virtual desktop indicator.

<details>
<summary>Notification history, forecast, window switcher and previews</summary>

<p align="center"><img src="docs/orla/islands-center.png" width="44%" alt="Notification center"> <img src="docs/orla/weather.png" width="48%" alt="Forecast"></p>

![Alt+Tab](docs/orla/switcher.png)
<p align="center"><img src="docs/orla/media-preview.png" alt="Media window preview"></p>

</details>

_The first two GIFs were recorded in Orla settings. The banner, screenshots and player frames use the native renderer with sample data. Window thumbnails are placeholders to keep private windows out of the gallery._

## Install and recover

1. Download the x64 installer from the [latest release](https://github.com/designstudio/Orla/releases/latest). The installer runs under your Windows account. The binaries are unsigned. Compare your download with `SHA256SUMS.txt`.
2. Open **General → Start with Windows** to choose whether Orla starts at sign-in. **About → Check now** checks GitHub Releases for updates.
3. Quit from **About** to bring back the Windows taskbar. A separate process watches for unexpected exits. If the bar is still missing, run the following from the folder containing Orla.exe.

```powershell
.\Orla.exe --quit
.\Orla.exe --restore
```

Uninstall from **Windows Settings → Apps → Installed apps**. Settings remain in `%LOCALAPPDATA%\SmoothIslands`.

## Performance and limits

On one 1080p desktop with 16 logical processors and an RTX 5070, 30 samples averaged **0.19% CPU** and **87.4 MiB** of working set including the recovery process. The main process averaged **0.011% GPU** across its engines. These are short desktop measurements and exclude GPU work by Windows’ compositor. [Test notes in Portuguese](docs/ESTABILIDADE.md)

File drops depend on the target app. Notification badges reflect Windows events and can differ from unread counts inside an app. Mixed-DPI layouts were tested in simulation. Physical multi-monitor setups and full-screen games need more coverage.

## Privacy

Weather is optional. City search and forecasts use Open-Meteo. IP detection contacts ipwho.is when requested. Orla stores the selected city and coordinates locally. Windows notification access powers history and badges. Clearing notifications in Orla also dismisses them in Windows. Keep private calendar URLs and configuration files out of public issues.

## Build and contribute

Orla uses Rust, Win32, Windows Composition, Direct2D and DirectWrite. On Windows x64, install Rust MSVC, Visual Studio C++ Build Tools and the Windows SDK.

```powershell
cargo build --locked --profile fast -p smooth-shell
.\target\fast\smooth-desktop.exe --try
```

[Contributing](CONTRIBUTING.md) · [Packaging and upstream](docs/RELEASING.md) · [Feature guide in Portuguese](docs/ILHAS.md) · [Report a bug](https://github.com/designstudio/Orla/issues/new/choose)

Orla is an independent fork of [Smooth Desktop](https://github.com/laroping/smooth-desktop) 1.0.5. Thanks to [fursonek](https://github.com/fursonek/smooth), laroping, Lemxy and the Smooth and WinRust contributors. [GPL-3.0-only](LICENSE) · [WinRust](licenses/winrust) · [Original README](README-UPSTREAM.md)
