# EdgeFlow — Custom touchpad gestures for Windows

EdgeFlow is a free, open-source Windows Precision Touchpad utility. Use Mac-style three-finger drag to move windows, slide along the touchpad edges to change volume and screen brightness, or assign shortcuts to individual apps.

[![Watch the 35-second EdgeFlow tour with the Windows touchpad dashboard](docs/media/cover.png)](https://tonymounir.github.io/EdgeFlow/#tour)

**[▶ Watch the interactive tour · 35 seconds](https://tonymounir.github.io/EdgeFlow/#tour)** · [Try all 46 interactive demos](https://tonymounir.github.io/EdgeFlow/gestures.html)

See how to set up three-finger drag, slide along the edges for volume and brightness, and pinch to open Task View. Jump to any of seven chapters, follow the English subtitles, or open a gesture to try it in the interactive guide.

| Touchpad dashboard | Animated gesture guide |
| --- | --- |
| [![Touchpad zones, brightness controls and gesture assignments](docs/media/dashboard.png)](docs/media/dashboard.png) | [![Three-finger drag lesson with playback speed and timeline controls](docs/media/lessons.png)](docs/media/lessons.png) |

**[Download EdgeFlow for Windows x64](https://github.com/tonymounir/EdgeFlow/releases/latest/download/EdgeFlow-Windows-x64.zip)** · [Release notes and SHA-256 checksums](https://github.com/tonymounir/EdgeFlow/releases) · [Gesture setup](Gestures.md)

Developed and maintained by [Tony Mounir](https://github.com/tonymounir).

## How to set up three-finger drag on Windows

1. Extract the ZIP to a folder you plan to keep and run **EdgeFlow.exe** as a standard user. The current build is unsigned, so Windows may show a warning. Only run a copy you trust.
2. In Windows **Touchpad** settings, set **Three-finger gestures → Swipes** to **Nothing**. This prevents Windows from switching apps while you drag.
3. In EdgeFlow, select either movement cell in the **3 fingers** row and enable **Three-finger drag in all apps**.
4. Place the pointer over a window’s title bar and move three fingers together to drag it. Try the same gesture over text to select it.

Close the dashboard to keep gestures running in the system tray. Launch EdgeFlow again to reopen it. Open **Gesture Guide** and search for an action like “brightness” or a finger count like “three fingers”. Select **Watch matches** to play just those examples. Use the speed selector or drag the playback slider to inspect each movement.

[Browse all 46 gestures](Gesture-reference.md) · [Drag and drop](Gesture-reference.md#drag-and-drop) · [Browser history](Gesture-reference.md#browser-history) · [Media controls](Gesture-reference.md#play-or-pause) · [Split an edge](Gesture-reference.md#split-an-edge)

## Touchpad edge controls and corner shortcuts

These mappings come with the **Mac-and-iPad.json** profile. Select a zone on the touchpad map to change its action.

| Gesture | Action |
| --- | --- |
| Slide in from the left edge, then move up or down | Raise or lower the volume |
| Slide in from the right edge, then move up or down | Adjust brightness on a supported built-in display |
| Slide along the top edge | Switch windows |
| Slide along the bottom edge | Scroll horizontally |
| Tap the top-left or top-right corner | Show the desktop or open Task View |
| Click the bottom-right corner once, twice or three times | Play or pause, skip ahead or go back a track |

## Mac-style drag or iPad-style navigation

Use **Export** to back up your settings before choosing **Import**. Importing one of the included profiles replaces your current mappings.

| Profile | Three-finger movement | Other examples |
| --- | --- | --- |
| Mac-and-iPad.json | Drag windows or select text | Pinch for Start, spread for desktop, five-finger app switching |
| iPad-navigation.json | Switch apps, open Start or search | Pause during an upward swipe for Task View |

Use **Add App** to customize gestures for a specific program. For example, the combined profile maps five-finger up and down swipes to browser history in Chrome, Edge and Firefox. [See all profile shortcuts](Gestures.md#combined-profile).

## What does EdgeFlow add to Windows touchpad settings?

[Windows touchpad settings](https://support.microsoft.com/en-us/windows/hardware/input-devices/touch-gestures-for-windows) let you customize three- and four-finger gestures. If you only want to switch desktops or open Task View, start there. EdgeFlow adds three-finger dragging, edge sliders, corner actions and different mappings for individual apps.

**Can I use three-finger drag and iPad navigation together?** Choose one mode at a time. Both use the same three-finger movements. You can keep Windows four-finger desktop switching enabled with either mode.

**How do I adjust the volume in smaller steps?** Hold **Ctrl + Shift** while sliding along the volume edge. The same shortcut gives finer brightness control.

## Compatibility and troubleshooting

**Which touchpads work with EdgeFlow?** The Windows download requires an x64 PC with a Windows Precision Touchpad. The dashboard shows live contacts as orange dots. If the touchpad reports only four fingers, use a different gesture for five-finger actions.

**Why does a swipe trigger two actions?** Windows and EdgeFlow can both respond to the same movement. Disable the overlapping Windows swipe or change the EdgeFlow assignment. [Compare gesture modes and Windows settings](Gestures.md#choose-a-mode).

## Local settings

EdgeFlow stores settings in `%APPDATA%\EdgeFlow\settings.json`. To upgrade from v0.10.0, export your profile in the old app, turn off **Start with Windows**, and quit it from the tray. Launch the new version, import the profile, and re-enable startup if desired. To uninstall, disable startup, quit EdgeFlow, and remove the extracted folder.

The Windows build blocks shell commands and restricts profile imports. Review shortcuts before importing. For details, see [security and profile restrictions](Gestures.md#security-in-this-windows-build).

## Build from source

On Windows, install Rust with rustup and put LLVM-MinGW on PATH. Run these commands in PowerShell from the repository root.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnullvm
$env:EDGEFLOW_TEST_PROFILES = $PWD.Path
cargo +stable-x86_64-pc-windows-gnullvm test --release --locked
cargo +stable-x86_64-pc-windows-gnullvm build --release --locked
Copy-Item target/release/edgeflow.exe EdgeFlow.exe
```

The Windows release includes the embedded guide. The inherited Linux source is outside the scope of this Windows release and does not include the Windows dashboard or Windows action restrictions.

## Update the website

Run `node tools/build-site.cjs` from the repository root after changing the app version or lessons. Commit the regenerated `docs/` files for GitHub Pages. The site reuses the desktop guide’s lesson definitions and animation renderer.

## Support EdgeFlow

EdgeFlow is free and open source. An optional donation helps Tony Mounir maintain the app and develop new gestures.

[![Donate with PayPal](docs/donate.svg)](https://paypal.me/TonyMonire)

## License

EdgeFlow is developed and maintained by **Tony Mounir** and distributed under the [MIT License](LICENSE).
