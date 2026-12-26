# Privacy Shield

![Privacy Shield Banner](banner.jpeg)

Privacy Shield is a planned lightweight Windows utility for placing opaque,
always-on-top panels over parts of your screen. It is intended for presentations,
screen sharing, and other situations where you want to visually obscure a region
of the desktop.

> **Project status:** Milestone 1 - CLI and configuration - is complete.
> M1 covers CLI parsing, localization (English/French), and help output.
> The panel rendering (M2) and remaining features are planned for subsequent milestones.

**Privacy limitation:** A panel is a visual overlay, not secure redaction. It
does not remove or encrypt the underlying content, and screen-sharing or
recording software may capture the screen differently. Verify the behavior of
your capture setup before relying on an overlay.

## Planned features

- One frameless, solid-color, always-on-top panel per launch; run multiple
  independent panels at once.
- Drag a panel to move it and drag its edges or corners to resize it.
- Use the `...` button to choose a palette color or open the native custom-color
  dialog. Right-clicking the panel does not open the menu.
- Close a panel using its `X` button or context menu. Escape and Alt+F4 do not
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

## Planned usage

The planned default panel is positioned at `(100, 100)`, measures 300 by 200
pixels, and uses the color `#1E1E1E`. Coordinates and dimensions are physical
desktop pixels; panels smaller than the on-screen controls are enlarged to fit
them (104 by 56 pixels at 100% scaling).

| Option | Meaning |
|---|---|
| `--help` | Show syntax, available options, and examples, then exit without opening a panel |
| `--x`, `--y` | Signed desktop coordinates of the panel's top-left corner |
| `--w`, `--width` | Width in pixels |
| `--h`, `--height` | Height in pixels |
| `--color` | `#RRGGBB` or a case-insensitive built-in color name |

Options with values will support both `--option value` and `--option=value`.
The built-in colors are Black, Dark Gray, White, Navy, Green, and Red. Invalid
or missing values will fall back to the affected field's default; unknown
options will be ignored and a concise error suggesting `--help` shown.
Help will use ANSI formatting in a console and a plain-text dialog when no
console is available. Errors shown without a console will also use a standard
dialog; both dialogs have an OK button.

For example, once the application is available, a PowerShell command could be:

```powershell
.\PrivacyShield.exe --x -100 --y 100 --width 400 --height 250 --color '#1E1E1E'
```

The quoted color prevents PowerShell from interpreting `#` as a comment.

## Platform and architecture

The initial target is Windows 10 version 1607 or later and Windows 11 on x64.
The planned implementation uses Rust, the `windows` crate, and native Win32
APIs. Each process owns one panel; no background service or single-instance
coordinator is planned.

The release goal is a standalone executable without an installer or separate
runtime. Binary size below 2 MB, memory use below 15 MB per instance, and
startup below 100 ms are targets, not measured results.

## Development

Privacy Shield is built in Rust using the `windows` crate and direct Win32 APIs.
The project follows a milestone-based development approach documented in
[instructions.md](instructions.md).

### M1 - CLI and configuration (Complete)

The first milestone establishes the Rust project structure and implements:
- Command-line argument parsing (`--x`, `--y`, `--w`/`--width`, `--h`/`--height`, `--color`)
- Help display (`--help` with ANSI console formatting or plain-text dialog)
- Error handling with field-specific fallback and localization
- Language detection (English and French based on Windows display language)

This development build displays help and errors but does not yet create a
panel. Normal launches report that the panel is unavailable and exit with an
error. The executable contains the supplied Windows icon.

Build and test commands:
```powershell
cargo check                              # Quick type-checking
cargo fmt --check                        # Verify formatting
cargo test                               # Run unit tests
cargo build --release --target x86_64-pc-windows-msvc  # Windows release build
.\target\x86_64-pc-windows-msvc\release\PrivacyShield.exe --help
```

The checked-in `icon.ico` contains multiple sizes generated from `icon.png`
and is embedded at build time. To regenerate it after changing the artwork,
use Pillow: `python -c "from PIL import Image; Image.open('icon.png').convert('RGBA').save('icon.ico', sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])"`.
Pillow is only needed to regenerate the icon, not for normal builds.

Planned:
- M2: Panel rendering and window management
- M3: Interactive panel manipulation (drag, resize)
- M4: Button-opened menu and color selection
- M5: Shortcut export functionality
- M6: Polish and performance optimization

### CI and releases

The Windows workflow checks formatting, runs tests, and builds an x64 MSVC
release before uploading the `.exe` and `.zip` as Actions artifacts.
Successful pushes to `main` will also publish both files in a GitHub Release;
pull requests and manual runs do not publish releases. GitHub Actions run 10
published release `v0.3.10`; the owner validated both assets and the version.

The tracked [VERSION](VERSION) file is `0.3.0` following PS-05 acceptance. After
each milestone is accepted, increment its minor component while keeping the
major unchanged.
The workflow replaces the final `0` with its run number, so baseline `0.1.0`
and run 42 produce release `v0.1.42`. Failed runs consume numbers; a re-run
retains the same version and cannot replace a published tag. Start a new
workflow run for a new version.

The executable's Windows Details show the version and product information.
Local builds use `VERSION`; CI embeds the generated release version and checks
that it matches the artifact name. Each numeric component must be at most
65535, the Windows version-resource limit.

- [Project instructions and implementation plan](instructions.md)
- [Agent and contributor guide](agent.md)
- [Original use cases and architecture](docs/Privacy%20Shield%20-%20Use%20Cases%20%26%20Architecture.pdf)
- [Extracted source requirements](docs/src/privacy-shield-use-cases-architecture.md)

## License

[MIT](LICENSE)
