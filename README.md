# Privacy Shield

![Privacy Shield Banner](banner.jpeg)

Privacy Shield is a lightweight Windows utility for placing opaque,
always-on-top panels over parts of your screen during presentations, screen
sharing, or other activities.

**Privacy limitation:** A panel is a visual overlay, not secure redaction. It
does not remove or encrypt the underlying content, and screen-sharing or
recording software may capture the screen differently. Verify the behavior of
your capture setup before relying on an overlay.

## Features

- One frameless, solid-color, always-on-top panel per launch; run multiple
  independent panels at once.
- Drag a panel to move it and drag its edges or corners to resize it.
- Use the `...` button to choose a palette color or open the native custom-color
  dialog. Menu swatches show the available colors, and icons identify other
  actions. Right-clicking the panel does not open the menu.
- Menu and close controls brighten when the pointer enters the panel and fade
  back to visible silhouettes when it leaves.
- Choose **Lock Position and Size** to prevent moving or resizing that panel;
  the menu then offers **Unlock Position and Size**. The menu and close controls
  remain usable, and pointer input does not pass through the locked panel.
  New panels start unlocked, including those opened from shortcuts.
- Open **About...** from the menu to see the application icon, build version,
  author Vincent DEBOSSE, and a link to the repository.
- Close a panel using its `X` button or the menu. Escape and Alt+F4 do not
  target the non-activating panel.
- Export a Windows shortcut from the `...` menu to recreate that panel's
  current position, size, and color. The shortcut references the executable's
  location at export time and may need updating if the executable moves.
  Choose **Export Shortcut...**, select a `.lnk` destination, and confirm any
  overwrite prompt. Canceling leaves existing files unchanged.
- Configure geometry and color through command-line arguments for scripts and
  shortcuts.
- Support multi-monitor desktops, including negative coordinates and mixed
  display scaling.
- Show application text in English or French, selected from the current user's
  Windows display language when each panel launches. Other languages fall back
  to English; already-running panels keep their language until restarted.
  Windows controls the language of its native dialog elements.

## Getting started

Download the Windows executable or ZIP from the
[latest release](https://github.com/vdebosse/privacy-shield/releases/latest).
Run the downloaded versioned executable, or extract and run
`PrivacyShield.exe` from the ZIP; no installer is needed. Drag the panel's
interior to move it, drag an edge or corner to resize it, and use the `...`
and `X` controls to open the menu or close it. Run the executable again for
another independent panel. The latest published release may not yet include
all changes described here.

For illustrated instructions, see the user manual in
[English](https://github.com/vdebosse/privacy-shield/wiki/%5BEN%5D-User-manual)
or [French](https://github.com/vdebosse/privacy-shield/wiki/%5BFR%5D-Manuel-utilisateur).

## Command line

The default panel is positioned at `(100, 100)`, measures 300 by 200 pixels,
and uses the color `#1E1E1E`. Coordinates and dimensions are physical desktop
pixels; positive sizes too small for the controls are enlarged to fit them
(104 by 56 pixels at 100% scaling).

| Option | Meaning |
|---|---|
| `--help` | Show syntax, available options, and examples, then exit without opening a panel |
| `--x`, `--y` | Signed desktop coordinates of the panel's top-left corner |
| `--w`, `--width` | Width in pixels |
| `--h`, `--height` | Height in pixels |
| `--color` | `#RRGGBB` or a case-insensitive built-in color name |

Options with values support both `--option value` and `--option=value`. Width
and height must be positive. The built-in English color names are Black,
Dark Gray, White, Navy, Green, and Red; quote names containing spaces.
Invalid or missing values fall back to the affected field's default; unknown
options are ignored. Either case displays a concise error suggesting `--help`
and retains other valid values. If an option is repeated, its last value wins,
including a fallback to the default if that value is invalid.
Help takes precedence over other options and uses ANSI formatting in a console
or a plain-text dialog when no console is available. Errors shown without a
console also use a standard dialog.

For example, in PowerShell with the executable extracted from the ZIP:

```powershell
.\PrivacyShield.exe --x -100 --y 100 --width 400 --height 250 --color '#1E1E1E'
```

The quoted color prevents PowerShell from interpreting `#` as a comment.

## Platform

The target platforms are Windows 10 version 1607 or later and Windows 11 on
x64. The application uses Rust, the `windows` crate, and native Win32 APIs.
Each process owns one panel; there is no background service or single-instance
coordinator.

The release is a standalone executable without an installer or separate
runtime. Binary size below 2 MB, memory use below 15 MB per instance, and
startup below 100 ms are targets, not guaranteed results.

## Development

Build on Windows with the Rust MSVC toolchain and Visual Studio Build Tools:

```powershell
cargo fmt --all -- --check
cargo test --locked --all-targets --target x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\PrivacyShield.exe --help
```

The checked-in `icon.ico` contains multiple sizes generated from `icon.png`
and is embedded at build time. To regenerate it after changing the artwork,
use Pillow: `python -c "from PIL import Image; Image.open('icon.png').convert('RGBA').save('icon.ico', sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])"`.
Pillow is only needed to regenerate the icon, not for normal builds.

### CI and releases

The Windows workflow checks formatting, runs tests, builds an x64 MSVC release,
and generates Rust test coverage for a SonarQube scan before packaging the
executable and ZIP. The scan uses tracked files without Git blame or history;
fork pull requests skip coverage and scanning, but still run the regular tests.
Successful pushes to `main` publish both files in a GitHub Release; pull
requests and manual runs do not publish releases.

The executable's Windows Details show the version and product information.
Local builds use the [VERSION](VERSION) baseline (`1.0.0`); CI uses the workflow
run number as the patch component and checks that the embedded version matches
the artifact name. GitHub Release notes come from the Unreleased section of the
changelog. Failed runs consume numbers, and a re-run cannot replace an existing
release. Each version component must be at most 65535.

- [Changelog](CHANGELOG.md)
- [Project instructions and implementation plan](instructions.md)
- [Agent and contributor guide](agent.md)
- [Original use cases and architecture](docs/Privacy%20Shield%20-%20Use%20Cases%20%26%20Architecture.pdf)
- [Extracted source requirements](docs/src/privacy-shield-use-cases-architecture.md)

## License

[MIT](LICENSE)
