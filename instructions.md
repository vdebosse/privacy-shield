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
interface supports scripted geometry and color; a button-opened menu supports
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
- Provide `--help` with syntax, all available options, and usage examples.
- Support `#RRGGBB` colors and case-insensitive names for the built-in palette.
- Allow the user to drag the panel, resize all edges and corners, change its
  color from the menu button, open the native custom-color dialog, and close
  only that panel.
- Export a Windows shortcut from the menu that recreates the
  current panel's position, size, and color.
- Display application text in English or French according to the current
  user's Windows display language.
- Provide an illustrated English and French user manual in the repository's
  GitHub Wiki.
- Let each panel lock its position and size, and provide application details
  and clearly grouped commands in its menu.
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
- Panel transparency, rounded corners, animated effects other than the control
  fade in UC-10, profiles, tray controls, global hotkeys, or a full settings
  window.
- An installer, auto-updater, code-signing pipeline, or x86 release.

## 3. Key decisions

| Decision | Choice | Reason |
|---|---|---|
| Language and native UI | Rust with the `windows` (`windows-rs`) crate and direct Win32 APIs | The source specification recommends Rust as a compact, memory-safe alternative to raw C/C++; direct Win32 avoids a heavyweight UI runtime. |
| CLI implementation | Parse arguments with the Rust standard library; do not add a CLI framework for v1 | The option set is small and avoiding an extra dependency supports the compact standalone goal. |
| Default panel | `x=100`, `y=100`, `width=300`, `height=200`, color `#1E1E1E` | Size and color follow the examples in the source; a predictable near-origin position is the simplest defined default. |
| Coordinates and size | Signed virtual-desktop pixel coordinates for x/y; positive pixel dimensions, enlarged when necessary to fit the DPI-scaled controls | Supports monitors left/above the primary display while keeping controls usable. |
| Invalid CLI values | Fall back per field to that field's default; ignore unknown options; show one concise startup error | Meets the graceful-fallback requirement while giving interactive users feedback; valid supplied fields remain useful. |
| Built-in palette | Black `#000000`, Dark Gray `#404040`, White `#FFFFFF`, Navy `#000080`, Green `#008000`, Red `#FF0000` | Provides the curated swatches from the source and makes named CLI colors deterministic. |
| DPI behavior | Per-Monitor V2 awareness; CLI geometry is in physical desktop pixels | Makes requested coordinates predictable across mixed-scaling monitors. |
| Executable target | x64 Windows MSVC release with the MSVC CRT statically linked when supported | Targets the documented standalone Windows executable without adding a runtime installer. |
| Shortcut export | Save a Windows `.lnk` to a user-selected location, targeting the current executable with CLI arguments for the current panel bounds and RGB color | A native shortcut reuses the existing CLI without introducing a separate layout format or background service. |
| Application language | Select English or French from the current user's Windows display language at each launch; use English for unsupported languages | The owner requested Windows display-language matching, with changes applied on launch. English is the v1 fallback. |
| Build and release version | Use `1.0.0` as the current `VERSION` baseline; increase the minor version when a milestone is accepted and use the GitHub Actions workflow run number as the patch/build component | The owner requested major version 1, with a minor increment per milestone and a new build number per workflow run. Re-runs are retries of the same build. |
| Automated release | Build and test on Windows; publish an `.exe` and `.zip` on every successful push to `main` | The owner explicitly requested automatic GitHub Releases. Pull requests and manual runs validate and upload workflow artifacts without publishing. |

## 4. Architecture

Each invocation is a single-process, event-driven Win32 program. There is no
shared process state or IPC.

1. **Entry point and configuration:** read Unicode command-line arguments and
   produce a validated `ShieldConfig` containing position, dimensions, and RGB
   color. Select the application language at launch before reporting invalid
   options once and using defaults for invalid fields.
2. **DPI and window initialization:** enable Per-Monitor V2 DPI awareness before
   creating windows; register the window class and create a borderless
   `WS_POPUP` window with `WS_EX_TOPMOST` and tool-window behavior.
3. **Window procedure:** paint the client area with the current solid color;
   use non-client hit testing for native move/resize behavior; enforce minimum
   dimensions; handle close and menu commands.
4. **Panel menu:** show the named swatches, Custom Color, Export Shortcut,
   and Close from the `...` button. Apply colors immediately; use the native Windows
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
  shortcut.rs      shortcut creation and native Save dialog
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
- GitHub Actions tests and builds the x64 MSVC target and publishes both the
  executable and a ZIP on successful `main` pushes when application, test,
  build, resource, or CI files changed since the latest published release.
  Documentation-only builds do not create a release or tag. CI artifacts are
  also available for pull requests and manually triggered runs.
- Generate each release's notes from entries newly added to the `Unreleased`
  section since the preceding published release tag, preserving their
  changelog headings and multiline content. If there are no new entries,
  explicitly say that there are no notable changes. Fail rather than publish
  misleading notes if the previous release or changelog cannot be read.
- The Windows workflow runs the SonarQube scan after the release build using
  project key `privacy-shield`; `SONAR_TOKEN` is supplied by the GitHub secret.
  The scan covers `src` and `build.rs` as source and `tests` as test code;
  Clippy is available to the Rust analyzer. Generate a Rust LCOV report with
  `cargo-llvm-cov` in the same tracked-source snapshot that SonarQube scans,
  using a separate coverage build directory, and pass it to the analyzer.
  Fork pull requests skip the coverage scan because repository secrets are
  unavailable to them; the ordinary tests still run.
- `VERSION` stores a `MAJOR.MINOR.0` baseline. After a milestone is accepted,
  increment the minor component in that file and keep the major component
  unchanged unless the owner requests a major release. Each new workflow run
  uses its run number as the patch component:
  for example, baseline `0.1.0` and run number `42` produce `0.1.42`. Failed
  runs consume numbers; re-running the same workflow is the same build and
  therefore keeps the same version. Start a new workflow run for a new version.
  Published releases are never replaced by a re-run.
- Embed Windows file/product version metadata and product identification in the
  executable. Local builds use `VERSION`; CI builds use the workflow-generated
  `MAJOR.MINOR.RUN_NUMBER` so Explorer and release assets agree. Windows version
  components are limited to 65535; reject versions that cannot be represented.
- GitHub Actions runs 10, 11, and 12 published releases `v0.3.10`, `v0.3.11`,
  and `v0.3.12`. The owner validated both assets and the version for `v0.3.10`.

## 5. Data model

Each process has an in-memory configuration:

