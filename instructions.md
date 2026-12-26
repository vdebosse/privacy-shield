# Privacy Shield: Project Instructions

Version 1

This file is the source of truth for what to build. It is written to be read by
any AI model or coding harness, or by a person. Read [agent.md](agent.md) first
for how to work; read this file for what to build.

The original product specification is
[Privacy Shield - Use Cases & Architecture.pdf](docs/Privacy%20Shield%20-%20Use%20Cases%20%26%20Architecture.pdf).
Its extracted requirements and provenance are recorded in
[docs/src/privacy-shield-use-cases-architecture.md](docs/src/privacy-shield-use-cases-architecture.md).
If something here is unclear or contradicts the code, do not guess silently:
record the choice in section 11 (Decision log).

## 1. Product summary

Privacy Shield is a small, native Windows desktop utility written in Rust. Each
launch creates one frameless, solid-color, always-on-top rectangle that a user
can move and resize to visually cover a region of the desktop. A command-line
interface supports scripted geometry and color; a right-click menu supports
interactive color changes and exporting the current panel as a shortcut. Each
process owns one independent panel, so users can run multiple panels at once.

This is a visual overlay, not secure redaction: it does not erase, encrypt, or
otherwise protect the underlying screen content, and capture behavior depends
on the screen-sharing or recording software.

## 2. Scope

### Goals

- Support Windows 10 version 1607 or later and Windows 11 on x64 for v1.
- Open one borderless, opaque, topmost panel per process, with no taskbar button
  or unnecessary window chrome.
- Support command-line position (`--x`, `--y`), size (`--w`/`--width`,
  `--h`/`--height`), and color (`--color`) options, in both `--name value` and
  `--name=value` forms.
- Support `#RRGGBB` colors and case-insensitive names for the built-in palette.
- Allow the user to drag the panel, resize all edges and corners, change its
  color from a right-click menu, open the native custom-color dialog, and close
  only that panel.
- Export a Windows shortcut from the right-click menu that recreates the
  current panel's position, size, and color.
- Keep multiple launches independent and work across the virtual desktop,
  including mixed-DPI monitors and monitors positioned to the left or above the
  primary monitor.
- Ship a portable, standalone `.exe` with no separate runtime or installer.
- Keep the release binary under 2 MB if practical, per-instance memory under
  15 MB, and startup under 100 ms as optimization targets rather than
  unverified guarantees.

### Non-goals for v1

- Securely redacting screen contents, controlling capture software, or
  guaranteeing what a particular recording/sharing product captures.
- Cross-platform support, a service, IPC, a single-instance coordinator, or
  automatic persistence of panel layouts.
- Transparency, rounded corners, animated effects, profiles, tray controls,
  global hotkeys, or a full settings window.
- An installer, auto-updater, code-signing pipeline, or x86 release.

## 3. Key decisions

| Decision | Choice | Reason |
|---|---|---|
| Language and native UI | Rust with the `windows` (`windows-rs`) crate and direct Win32 APIs | The source specification recommends Rust as a compact, memory-safe alternative to raw C/C++; direct Win32 avoids a heavyweight UI runtime. |
| CLI implementation | Parse arguments with the Rust standard library; do not add a CLI framework for v1 | The option set is small and avoiding an extra dependency supports the compact standalone goal. |
| Default panel | `x=100`, `y=100`, `width=300`, `height=200`, color `#1E1E1E` | Size and color follow the examples in the source; a predictable near-origin position is the simplest defined default. |
| Coordinates and size | Signed virtual-desktop pixel coordinates for x/y; positive pixel dimensions with a 20×20 minimum | Supports monitors left/above the primary display and prevents an unrecoverably small window. |
| Invalid CLI values | Fall back per field to that field's default; ignore unknown options; show one concise startup error | Meets the graceful-fallback requirement while giving interactive users feedback; valid supplied fields remain useful. |
| Built-in palette | Black `#000000`, Dark Gray `#404040`, White `#FFFFFF`, Navy `#000080`, Green `#008000`, Red `#FF0000` | Provides the curated swatches from the source and makes named CLI colors deterministic. |
| DPI behavior | Per-Monitor V2 awareness; CLI geometry is in physical desktop pixels | Makes requested coordinates predictable across mixed-scaling monitors. |
| Executable target | x64 Windows MSVC release with the MSVC CRT statically linked when supported | Targets the documented standalone Windows executable without adding a runtime installer. |
| Shortcut export | Save a Windows `.lnk` to a user-selected location, targeting the current executable with CLI arguments for the current panel bounds and RGB color | A native shortcut reuses the existing CLI without introducing a separate layout format or background service. |

