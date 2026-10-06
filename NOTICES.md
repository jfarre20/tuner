# Third-party notices

tuner itself is licensed under GPL-3.0-or-later (see `LICENSE`). It includes, bundles or uses the
following third-party material.

## Bundled in the repository

### ws3kp (WeatherSTAR 3000+ web app)
- Vendored in `assets/ws3kp`, see also `assets/ws3kp/VENDORED.md`.
- Source: https://github.com/netbymatt/ws3kp
- License: MIT. Copyright (c) 2024 Matt Walsh. The full license text is in `assets/ws3kp/LICENSE`.

### VCR OSD Mono font
- File: `assets/VCR_OSD_MONO_1.001.ttf`
- By Riciery Santos Leal. Freeware, from https://www.dafont.com/vcr-osd-mono.font
- Redistributed unmodified.

## Bundled in the Windows release zip

### FFmpeg
- Shared libraries (DLLs) from https://ffmpeg.org, built by BtbN (the `gpl-shared` builds).
- Licensed under the LGPL/GPL; the gpl builds are GPL. FFmpeg source and build scripts are
  available from https://ffmpeg.org and https://github.com/BtbN/FFmpeg-Builds.

## Rust crates (main dependencies, not exhaustive)

Licenses as given in the crates.io metadata for the versions in `Cargo.lock`. Run
`cargo metadata` for the full list.

| Crate | License |
|---|---|
| winit | Apache-2.0 |
| wgpu | MIT OR Apache-2.0 |
| cpal | Apache-2.0 |
| gilrs | MIT OR Apache-2.0 |
| fontdue | MIT OR Apache-2.0 OR Zlib |
| png | MIT OR Apache-2.0 |
| serde | MIT OR Apache-2.0 |
| ureq | MIT OR Apache-2.0 |
| webview2-com | MIT |
| windows | MIT OR Apache-2.0 |
| chrono | MIT OR Apache-2.0 |
| ffmpeg-next (Rust wrapper for FFmpeg) | WTFPL |

## Network services used (not bundled)

- https://www.zippopotam.us : postal code to location lookup.
- https://api.weather.gov : US National Weather Service API.