```text
ShieldConfig {
  x: signed desktop pixel coordinate,
  y: signed desktop pixel coordinate,
  width: positive pixel dimension (enlarged to fit controls if needed),
  height: positive pixel dimension (enlarged to fit controls if needed),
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
- The `...` button opens a menu with the six named palette colors, Custom
  Color, Export Shortcut, and Close. Right-clicking the panel does not open it.
- Two unfilled, thin-bordered square controls appear at the top right: `...`
  opens the same menu and `X` closes that panel. Their subdued outlines and
  symbols contrast with the selected panel color.
- Custom Color opens the native Windows color chooser. Choosing any color
  updates the panel immediately without changing its bounds.
- The context-menu Close command closes the current panel. Because the panel
  remains non-activating, Escape and Alt+F4 are not supported as panel-specific
  close shortcuts.
- A new launch uses defaults plus its own CLI arguments; an exported shortcut
  supplies its saved arguments.
- Application-owned labels and messages appear in English or French based on
  the user's Windows display language. Windows controls the language of its
  native dialog elements.
- When no console is available, show error messages and CLI help as plain text
  in a standard Windows dialog with a single OK button.

## 7. Interaction

- **Move:** dragging the panel interior with the left mouse button moves it.
- **Resize:** hit-test a 6-pixel border zone for all edges/corners and let
  Windows perform native resizing. The minimum size fits both controls;
  positive CLI dimensions smaller than that minimum are enlarged to fit.
- **Color:** the `...` button opens the named palette and Custom Color dialog;
  selecting a swatch or confirming a custom color repaints only that panel
  immediately. Canceling the custom dialog leaves its color unchanged.
- **Close:** the context-menu Close command terminates only the current
  instance. The owner chose to preserve `WS_EX_NOACTIVATE`, so Escape and Alt+F4
  are not supported as panel-specific close shortcuts; use the context menu.
- **Export shortcut (UC-08):** open the `...` menu, choose Export Shortcut,
  and choose a name and destination in a native Save dialog. The resulting
  `.lnk` launches the current executable with the panel's current x, y, width,
  height, and exact RGB color. Launching it creates a new independent panel
  with those values; it does not change or close the original panel.
  Cancellation creates or changes nothing. Ask before replacing an existing
  file; report export failures and do not claim success. The shortcut references
  the executable at its export-time location and may need updating if it moves.
- **Follow Windows language (UC-09):** at launch, use the current user's
  Windows display language to choose French for French language variants and
  English for English or unsupported languages. Application-owned menu labels,
  color names, dialog titles, and error messages use the selected language.
  Windows-provided dialog elements follow Windows' own localization. If the
  display language cannot be determined, notify the user and use English.
  Changes to the Windows display language apply to newly launched panels;
  already-running panels retain their language until restarted.
  CLI flags and accepted English color names remain unchanged in both
  languages so scripts and exported shortcuts remain compatible.
- **Control visibility (UC-10):** a person using a mouse or touch screen needs
  to find the menu and close controls without distracting from the panel.
  When no pointer is over the panel, both controls remain visible as subtle
  silhouettes. Moving a pointer onto the panel smoothly brightens them;
  leaving smoothly fades them back to the silhouette. They never disappear
  completely and remain tappable without a prior hover. Their contrast must
  remain discernible against light and dark panel colors. The transition affects
  only the controls: the panel remains opaque and non-activating, and moving,
  resizing, and the controls' existing actions keep working.
  If the pointer re-enters during a fade-out or leaves during a fade-in, the
  transition reverses smoothly.
- **User manual (UC-11):** a user can consult a manual in English or French
  in the repository's GitHub Wiki and navigate between the two languages.
  Both versions cover the same current functionality: obtaining and launching
  the application, using and closing panels, colors, shortcut export, CLI
  options and help, language behavior, and the visual-overlay privacy
  limitation. Illustrate relevant steps with the screenshots maintained in the
  Wiki repository: multiple panels, the menu, the custom-color dialog and
  result, and help, with descriptive alternative text.
  Check screenshots for sensitive content and suitability before publication;
  do not publish personal or sensitive screen content. Keep both versions
  current as behavior changes, and link to the published manual from the README.
- **Lock panel geometry (UC-12):** a menu toggle locks or unlocks the current
  panel's position and size. Each new panel starts unlocked. While locked,
  pointer input cannot move or resize it and does not pass through to underlying
  windows; the menu and close controls remain usable. Other panel instances are
  unaffected, and an exported shortcut starts a new unlocked panel.
- **About (UC-13):** the panel menu opens a localized About dialog showing the
  application icon, title, actual embedded build version, author Vincent DEBOSSE,
  and an actionable link to the GitHub repository. Opening the link or dialog
  must report failures without closing or changing the panel.
- **Menu grouping (UC-14):** separators divide the color choices, shortcut
  export, lock toggle, About, and Close commands into clear groups.
- **Menu icons (UC-15):** show each named color as a matching swatch, and show
  a palette for Custom Color, floppy disk for Export Shortcut, padlock for the
  lock toggle, question mark for About, and X for Close. Show an open padlock
  when unlocked and a closed padlock when locked. The localized command text
  says Lock or Unlock according to the available action. Preserve the native
  checked state, menu actions, and DPI-aware sizing; Windows may not draw the
  checkmark alongside the icon.
- **Multi-monitor:** allow normal virtual-desktop coordinates, including
  negative x/y values. Per-Monitor V2 awareness keeps geometry expressed in
  physical pixels.
- **CLI:** support `--help`, `--x`, `--y`, `--w`/`--width`, `--h`/`--height`, and
  `--color`; options with values accept space-separated and equals forms.
  Width and height must be positive; sizes below the DPI-scaled control minimum
  are enlarged. Hex colors use `#RRGGBB`; names are the palette names above.
  An invalid value or missing value resets only that option's field to its
  default; an unknown option is ignored. Either case produces one concise error
  message suggesting `--help`, and other valid options are retained. Without
  a console, show the error in a standard dialog with an OK button; after the
  user dismisses it, continue using the retained values and defaults.
  If a field is supplied repeatedly, the last occurrence determines that field,
  including resetting it to the default if that occurrence is invalid.
- **CLI help:** `--help` displays the syntax, every available option including
  `--help` itself, and a few usage examples at the end. Use ANSI formatting
  when displaying help in a console; when no console is available, show the
  same help as plain text in a standard dialog with an OK button. Help is
  localized according to UC-09.
  After displaying help, exit successfully without opening a panel. If `--help`
  is combined with other options, show help and exit without processing them.

## 8. Milestones

