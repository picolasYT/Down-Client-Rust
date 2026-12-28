# Mod Menu compatibility for Down Client

Unofficial MIT-licensed adaptation of [ModMenuHorizon v2.1](https://github.com/tariksabanuz/ModMenuHorizon/tree/dd468b1e07e003d7f626f44dc64278957f958e60) by tariksabanuz. Original license is in `mixins/mod_menu/LICENSE`.

Target: Horizon Nightly 2026-11-13, 9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0. The options return flag changed from `options_to_game` to `options_to_world_options`; the port preserves the new flag when opening native module settings. The existing native hooks and title/option signatures are retained. No changes to the base client's compatibility enforcement. The source bundle is compiled in CI together with Down Client.

Replace an existing mod_menu .hnmod (don't keep duplicate IDs). Leave serverify unchanged: the launcher's log did not flag its pin, but its full runtime compatibility has not yet been tested in this CI.
