# Working on Compact Machines (native Horizon mod, SDK format)

> **Build/test is hosted only:** use `ports/tools/gh-slice.sh` (`test/github-actions-<mod>`);
> the workflow runs fmt/clippy/test, package x2 + check/fits + e2e and uploads `hmod-package-<runid>`;
> `mirror` deploys the `.hmod`. Do not run local cargo/build/test/e2e; see `../_shared/github-actions-pipeline.md`.

This repository is the port, not Horizon and not horizon-mixins. Never modify the original
checkout or player resources; do not commit `target/`, `.horizon/`, exported sources or
Minecraft assets (the carried ones in `assets/` and `data/` are the mod's own, MIT, and ship
deliberately).

**There is no staging step and no mixin plan.** One flat `.hmod` holds `horizon-mod.toml` (the
only identity, `api = "0.2"`, `[native]` pins), `Cargo.toml` (its only dependency is
`horizon-mod-api` from the fetched `.horizon/sdk/`), `src/lib.rs` (the one
`#[mod_api::horizon_mod] impl Hooks`), `src/support.rs` (the game glue: the machine block entity,
the item components, the device's clicks, the deferred teleports, the shell build, the world file
and the commands) and `src/runtime.rs` (the pure room rules, unit-tested). `assets/` and `data/`
are the carried content and travel in the same file. The retired `.hnmod` layout is history:
`../_shared/evidence/compactmachines/retired-hnmod-0.1.0/`.

Keep every room rule and number in `src/runtime.rs` with its test; the glue only reads the game,
calls `runtime`, and writes the result back. **Do not "tidy" `src/runtime.rs`:** it was migrated
byte-identically from the retired port and has only changed under explicit slice rulings (the PSD's
config and spawn, the loop rule, and the 2026-12-17 room-grid ruling that moved `ROOM_BASE`'s y to
1 so the rooms fit the jar's 48-tall compact level) - every change needs its test. A test of a
glue-only helper belongs next to its code in `src/support.rs`.
