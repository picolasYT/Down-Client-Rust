# Down Client Rust – Horizon Legacy

Experimental Rust port of Down Client for the legacy Horizon native mod format, **.hnmod**. First milestone (v0.1.0); not feature parity with the Java client.

## Features
- Modular HUD: watermark, FPS and 1% low, coordinates and compass, CPS, keystrokes.
- Zoom (hold C and scroll to adjust); configurable keybinds, right Shift toggles HUD.
- Options > Mods > Down Client Rust: individual persistent toggles.
- Local session waypoints: add/select/list/remove with current coordinates and distance in the same dimension.
- Local tick-based reminder (initial nonblocking macro action), cancel and module commands.

## Commands
- /down modules
- /down toggle hud|fps|coordinates|cps|keystrokes|waypoints|zoom
- /down waypoint add Base
- /down waypoint select Base
- /down waypoint list
- /down waypoint remove Base
- /down remind 100 Test
- /down cancel

## Installation
For the legacy Horizon Nightly from October 30, 2026, commit `ba6344a59cb9e755b730dcf02285fc0d33b97d3c` (Minecraft-compatible game 26.3), with native hook API 3. Download the .hnmod from Releases and install it as a native mod on a compatible legacy launcher/instance. Build in Options > Mods after reviewing the Rust sources and accepting the native-code warning yourself. Native mods run with your computer account permissions and are not sandboxed. This is not a Java .jar, newer .hmod or standalone executable. No Mojang assets are included. Horizon compiles the bundle against the pinned SDK.

## Build
`cargo test` runs isolated Rust tests. `python tools/package.py` creates the deterministic source bundle in target/. CI stages the pinned real Horizon sources and checks the actual patched client before release. Gameplay on the graphical client is a separate check.

## Scope of port
The original Java project's complete addon API, macro editor, packet/payload tooling, combat/movement and other render modules are not ported in this milestone. Waypoints are session-local, not persisted across worlds. The source is GPL-3.0; see LICENSE and CREDITS.md.
