# EdgeFlow gesture guide for Windows Precision Touchpads

[Download EdgeFlow for Windows x64](https://github.com/tonymounir/EdgeFlow/releases/latest/download/EdgeFlow-Windows-x64.zip) or follow the [three-finger drag setup](README.md#how-to-set-up-three-finger-drag-on-windows).

Run **EdgeFlow.exe** and choose **Gesture Guide**. Search by action or finger count, then choose **Watch matches**. Clear the search to **Watch all** 46 demos. Use **Speed** to slow playback to 0.5× or 0.75×, or speed it up to 1.5×. Drag the timeline to pause on any frame. Outside input fields, use **←** and **→** to browse, **/** to search, and **Space** on the page background to play or pause. [Preview gestures online](https://tonymounir.github.io/EdgeFlow/gestures.html) or [read the gesture reference](Gesture-reference.md). The guide illustrates the original combined profile. Your live settings remain in the native app.

Choose a profile, then select a zone or gesture on the touchpad map. Edit its action on the right. Changes save automatically. Open Settings to change slide speed, zone sizes, startup, full-screen behavior or click requirements. Select Back to editor to return.

Use Search gestures to jump to an action, such as brightness or pinch. Manage Profiles switches between existing apps. To remove a profile, first select it and then choose Manage Profiles again. Custom Gesture opens the list of configurable gestures. Sensitivity opens Preferences. Windows Touchpad opens the system settings for your hardware.

The map displays live contacts in orange. Choose the brightness edge to see the current level and adjust it on a supported built-in display. EdgeFlow stores your profiles locally in %APPDATA%\EdgeFlow.

## Resizing EdgeFlow

Wide windows show the map and action editor side by side. In a narrow window, select a zone or choose Zone editor to edit the selection. Choose Touchpad map to return. You can also search by name and press Enter to open the selected zone. If the window is short, use the mouse wheel, vertical scrollbar or Tab to reach the remaining controls.

## Choose a mode

Select either Drag cell on the three-finger row in EdgeFlow. Choose three-finger drag to move windows or select text. Choose iPad navigation instead for sideways app switching, down for Search and up for Start. Pause at the end of an upward swipe for at least half a second before lifting to open Task View. Turning both modes off restores ordinary configurable three-finger swipes.

Windows Settings > Bluetooth & devices > Touchpad should have three-finger swipes set to Nothing and four-finger swipes set to Switch desktops and show desktop. Three-finger tap opens Search and four-finger tap opens notifications. Four-finger swipes handle Task View, desktop and desktop switching.

## Combined profile

- Four-finger pinch and release toggles Start. Hold the pinch for half a second before lifting for Task View. Spread to show or restore the desktop.
- Five fingers sideways switch windows. Swipe up for Start or down for Search. In Chrome, Edge and Firefox, up goes back and down goes forward. Tap five fingers for Quick Settings.
- In Microsoft Edge, twist two fingers at least 40 degrees for PDF rotation. This sends Ctrl + [ or Ctrl + ] throughout Edge. To disable it, select Pinch in EdgeFlow and clear the PDF rotation option.
- Slide in along the left edge for volume, right for brightness, top for window switching and bottom for horizontal scrolling.
- Tap top left once for desktop, twice to zoom in or three times to reset zoom. Hold for taskbar focus. Tap top right once for Task View or twice for notifications. Hold for Widgets.
- Physically click bottom left to lock your PC. Click bottom right once to play or pause, twice to skip or three times for the previous track. Hold bottom right for Quick Settings.

## Profiles and backups

Use Export in EdgeFlow before importing a profile. Mac-and-iPad.json uses drag. iPad-navigation.json replaces drag with three-finger navigation. Import replaces your mappings. For single changes, use the native controls. The guide's Profile editor works on a copy. Load a recent export there, edit and download it, then use Import in EdgeFlow.

This Windows build keeps the original profile format. Avoid running two versions at once.

## Security in this Windows build

Use profiles from trusted sources. Read the shortcut list before confirming. Even ordinary shortcuts can affect the active window or clipboard. The Import button rejects files larger than 1 MiB, more than 128 app profiles, more than 20 distinct custom shortcuts, programs, websites, shell commands and action sequences. This applies to your own exports too. Keep the original as a reference if you have advanced assignments.

Add trusted programs, HTTPS websites and sequences manually in the dashboard. Use full paths to .exe files on fixed drives. Shell commands are disabled. If you edit settings outside EdgeFlow, actions with custom shortcuts or external targets do not reload automatically. The app trusts your existing settings.json at startup. Never replace it with an untrusted file. Run EdgeFlow as a standard user. Diagnostic mode logs touch data and should stay off for normal use.

Older backups and upstream builds do not include these protections.

## Build from source

With Rust and LLVM-MinGW on PATH run these commands in the source directory.

    cargo +stable-x86_64-pc-windows-gnullvm test --release --locked
    cargo +stable-x86_64-pc-windows-gnullvm build --release --locked

Cargo produces target/release/edgeflow.exe. Install it as EdgeFlow.exe. The guide is embedded at build time.