## 4. Architecture

Each invocation is a single-process, event-driven Win32 program. There is no
shared process state or IPC.

1. **Entry point and configuration:** read Unicode command-line arguments and
   produce a validated `ShieldConfig` containing position, dimensions, and RGB
   color. Report invalid options once and use defaults for invalid fields.
2. **DPI and window initialization:** enable Per-Monitor V2 DPI awareness before
   creating windows; register the window class and create a borderless
   `WS_POPUP` window with `WS_EX_TOPMOST` and tool-window behavior.
3. **Window procedure:** paint the client area with the current solid color;
   use non-client hit testing for native move/resize behavior; enforce minimum
   dimensions; handle close and menu commands.
4. **Context menu:** show the named swatches, Custom Color, Export Shortcut,
   and Close on right-click. Apply colors immediately; use the native Windows
   color chooser for a custom color.
5. **Message loop and cleanup:** dispatch events until that process's window is
   closed, then release owned GDI/menu resources.
6. **Shortcut export:** capture the live panel's physical-pixel bounds and
   color, ask for a destination, and create a Windows shortcut pointing to the
   current executable with equivalent CLI arguments. Report save errors.

Suggested Rust module boundaries:

```text
src/
  main.rs          entry point, DPI setup, message loop
  config.rs        defaults, CLI parsing, validation, color parsing
  window.rs        window creation, window procedure, hit testing, painting
  palette.rs       popup palette and native custom-color dialog
```

Keep the parser and pure configuration logic independent of Win32 so it can be
unit-tested on the host. Keep Win32 handles owned and released within the
window/menu lifecycle; use RAII wrappers where practical.

### 4.1 Deployment

- Build a Windows x64 MSVC release executable named `PrivacyShield.exe`.
- Link the MSVC CRT statically where supported; depend only on Windows system
  APIs at runtime.
- Do not check build output into source control. The distributable is the
  release `.exe`; no installer is required.
- Verify binary size, cold startup latency, and per-instance memory on release
  builds rather than assuming estimates from the source document are met.

## 5. Data model

Each process has an in-memory configuration:

```text
ShieldConfig {
  x: signed desktop pixel coordinate,
  y: signed desktop pixel coordinate,
  width: positive pixel dimension (minimum 20),
  height: positive pixel dimension (minimum 20),
  color: opaque RGB color
}
```

The live window state owns its current bounds, color, and native resources. It
is discarded when the process exits. An explicitly exported `.lnk` persists
the current executable target and the panel's position, size, and color as CLI
arguments; there is no automatic saved configuration.

## 6. User interface

- One solid-color, rectangular, borderless topmost panel; no title bar, taskbar
  button, or main application window.
- Right-click opens a context menu with the six named palette colors, Custom
  Color, Export Shortcut, and Close.
- Custom Color opens the native Windows color chooser. Choosing any color
  updates the panel immediately without changing its bounds.
- Alt+F4 and Escape close the current panel.
- A new launch uses defaults plus its own CLI arguments; an exported shortcut
  supplies its saved arguments.

## 7. Interaction

- **Move:** dragging the panel interior with the left mouse button moves it.
- **Resize:** hit-test a 6-pixel border zone for all edges/corners and let
  Windows perform native resizing. Enforce a minimum of 20×20 pixels.
- **Color:** right-click opens the palette; selecting a swatch or custom color
  repaints the panel immediately.
- **Close:** Close, Escape, or Alt+F4 terminates only the current instance.
- **Export shortcut (UC-08):** right-click the panel, choose Export Shortcut,
  and choose a name and destination in a native Save dialog. The resulting
  `.lnk` launches the current executable with the panel's current x, y, width,
  height, and exact RGB color. Launching it creates a new independent panel
  with those values; it does not change or close the original panel.
  Cancellation creates or changes nothing. Ask before replacing an existing
  file; report export failures and do not claim success. The shortcut references
  the executable at its export-time location and may need updating if it moves.
- **Multi-monitor:** allow normal virtual-desktop coordinates, including
  negative x/y values. Per-Monitor V2 awareness keeps geometry expressed in
  physical pixels.
