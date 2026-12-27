# Changelog

Meaningful changes are recorded under Unreleased until a published release is
verified. Automated build-only releases with no meaningful changes may be
omitted. See [GitHub Releases](https://github.com/vdebosse/privacy-shield/releases)
for all published builds.

## Unreleased

### Added

- Add regression tests for panel message handling and redirected console output.
- Generate Rust test coverage reports for SonarQube analysis.
- Fade panel controls between subtle silhouettes and their hover appearance.
- Add a per-panel position and size lock, unlocked on launch.
- Add an About dialog with application details and a repository link.
- Add color swatches and action icons to the panel menu.
- Publish an illustrated user manual in English and French in the GitHub Wiki.

### Changed

- Refactor panel message handling and console output to reduce complexity.
- Limit SonarQube analysis to Rust source and tests.
- Advance the version baseline to 1.0.0.
- Group color, export, lock, About, and close menu commands with separators.
- Refresh the extracted use-case and architecture document for the current release.
- Publish GitHub release notes directly from the Unreleased changelog section.
- Maintain manual illustrations in the Wiki rather than the main repository.
- Synchronize README usage and release details with the current project.

### Fixed

- Reposition panels into a visible monitor work area after display configuration changes.
- Handle window-message failures and release panel state when window creation fails.
- Initialize the release checkout with SHA-256 to support the repository's Git format.

## [0.3.12] - 2026-12-26

### Fixed

- Localized the shortcut destination-path error in English and French.

### Changed

- Updated the README to describe the current application and moved release
  history into this changelog.

## [0.3.11] - 2026-12-26

### Changed

- Updated the documentation to record the first successful CI release.

## [0.3.10] - 2026-12-26

First published Windows x64 executable and ZIP.

### Development before release

- Established the project architecture and Windows build and release workflow.
- Added Rust command-line configuration, help, and English/French text.
- Created independent opaque, topmost panels with native move and resize.
- Added palette and custom colors, menu and close controls, and shortcut export;
  replaced right-click menu activation with the `...` button.
- Fixed CI checkout and shortcut-path testing, and enabled SonarQube scanning
  of tracked files without Git blame/history.

[0.3.12]: https://github.com/vdebosse/privacy-shield/releases/tag/v0.3.12
[0.3.11]: https://github.com/vdebosse/privacy-shield/releases/tag/v0.3.11
[0.3.10]: https://github.com/vdebosse/privacy-shield/releases/tag/v0.3.10
