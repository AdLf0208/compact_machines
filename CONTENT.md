# Compact Machines - carried content

The package carries the jar's own content half beside the Rust code. Since the SDK format the
package root is the mod root:

| Path | What |
|---|---|
| `horizon-mod.toml` | the manifest and identity: id, version, api, side, capabilities, `[native]` pin |
| `Cargo.toml` | one crate; its only dependency is `horizon-mod-api` from the fetched SDK |
| `src/lib.rs` | the one `impl Hooks` (the module table in its doc comment) |
| `src/runtime.rs` | the pure room rules: templates, codes, the region spiral, the store file, each room's own spawn, the entry history and its loop rule (and its reset on a dimension change or an eject), the PSD's options, its after-use action and its item cooldown readout, the dye colours and the machine tints (the block's RGB and the item's opaque ARGB), the out-of-bounds damage and escape rules, the room attachment's readout and level-join lookup (the non-player join veto, and the pre-spawn veto), command parsing (rooms, rooms summary|find, info, give, teleport (both with the jar's player target), eject, rebind, unbind, upgrades, enable_basic_templates) - unit-tested |
| `src/support.rs` | the game glue: the machine block entity (also a read source: its saved room code/template is read when the world file names nothing for that machine, and written back at every bind, rebind and unbind, with the machine's colour saved beside it), its drop (`block_drops`: the machine item takes the room code or template from the world file, or from the block entity when the file lost it, plus the machine colour from the block entity; the unbound `new_machine` item takes its template and colour, white when the block saved none), item components, the machine's colour sent to clients (`block_entity_update_tag`) and its tinted model layers drawn from the block entity with that colour (`block_entity_submit`: the tint layer in the colour, the overlay white, in the model's order, at a 128-block view distance), the machine items' tint source (registered once at start; it colours each stack from its `machine_color` component), the jar's player room attachments (written at join, at every room entry and exit, and on a level join), the non-player join veto (`entity_join_level`), the pre-spawn veto (`finalize_spawn`), the entry-history reset on a dimension change out of the compact level, the PSD's clicks (including the sneaking spawn move and the after-use hand write under `damage_psd_on_exit`), a dye's colour write and its consumption, the PSD's `config/compactmachines.conf` options, the deferred teleports, the shell build, the out-of-bounds handler and its `damage_oob`/`allow_*_oob` game rules, the world file and the commands |
| `assets/compactmachines/` | blockstates, models, item definitions, textures and lang for the four blocks and three items; the machine block's blockstate names the border-only model (its tint and overlay layers are drawn from the block entity) while the item keeps the full three-layer model, and the machine items' `items/` definitions name this mod's colour tint source on the model's tint index 0 |
| `data/compactmachines/` | block/item data (including the compact level's `machine_void_air`), the eight per-template machine recipes, the wall/module/PSD recipes, loot tables, tags, the compact world's `machine` biome (`worldgen/biome/machine.json`), and the licence copies under `data/compactmachines/license/` |
| `data/c/tags/item/` | the `c:` item tags the jar's recipes name (ingots copper/iron/gold/netherite, gems diamond, obsidians, nether stars, glass panes, nuggets), declared by this port so the carried recipes can match |
| `LICENSE`, `LICENSE-NOTICE.md` | the MIT licence read from the jar's `neoforge.mods.toml`, and where it was read |
| `README.md`, `CONTENT.md`, `RECEIPT.md`, `VALIDATION.md`, `FINDINGS.md`, `notes.md` | documentation, the upstream behaviour extracted, and the evidence record |

Everything the mod adds to the game is behaviour over eight room templates: a machine block that
owns a compact room (3x3x3 up to 45x45x45, plus the farming 21x11x21), entered and left with the
Personal Shrinking Device. A room lives in the port's own compact dimension
`compactmachines:compact_world` (a registered void level: one compact world for every machine, as
upstream has), at a reserved site of that level's 1024-block grid. The level is the jar's own: 48
blocks tall from y=0, filled by the port's chunk generator with its `machine_void_air`, with its
`machine` biome as the one biome and the fixed time carried as the dimension type's flag. The room
grid sits on the interior floor at y=1 (the shell floor is y=0), so even the tallest room fits.
A template's declared floor block is carried into its room: `farming`'s
`minecraft:grass_block` (the only floor the jar's template data declares) is written to the
interior floor layer under its spawn, while the other seven templates keep the shell block there.
The machine blocks carry the jar's block facts - hardness 8, blast resistance 20, the iron sound
set and `push_reaction: IGNORE_ENTITY` (a piston cannot push a machine) - while the note-block
instrument has no declaration field at this pin and stays a gap.

Inside the compact level's void filler the jar's out-of-bounds handler runs from the player's
post-tick: the damage half (down to half a heart, with the three effects, while
`compactmachines:damage_oob` is on) and then the escape half - a player is teleported to their
respawn point (or the Overworld spawn when they have none) unless their game mode's rule allows
them to stay: `allow_survival_oob` (survival/adventure, default false), `allow_creative_oob`
(default true), `allow_spectator_oob` (default true). It is a mod-initiated move, not the
teleport veto. The jar's join handler is the same rule from `player_logged_in`: a player who
joins in the compact level outside every room is escaped too, and one who joins inside a room
carries it as the jar's player attachment (its code and owner; `/compactmachines info` reads it).
A non-player entity that joins the compact level outside every room is kept out, and a mob whose
spawn is finalized there outside every room is cancelled before it exists (the jar's
`RoomEventHandler.checkSpawn`), while one spawning inside a room spawns.

A machine item's vanilla `minecraft:custom_name` text component (since 0.2.34) is saved on the
placed block entity as its `"CustomName"` NBT (the jar's implicit components), kept through a
room click, rebind or dye, and copied back onto the machine's drop as `minecraft:custom_name`;
a machine with no saved name drops no custom name.
