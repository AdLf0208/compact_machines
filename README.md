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
machine item carrying its room and colour through break/place (the drop takes the
binding from the world file, or from the block entity when the file lost it, and
the machine colour from the block entity), a dye used on a machine setting its
colour (the jar's `tryDyingMachine`: the dye's firework colour is written to the
block entity and one dye is consumed outside creative), the machine's model drawn
tinted by that colour (the jar's `BlockColor`: the tinted layers are drawn from
the block entity with its saved colour, since the pin's block tint source cannot
read one), the machine item's model tinted from its `machine_color` component
(the jar's `ItemColor`, through the item tint source this mod registers), and the
jar's commands
(`rooms`, `rooms summary|find`, `info`, `give`, `teleport` (both with the jar's
player target), `eject`, `rebind`, `unbind`,
`upgrades add|remove`, `enable_basic_templates`).
A template's declared floor block is carried into its room: `farming`'s
`minecraft:grass_block` (the only floor the jar's template data declares) is
the block under its spawn, while the other seven templates keep the shell block
on the floor. The machine blocks keep the jar's block properties - hardness 8,
blast resistance 20, the iron sound set and `PushReaction.IGNORE` - so a piston
cannot push a machine; the jar's note-block instrument (`COW_BELL`) is still not
declarable in the content schema and stays a gap.
Every room lives in the port's own compact dimension
`compactmachines:compact_world` (one compact world for every machine, as
upstream has): the jar's own level, 48 blocks tall (min_y 0) and filled with its
`machine_void_air`, with its `machine` biome and fixed time. The room grid is
the jar's `x,z = 30000 + region·1024`, on the interior floor at `y = 1` (the
shell floor is y=0, and even the tallest room's shell fits under height 48, as
upstream's rooms do).

The PSD's options are read from `config/compactmachines.conf` at world open
(the jar's `ShrinkingDeviceConfiguration`): `max_allowed_depth` (1..25, default
5), `allow_loops` (default true) and `after_use` (`do_nothing`/`damage`/`break`).
On a successful room exit the `compactmachines:damage_psd_on_exit` rule (the
jar's `damage_psd_on_exit`, default false) lets `after_use = break` consume the
held PSD (creative players are exempt); `damage` has nothing to wear, as the
PSD declares no durability. A missing file keeps the defaults, and a bad line
keeps that key's default. Each shift - entry or exit - puts the jar's 25-tick
cooldown on the device as the game's real item cooldown (`ItemCooldowns`), so
the client draws it and a click within it does nothing; `/compactmachines info`
prints it (`Cooldown: <percent> (<n> of 25 ticks left)` or `Cooldown: none`).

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
one exit names the room returned into, and the last exit clears it. A level join
writes it as well (the jar's `RoomEventHandler.entityJoined`): a `/tp` into a
room - inside the compact level or into it - names that room and its owner, with
no machine click and no relaunch. A non-player entity that joins the compact
level outside every room is kept out at the join (the same handler cancels it),
while one joining inside a room is allowed. A mob about to spawn in the compact
level outside every room is cancelled before it exists (the jar's
`RoomEventHandler.checkSpawn` on `FinalizeSpawnEvent`), while one spawning
inside a room is allowed. A move out
of the compact level into any other level clears that player's entry chain
(the jar's `RoomEventHandler.entityChangedDimensions` calling
`PlayerUtil.resetPlayerHistory`), so a later room entry starts a fresh chain.

The machine's own block entity is a read source beside the room registry, as
the jar's block entities are: it saves the room code of a bound machine (or the
template of an unbound one, with the owner) and the machine's colour
(`machine_color`, the jar's attachment), and a machine whose registry line
was lost - a crash between a bind and the next save - still opens its room when
clicked. The registry file stays the authority: the block's copy is read only
when the file names nothing for that machine, and what it says is written back
into the file. A broken machine's drop carries the same colour beside its room
code or template (white when the block saved none), so the item keeps the colour
the machine showed; the unbound `new_machine`'s drop carries its template and
colour the same way.

Gaps (each named in `notes.md`): the preview and upgrade
screens; the PSD's keybinds;
Jade/JEI/Curios; the villager; the teleport veto.

## Commands

| Command | What it does |
|---|---|
| `/compactmachines rooms` | the registered rooms and their count |
| `/compactmachines rooms summary` | the registered-room count (the jar's `CMRoomsSubcommand`) |
| `/compactmachines rooms find chunk <x> <z>` | the room whose shell covers that chunk, or a refusal |
| `/compactmachines rooms find connected_to <pos>` | the room a bound machine at that position opens, or a refusal |
| `/compactmachines rooms find player <player>` | the room the player's chunk is in; refused outside the compact dimension |
| `/compactmachines info` | the room you stand in: its size, its code; the room attachment a join recorded (code and owner) when there is one; the PSD's cooldown; the PSD's options and your entry depth |
| `/compactmachines give new <template>` | a `new_machine` carrying that template (op 2) |
| `/compactmachines give existing <room>` | a bound `machine` for that room (op 2) |
| `/compactmachines give <player> new <template>` | the same machine, given to that online player (op 2; the jar's `giveSpecificPlayer` branch) |
| `/compactmachines give <player> existing <room>` | the same bound machine, given to that online player (op 2) |
| `/compactmachines teleport <room>` | enter that room (op 2) |
| `/compactmachines teleport <player> <room>` | put that online player into that room (op 2; the jar's second `CMTeleportSubcommand` branch) |
| `/compactmachines eject [player]` | clear your entry chain and go to your respawn point, or the Overworld spawn when you have none; the player form is op 2 |
| `/compactmachines rebind <pos> <room>` | point the machine at that position at another room (op 2) |
| `/compactmachines unbind <pos>` | turn that machine back into an unbound one (op 2) |
| `/compactmachines upgrades add <upgrade>` / `upgrades remove <upgrade>` | the jar's room-upgrade command: no upgrade type is registered in this port, so it refuses every id and changes nothing (op 2) |
| `/compactmachines enable_basic_templates` | the jar's datapack switch: all eight templates are built in, so it answers that they are already available (op 2) |

## Building it

The package is built by the launcher against the pinned game build
(`horizon-launcher native-build .`); `cargo horizon-mod build` packs it
(`cargo horizon-mod check compactmachines.hmod` is the registry's own check).
`src/runtime.rs` and its tests build and run with `cargo test` alone, which is
the port's unit gate.

Licence: MIT, read from the jar; see [LICENSE](LICENSE) and
[LICENSE-NOTICE.md](LICENSE-NOTICE.md). Local-only until the maintainer approves
publishing.
