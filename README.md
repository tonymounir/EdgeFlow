# EdgeFlow

Developed and maintained by [@tonymounir](https://github.com/tonymounir).

Customize a Windows Precision Touchpad with edge controls, corner actions and multi-finger gestures. EdgeFlow runs in the system tray and includes a native Windows dashboard with live touch feedback.

**[Download EdgeFlow for Windows x64](https://github.com/tonymounir/EdgeFlow/releases/latest/download/EdgeFlow-Windows-x64.zip)** · [All releases and checksums](https://github.com/tonymounir/EdgeFlow/releases) · [Gesture guide](Gestures.md)

## Get started

1. Download the Windows ZIP above and extract it to a folder you intend to keep. The green Code button on GitHub downloads source files.
2. Run **EdgeFlow.exe** as a standard user. This is an unsigned community build. Windows may show a warning. Only run a copy you trust.
3. Select a zone on the map or open **Gesture Guide** for animated examples. Close the dashboard to keep gestures running. Launch EdgeFlow again to reopen it, or use the tray menu to quit.
4. To enable a sample configuration, select **Import** and choose one of the included JSON files. Export your current settings first. Import replaces your mappings.

EdgeFlow targets 64-bit Windows PCs with a Precision Touchpad. The number of fingers tracked depends on the device. Brightness control requires a supported built-in display. Windows may already handle certain gestures. See [gesture setup](Gestures.md) for how to avoid conflicts.

## Choose a profile

| Profile | Three-finger movement | Other examples |
| --- | --- | --- |
| Mac-and-iPad.json | Drag windows or select text | Pinch for Start, spread for desktop, five-finger app switching |
| iPad-navigation.json | Switch apps, open Start or search | Pause during an upward swipe for Task View |

Both profiles include customizable edge controls for volume, brightness, window switching and scrolling. You can also set per-app gestures. The animated guide demonstrates optional assignments as well as profile defaults.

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

## Credits and license

EdgeFlow builds on open-source touchpad software by [arxhr007](https://github.com/arxhr007) and contributors. Distributed under the [MIT license](LICENSE).
