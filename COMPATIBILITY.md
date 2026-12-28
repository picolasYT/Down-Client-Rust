# Down Client Java → Horizon Legacy compatibility audit

Pinned Horizon Nightly 2026-11-13, `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`, legacy hook API 415. This uses 22 injected hooks and Rust source only; the exact pin is required because sprint uses one private engine entry point. This matrix covers the Java built-in module registration list plus Name Censor. Implemented mode means a real hook and behavior, **not** full Java feature parity. Visual gameplay still requires manual verification.

| Java module | Rust port status |
|---|---|
| Flight | Not ported — requires a dedicated Horizon implementation and runtime test |
| Sprint | Implemented mode — Vanilla sprint mapping; normal movement eligibility preserved |
| Parkour | Implemented mode — Collision-based edge jump |
| Speed | Not ported — requires a dedicated Horizon implementation and runtime test |
| BoatFly | Not ported — requires a dedicated Horizon implementation and runtime test |
| EntityControl | Not ported — requires a dedicated Horizon implementation and runtime test |
| InvMove | Not ported — requires a dedicated Horizon implementation and runtime test |
| Sneak | Implemented mode — Vanilla hold sneak |
| NoSlow | Not ported — requires a dedicated Horizon implementation and runtime test |
| AirJump | Not ported — requires a dedicated Horizon implementation and runtime test |
| NoClip | Not ported — requires a dedicated Horizon implementation and runtime test |
| Waypoints | Implemented mode — Session-local navigation, HUD, world beam and label; no death tracking |
| FastUse | Not ported — requires a dedicated Horizon implementation and runtime test |
| FastBreak | Not ported — requires a dedicated Horizon implementation and runtime test |
| AimAssist | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoClicker | Not ported — requires a dedicated Horizon implementation and runtime test |
| TriggerBot | Not ported — requires a dedicated Horizon implementation and runtime test |
| KillAura | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoArmor | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoCrystal | Not ported — requires a dedicated Horizon implementation and runtime test |
| CrystalOptimized | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoMace | Not ported — requires a dedicated Horizon implementation and runtime test |
| Criticals | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoTotem | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoSign | Not ported — requires a dedicated Horizon implementation and runtime test |
| AntiBot | Not ported — requires a dedicated Horizon implementation and runtime test |
| AntiVanish | Not ported — requires a dedicated Horizon implementation and runtime test |
| AntiHunger | Not ported — requires a dedicated Horizon implementation and runtime test |
| AiChat | Not ported — requires a dedicated Horizon implementation and runtime test |
| VerticePilot | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoFish | Not ported — requires a dedicated Horizon implementation and runtime test |
| InstantRebreak | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoTool | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoMine | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoBuild | Not ported — requires a dedicated Horizon implementation and runtime test |
| Scaffold | Not ported — requires a dedicated Horizon implementation and runtime test |
| NoFall | Not ported — requires a dedicated Horizon implementation and runtime test |
| NoInteract | Implemented mode — Cancel use interactions on supported hook path; per-block filters pending |
| AirPlace | Not ported — requires a dedicated Horizon implementation and runtime test |
| OffhandInteract | Not ported — requires a dedicated Horizon implementation and runtime test |
| Spam | Not ported — requires a dedicated Horizon implementation and runtime test |
| PayAll | Not ported — requires a dedicated Horizon implementation and runtime test |
| BookBot | Not ported — requires a dedicated Horizon implementation and runtime test |
| PacketCanceller | Not ported — requires a dedicated Horizon implementation and runtime test |
| AutoReconnect | Not ported — requires a dedicated Horizon implementation and runtime test |
| Hide | Implemented mode — Panic toggle for mod behavior, not UI concealment |
| InventoryTweaks | Not ported — requires a dedicated Horizon implementation and runtime test |
| SafeWalk | Implemented mode — Collision-based auto-sneak |
| BetterTooltips | Implemented mode — Item ID, count and damage from actual stack |
| Fullbright | Implemented mode — Horizon built-in local-world fullbright; third-party server protection preserved |
| FakeCoords | Implemented mode — Offset own HUD coordinates only; F3 and other screens pending |
| Xray | Not ported — requires a dedicated Horizon implementation and runtime test |
| World | Implemented mode — Custom targeted block outline; skybox/darkening pending |
| Viewmodel | Implemented mode — Fixed hand pose offset/scale |
| Freecam | Not ported — requires a dedicated Horizon implementation and runtime test |
| FreeLook | Not ported — requires a dedicated Horizon implementation and runtime test |
| Esp | Implemented mode — Native entity glow outline, not box/chams mode |
| Chams | Not ported — requires a dedicated Horizon implementation and runtime test |
| ItemEsp | Implemented mode — Native item outline |
| NameTags | Implemented mode — Override native name-tag visibility; additional metadata pending |
| Tracers | Implemented mode — Visible loaded mob tracers, depth tested |
| StorageEsp | Implemented mode — Nearby cached storage block outlines, depth tested |
| BaseFinder | Not ported — requires a dedicated Horizon implementation and runtime test |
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
