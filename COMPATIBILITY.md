# Down Client Java → Horizon Legacy compatibility audit

Pinned Horizon Nightly 2026-11-13, `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`, legacy hook API 415. This uses 26 injected hooks and Rust source only; the exact pin is required because several modules use private engine entry points. This matrix covers the Java built-in module registration list plus Name Censor. Implemented mode means a real hook and behavior, **not** full Java feature parity. Visual gameplay still requires manual verification.

| Java module | Rust port status |
|---|---|
| Flight | Implemented mode (new, gameplay unverified) — Local-world ability flight; restore original state when disabled |
| Sprint | Implemented mode — Vanilla sprint mapping; normal movement eligibility preserved |
| Parkour | Implemented mode — Collision-based edge jump |
| Speed | Implemented mode (new, gameplay unverified) — Local-world bounded horizontal velocity multiplier |
| BoatFly | Not ported — requires a dedicated Horizon implementation and runtime test |
| EntityControl | Not ported — requires a dedicated Horizon implementation and runtime test |
| InvMove | Not ported — requires a dedicated Horizon implementation and runtime test |
| Sneak | Implemented mode — Vanilla hold sneak |
| NoSlow | Implemented mode (new, gameplay unverified) — Local-world bounded movement-speed compensation while using an item; partial, not full slowdown removal |
| AirJump | Implemented mode (new, gameplay unverified) — Local-world jump on a new Space press while airborne or grounded |
| NoClip | Not ported — requires a dedicated Horizon implementation and runtime test |
| Waypoints | Implemented mode — Session-local navigation, HUD, world beam and label; no death tracking |
| FastUse | Implemented mode (new, gameplay unverified) — Local-world item-use delay cleared, not item consumption time |
| FastBreak | Implemented mode (new, gameplay unverified) — Local-world positive mining speed multiplied by 1.8 |
| AimAssist | Implemented mode (new, gameplay unverified) — Local practice mobs: gradual in-range aim while holding attack, line-of-sight test |
| AutoClicker | Implemented mode (new, gameplay unverified) — Repeat vanilla attack clicks every three ticks while physical attack held |
| TriggerBot | Implemented mode (new, gameplay unverified) — Vanilla attack when crosshair targets an entity, with game reach and cooldown |
| KillAura | Implemented mode (new, gameplay unverified) — Local practice mobs: gradual target aim and vanilla attack when crosshair hits a mob |
| AutoArmor | Implemented mode (new, gameplay unverified) — Inventory-open equipment upgrades via normal slot clicks, rank by material |
| AutoCrystal | Not ported — requires a dedicated Horizon implementation and runtime test |
| CrystalOptimized | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoMace | Implemented mode (new, gameplay unverified) — Local-world hotbar mace selection while falling and holding attack |
| Criticals | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoTotem | Implemented mode (new, gameplay unverified) — Inventory-open automatic placement into empty offhand via normal slot clicks |
| AutoSign | Implemented mode (new, gameplay unverified) — Fill one line from explicitly set /down sign text and submit the open editor |
| AntiBot | Not ported — requires a dedicated Horizon implementation and runtime test |
| AntiVanish | Not ported — requires a dedicated Horizon implementation and runtime test |
| AntiHunger | Not ported — requires a dedicated Horizon implementation and runtime test |
| AiChat | Not ported — requires a dedicated Horizon implementation and runtime test |
| VerticePilot | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoFish | Implemented mode (new, gameplay unverified) — Reel on local bobber nibble, timed recast; remote fishing remains unverified |
| InstantRebreak | Implemented mode (new, gameplay unverified) — Hold normal attack on last targeted block if it reappears at the crosshair |
| AutoTool | Implemented mode (new, gameplay unverified) — Select best matching hotbar tool by block and material heuristic; not enchantment-aware |
| AutoMine | Implemented mode (new, gameplay unverified) — Hold vanilla attack while targeting a block, release on exit/toggle |
| AutoBuild | Not ported — requires a dedicated Horizon implementation and runtime test |
| Scaffold | Not ported — requires a dedicated Horizon implementation and runtime test |
| NoFall | Implemented mode (new, gameplay unverified) — Local-world downward velocity cap and reduced accumulated fall distance; not immunity |
| NoInteract | Implemented mode — Cancel use interactions on supported hook path; per-block filters pending |
| AirPlace | Not ported — requires a dedicated Horizon implementation and runtime test |
| OffhandInteract | Not ported — requires a dedicated Horizon implementation and runtime test |
| Spam | Not ported — requires a dedicated Horizon implementation and runtime test |
| PayAll | Not ported — requires a dedicated Horizon implementation and runtime test |
| BookBot | Not ported — requires a dedicated Horizon implementation and runtime test |
| PacketCanceller | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoReconnect | Implemented mode (new, gameplay unverified) — Enable and restore Horizon's built-in reconnect setting |
| Hide | Implemented mode — Panic toggle for mod behavior, not UI concealment |
| InventoryTweaks | Implemented mode (new, gameplay unverified) — Enable and restore Horizon's native container sorting buttons |
| SafeWalk | Implemented mode — Collision-based auto-sneak |
| BetterTooltips | Implemented mode — Item ID, count and damage from actual stack |
| Fullbright | Implemented mode — Horizon built-in local-world fullbright; third-party server protection preserved |
| FakeCoords | Implemented mode — Offset own HUD coordinates only; F3 and other screens pending |
| Xray | Implemented mode (new, gameplay unverified) — Local-world selected block outlines through walls, configurable block ID; not full terrain filtering |
| World | Implemented mode — Custom targeted block outline; skybox/darkening pending |
| Viewmodel | Implemented mode — Fixed hand pose offset/scale |
| Freecam | Implemented mode (new, gameplay unverified) — Detached render camera with WASD, Space/Shift and arrow keys; player input stopped |
| FreeLook | Implemented mode (new, gameplay unverified) — Independent arrow-key camera offsets; normal movement remains |
| Esp | Implemented mode — Native entity glow outline, not box/chams mode |
| Chams | Implemented mode (new, gameplay unverified) — Local-world translucent through-wall entity boxes; not mesh coloring |
| ItemEsp | Implemented mode — Native item outline |
| NameTags | Implemented mode — Override native name-tag visibility; additional metadata pending |
| Tracers | Implemented mode — Visible loaded mob tracers, depth tested |
| StorageEsp | Implemented mode — Nearby cached storage block outlines, depth tested |
| BaseFinder | Implemented mode (new, gameplay unverified) — Nearby storage count on HUD and outlines; no automatic remote base detection |
| ChunkFinder | Not ported — requires a dedicated Horizon implementation and runtime test |
| BlockEsp | Implemented mode — Nearby configurable block ID outlines |
| BlockSearch | Implemented mode — Bounded nearby search, nearest coordinates on HUD |
| NoRender | Implemented mode — Hide first-person hand and atmospheric fog; other toggles pending |
| FpsBoost | Implemented mode — Reversible graphics settings preset |
| XCarry | Not ported — requires a dedicated Horizon implementation and runtime test |
| Hud | Implemented mode — HUD, FPS/CPS, keys, coordinates, compass, biome/time |
| AdminTools | Not ported — requires a dedicated Horizon implementation and runtime test |
| GoldenLever | Not ported — requires a dedicated Horizon implementation and runtime test |
| Teams | Not ported — requires a dedicated Horizon implementation and runtime test |
| PingSpoof | Not ported — requires a dedicated Horizon implementation and runtime test |
| Blink | Not ported — requires a dedicated Horizon implementation and runtime test |
| NameCensor | Implemented mode — Local player name-tag aliases and explicitly configured chat names |

Not ported does not mean impossible. Packet-based, inventory-automation, addon/macro, combat, physics and Java-specific internals need separate validation. No inert toggle is registered for these names.