| Milestone | Scope | Exit condition |
|---|---|---|
| M1 — Rust and configuration foundation | Cargo project, Windows target/build settings, `ShieldConfig`, CLI, help, and color parsing | Parser tests cover defaults, aliases, equals syntax, signed coordinates, validation, fallback, and help; Windows release target builds. |
| M2 — Native panel | DPI setup, registered Win32 window, solid paint, topmost/tool-window styles, message loop, per-process lifetime | Default and configured rectangles appear at the requested bounds/color with no taskbar button; two launches create independent windows. |
| M3 — Direct manipulation | Interior drag, edge/corner resize, minimum size, mixed-DPI and virtual-desktop handling | Manual Windows checks cover every edge/corner, minimum size, and a monitor left/above the primary display. |
| M4 — Palette and lifecycle | Right-click palette, immediate swatch changes, native custom-color dialog, Close/Escape/Alt+F4, English/French UI | Each color action updates only that panel; each close action terminates only its process; application text follows the Windows display language. |
| M5 — Shortcut export | Export the current panel as a Windows shortcut using the button-opened menu and a native Save dialog | A saved shortcut recreates current bounds and color; cancel, replacement confirmation, and errors behave as specified. |
| M6 — Release and acceptance | Standalone release artifact, build/test instructions, size/startup/memory measurements, final manual acceptance | Release `.exe` runs without an installer/runtime; all UC-01–UC-15 scenarios and stated non-functional targets have recorded evidence or explicit deviations. |

## 9. Brand

Use the product name **Privacy Shield** and executable name
`PrivacyShield.exe`. Embed the supplied icon in the Windows executable for
Explorer. The panel itself is intentionally unbranded: it is a single-color
rectangle. Use the built-in palette from section 3.

## 10. Open questions

- Confirm whether the initial public release should support only x64 or also
  provide a 32-bit Windows executable; v1 planning assumes x64 only.
- Confirm whether the supported minimum should remain Windows 10 version 1607,
  or be raised to a newer Windows 10/11 baseline before release.
- Confirm any future distribution channel beyond GitHub Releases or any
  code-signing requirements before configuring them.

## 11. Decision log

Add one line per decision: date, decision, reason, who or what made it. Newest
first.

