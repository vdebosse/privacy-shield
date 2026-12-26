# Privacy Shield: Use Cases and Architecture

## 1. Overview

Privacy Shield is a lightweight Windows desktop utility that places opaque,
always-on-top panels over selected areas of the screen. It supports
presentations, screen sharing, recordings, and work in public or shared
spaces.

A separate process creates each panel. The processes are independent, so
multiple panels can remain on the desktop at the same time.

Privacy Shield is a visual overlay. It does not erase, encrypt, or otherwise
protect the underlying content. Screen-sharing and recording software may
handle the composed screen differently, and users should verify the behavior
of their capture setup before relying on an overlay.

## 2. Actors

- **User:** operates a panel with a mouse, touch input, keyboard, or native
  menu controls.
- **Automation caller:** starts the application with command-line geometry and
  color values or launches a previously exported shortcut.

## 3. Platform and delivery

Privacy Shield targets Windows 10 version 1607 and later and Windows 11 on x64.
It is implemented in Rust with the `windows` crate and native Win32 APIs.

The application is delivered as a standalone executable. It does not require an
installer or a separate runtime. Each process owns one panel and does not use
a background service, inter-process communication, or a single-instance
coordinator.

Release builds use the MSVC toolchain. The binary is optimized for size and
linkage is statically configured where supported.

## 4. Product behavior

### 4.1 Panel creation

Every invocation creates one frameless, opaque, topmost panel. The panel uses
tool-window and no-taskbar styles and does not add unnecessary application
chrome.

The default configuration is:

| Property | Default |
|---|---|
| Position | `(100, 100)` |
| Size | `300 x 200` pixels |
| Color | `#1E1E1E` |

Coordinates and dimensions are physical desktop pixels. Per-Monitor V2 DPI
awareness keeps CLI coordinates predictable across monitors with different
scaling factors.

### 4.2 Movement and resizing

The interior of a panel can be dragged to move it across the virtual desktop.
Any edge or corner can be dragged to resize it. Native resize cursors indicate
the available resize direction.

The panel can occupy monitors to the left or above the primary monitor;
negative coordinates are valid. Minimum width and height are 20 pixels unless
the DPI-scaled menu and close controls require a larger minimum. Positive CLI
dimensions smaller than the controls' minimum are enlarged to fit the controls.

### 4.3 Color selection

The `...` button opens the panel menu. The menu provides:

| Color | RGB value |
|---|---|
| Black | `#000000` |
| Dark Gray | `#404040` |
| White | `#FFFFFF` |
| Navy | `#000080` |
| Green | `#008000` |
| Red | `#FF0000` |
| Custom Color | Native Windows color chooser |

A swatch selection updates only the current panel immediately. A custom color
is accepted through the native chooser and is retained for that panel process.
Canceling the chooser leaves the panel unchanged.

Right-clicking the panel does not open the menu.

### 4.4 Panel controls

The menu and close controls remain usable with either a mouse or touch input.
The close control closes only the selected process.

Without a pointer over the panel, the controls remain visible as subtle
silhouettes. When a pointer enters the panel, they brighten. When the pointer
leaves, they fade back to the silhouette state. Reversing direction interrupts
the transition smoothly. The fade affects only the controls; the panel remains
opaque and the menu and close actions remain available.

Escape and Alt+F4 are not panel-specific close shortcuts because the panels
use `WS_EX_NOACTIVATE`.

### 4.5 Menu

The native menu groups actions with separators:

1. Black, Dark Gray, White, Navy, Green, Red, and Custom Color
2. Export Shortcut
3. Lock or Unlock Position and Size
4. About
5. Close

Named colors appear as matching swatches. Commands use their native or
application-defined icons. The lock command uses an open padlock while the
panel is unlocked and a closed padlock while it is locked. The localized action
text reflects the available action.

### 4.6 Locking geometry

Each panel starts unlocked. The menu can lock or unlock the panel's position
and size independently.

While locked, pointer input cannot move or resize the panel and does not pass
through to the underlying window. The menu and close controls remain usable.
Locking one panel does not affect any other panel. A shortcut that launches a
new panel starts it unlocked.

### 4.7 Shortcut export

The Export Shortcut command opens a native Save dialog. The destination must
be a Windows shortcut with a `.lnk` extension. Existing files require explicit
overwrite confirmation.

The shortcut stores the current executable location and the panel's live
physical-pixel position, size, and exact RGB color. Launching the shortcut
creates a new independent panel with those values without changing or closing
the original panel.

