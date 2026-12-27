# Changelog

Meaningful changes are recorded under Unreleased until a published release is
verified. Release notes include entries added since the previous release.
Automated build-only releases with no meaningful changes may be omitted. See
[GitHub Releases](https://github.com/vdebosse/privacy-shield/releases) for all
published builds.

## Unreleased

### Changed

- Skip releases when no application, test, build, resource, or CI files changed.
- Generate release notes from new changelog entries since the previous release.

## [1.0.24] - 2026-12-27

### Added

- Add regression tests for panel message handling and redirected console output.

## [1.0.22] - 2026-12-27

### Changed

- Refactor panel message handling and console output to reduce complexity.

## [1.0.20] - 2026-12-27

### Added

- Generate Rust test coverage reports for SonarQube analysis.

## [1.0.18] - 2026-12-27

### Changed

- Limit SonarQube analysis to Rust source and tests.

### Fixed

- Reposition panels into a visible monitor work area after display configuration changes.

## [1.0.15] - 2026-12-26

### Added

- Publish an illustrated user manual in English and French in the GitHub Wiki.

### Changed

- Refresh the extracted use-case and architecture document for the current release.
- Publish GitHub release notes directly from the Unreleased changelog section.
- Maintain manual illustrations in the Wiki rather than the main repository.
- Synchronize README usage and release details with the current project.

### Fixed

- Handle window-message failures and release panel state when window creation fails.
- Initialize the release checkout with SHA-256 to support the repository's Git format.

## [1.0.13] - 2026-12-26

### Added

- Fade panel controls between subtle silhouettes and their hover appearance.
- Add a per-panel position and size lock, unlocked on launch.
- Add an About dialog with application details and a repository link.
- Add color swatches and action icons to the panel menu.

### Changed

- Advance the version baseline to 1.0.0.
- Group color, export, lock, About, and close menu commands with separators.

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

[1.0.24]: https://github.com/vdebosse/privacy-shield/releases/tag/v1.0.24
[1.0.22]: https://github.com/vdebosse/privacy-shield/releases/tag/v1.0.22
[1.0.20]: https://github.com/vdebosse/privacy-shield/releases/tag/v1.0.20
[1.0.18]: https://github.com/vdebosse/privacy-shield/releases/tag/v1.0.18
[1.0.15]: https://github.com/vdebosse/privacy-shield/releases/tag/v1.0.15
[1.0.13]: https://github.com/vdebosse/privacy-shield/releases/tag/v1.0.13
[0.3.12]: https://github.com/vdebosse/privacy-shield/releases/tag/v0.3.12
[0.3.11]: https://github.com/vdebosse/privacy-shield/releases/tag/v0.3.11
[0.3.10]: https://github.com/vdebosse/privacy-shield/releases/tag/v0.3.10