| Date | Decision | Reason |
|---|---|---|
| 2026-12-27 | Skip publishing releases and tags without application, test, build, resource, or CI changes since the latest release; remove the documentation-only v1.0.16 release while retaining its tag. | The owner requested avoiding release-page clutter from builds without code changes. |
| 2026-12-27 | Generate release notes by comparing the current and previous published tags' Unreleased changelog entries, and correct existing releases from v1.0.13 onward. | The owner requested version-to-version notes instead of repeating all accumulated Unreleased entries. |
| 2026-12-27 | Add focused regression tests for the refactored panel message handlers and console output. | Build 1.0.21 failed the 80% new-code coverage gate; the later passing gate has a newer baseline and does not establish that the previously uncovered behavior is tested. |
| 2026-12-27 | Refactor the Win32 message procedure and console output into focused handlers without changing behavior. | SonarQube reports cognitive complexity above its threshold in both functions; preserve message routing and error handling. |
| 2026-12-27 | Generate Rust LCOV coverage in the SonarQube source snapshot with a separate build directory and import it through the Rust analyzer. | The owner requested test coverage in SonarQube; matching source paths prevents the snapshot from invalidating the report. |
| 2026-12-27 | Pass each generated build version to SonarQube as `sonar.projectVersion`. | The owner requested build-version identification in SonarQube for release activity and accurate new-code tracking. |
| 2026-12-27 | Restrict SonarQube to Rust source and tests and prepare Clippy in CI. | The owner requested Rust analysis instead of Python helper analysis after installing the Rust plugin. |
| 2026-12-27 | Reposition an existing panel to the nearest monitor work area on display configuration changes. | Issue #3 reports that a panel can become inaccessible after a monitor becomes primary or its resolution changes; clamping it to the nearest monitor keeps it visible and recoverable. |
| 2026-12-27 | Set `GIT_DEFAULT_HASH=sha256` for the release job checkout as well as the build job checkout. | Release run 52025021320 failed to fetch this SHA-256 repository because the added checkout initialized a SHA-1 repository. |
| 2026-12-27 | Align the README with current usage and release behavior, and correct the stale CLI minimum-size statement. | The owner requested README synchronization; the parser accepts positive sizes and the window enlarges them to fit its controls. |
| 2026-12-27 | Remove the example images from the main repository and maintain the published illustrations in the Wiki. | The owner requested removing duplicate examples and approved deleting the older cropped image that was not published. |
| 2026-12-27 | Use the `CHANGELOG.md` Unreleased section as the GitHub Release notes instead of `--generate-notes`. | The owner reported that automatic branch-comparison links replace the literal release changelog. |
| 2026-12-26 | Prefix the Wiki manual titles with language codes and display privacy limitations in compact informational panels. | The owner requested `[EN]` and `[FR]` titles and smaller privacy notices. |
| 2026-12-26 | Use flag-labelled named manual pages and retain Wiki Home as a language selector. | The owner requested language-specific page titles without redundant in-page titles and chose a selector because GitHub derives titles from filenames. |
| 2026-12-26 | Refresh the extracted use-case and architecture document to separate original PDF facts from the current implementation and recorded release baseline. | The existing extracted document described only PS-01 through PS-02 status and omitted the implemented UC-08 through UC-15 features. |
| 2026-12-26 | Maintain the manuals only in the GitHub Wiki repository and add captions beneath their illustrations. | The owner requested removing the local `docs/wiki/` copies and captioning every picture. |
| 2026-12-26 | Publish the approved bilingual manuals and selected cropped illustrations to the initialized GitHub Wiki. | The owner explicitly approved replacing the placeholder Home page and publishing the manuals and images. |
| 2026-12-26 | Use the owner's cropped faded-controls example in the local bilingual drafts; omit the older cropped example. | The owner removed the unrelated donation details, and the newer image illustrates both panels and faded controls. |
| 2026-12-26 | Draft the English and French wiki pages locally under `docs/wiki/`, using local screenshot references until publication. | The owner requested PS-10; local review precedes publication, and wiki navigation and image links must be adapted and verified when publishing. |
| 2026-12-26 | Hold the full-page examples back from publication pending a suitable replacement or crop. | They include unrelated third-party webpage and donation details; the older example also shows a superseded menu. |
| 2026-12-26 | Reserve the updated menu and faded-controls example screenshots for PS-10 rather than including them in the review-fixes commit. | The owner supplied updated wiki illustrations and requested keeping them for the manual. |
| 2026-12-26 | Transfer panel state to the window only during successful creation, report message-loop failures, and preserve exact Win32 resource identifiers while addressing strict Clippy findings. | The owner requested fixes for the Rust review findings without changing normal panel behavior. |
| 2026-12-26 | Keep the Rust best-practices review behavior-preserving and document non-obvious Win32 and COM conventions; report pre-existing findings separately. | The owner requested a code review and explanatory comments, not behavioral fixes. |
| 2026-12-26 | Add the Apollo Rust best-practices skill and its upstream license notices to the repository's agent configuration. | The owner requested committing the new skill for Rust work. |
| 2026-12-26 | Change the localized lock command between Lock and Unlock as the state changes. | The owner reported that the native checkmark did not appear alongside the icon and requested a text alternative. |
| 2026-12-26 | Show an open or closed menu padlock matching the panel's unlocked or locked state. | The owner reported that an unchanged icon made the lock state hard to distinguish. |
| 2026-12-26 | Add swatches and command icons to the existing native panel menu, keeping the lock checkmark and commands. | The owner requested visual menu cues based on the provided terminal-menu example. |
| 2026-12-26 | Advance the version baseline and Cargo package to `1.0.0`, retaining workflow-run patch numbering. | The owner requested major version 1. |
| 2026-12-26 | Use the Windows common-controls task dialog with the embedded application icon and build version for About; activate common-controls v6 through an application manifest. | Provides a native actionable repository link without a new dependency or a second version source. |
| 2026-12-26 | Add UC-12–UC-14 and PS-11 for per-panel geometry locking, an About dialog, and grouped menu commands. While locked, retain menu/close access and block rather than pass through pointer input. | The owner requested these features and selected geometry-only locking to keep the toggle accessible. |
| 2026-12-26 | Implement control fading over 200 ms between 20% and 65% contrast, using native pointer tracking and a timer only during transitions. | Provides a visible silhouette and reversible hover feedback without changing panel opacity or continuously polling. |
| 2026-12-26 | Localize malformed shortcut save-path errors and validate language selection without changing the owner's Windows settings. | PS-08 requires application-owned errors in English and French; live language-switch checks require owner validation. |
| 2026-12-26 | Add UC-11 and PS-10 for an illustrated English/French user manual in the repository's GitHub Wiki. | The owner requested bilingual wiki documentation and supplied example screenshots. |
| 2026-12-26 | Keep the README focused on the current implementation and maintain release history in `CHANGELOG.md`. | The owner requested removing milestone tracking from the README and keeping a separate changelog. |
| 2026-12-26 | Prepare a tracked-file snapshot for the required SonarQube scan without Git metadata. | The owner approved this approach after JGit's SHA-256 incompatibility blocked CI; Git blame and history will be unavailable to the scan. |
| 2026-12-26 | Keep SonarQube scanning required for release while investigating Git compatibility. | The owner chose not to bypass the scan after CI encountered the SHA-256 Git metadata failure. |
| 2026-12-26 | Compare resolved shortcut target paths in the round-trip test. | Windows may return the long spelling of a target saved with an equivalent 8.3 short path; CI exposed the false failure. |
| 2026-12-26 | Configure the checkout step to initialize a SHA-256 Git repository. | CI checkout failed because this repository uses SHA-256 object IDs while the runner's default Git initialization uses SHA-1; a local SHA-256 fetch succeeds. |
| 2026-12-26 | Accept PS-05 and advance `VERSION` and the Cargo package to `0.3.0`. | The owner validated shortcut export and authorized committing and pushing the completed work. |
| 2026-12-26 | Remove right-click menu activation; keep the `...` button as the way to open the panel menu. | The owner reported unreliable right-click behavior and requested the button action only. |
| 2026-12-26 | Add UC-10 and PS-09 for controls that brighten on pointer entry and fade to a visible silhouette on exit. | The owner requested less distracting controls while retaining discoverability and touch access. |
| 2026-12-26 | Implement PS-05 using the native Save dialog and Windows Shell Link COM interfaces, with explicit overwrite prompting and a `.lnk` destination. | The owner requested the next milestone; this preserves live geometry and color without introducing another persistence format. |
| 2026-12-26 | Accept PS-04 and advance `VERSION` and the Cargo package to `0.2.0`. | The owner validated the controls, palette, custom-color accept/cancel, and independent close, then authorized commit and push. |
| 2026-12-26 | Add top-right menu and close controls, and enlarge positive CLI dimensions smaller than the controls' minimum. | The owner requested touch-friendly alternatives to right-click and chose to clamp existing small panel sizes. |
| 2026-12-26 | Preserve `WS_EX_NOACTIVATE` for PS-04 and provide Close through the context menu; document that Escape and Alt+F4 cannot reliably target a non-activating panel. | The owner chose to preserve non-activation rather than divert keyboard focus to the overlay. |
| 2026-12-26 | Start PS-04 with per-panel palette/custom-color handling, a context-menu Close command, and localized menu labels. | The owner requested the next milestone; color state remains owned by each independent panel process. |
| 2026-12-26 | Clean Cargo build outputs and regenerate the release executable after the owner could not open the context menu in the executable they found. | Remove stale local binaries from the test path before requesting a focused retest of the exact release artifact. |
| 2026-12-26 | Temporarily remove the panel's topmost z-order while `TrackPopupMenu` is displayed, then restore it without activation. | The owner observed that the menu opened but appeared behind the panel; temporarily lowering the visible panel lets the native menu render in front without activating the overlay. |
| 2026-12-26 | Set the explicit move cursor on the panel interior with `IDC_SIZEALL` during `WM_SETCURSOR`, while retaining Win32 resize cursors for edge/corner hits. | The owner reported that native dragging worked but the interior move cursor was missing. |
| 2026-12-26 | Implement PS-03 through Win32 non-client hit-testing, using the specified 6-pixel resize zones and native minimum-track sizing while preserving signed physical screen coordinates under Per-Monitor V2. | The owner requested PS-03; native window handling supplies standard drag/resize behavior across the virtual desktop. |
| 2026-12-26 | Run the SonarQube scan after the Windows release build, use project key `privacy-shield` and the configured server URL, and skip fork pull requests. | The owner requested CI analysis; fork PRs do not receive the repository token, so scanning those PRs would fail and must not expose the secret. |
| 2026-12-26 | Set the panel window class cursor to the standard Windows arrow by default. | The owner requested a normal cursor now; PS-03 adds native move and resize behavior through hit-testing. |
| 2026-12-26 | Implement PS-02 with a native `WS_POPUP` window, `WS_EX_TOPMOST` and `WS_EX_TOOLWINDOW`, Per-Monitor V2 awareness, and GDI solid-color painting. | The window module keeps PS-02 scoped to native panel initialization and painting while PS-03 owns manipulation and PS-04 owns lifecycle/menu behavior. |
| 2026-12-26 | Accept PS-01 and advance `VERSION` and the Cargo package to `0.1.0`. | The owner explicitly validated PS-01 and requested its commit; the agreed milestone scheme increments the minor version. |
| 2026-12-26 | Embed executable file and product version metadata using `VERSION` locally and the generated build version in CI; reject components above the Windows 16-bit limit. | The owner requested populated Explorer Details fields and the current build version without silent truncation. |
| 2026-12-26 | Embed a multi-resolution Windows icon derived from `icon.png` in the executable during the Rust build. | The owner reported that the executable is missing the supplied icon; embedding it keeps the executable portable. |
| 2026-12-26 | Provide `banner.jpeg` and `icon.png` application assets and use the banner in the README; executable icon embedding remains future work. | The supplied `build.rs` only declares an input and does not embed an icon; do not describe the planned branding as implemented. |
| 2026-12-26 | For repeated CLI fields, the last occurrence wins, including invalid values resetting the field to its default. Until PS-02 provides a panel, the PS-01 executable reports that the panel is unavailable instead of silently succeeding. | Makes parsing deterministic and keeps the foundation honest about its incomplete user-visible behavior. |
| 2026-12-26 | Show errors and help in a standard Windows dialog with an OK button when no console is available. | Owner requested visible messages for console-free launches; invalid CLI input still falls back after acknowledgment. |
| 2026-12-26 | Add `--help` showing syntax, all options, and examples; use ANSI in a console or a plain-text dialog without one, then exit without opening a panel. Help takes precedence over other options. | Owner specified the content and selected console/dialog output and exit behavior; help precedence keeps the requested standalone help action predictable. |
| 2026-12-26 | Add UC-09: choose English or French from the current user's Windows display language at launch, falling back to English for unsupported languages; keep CLI syntax language-independent. | Owner requested English/French localization, selected Windows display language as the source, and chose launch-time updates. Stable CLI syntax preserves automation and exported shortcuts. |
| 2026-12-26 | Add Windows GitHub Actions builds and publish versioned EXE/ZIP releases on successful `main` pushes; use `0.MINOR.RUN_NUMBER` from `VERSION`, advancing minor manually after accepted milestones. | Owner selected major 0, patch-based build numbering, automatic publication, and a tracked milestone version. Workflow re-runs are retries of the same build; new runs provide new patch numbers. |
| 2026-12-26 | Add UC-08: export the current panel to a user-selected Windows `.lnk`, using the executable and CLI arguments to restore its live bounds and color. | Owner requested right-click shortcut export; a native Save dialog and existing CLI provide a familiar, explicit opt-in workflow. |
| 2026-12-26 | Adopt Rust + `windows`/Win32, Windows x64 standalone v1, and the five-milestone plan in this file. | Implements the supplied architecture recommendation while honoring the stated Windows-native, small, portable, multi-instance goals. |
| 2026-12-26 | Set defaults to `(100,100)`, `300×200`, `#1E1E1E`; define palette hex values; fall back per invalid CLI field and report/ignore unknown options. | The source leaves some defaults and behavior open; explicit choices make implementation and acceptance tests deterministic. Defaults follow source examples; remaining details are project planning decisions. |
| 2026-12-26 | Treat the overlay as visual obscuring, not secure redaction or a capture guarantee. | Avoids promising protection the specified opaque topmost window cannot guarantee across capture software. Source specification and product interpretation. |

