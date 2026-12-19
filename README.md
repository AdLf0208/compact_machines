# Compact Machines for Horizon

A native Horizon port of **Compact Machines 7.0.81**
(`CompactMods/CompactMachines`, MIT) for Minecraft 26.3: a machine block that
owns a compact room you can enter and leave with the Personal Shrinking Device.

Slice 1 is the **machine and one room, at the jar's own sizes**: place a
`new_machine` (a 7³ `normal` room by default, or any template through
`/compactmachines give new <template>`), use the PSD on it, and you arrive
inside a sealed room whose interior is exactly the template's size — 7×7×7
inside a 9×9×9 shell for `normal`, 3×3×3 inside 5³ for `tiny`. Use the PSD inside
and you are back at the machine; use it while sneaking and the room's spawn
moves to where you stand, so the next entry arrives there. Rooms have a code
(`XXXX-XXXX-XXXX` from the jar's own alphabet), an owner and a site on the jar's
1024-block grid, and they persist in `<world>/compactmachines/rooms.dat`, so a
room, its spawn and its machine survive a relaunch.

## One package, code and content

The 2026-11-17 mod-API merge retired the `.hnmod` container, so this is **one
flat `.hmod`** (`api = "0.2"`):

```text
compactmachines.hmod
  horizon-mod.toml   the only manifest: id, version, api, side, [native] pins
  Cargo.toml         one crate; its only dependency is the fetched SDK
  src/lib.rs         the one `#[mod_api::horizon_mod] impl Hooks`
  src/runtime.rs     the pure room rules (unit-tested, no game type)
  src/support.rs     the glue: block entity, items, clicks, teleports, commands
  assets/, data/     the carried content: 5 blocks, 3 items, recipes, loot, tags,
                     the compact world's biome (data/compactmachines/worldgen)
```

The room rules (templates, codes, the region spiral, the shell geometry, the
registry file, the PSD's config and spawn, the entry history) live in
`src/runtime.rs`, which has grown slice by slice; `src/support.rs` is the glue
against the SDK's typed hooks and Parts. `notes.md` carries the hook table and
the migration's own traps.

## The slice, and what it does not do

In: the five blocks (`machine`, `new_machine`, `wall`, `solid_wall` and the
dimension's `machine_void_air`), the three items (`personal_shrinking_device`, `shrinking_module`, `enlarging_module`),
their recipes, loot, tags, lang, models and textures carried from the jar; the
room registry, room codes, the region spiral, the eight templates' sizes, the
shell build, entering and leaving with the PSD, the PSD's sneaking use moving a
room's spawn, the nesting depth limit (5), the
machine item carrying its room through break/place, and the five commands.
A template's declared floor block is carried into its room: `farming`'s
`minecraft:grass_block` (the only floor the jar's template data declares) is
the block under its spawn, while the other seven templates keep the shell block
on the floor.
Every room lives in the port's own compact dimension
`compactmachines:compact_world` (one compact world for every machine, as
upstream has): the jar's own level, 48 blocks tall (min_y 0) and filled with its
`machine_void_air`, with its `machine` biome and fixed time. The room grid is
the jar's `x,z = 30000 + region·1024`, on the interior floor at `y = 1` (the
shell floor is y=0, and even the tallest room's shell fits under height 48, as
upstream's rooms do).

The PSD's options are read from `config/compactmachines.conf` at world open
(the jar's `ShrinkingDeviceConfiguration`): `max_allowed_depth` (1..25, default
5), `allow_loops` (default true) and `after_use` (`do_nothing`/`damage`/`break`;
`break` is not applied at this pin). A missing file keeps the defaults, and a
bad line keeps that key's default.

Inside the compact level's void filler the jar's out-of-bounds handler applies:
a survival/adventure player standing outside every room is hurt down to half a
heart (with the jar's nausea, slowness and blindness) unless the
`compactmachines:damage_oob` game rule is off; creative and spectator players
are exempt from that damage, as upstream has it. The same handler then escapes
the filler: a player is teleported to their respawn point (or the Overworld
spawn when they have none) unless their game mode's rule allows them to stay -
`compactmachines:allow_survival_oob` (survival and adventure, default false),
`allow_creative_oob` (default true) and `allow_spectator_oob` (default true).
This is a mod-initiated move, not the teleport veto.

The jar's join handler is ported as well (`PlayerEventHandler.onPlayerJoinedServer`):
a player who joins while in the compact level and outside every room is escaped
by the same `allow_*_oob` rules, so a player saved in a wall or otherwise out of
bounds cannot stay there by reconnecting. A player who joins inside a room
carries that room as the jar's player attachment (`CURRENT_ROOM_CODE` and
`CURRENT_ROOM_DEBUG_INFO`: its code and its owner), which `/compactmachines info`
prints; joining outside every room removes it. The attachment follows the jar's
`RoomHelper` writes too: a room entry (or a nested one) names that room at once,
one exit names the room returned into, and the last exit clears it. A move out
of the compact level into any other level clears that player's entry chain
(the jar's `RoomEventHandler.entityChangedDimensions` calling
`PlayerUtil.resetPlayerHistory`), so a later room entry starts a fresh chain.

Gaps (each named in `notes.md`): the preview and upgrade
screens; the PSD's keybinds and its cooldown UI (the cooldown is server-side);
Jade/JEI/Curios; the villager; `damage_psd_on_exit`; the teleport veto;
machine dyeing's coloured renderer.

## Commands

| Command | What it does |
|---|---|
| `/compactmachines rooms` | the registered rooms and their count |
| `/compactmachines info` | the room you stand in: its size, its code; the room attachment a join recorded (code and owner) when there is one; the PSD's options and your entry depth |
| `/compactmachines give new <template>` | a `new_machine` carrying that template (op 2) |
| `/compactmachines give existing <code>` | a bound `machine` for that room (op 2) |
| `/compactmachines teleport <code>` | enter that room (op 2) |

## Building it

The package is built by the launcher against the pinned game build
(`horizon-launcher native-build .`); `cargo horizon-mod build` packs it
(`cargo horizon-mod check compactmachines.hmod` is the registry's own check).
`src/runtime.rs` and its tests build and run with `cargo test` alone, which is
the port's unit gate.

Licence: MIT, read from the jar; see [LICENSE](LICENSE) and
[LICENSE-NOTICE.md](LICENSE-NOTICE.md). Local-only until the maintainer approves
publishing.