- **CLI:** support `--x`, `--y`, `--w`/`--width`, `--h`/`--height`, and
  `--color`; accept space-separated and equals forms. Width and height must be
  at least 20. Hex colors use `#RRGGBB`; names are the palette names above.
  An invalid value or missing value resets only that option's field to its
  default; an unknown option is ignored. Either case produces one concise error
  message, and other valid options are retained.

## 8. Milestones

| Milestone | Scope | Exit condition |
|---|---|---|
| M1 — Rust and configuration foundation | Cargo project, Windows target/build settings, `ShieldConfig`, CLI and color parsing | Parser tests cover defaults, aliases, equals syntax, signed coordinates, validation, and fallback; Windows release target builds. |
| M2 — Native panel | DPI setup, registered Win32 window, solid paint, topmost/tool-window styles, message loop, per-process lifetime | Default and configured rectangles appear at the requested bounds/color with no taskbar button; two launches create independent windows. |
| M3 — Direct manipulation | Interior drag, edge/corner resize, minimum size, mixed-DPI and virtual-desktop handling | Manual Windows checks cover every edge/corner, minimum size, and a monitor left/above the primary display. |
| M4 — Palette and lifecycle | Right-click palette, immediate swatch changes, native custom-color dialog, Close/Escape/Alt+F4 | Each color action updates only that panel; each close action terminates only its process. |
| M5 — Shortcut export | Export the current panel as a Windows shortcut using the right-click menu and a native Save dialog | A saved shortcut recreates current bounds and color; cancel, replacement confirmation, and errors behave as specified. |
| M6 — Release and acceptance | Standalone release artifact, build/test instructions, size/startup/memory measurements, final manual acceptance | Release `.exe` runs without an installer/runtime; all UC-01–UC-08 scenarios and stated non-functional targets have recorded evidence or explicit deviations. |

## 9. Brand

Use the product name **Privacy Shield** and executable name
`PrivacyShield.exe`. The panel itself is intentionally unbranded: it is a
single-color rectangle. Use the built-in palette from section 3; a custom icon,
logo, and broader visual identity are not required for v1.

## 10. Open questions

- Confirm whether the initial public release should support only x64 or also
  provide a 32-bit Windows executable; v1 planning assumes x64 only.
- Confirm whether the supported minimum should remain Windows 10 version 1607,
  or be raised to a newer Windows 10/11 baseline before release.
- Confirm the preferred method and channel for distributing the standalone
  executable before setting up publishing or signing.

## 11. Decision log

Add one line per decision: date, decision, reason, who or what made it. Newest
first.

| Date | Decision | Reason |
|---|---|---|
| 2026-12-26 | Add UC-08: export the current panel to a user-selected Windows `.lnk`, using the executable and CLI arguments to restore its live bounds and color. | Owner requested right-click shortcut export; a native Save dialog and existing CLI provide a familiar, explicit opt-in workflow. |
| 2026-12-26 | Adopt Rust + `windows`/Win32, Windows x64 standalone v1, and the five-milestone plan in this file. | Implements the supplied architecture recommendation while honoring the stated Windows-native, small, portable, multi-instance goals. |
| 2026-12-26 | Set defaults to `(100,100)`, `300×200`, `#1E1E1E`; define palette hex values; fall back per invalid CLI field and report/ignore unknown options. | The source leaves some defaults and behavior open; explicit choices make implementation and acceptance tests deterministic. Defaults follow source examples; remaining details are project planning decisions. |
| 2026-12-26 | Treat the overlay as visual obscuring, not secure redaction or a capture guarantee. | Avoids promising protection the specified opaque topmost window cannot guarantee across capture software. Source specification and product interpretation. |

## 12. Progress

Current state: project specification and implementation plan prepared and
updated with UC-08 shortcut export; no application code or feature behavior has
been implemented. The README documents the planned product and current status.
The owner requested a baseline commit before implementation. Await owner review
of the decisions and plan before starting M1.

### Implementation plan