## 12. Progress

Release-note delta generation is in progress on branch
`fix/release-changelog-deltas`. The seven published releases from v1.0.13
through v1.0.24 were updated and individually verified against their adjacent
tag snapshots; their original notes were backed up in the session workspace.
The owner then requested skipping documentation-only releases and authorized
deleting v1.0.16 while retaining its tag. The release and its assets were
deleted and the tag remains; v1.0.18's notes match its new v1.0.15 baseline.
PowerShell regression tests cover release-note deltas and release eligibility,
including the documentation-only v1.0.15-to-v1.0.16 comparison. Workflow YAML
validation passed. The owner validated the changes and authorized the commit;
an actual CI release is still pending.

Coverage regression tests are in progress on branch `test/sonar-coverage`.
Build 1.0.21 failed the 80% new-code coverage condition; build 1.0.22 passed
after the previous-version baseline advanced. SonarQube reported 65.3%
overall coverage before these tests. Added hidden-window and console regression
tests; the Windows instrumented run passed 54 unit and 3 integration tests,
with 77.47% overall LCOV line coverage. Local LCOV covers all 268 instrumented
lines added in the Rust files relative to `main`. Relative to pre-refactor
commit `910d152`, the changed-line LCOV estimate is 75.4%, below 80%; it is
not the SonarQube new-code calculation. Formatting and strict Clippy passed.
The owner validated the tests and requested a pull request. A subsequent
SonarQube scan remains necessary; do not claim the historical failing gate has
been repaired or the new gate has passed.

SonarQube cognitive-complexity refactoring is in progress on branch
`refactor/sonar-complexity`. The console output and panel window procedure were
split into focused handlers without intended behavior changes. Formatting,
39 unit tests, 3 integration tests, strict Clippy, and the locked Windows MSVC
release build passed. IDE analysis was requested, but the server findings need
verification in a subsequent SonarQube scan. The owner validated the refactor;
the owner requested a pull request and CI validation. The branch also contains
the owner's existing `7f5e641` requirements commit.

SonarQube coverage integration is in progress on branch
`ci/sonarqube-rust-coverage`. Instrumented tests in a tracked-source snapshot
passed: 39 unit tests and 3 integration tests. The LCOV report resolved all six
application source paths in that snapshot and recorded 1,559 of 2,317 lines
hit. Workflow YAML and coverage wiring checks passed. The owner reviewed and
authorized the commit; an actual SonarQube import in CI remains pending. The
owner may request improved coverage after verifying the report.

SonarQube Rust scan configuration now restricts source and test paths and
prepares Clippy. YAML parsing, scope assertions, and `git diff --check` passed;
the owner reviewed and validated the configuration, but an actual SonarQube
scan remains pending.

