# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.4](https://github.com/emu198x/nintendo-s-ppu/compare/emu198x-nintendo-s-ppu-v0.1.3...emu198x-nintendo-s-ppu-v0.1.4) - 2026-12-29

### Performance

- draw the SNES picture in runs of dots for hosts that batch it
- draw each SNES picture with about a quarter less processor time

## [0.1.3] - 2026-11-30

### Changed

- Released from its own repository, [emu198x/nintendo-s-ppu](https://github.com/emu198x/nintendo-s-ppu), with its history. Adds tests for VRAM increments after the low byte and for Mode 7 on a sub-screen-only layer; no change in behaviour.

## [0.1.2] - 2026-11-30

### Changed

- Background, window and colour-math register writes iterate their arrays
  rather than indexing them, for Rust 1.100's Clippy. No change in behaviour.

## [0.1.1] - 2026-11-03

### Added

- `has_valid_memory_layout()`: checks restored VRAM, OAM and frame-buffer
  sizes before a machine installs a saved state.

### Added

- The SNES S-PPU1 (5C77) and S-PPU2 (5C78) picture processor pair, stepped
  one dot at a time and checked against ares's PPU. First release, at 0.1.0.
  Until now the crate was versioned with the Emu198x suite and unpublished.