| ID | Status | Scope | Requirement references | Outcome / exit condition |
|---|---|---|---|---|
| PS-01 | TODO | Create Cargo project, define Windows x64 MSVC release configuration and modular structure; implement/test config and CLI parsing. | UC-02; standalone, compact, startup, DPI NFRs | Defaults and every supported option work; invalid fields use defaults with one concise error; parser tests pass; Windows release target compiles. |
| PS-02 | TODO | Enable Per-Monitor V2 and create/paint the frameless, opaque, topmost panel with correct taskbar/tool-window behavior. | UC-01, UC-02; standalone, DPI NFRs | Default/configured panel appears at the requested physical-pixel geometry and color; no unwanted taskbar button or chrome. |
| PS-03 | TODO | Implement native interior dragging, edge/corner resizing, minimum dimensions, and multi-monitor behavior. | UC-03, UC-04; DPI NFR | Manual checks pass for move, all resize zones, 20×20 minimum, mixed DPI, and negative virtual-desktop coordinates. |
| PS-04 | TODO | Implement palette, native custom color dialog, close commands, and independent multi-process behavior. | UC-05, UC-06, UC-07 | Color changes do not move/close the panel; each close affects only its own instance; two or more panels coexist independently. |
| PS-05 | TODO | Export current panel configuration as a Windows shortcut through the context menu and a native Save dialog. | UC-08; UC-02, UC-07 | Test round-trip of moved/resized panels with custom colors and negative coordinates; verify paths with spaces/Unicode, independent launch, cancel, overwrite confirmation, and error reporting. |
| PS-06 | TODO | Package and validate the release executable; document reproducible build/test steps and measure non-functional targets. | UC-01–UC-08; all NFRs | Standalone `.exe` acceptance is verified; record size, startup, memory, OS, and manual scenario results, including any target not met. |

Status semantics:

- **TODO**: no complete user-visible implementation is accepted for this plan
  item, or a required platform portion is still absent.
- **IN PROGRESS**: part of the scoped behavior is implemented but the plan item
  does not yet satisfy every referenced acceptance scenario on every listed
  platform.
- **DONE**: every referenced acceptance scenario is implemented and has
  appropriate automated or manual verification evidence.

## 13. Repository working conventions

### Repository layout

```text
Privacy Shield/
  AGENTS.md
  agent.md
  instructions.md
  README.md
  docs/
    Privacy Shield - Use Cases & Architecture.pdf
    src/
      privacy-shield-use-cases-architecture.md
  src/                         Rust application modules (M1)
  Cargo.toml                   package and dependencies (M1)
  Cargo.lock                   reproducible binary dependency resolution
  .cargo/config.toml           Windows release linker/CRT settings (M1)
  tests/                       integration/acceptance tests as appropriate
  test-results/
    screenshots/windows/       synthetic UI-test evidence
  workdir/                     repository maintenance/document helpers
```

Create implementation directories as their milestone begins. Record material
layout changes in the decision log. Never commit `.env` files, secrets, or
generated build output.

### Project-specific rules

- Follow [agent.md](agent.md), keep changes focused, and update this file's
  decision log and progress at each handover.
- Keep CLI parsing/configuration testable without opening a native window.
- Avoid heavyweight GUI frameworks and runtime services; add dependencies only
  when the implementation justifies them.
- Do not promise secure redaction; test and describe the actual behavior of
  supported capture tools before making any capture-specific claim.
- Save synthetic screenshots for Windows UI acceptance checks under
  `test-results/screenshots/windows/`, with stable descriptive names; never
  include real personal or sensitive screen content.
- Preserve unrelated work. Do not commit or push without explicit owner
  validation and authorization.

### Code graph

Use the code graph workflow in [agent.md](agent.md) for source exploration and
keep its generated cache current. Do not maintain per-file metadata snapshots.

### Commands

| Task | Command |
|---|---|
| Format check | `cargo fmt --all -- --check` |
| Unit/integration tests | `cargo test --all-targets` |
| Windows x64 MSVC release build | `cargo build --release --target x86_64-pc-windows-msvc` |
| Inspect release executable size | `(Get-Item target\x86_64-pc-windows-msvc\release\PrivacyShield.exe).Length` |
| Code graph (Python) | `python workdir\code-graph.py query "<regex>"`; `python workdir\code-graph.py outline <repo-relative-path>` |
| Code graph (PowerShell) | `.\workdir\code-graph.ps1 query "<regex>"`; `.\workdir\code-graph.ps1 outline <repo-relative-path>` |

Run the Windows build on a machine with the Rust MSVC target and Visual Studio
Build Tools installed. Add runtime measurement commands when the implementation
chooses and verifies a repeatable measurement method.

### Handover

Before stopping:

1. Update section 12 with completed, in-progress, next, and blocked work.
2. Log each new implementation decision in section 11 with a date and reason.
3. Explicitly ask the owner to test and validate feature work, with actionable
   review steps and artifacts. Wait for explicit validation and commit
   authorization before committing.
4. Preserve screenshots and code metadata together with the implementation.