Issue #3 investigation in progress on branch `fix/issue-3-display-reposition`.
The panel now reconciles its position with the nearest monitor work area on
`WM_DISPLAYCHANGE` and `WM_SETTINGCHANGE`; a regression test covers left/right
and vertical clamping. `cargo fmt --all -- --check`, all 39 unit tests plus
3 executable integration tests, strict Clippy, and the locked MSVC release build
passed. The owner validated the display-change behavior. SonarQube scans now
receive the generated build version as `sonar.projectVersion`.

Release workflow repair: run 52025021320 passed
build, tests, scan, and packaging, but the release checkout failed before
creating a tag or release. The release checkout now uses the existing SHA-256
initialization setting. A PowerShell check confirms both checkouts specify it;
an isolated SHA-256 Git initialization and fetch of HEAD passed, as did
`git diff --check`. The owner validated the fix and authorized commit and push.
Run 52026075286 passed both jobs and published `v1.0.15` with EXE and ZIP
assets and the changelog notes. GitHub emitted Node.js action deprecation
warnings, but they did not fail the run.

README synchronization updates usage, localization, CLI fallback, and release
notes to reflect the current project. The stale CLI minimum-size statement was
corrected to match the parser and the control-fitting behavior. `git diff
--check` passed, local README links resolve, and both Wiki manual links and the
latest-release link returned HTTP 200. The owner validated the README and
authorized a documentation commit.

Release notes now use the literal `CHANGELOG.md` Unreleased section. The
Windows workflow checks out the source in the release job, extracts that
section into `release-notes.md`, and passes the file to `gh release create`
instead of using `--generate-notes`. Automated end-to-end validation remains
dependent on a workflow run or a local GitHub CLI test.

Documentation refresh in progress: `docs/src/privacy-shield-use-cases-architecture.md`
now records the `1.0.0` package baseline, the latest published `0.3.12` release,
UC-08 through UC-15, the current Rust layout, and PS-06 acceptance remaining
open. Verify the updated document for source-fact and implementation separation.

Current state: PS-01 and PS-02 were validated and merged to `main` in PRs #1
(`85c11bb`) and #2 (`23a14b6`). PS-03 was pushed directly to `main` in
`ab3a583`; the owner accepted PS-04, committed and pushed as `02ee1a7`.
PS-05 is accepted. The PDF documentation update was
included in that push. The GitHub workflow for PR #2 failed during checkout because the runner
could not fetch the requested commit SHA; its tests, build, and SonarQube steps
did not run. The Cargo project implements CLI parsing, localized help/errors,
and console/dialog output.
The supplied icon is embedded in the executable at seven sizes from 16 to 256
pixels using the checked-in `icon.ico` and a Windows resource build step.
`cargo fmt --all -- --check` passed, and
`cargo test --locked --all-targets --target x86_64-pc-windows-msvc` passed
seven CLI/localization tests and two executable resource integration tests.
The locked MSVC release build succeeded at 322,048 bytes. Its Windows properties
report local version `0.1.0`; a synthetic pre-acceptance CI build reported `0.0.42`, and
`0.0.65536` was rejected. The icon group contains seven sizes, and the owner
validated the executable icon. Help was checked in a synthetic console and
with redirected output. On an isolated
Windows desktop, French help, invalid-input, and panel-unavailable dialogs were
captured and dismissed with OK; help exited successfully and invalid input
exited unsuccessfully after the unavailable-panel message. The owner confirmed
the help dialog's appearance, not milestone acceptance. English and French
language selection and help text have unit tests; English dialog display has
not been manually verified.

The owner validated PS-01 and the executable version details. PR #1 is merged.

PS-02 is complete: the native Win32 panel enables Per-Monitor V2, creates a
borderless topmost tool window, paints its configured color, and shows the
standard arrow cursor by default. Local formatting, tests, and a release build
passed, and the owner manually validated the panel. The remote GitHub Actions
run did not reach build or scan steps because checkout failed. Later CI results
are recorded under PS-07 below.

PS-03 is complete: native non-client hit-testing handles interior dragging and
six-pixel edge/corner resize zones; minimum tracking size is 20×20 pixels, and
signed coordinates preserve negative virtual-desktop positions under
Per-Monitor V2. `WM_SETCURSOR` sets the standard four-direction `IDC_SIZEALL`
cursor for `HTCAPTION` and retains native resize cursors. Formatting, all 18
Windows-target tests, and the 324,096-byte release build passed. Commit `ab3a583`
is on `main`.

PS-04 implementation: the localized context menu uses
the shared six-color palette, and the native custom-color dialog starts with
the panel's current color and retains custom swatches per process. Choosing a
color updates only that panel; cancel leaves it unchanged. Context-menu Close
destroys only that window. `WS_EX_NOACTIVATE` remains enabled, so Escape/Alt+F4
are not panel-specific close shortcuts. Formatting, 19 unit tests, both
resource integration tests, and the rebuilt 329,728-byte release passed. After
the owner reported difficulty opening the context menu, `cargo clean` removed
1,008.7 MiB of build outputs and the release was rebuilt at
`target/x86_64-pc-windows-msvc/release/PrivacyShield.exe`. The owner then
confirmed the menu appears behind the panel. The panel now temporarily leaves
the topmost z-order while `TrackPopupMenu` is active and is restored with
`SWP_NOACTIVATE`; the owner confirms the menu is visible and validated the
palette, custom-color accept/cancel, and independent close. Full English and
French language verification remains in PS-08.

The owner additionally requested visible menu and close controls matching the
provided reference, with a minimum panel size that fits them. Both controls
are implemented with DPI-scaled 40-DIP hit areas, dim contrast on the current
panel color, and a 104×56-pixel minimum at 100% scaling. Positive CLI sizes
below the current display's minimum are enlarged; movement, resize borders,
and right-click remained available in that build. `cargo fmt --all -- --check`, 21 unit tests,
two resource integration tests, and the 333,824-byte release build passed.
Unit tests cover layout, hit testing, color contrast, and minimum size; the
owner confirmed that the requested control validation checks passed and
authorized committing and pushing PS-04.

PS-05 implementation was accepted and pushed as `5bce54b`. The localized menu opens a
native Save dialog with overwrite confirmation and writes a Windows `.lnk`
whose arguments capture the live panel bounds and exact color. Cancellation
does not write a file; non-`.lnk` destinations and save failures are reported.
The Shell Link round-trip test covers Unicode and space-containing paths,
negative coordinates, and custom RGB; another test checks a failed save.
Formatting, 24 unit tests, two resource integration tests, and the 343,040-byte
release build passed. The owner confirmed the requested PS-05 validation
checks passed, including shortcut launch, cancellation, and overwrite prompt.
The owner authorized committing and pushing this work.

