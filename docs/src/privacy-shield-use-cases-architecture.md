# Privacy Shield — extracted source requirements

- **Source:** `docs/Privacy Shield - Use Cases & Architecture.pdf`
- **Title:** Privacy Shield: Use-Case Document, Architecture & Technology Stack Recommendation
- **Document date/version:** Not specified in the source.
- **Pages:** 4
- **Purpose:** Working text extraction to keep requirements and page provenance available for project planning.
- **Extraction note:** Based on the PDF text and page content supplied with the project request. The source has no diagrams requiring separate visual interpretation; its architecture is expressed as text and tables.

## Source facts

### Overview and actors (page 1)

Privacy Shield is described as a lightweight Windows utility that creates
frameless, always-on-top, solid-color rectangular overlays. Each running
instance manages one panel; multiple launches provide independent panels.
Intended uses include obscuring screen regions during screen sharing,
presentations, recordings, and work in public spaces.

Actors:

- Primary user operating the panel with mouse, keyboard, or shortcut/script.
- Automation/CLI caller launching instances with predefined geometry and color.

### Use cases (pages 1–2)

| ID | Behavior | Acceptance points |
|---|---|---|
| UC-01 | Launch with no arguments | Borderless, topmost rectangle; example size 300×200 and color `#1E1E1E`; no taskbar bloat or unnecessary chrome. |
| UC-02 | Launch with CLI geometry/color | Accept `--x`, `--y`, `--w`/`--width`, `--h`/`--height`, and `--color`; apply at startup; invalid arguments gracefully fall back to defaults or produce a brief error. |
| UC-03 | Move | Left-click/drag inside; move smoothly and remain topmost across single/multiple monitors. |
| UC-04 | Resize | Drag an edge/corner; cursor indicates resize; maintain a sane minimum, example 20×20 pixels. |
| UC-05 | Change color | Right-click a curated palette (examples: Black, Dark Gray, White, Navy, Green, Red) or Custom Color; update immediately without closing/repositioning. |
| UC-06 | Close | Close from context menu or Alt+F4/Escape; only the selected instance closes. |
| UC-07 | Multiple instances | No single-instance mutex; each process owns an independent panel. |

### Non-functional requirements (page 2)

- Portable standalone `.exe`, no external runtime or installer.
- Target under approximately 2 MB binary size and approximately 5–15 MB RAM
  per instance.
- Target startup under 100 ms.
- Per-Monitor V2 DPI awareness for predictable CLI pixels on mixed-scaling
  monitors.

### Stack recommendation and architecture (page 3)

The source compares raw Win32 C/C++ (smallest), Rust with `windows-rs`
(memory-safe compact modern alternative), and native-AOT C#. It recommends C/C++
with statically linked CRT or Rust with `windows-rs`; it cautions against
heavyweight cross-platform UI frameworks for the standalone/compact goal.

Suggested event-driven process:

1. Parse configuration and CLI into a `ShieldConfig`.
2. Enable Per-Monitor V2 DPI and register a Win32 window class.
3. Create a borderless topmost window.
4. Run the Win32 message loop to paint, move/resize, enforce minimum size,
   display the color menu, apply colors, and close the window.

### Win32 implementation notes (page 4)

- Use `WM_NCHITTEST` for edge/corner resize zones (example 6 px) and interior
  drag behavior.
- Handle right-click through `WM_NCRBUTTONUP` so the custom popup menu is shown.
- Use an owner-drawn native menu for swatches, plus a Custom item that invokes
  `ChooseColorW`.
- Use `CommandLineToArgvW` for Unicode parsing and support both
  `--flag value` and `--flag=value`.

### Suggested original layout (page 4)

The source proposes `main.cpp`, `cli_parser.cpp`, `window.cpp`,
`palette_menu.cpp`, a DPI/common-controls manifest, resources, and
`CMakeLists.txt`. For this Rust project, this is treated as architectural
guidance rather than a required file layout.

## Planning interpretation

The Rust project specification in the repository adopts the user-selected Rust
stack, expresses the source's acceptance criteria as implementation milestones,
and makes previously unspecified defaults and palette RGB values explicit.
Those choices are recorded in `instructions.md` section 11. The source describes
visual obscuring; the project specification does not interpret it as guaranteed
secure redaction or capture prevention.

The owner added two use cases after the source document:

- **UC-08 — Export shortcut:** Save a `.lnk` that launches the current executable
  with CLI arguments for the panel's position, size, and color.
- **UC-09 — Display language localization:** Select English or French at launch
  from the Windows display language; use English for unsupported languages.

The implemented Rust project uses this layout:

```
privacy-shield/
├── Cargo.toml              # Rust project manifest
├── Cargo.lock              # Locked dependency versions
├── build.rs                # Compiles executable icon and version resources
├── privacy-shield.rc       # Windows executable resources
├── src/
│   ├── main.rs             # Entry point with language detection & orchestration
│   ├── config.rs           # CLI parser and ShieldConfig
│   ├── locale.rs           # Windows language detection, localized strings (EN/FR)
│   └── output.rs           # Console/dialog output handling with ANSI support
├── docs/
│   ├── Privacy Shield - Use Cases & Architecture.pdf
│   └── src/privacy-shield-use-cases-architecture.md
├── banner.jpeg             # Application branding
├── icon.png, icon.ico      # Source artwork and embedded Windows icon
├── README.md               # User-facing documentation
├── instructions.md         # Technical spec, decisions, milestones
├── agent.md                # Contributor guide
└── VERSION                 # Semantic version baseline
```

**Milestone status:** PS-01 is accepted. PS-02 (panel rendering and window
management) and later interactive features remain planned. See `instructions.md`
section 12 for current test results, measurements, and remaining validation.