The shortcut may require updating if the executable moves. Canceling leaves
the destination unchanged. Save and overwrite failures are reported to the
user.

### 4.8 Localization

Application-owned text is available in English and French. At each launch, the
application selects French for a French Windows display-language variant and
English for English or unsupported languages.

If the display language cannot be determined, the application reports a
localized startup error and uses English. An already-running panel retains its
language until restarted.

CLI syntax and accepted English color names remain language-independent.
Windows-provided dialogs follow Windows' own localization.

### 4.9 About

The About dialog identifies the application, embedded build version, author,
and repository. The repository link opens through the Windows shell. Dialog or
link failures are reported without changing or closing the panel.

## 5. Command line

The parser accepts these options:

| Option | Meaning |
|---|---|
| `--help` | Show syntax, options, and examples, then exit |
| `--x`, `--y` | Signed virtual-desktop coordinates of the top-left corner |
| `--w`, `--width` | Panel width in pixels |
| `--h`, `--height` | Panel height in pixels |
| `--color` | `#RRGGBB` or a case-insensitive built-in color name |

Options with values accept `--option value` and `--option=value`.

- Width and height must be positive.
- Hexadecimal colors use `#RRGGBB`.
- Built-in names are Black, Dark Gray, White, Navy, Green, and Red.
- A repeated field uses the last occurrence.
- Invalid or missing values reset only the affected field to its default.
- Unknown options are ignored.
- One concise error suggests `--help` for invalid input or unknown options.

Help takes precedence over all other options. It displays an ANSI-formatted
version in a console and plain text in a standard dialog when no console is
available. Help exits successfully without creating a panel.

Errors and startup output use a console in a console session and a standard
Windows dialog without a console.

## 6. Architecture

Each invocation is an independent, event-driven Win32 process. There is no
shared application state or IPC.

### 6.1 Entry point

The entry point detects the launch language, parses Unicode command-line
arguments, and creates the panel configuration. It also selects console or
dialog output based on the execution environment.

### 6.2 Configuration

`ShieldConfig` contains the panel position, dimensions, and RGB color. Parsing
is deterministic and independent of native window creation, allowing validation
and CLI behavior to be tested separately.

### 6.3 Window initialization

The application enables Per-Monitor V2 DPI awareness, registers a Win32 window
class, and creates a borderless `WS_POPUP` window with `WS_EX_TOPMOST`,
`WS_EX_TOOLWINDOW`, and `WS_EX_NOACTIVATE` behavior.

The window procedure paints the client area with GDI, applies native
hit-testing for movement and resizing, updates the minimum tracking size, and
dispatches menu, control, palette, shortcut, lock, and close actions.

### 6.4 State ownership

Each process owns its own configuration, window state, language selection,
custom color, lock state, menu resources, and message-loop lifetime. State is
transferred to the window only after successful window creation.

The message loop continues until the panel closes. Window and GDI resources
are released before the process exits.

### 6.5 Shortcut integration

Shortcut export captures live panel geometry and color, opens the native Save
dialog, and creates a Windows Shell Link COM object targeting the current
executable. The exported arguments are equivalent to the corresponding CLI
configuration.

### 6.6 Repository layout

The current Rust source layout is:

```text
src/
  main.rs        Entry point, language selection, and orchestration
  config.rs      Defaults, CLI parsing, and color parsing
  locale.rs      Windows language detection and localized text
  output.rs      Console and dialog output
  shortcut.rs    Native Save dialog and Windows shortcut creation
  window.rs      Win32 panel, controls, menu, hit-testing, and painting
```

Supporting files provide the Cargo manifest, locked dependencies, executable
icon and version resources, and Windows common-controls manifest.

## 7. Technical constraints

- Windows 10 version 1607 or later and Windows 11 on x64.
- Rust edition 2024 with native Win32 APIs.
- No external GUI framework or application runtime.
- No installer or background service.
- No persistence between launches.
- No inter-process communication or shared panel state.
- No panel transparency or rounded-window behavior.
- No global hotkeys, tray controls, profiles, or settings window.
- No secure-redaction or capture-prevention guarantee.
- No cross-platform support or x86 release.

## 8. Non-functional goals

- A portable standalone executable.
- Binary size below approximately 2 MB when practical.
- Per-instance memory below approximately 15 MB.
- Startup below approximately 100 ms.
- Predictable geometry across mixed-DPI monitors.
- A minimum 20-pixel panel size or a larger DPI-scaled size for control
  usability.

These are optimization goals. Binary size, memory use, startup time, and
capture behavior may vary by system and environment.