UC-10 / PS-09 is planned, not implemented. Complete it before PS-06 final
acceptance; it must not alter the panel's opacity or disable touch controls.

Right-click menu activation was removed in `5bce54b`; the `...` button
still opens the menu. The menu-routing test covers button requests and client
and non-client right-click messages. Formatting, 25 unit tests, two resource
integration tests, and the 343,040-byte Windows release build passed. The owner
validated right-click, menu actions, and panel manipulation and authorized
committing and pushing the change.

PS-07: the push of PS-05 triggered workflow run 7, which failed at checkout:
the runner initialized a SHA-1 repository and could not fetch the SHA-256 commit.
Local probes reproduced the failure with SHA-1 and checked out the same commit
using `GIT_DEFAULT_HASH=sha256`; Ruby parsed the updated workflow YAML. The
owner reviewed the checkout-scoped fix and authorized committing and pushing it
for a live run. Run 8 passed checkout but failed a shortcut test because Windows
expanded the temporary directory's short path. The same failure was reproduced
locally with a short-path temporary directory. The test now compares canonical
paths; all 25 unit and two resource tests pass with a short-path temporary
directory, and the local release build succeeds. The owner reviewed and
authorized committing and pushing the test fix for another CI run. The release
build and tests passed in run 9, but the SonarQube scanner failed while reading
the SHA-256 Git shallow file. Packaging and release were skipped; PS-07 remains
blocked on a compatible scanning approach at that point. The owner chose to retain the scan
as a release requirement. JGit's SHA-256 support request remains open:
https://github.com/eclipse-jgit/jgit/issues/73. A local `git archive` probe
produced all 48 tracked files with exact committed contents and no Git metadata
or untracked files. Snapshot scanning would omit Git blame/history; an actual
SonarQube scan using that snapshot has not been run. The owner approved
implementing the snapshot workflow for review. The workflow now
archives tracked regular files outside the checkout, disables SCM integration
for the scan, and keeps the scan required. Its actual preparation step was
tested locally: all 48 files matched committed contents, no Git metadata was
copied, and an existing destination caused an explicit failure. Workflow YAML
and matching scan conditions also passed local checks. The owner reviewed and
authorized committing and pushing the workflow for a live CI scan.
Run 10 passed checkout, tests, release build, SonarQube scan, packaging and
publication. Release `v0.3.10` lists both the EXE and ZIP assets. The owner
validated both downloads and the version. Run 11 also passed and published
`v0.3.11` with both assets, confirming the build-version increment. Run 12
passed and published `v0.3.12` with EXE and ZIP assets. PS-07 is complete;
PS-08 retains the validation limitation documented below.

Documentation now describes the current implementation in the README and
records released changes and a concise Git-history-based summary of development
before the first published release in `CHANGELOG.md`. Keep both current as the
product changes. UC-11 / PS-10 is planned: the owner supplied example images
for an English/French wiki manual; the manual has not yet been written or
published.

PS-08 is in progress. The unterminated shortcut save-path error is now localized;
its regression test failed before the fix and passes in both languages.
`cargo fmt --all -- --check` passed, and the Windows-target test suite passed
26 unit tests and two resource integration tests. The locked release build
succeeded. Existing tests cover language variants, unsupported languages,
detection failure, menu labels, help, and stable CLI parsing. The current
Windows UI language reported `0x040C` (French); system settings were not
changed by the agent. The owner validated English and French launch behavior.
Windows required signing out to switch display language, so retaining an
already-open panel's language across an in-session switch was not manually
verified; PS-08 remains in progress.

PS-09 is complete. Client and non-client pointer tracking animate the
control contrast without changing panel opacity or hit-testing. Tests cover
both transition reversal directions and light/dark contrast.
`cargo fmt --all -- --check` passed; the Windows-target suite passed 27 unit
tests and two resource integration tests, and the locked release build
succeeded. The owner validated the visual and interaction checks, including
touch. No synthetic screenshots were captured for that owner-run validation.

PS-11 is complete. Per-panel geometry locking, grouped menu commands, and
the localized About dialog are implemented alongside the validated PS-09 fade
work. `cargo fmt --all -- --check` and `git diff --check` passed;
`cargo test --locked --target x86_64-pc-windows-msvc` passed 31 unit and
three integration tests, including the executable manifest and active
common-controls version. A separate version-resource test passed with
`PRIVACY_SHIELD_BUILD_VERSION=0.3.123`; the locked Windows release build
succeeded. The local release at validation was `0.3.0`. The owner reported that
the requested menu, lock, About, repository-link, and fade-regression
validation passed.
No PS-11 UI screenshots were captured during the owner-run validation. The
owner authorized committing PS-11 after PS-09.

The owner requested a major-version increase. `VERSION`, the Cargo package,
and its lockfile now use the `1.0.0` baseline. The Windows suite passed 31 unit
and three integration tests, the release build reports file and product version
`1.0.0`, and the version-resource test passed with CI-style version `1.0.123`.
The owner validated the local version display and authorized commit and push.
PS-10 and the PS-06 release-acceptance work remain open.

PS-12 is complete. The native menu uses DPI-scaled color swatches and
command icons while retaining the native checked state. The Windows suite passed
33 unit and three integration tests, including bitmap mapping, scaling,
lock-state icons, and cleanup on failure; the locked release build succeeded.
The owner said the menu looked perfect, then reported that the lock icon
needed to reflect its state and that the native checkmark did not appear.
Open and closed lock icons and localized Lock/Unlock action text are now
implemented; the owner validated these corrections and the menu actions.
The desktop test tool did not save a synthetic screenshot; focus restoration
dismissed the popup before it could be captured. The owner authorized commit
and push.

The owner requested committing the Rust best-practices skill and its Privacy
Shield agent integration. The repository retains both upstream license notices
outside the installed skill directory, preserving the skill lock contents.

The Rust best-practices review adds explanatory comments without changing
behavior. Review findings include incorrect handling of `GetMessageW` errors
and a possible state allocation leak when window creation fails before state
registration, plus strict Clippy failures. The owner requested fixes: window
creation now transfers state ownership in `WM_CREATE`, and message-loop errors
stop dispatch, close the panel, and report a localized failure. Resource IDs
retain their exact values; do not replace Win32 resource ID 1 with Clippy's
generic dangling-pointer suggestion, which changes the ID.

