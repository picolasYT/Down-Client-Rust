# Down Client Rust – Horizon Legacy 0.2.0

Experimental native Rust port for the **.hnmod** legacy format. Targets Nightly November 13 2026 (commit `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`, API 415). October legacy releases remain available under v0.1.0.

## Functional modules and modes
- **HUD** — `hud`
- **FPS** — `fps`
- **Coordinates** — `coordinates`
- **CPS** — `cps`
- **Keystrokes** — `keystrokes`
- **Waypoints** — `waypoints`
- **Zoom** — `zoom`
- **Sprint** — `sprint`
- **Sneak** — `sneak`
- **Parkour** — `parkour`
- **SafeWalk** — `safe-walk`
- **Viewmodel** — `viewmodel`
- **No Render** — `no-render`
- **No Interact** — `no-interact`
- **Fake Coords** — `fake-coords`
- **Fullbright** — `fullbright`
- **FPS Boost** — `fps-boost`
- **Nametags** — `nametags`
- **ESP (outline)** — `esp`
- **Item ESP** — `item-esp`
- **Storage ESP** — `storage-esp`
- **Block ESP** — `block-esp`
- **Block Search** — `block-search`
- **Better Tooltips** — `better-tooltips`
- **World (highlight)** — `world`
- **Name Censor** — `name-censor`
- **Tracers (tracked entities)** — `tracers`
- **Panic Mode** — `panic`

See [COMPATIBILITY.md](COMPATIBILITY.md) for **every original built-in module**, exact scope and unfinished modules. This is not full equivalence. No placeholder toggles for unfinished modules.

## Commands
- /down modules; /down toggle <module>
- /down waypoint add Base; /down waypoint select Base; /down waypoint list; /down waypoint remove Base
- /down search minecraft:diamond_ore
- /down coords 10000 0 10000
- /down censor Username
- /down remind 100 Test; /down cancel

Options > Mods > Down Client Rust exposes module toggles. C holds zoom; scroll adjusts zoom; right Shift toggles HUD; End toggles panic mode.

Install the .hnmod using a compatible legacy Horizon instance. Review the Rust sources before accepting the launcher's trust prompt: native mods are unsandboxed and run with the user's permissions. No Minecraft assets or game executables are included. Run `cargo test` for unit tests, `python tools/package.py` to reproduce the bundle. CI stages the pinned source, publishes an explicitly experimental prerelease, and compiles the staged client. Graphical gameplay requires separate verification.
