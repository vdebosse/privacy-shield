# Privacy Shield

Privacy Shield is a planned lightweight Windows utility for placing opaque,
always-on-top panels over parts of your screen. It is intended for presentations,
screen sharing, and other situations where you want to visually obscure a region
of the desktop.

> **Project status:** Planning only. The Rust application, executable, and
> features described below have not yet been implemented or tested.

**Privacy limitation:** A panel is a visual overlay, not secure redaction. It
does not remove or encrypt the underlying content, and screen-sharing or
recording software may capture the screen differently. Verify the behavior of
your capture setup before relying on an overlay.

## Planned features

- One frameless, solid-color, always-on-top panel per launch; run multiple
  independent panels at once.
- Drag a panel to move it and drag its edges or corners to resize it.
- Right-click to choose a palette color or open the native custom-color dialog.
- Close a panel from its menu, or with Escape or Alt+F4.
- Export a Windows shortcut from the right-click menu to recreate that panel's
  current position, size, and color. The shortcut references the executable's
  location at export time and may need updating if the executable moves.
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
desktop pixels; the minimum panel size is 20 by 20 pixels.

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

There is no Cargo project or executable yet. The initial milestone is to create
the Rust project and implement configuration and CLI parsing. Planned build,
formatting, and test commands are recorded in [instructions.md](instructions.md);
they cannot be run against the application until that milestone is implemented.

### CI and releases

The Windows workflow will check formatting, run tests, and build an x64 MSVC
release before uploading the `.exe` and `.zip` as Actions artifacts. It
currently fails until M1 adds `Cargo.toml`, `Cargo.lock`, and the application
executable. Successful pushes to `main` will also publish both files in a
GitHub Release; pull requests and manual runs do not publish releases.

The tracked [VERSION](VERSION) file starts at `0.0.0`. After a milestone is
accepted, increment its minor component while keeping the major unchanged.
The workflow replaces the final `0` with its run number, so baseline `0.1.0`
and run 42 produce release `v0.1.42`. Failed runs consume numbers; a re-run
retains the same version and cannot replace a published tag. Start a new
workflow run for a new version.

- [Project instructions and implementation plan](instructions.md)
- [Agent and contributor guide](agent.md)
- [Original use cases and architecture](docs/Privacy%20Shield%20-%20Use%20Cases%20%26%20Architecture.pdf)
- [Extracted source requirements](docs/src/privacy-shield-use-cases-architecture.md)

## License

[MIT](LICENSE)