Verification passed: `cargo fmt --all -- --check`; `cargo test --all-targets
--locked --offline --target x86_64-pc-windows-msvc` (38 unit and three
integration tests); `cargo clippy --all-targets --all-features --locked
--offline --target x86_64-pc-windows-msvc -- -D warnings`; and
`cargo build --release --locked --offline --target x86_64-pc-windows-msvc`.
The owner is asked to launch `target\x86_64-pc-windows-msvc\release\PrivacyShield.exe`,
check move/resize, menu and About, and close/reopen the panel. Error paths are
covered by automated tests. The owner reported that validation passed and
authorized committing the review and fixes. PS-10 and PS-06 remain open.
At that point, the owner's updated menu and faded-controls screenshots were
reserved for PS-10 and reviewed for suitability and sensitive content.

PS-10 is in progress. The owner cropped the full-page examples to remove
donation details and the outdated menu. The manual uses the newer faded-controls
example; the older cropped image is not used. Screenshots retain sample webpage
text. The owner initialized the GitHub Wiki and approved publication. Wiki
commit `237fb7d` published both manuals and five selected illustrations.
Both public pages returned HTTP 200, language navigation was checked, and all
five image URLs returned HTTP 200. The README links to both languages locally;
its published version awaits an authorized main-repository commit and push.
The owner requested removing the local manual copies and adding image captions;
maintain manual content only in the Wiki repository. Wiki commit `ee6689b`
published captions for all five images in both languages. The owner requested
flag-labelled page titles, removal of duplicate headings, and a Home language
selector. Wiki commit `20a86c0` published these changes; the public selector
and both titled pages were checked, including their language links and first
sections. The owner then requested language-code titles and smaller
informational privacy panels. Wiki commits `3d32343` and `6f445e5` published
the revisions; both pages returned HTTP 200 with rendered informational panels
and smaller text. The owner validated the published Wiki and README links.
The owner requested removing the
repository's example images, including the older cropped image not published
in the Wiki. The published Wiki remains the source for manual illustrations.
The owner validated the removal and authorized a documentation commit; a push
requires separate authorization.

### Implementation plan

| ID | Status | Scope | Requirement references | Outcome / exit condition |
|---|---|---|---|---|
| PS-01 | DONE | Create Cargo project, define Windows x64 MSVC release configuration and modular structure; implement/test config, CLI parsing, and localized help/errors. | UC-02, UC-09; standalone, compact, startup, DPI NFRs | Defaults and supported options parse; invalid fields use defaults with one concise localized error; localized help, console ANSI, no-console error/help OK dialogs and help exit are tested; the Windows release builds and the owner validated PS-01. English dialog display has not been manually verified. |
| PS-02 | DONE | Enable Per-Monitor V2 and create/paint the frameless, opaque, topmost panel with correct taskbar/tool-window behavior. | UC-01, UC-02; standalone, DPI NFRs | Local tests/build passed and the owner manually validated the panel; the GitHub workflow failed before build and SonarQube execution. |
| PS-03 | DONE | Implement native interior dragging, edge/corner resizing, minimum dimensions, and multi-monitor behavior. | UC-03, UC-04; DPI NFR | Automated tests cover all hit zones, signed coordinates, and minimum size; the owner requested the completed work be pushed. |
| PS-04 | DONE | Implement palette, native custom color dialog, context-menu Close, and independent multi-process behavior. | UC-05, UC-06, UC-07 | Owner validated the palette, custom-color accept/cancel, independent close, and panel controls. Preserve `WS_EX_NOACTIVATE`; full language validation remains PS-08. |
| PS-05 | DONE | Export current panel configuration as a Windows shortcut through the menu and a native Save dialog. | UC-08; UC-02, UC-07 | Round-trip and failed-save tests passed; the owner validated shortcut launch, cancellation, and overwrite confirmation. |
| PS-06 | TODO | Package and validate the release executable; document reproducible build/test steps and measure non-functional targets. | UC-01–UC-15; all NFRs | After PS-09, PS-10, PS-11, and PS-12, verify acceptance; record size, startup, memory, OS, and manual scenario results, including any target not met. |
| PS-07 | DONE | Run Windows CI and publish successful main-branch builds with milestone/build SemVer and EXE/ZIP assets. | Section 4.1; owner CI/release request | Runs 10 and 11 passed and published `v0.3.10` and `v0.3.11`; the owner validated both downloads and the version for run 10. |
| PS-08 | IN PROGRESS | Resolve the Windows display language per launch and localize all application-owned UI and messages in English and French. | UC-09; UC-02, UC-05, UC-08 | Automated language-selection and CLI tests pass; the owner validated English and French. Windows required signing out, so an already-open panel across an in-session language switch remains unverified. |
| PS-09 | DONE | Fade the menu and close controls between a subtle, always-visible silhouette and their brighter hover appearance. | UC-10; UC-03–UC-07; DPI NFR | Automated fade and contrast tests pass; the owner validated pointer transitions, light/dark colors, opacity, interactions, and touch. |
| PS-10 | IN PROGRESS | Prepare and publish illustrated English and French user manuals in the GitHub Wiki. | UC-11 | Review the supplied images for suitability and sensitive content, draft equivalent manuals, obtain owner approval before publishing, then verify both wiki versions, language navigation, image and README links, and owner validation. |
| PS-11 | DONE | Add per-panel geometry lock, About dialog, and grouped menu commands. | UC-12–UC-14; UC-03–UC-10 | Automated tests and release build passed; the owner validated the requested behavior and authorized committing it. |
| PS-12 | DONE | Add color swatches and command icons to the panel menu. | UC-15; UC-05, UC-08, UC-12–UC-14 | Automated tests and owner validation passed; the owner authorized commit and push. |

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
  CHANGELOG.md                 user-facing changes and release history
  VERSION                      milestone version baseline for CI releases
  icon.png, icon.ico           supplied artwork and multi-resolution Windows icon
  privacy-shield.rc            Windows executable icon resource
  privacy-shield.manifest      Windows common-controls activation
  build.rs                     compiles the resource into the executable
  .agents/skills/              installed agent skills
  .agents/licenses/            third-party skill license notices
  skills-lock.json             installed skill source and revision
  .github/workflows/           Windows build, test, and release workflow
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
- Keep [README.md](README.md) focused on current behavior and usage, not
  milestone status. Record meaningful changes in [CHANGELOG.md](CHANGELOG.md)
  under Unreleased as they are made; move them under a verified published
  version when recording that release. Automated builds with no meaningful
  changes need not receive a separate entry.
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
| Release workflow regression tests | `.\.github\scripts\test-release-notes.ps1`; `.\.github\scripts\test-release-changes.ps1` |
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
