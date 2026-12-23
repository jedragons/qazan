# Change Log

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/).

## Unreleased

## 0.1.1

### Added

- Install prebuilt `qazan` CLI binaries from GitHub Releases with `cargo binstall qazan-cli` (Linux x64/ARM64, macOS ARM64, Windows x64/ARM64).
- `CHANGELOG.md` tracking releases in Keep a Changelog format.

### Changed

- Use `macos-26` instead of `macos-15` in GitHub Actions check and release workflows.

## 0.1.0

First public release of the `qazan` workspace crates, the `qazan` CLI executable (`qazan-cli`), and the native Lua 5.5 module (`qazan-lua`).

### Added

- Modular Rust workspace (`qazan`, `qazan-core`, `qazan-aseprite`, `qazan-blender`, `qazan-famistudio`, `qazan-glsl`, `qazan-icons`, `qazan-cli`, `qazan-lua`) exposing explicit one-shot asset processors through a Rust library, CLI, and Lua 5.5 module.
- Safe staged publication in `qazan-core`: validates overlapping input/output paths (including symlinks, case-only aliases on macOS/Windows, and Unix hard links), writes outputs to temporary staging directories, skips byte-identical files, backs up replaced files, and rolls back failed replacements in reverse order.
- Aseprite atlas processor (`qazan aseprite atlas`, `qazan.aseprite.atlas`): packs `.ase`/`.aseprite` sprites into PNG + JSON atlases with support for empty and linked cels, RGBA/grayscale/indexed palettes, layer and nested group visibility, combined layer and cel opacity, seven blend modes, tag/layer/inclusive frame range selection, tag playback direction and repeat metadata, duplicate animation key rejection, and atlas overflow errors.
- Blender static mesh exporter (`qazan blender glb`, `qazan.blender.glb`): exports a single named mesh from a self-contained `.blend` file to a Y-up GLB with zero origin in isolated background mode and validates the GLB header and binary chunk before publishing.
- FamiStudio audio processor (`qazan famistudio inspect` / `export`, `qazan.famistudio`): inspects project songs, instruments, pattern lengths, and loop points, and exports songs to WAV or OGG with configurable sample rate, bitrate, channel mask, loop count, and optional separate intro audio.
- GLSL shader preprocessor and validator (`qazan glsl validate`, `qazan.glsl.validate`): resolves relative `#include` directives with `#line` source mapping and custom defines, validates vertex and fragment stages via `glslangValidator`, and writes Make-style `.d` depfiles with refreshed timestamps for Baursak caching.
- SVG launcher icon generator (`qazan icons android` / `ios`): rasterizes square foreground and background SVGs into Android adaptive and legacy mipmap sets (`mdpi`–`xxxhdpi` plus XML descriptors) and iOS `AppIcon` sets (`icon-1024.png` and `Contents.json`).
- Native Lua 5.5 module (`qazan-lua`) on Linux and macOS with cached Baursak native build (`baursak/native/build.lua`), non-blocking background worker jobs that cooperatively yield Lua coroutines, and LuaLS type definitions exposed via `baursak_meta()` (`bk --definitions`).
- GitHub Actions CI checks, cross-platform release packaging, and automatic crates.io workspace publishing on `v*` tags.

### Changed

- Renamed the workspace, crates, CLI binary, and Lua module from `asset-pipeline` to `qazan`.
- Removed the built-in file watcher and internal mtime cache so Baursak owns task scheduling, caching, depfiles, and watch mode.
