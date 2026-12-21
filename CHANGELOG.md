# Changelog

## Unreleased

### Fixed

- --help prints usage to stdout and exits 0 (2026-12-15, `60fce71`)
- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `807a1d5`)

### Changed

- persistent state and functional CLI (2026-12-06, `5042f90`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `236d50b`)
