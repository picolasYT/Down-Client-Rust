# Down Client Rust – Horizon Legacy 0.4.1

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

## New in 0.3.0 (gameplay not yet verified)
- **Flight** — Local-world ability flight; restore original state when disabled
- **Speed** — Local-world bounded horizontal velocity multiplier
- **NoSlow** — Local-world bounded movement-speed compensation while using an item; partial, not full slowdown removal
- **AirJump** — Local-world jump on a new Space press while airborne or grounded
- **NoFall** — Local-world downward velocity cap and reduced accumulated fall distance; not immunity
- **FastUse** — Local-world item-use delay cleared, not item consumption time
- **FastBreak** — Local-world positive mining speed multiplied by 1.8
- **AutoClicker** — Repeat vanilla attack clicks every three ticks while physical attack held
- **TriggerBot** — Vanilla attack when crosshair targets an entity, with game reach and cooldown
- **AutoMine** — Hold vanilla attack while targeting a block, release on exit/toggle
- **AutoTool** — Select best matching hotbar tool by block and material heuristic; not enchantment-aware
- **AutoSign** — Fill one line from explicitly set /down sign text and submit the open editor
- **AutoFish** — Reel on local bobber nibble, timed recast; remote fishing remains unverified
- **AutoReconnect** — Enable and restore Horizon's built-in reconnect setting
- **InventoryTweaks** — Enable and restore Horizon's native container sorting buttons
- **Freecam** — Detached render camera with WASD, Space/Shift and arrow keys; player input stopped
- **FreeLook** — Independent arrow-key camera offsets; normal movement remains
- **BaseFinder** — Nearby storage count on HUD and outlines; no automatic remote base detection

## New in 0.4.0 (gameplay not yet verified)
- **Xray** — Local-world selected block outlines through walls, configurable block ID; not full terrain filtering
- **Chams** — Local-world translucent through-wall entity boxes; not mesh coloring
- **AutoArmor** — Inventory-open equipment upgrades via normal slot clicks, rank by material
- **AutoTotem** — Inventory-open automatic placement into empty offhand via normal slot clicks
- **AimAssist** — Local practice mobs: gradual in-range aim while holding attack, line-of-sight test
- **KillAura** — Local practice mobs: gradual target aim and vanilla attack when crosshair hits a mob
- **AutoMace** — Local-world hotbar mace selection while falling and holding attack
- **InstantRebreak** — Hold normal attack on last targeted block if it reappears at the crosshair

## Commands
- /down modules; /down toggle <module>
- /down waypoint add Base; /down waypoint select Base; /down waypoint list; /down waypoint remove Base
- /down search minecraft:diamond_ore
- /down coords 10000 0 10000
- /down censor Username
- /down remind 100 Test; /down cancel

- /down sign Hello — set the AutoSign template

Options > Mods > Down Client Rust exposes module toggles. C holds zoom; scroll adjusts zoom; right Shift toggles HUD; End toggles panic mode.

Install the .hnmod using a compatible legacy Horizon instance. Review the Rust sources before accepting the launcher's trust prompt: native mods are unsandboxed and run with the user's permissions. No Minecraft assets or game executables are included. Run `cargo test` for unit tests, `python tools/package.py` to reproduce the bundle. CI stages the pinned source, compiles the staged client, and publishes an explicitly experimental prerelease only after a successful build. Graphical gameplay requires separate verification.

## Picolas Rust: Mod Menu pin conflict
If Mod Menu shows pin `6475f62` but Down Client uses `9f42064`, remove the old Mod Menu HNMOD from the native mods folder and replace it with the separately packaged `mod-menu-0.3.6-9f42064.hnmod` from this release. Both have the same Horizon revision. See [compatibility port](compat/README.md). Do not keep duplicate mods with the same ID. This also fixes the Rust String type-inference errors from the previous 0.4.0 attempt.
