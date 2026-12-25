# Compact Machines — port notes

Ported from **Compact Machines 7.0.81** (`CompactMods/CompactMachines`, **MIT**,
rank 0), Minecraft Java 1.21.1 NeoForge. The jar is
`compactmachines-neoforge-7.0.81.jar` (684,420 B, 457 entries,
`META-INF/neoforge.mods.toml` says `license = "MIT"`), kept as evidence at
`ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar`. Upstream
behaviour was read from the public repository, branch `21.1/main`, commit
`83eaf43a641495b913b81f14616a64e91bae971f`; the inventory and the behaviour
extracted are in [FINDINGS.md](FINDINGS.md). This is a clean-room Rust rewrite,
not a translation.

**LOCAL-ONLY** until the maintainer approves publishing (ARCHITECTURE.md §8).
MIT permits redistribution with the copyright and licence notice; the block and
item art, models and blockstates are carried from the jar, so the notice travels
with them ([LICENSE](LICENSE)).

Status: **slice 1 implemented and verified in-game** — the machine block, its
room (with the jar's own sizes), the Personal Shrinking Device's enter/leave,
the world registry and the commands. **0.2.1 is the current flat SDK package**
(0.2.0 fixed by the PR #1234 review; see **"Review fixes (2026-11-18) — 0.2.1"**
at the end of this file, which includes the port's **first in-game run**:
`PASS` + `E2E EXIT:0`). The `.hnmod` container was retired on 2026-11-18; see
"Migration to the SDK format" for that file map.

## Class + tier and approach

**Class:** content · **tier:** deep (`ports/ledger.csv`, source-map row
`compactmachines`). Per `horizon/docs/modpacks.md` a `deep` port is about
entities, renderers, dimensions or new vanilla hooks; the machine's deep half is
the **room** — its identity, its geometry and moving a player in and out. The
brief's rule for this tier is "one room size, one entrance, and record what
needs a dimension API as a gap"; the slice does that and then proves the scaling
numbers with a second size.

**Approach chosen (updated by slice 8, 0.2.7):** every room is a **sealed
`solid_wall` shell in the port's own registered dimension
`compactmachines:compact_world`** (a void level with a mod chunk generator),
identified by a room code and persisted in `<world>/compactmachines/rooms.dat`.
A site is validated (chunk tickets, then a block read) before the player moves;
the shell write happens from the compact level's own tick (`level_tick_post`),
because the pin refuses a block write to a level that is not in place. The
player is moved by the typed `entity_teleport_to_level`. Rooms made by older
versions keep the vanilla level they were made in - the store records each
room's dimension.

## The jar's numbers this slice uses (all from the jar, cited in FINDINGS.md §2)

| Template | Interior | Colour | Shell |
|---|---|---|---|
| tiny | 3 × 3 × 3 | `#C95B13` | 5³ (98 blocks) |
| small | 5 × 5 × 5 | `#D4D2D2` | 7³ |
| normal | 7 × 7 × 7 | `#FBF236` | 9³ (386 blocks) |
| large | 9 × 9 × 9 | `#211B2E` | 11³ |
| giant | 11 × 11 × 11 | `#43D6CD` | 13³ |
| colossal | 13 × 13 × 13 | `#423F42` | 15³ |
| farming | 21 × 11 × 21 | `#00FF00` | 23 × 13 × 23 |
| soaryn | 45 × 45 × 45 | `#7B2FBE` | 47³ |

Also carried: the machine's hardness 8 and blast resistance 20 with the metal
sound set (`minecraft:iron_block`, the content schema's way of naming iron's
sounds) and `requiresCorrectToolForDrops`; the breakable wall's 3 / 128; the
solid wall's hardness −1, blast resistance 3,600,000.8 and light 15; the PSD's
one-item stack and its 25-tick cooldown after each shift (the game's own item
cooldown since 0.2.20: `ItemCooldowns`, drawn by the client and printed by
`/compactmachines info`) with its default
`max_allowed_depth = 5`; room codes of 12 characters from the 31-character
alphabet `0123456789ABDFGHJKLMNPQRSTVWXYZ` as `XXXX-XXXX-XXXX`; the 1024-block
room grid (a region is 64 chunks, the room centred on block 8 of it) and the
square-spiral allocation order. The machine's note-block instrument
(`COW_BELL`) is not expressible in the content schema (its
`PushReaction.IGNORE` is carried since 0.2.25 as `push_reaction: IGNORE_ENTITY`);
the instrument is recorded as a gap rather than claimed.

## Hooks

*(The 0.1.0 `.hnmod` layout; the SDK mapping — every injection's new home — is
the "Helper → hook table" under "Migration to the SDK format" below.)*

| Hook (API) | Helper | What it does |
|---|---|---|
| `content_root` (AE2 pattern) | `embedded_content.rs` | writes the bundled `.hmod` to `.horizon-cache/` and adds it to the dev list — one installable file |
| `component_types` (65) | `component_types.rs` | registers `compactmachines:room_template`, `:room_code`, `:machine_color` before content loads |
| `block_entity` (15) | `block_entity.rs` | both machine blocks are block entities |
| `block_entity_ticks` (15) | `ticks.rs` | they tick |
| `place_block` (14) | `place.rs` | a placed machine takes its item's template (unbound) or room code (bound) |
| `use_item_on` (13) | `use_on.rs` | PSD on a machine: create the room (unbound) or enter it; claims the click |
| `use_item` (13) | `use_item.rs` | PSD in the air inside a room: leave to the last entry point |
| `right_click_block` (21) | `right_click.rs` | a click without a PSD says the room and its size |
| `destroy_block` (14) | `destroy.rs` | forgets the binding, remembers it for the drop |
| `loot_drops` (75) | `loot.rs` | the machine drops its item with the room code (or the template) |
| `world_lifecycle` (3) | `world.rs` | loads the registry at open, flushes it at close |
| `server_tick` (4) | `server_tick.rs` | runs the queued `/tp`, places the shell, writes the registry at most once a second |
| `server_stopping` (44) | `stopping.rs` | flush |
| `register_commands` (8) | `register.rs` | `/compactmachines rooms\|info\|give new\|give existing\|teleport` |
| `perform_command` (8) | `perform.rs` | the command bodies |

All 15 injections resolve against the pin's stamped `native-hooks.json`
(432 hooks / 174 helpers); no pending fragment is named.

## Slice boundary

In: the four blocks (`machine`, `new_machine`, `wall`, `solid_wall`), the three
items (`personal_shrinking_device`, `shrinking_module`, `enlarging_module`),
their recipes (wall, both modules, the PSD, the `normal` machine), loot, tags,
lang, models and textures carried from the jar; the room registry, room codes,
the region spiral, the eight templates' sizes as data, the shell build, entering
and leaving with the PSD, the nesting depth limit (5), the machine item carrying
its room through break/place, and the five commands.

Not ported (see Gaps): the jar's dimension data (its 48-tall
`machine_void_air` flat layer, the `machine` biome and the dimension type's
fixed time 18000) - the registered compact dimension is a void level with the
Overworld's build shape; the room generator's structures/floors beyond the
shell; the preview screen; room upgrades; the PSD's keybinds; Jade/JEI/Curios
integrations; the villager; `damage_psd_on_exit` is applied since 0.2.19 (the rule gates the
PSD's after-use action); the teleport veto.

## Gaps (each one is an API or a slice the pin cannot carry yet)

| Gap | Why | What the slice does instead |
|---|---|---|
| **Compact dimension** | *closed 2026-12-17 (0.2.7):* `DimensionsRegistrar` registers `compactmachines:compact_world` (a void chunk generator + `DimensionSettings`) and every new room lives in it. Still missing from the jar's dimension: its own data (the 48-tall flat layer of `machine_void_air`, the `machine` biome, fixed time 18000, `min_y` 0 / height 48) - the port keeps the Overworld's build shape so the room grid at y=200 fits, and reconciling the grid's y with the jar's 48-tall level is the next slice's ruling | the room shell, its chunk tickets and the entry teleport all use the room's own level |
| **No player-position write** | the pin has no hook that moves a player; `native_run_command` is refused inside player hooks | the deferred `execute in <dim> run tp` from `server_tick` (the `waystones` pattern) |
| **No teleport veto** | `entity_teleport` is listen-only, so a non-command teleport out of a room cannot be cancelled | the shell is `solid_wall` (unbreakable), which keeps players in by geometry |
| **No pre-spawn veto outside a room** | upstream cancels entity spawns outside the room bounds | the room is lit (solid wall, light 15) and is a plain Overworld box; mobs can still walk in from outside if the shell is breached |
| **Block entity reads** | a hook cannot read another block entity's saved compound at an arbitrary position - **closed for the machine's binding, its click path and its drop (0.2.26/0.2.27)**: `block_entity(level, pos)`, `BlockEntityRef::data`, and `block_drops`'s held `block_entity_data` | the machine/room state lives in a world file keyed by dimension + position; the BE is a read source beside it (file first, block second) |
| **Per-template craftable machines** | upstream writes the template into the recipe result's item components. All eight recipes are carried since 0.2.3 and every one is now craft+place+enter proven in game: `tiny` (0.2.3), and `small`/`normal`/`large`/`giant`/`colossal`/`farming`/`soaryn` (2026-12-16 top-up, each asserting its room size 5x5x5 … 45x45x45) | `/compactmachines give new <template>` gives the same item with the same component for any template |
| Preview screen, upgrade screen, keybinds, Jade/JEI/Curios, villager | client half and integrations (the jar's fifth gamerule, `damage_psd_on_exit`, is applied since 0.2.19) | `/compactmachines info` replaces the preview; `compactmachines:damage_oob` is registered and applied since 0.2.10 and the escape teleport's `allow_*_oob` since 0.2.11; the rest is deferred |
| The coloured renderer | the client tint layers are a renderer feature | **ported:** the jar's dye interaction (0.2.30: any of the 16 dye items writes its firework colour into the block entity's `machine_color` and one dye is consumed outside creative) and the colour travels on the machine item, the block entity and both drops; the block's tint and overlay layers are drawn from the block entity with its colour since 0.2.31 (`block_entity_submit`, because the pin's block tint source cannot read a block entity), and since 0.2.32 the machine item model is tinted from its `machine_color` component by the port's registered item tint source (`register_item_tint_sources` + `item_tint_source`) |
| The machine's note-block instrument (`COW_BELL`) | *closed 2026-12-25 (0.2.33, ee172b7):* `BlockProperties.instrument: Option<NoteInstrument>` (`#[wire(since = 3)]`) carries `"COW_BELL"` in `data/compactmachines/horizon/block/{machine,new_machine}.json`, so a note block above a machine reads `instrument=cow_bell`; the retired pin had no such field | the instrument is now declared in the content JSON; the machine's `PushReaction.IGNORE` is carried since 0.2.25 (`push_reaction: IGNORE_ENTITY`) |
| PSD "set room spawn" (sneaking) | the slice has one spawn per room (`IRoomBoundaries.defaultSpawn`) | sneak-use is not special-cased; the room spawn is its centre |

## Deliberate deviations (kept, and why)

- **Spawn is on the floor.** Upstream's `defaultSpawn` is the interior centre
  with feet at `inner.minY + 1`, one block above the floor (a one-block drop on
  arrival); this port puts the feet at the interior floor so the player lands on
  it. Same column, one block lower.
- **The shell is `solid_wall`.** Upstream's room generator is part of its
  virtual chunk generator (not in the source branch read) and its walls are the
  breakable `wall`; without a teleport veto a breakable shell would leak into
  the Overworld, so the shell is the unbreakable variant. `wall` is carried and
  craftable with the jar's recipe.
- **25-tick cooldown, now the item's own.** The pin has no helper when this was
  written, so the port kept the cooldown server-side (it is also what stops one
  click from both entering and leaving: the click fires `use_item_on` *and* the
  item's own use). Since 0.2.20 it is the pin's real `ItemCooldowns` entry on
  the PSD's group (`PlayerRef::set_item_cooldown`), so the client draws it too.
- **Rooms are not rebuilt after a restart** unless they were never finished:
  `built` is persisted, and the shell cannot be broken by a player.

## Upstream defects fixed

None found that this slice implements. Two candidates were checked and are
**not** defects:

- **The one-block-high spawn** (`IRoomBoundaries.defaultSpawn` puts the feet at
  `innerBounds.minY + 1`, one block above the floor): a one-block drop that
  changes nothing a player can use, so it is recorded under deviations, not
  fixed as a defect.
- **Recipe ingredients under `c:` tags** recorded in the jar
  (`c:nuggets/iron`, `c:ingots/gold`, …): not a defect — the tags are NeoForge's
  ecosystem convention, so this port **declares them itself**
  (`content/data/c/tags/item/…`), which is the sanctioned way to keep the
  recipes matching (ruling 2026-11-11, step 3).

The jar's room sizes, colours, block facts and recipe shapes agree with its own
data and with the source read, so nothing else qualified.

## Verification (evidence paths)

| Step | Command | Result |
|---|---|---|
| Unit + embedded tests | `cargo test --locked --offline`; `tools/horizon.py test` | 32 tests, 32 embedded (`game::compactmachines::tests`), 0 failed |
| Lint | `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings` | clean |
| Ladder | `tools/horizon.py stage → check → test → build` | `cargo_exit` 0 at check and build (`../_shared/evidence/compactmachines/ladder/horizon-{check,test,build}.log`) |
| Content | `horizon-mod build` + `horizon-mod check` | `no code: content only`; 27,675 B, SHA-256 `3663ec3b…a78c08`, 53 entries |
| Native bundle | `tools/package.py` + `horizon-mod check … --kind native-mod` | 37,922 B, SHA-256 `74a00b8a…93b663`, 20 entries; byte-identical on a second run |
| e2e (default) | `tools/e2e.sh` (control leg + embedded leg) | `PASS: …` `EXIT:0` — `_shared/evidence/compactmachines/e2e-default.log` |
| e2e (selftest) | `SELFTEST=1 tools/e2e.sh` | `FAIL: no tiny wall …` `EXIT:1` — `e2e-selftest.log` |
| Content alone | `tools/hmod-load.sh` (shared game) | `PASS … EXIT:0`, with a negative control — `hmod-load.log` |

The default e2e logs: the control leg (the same binary with `.horizon-cache`
unusable → both ids unknown, the block stays air), the embedded leg (no
`--dev-mod`; the bundle writes its 27,675 B content file, `/compactmachines give
new` → a 9³ shell with 7³ of air, the PSD in and out, a `tiny` machine → a 5³
shell with 3³ of air, the registry surviving a relaunch with both rooms and the
binding re-entered by `/compactmachines teleport <code>`), and `EXIT:0`.

## Skills

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3–§10, the pin's
`docs/modpacks.md` / `docs/mods.md` / `docs/native-mods.md` /
`docs/horizon-ctl-commands.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md`,
`ports/_shared/build-slots-usage.md`, the source-map row, the jar, and the
reference ports (`dimstorage`, `enderstorage`, `waystones`, `charginggadgets`).

## Reviewer repairs (2026-11-11) — PR review items and what changed


Each item below is quoted from `ports/_shared/horizon-mods/reviews/pr-*-compactmachines.md` (the review is the specification), with what this repair did about it.

- **Reviewer:** [P1] rooms overwrite the existing world without checking that their site is empty
  **Repair:** Fixed in code: a room only takes a site whose whole volume (shell **and** interior) is air. An occupied site moves the room to the next free region (`Store::relocate`), so no player build is overwritten and no interior can suffocate the arriving player. Tests: `site_tests::a_site_is_free_only_when_its_whole_box_is_air` and `an_occupied_site_is_moved_aside_and_only_the_room_moves`; the build loop logs the move and gives up after 64 sites. The registry page now states the persistent Overworld modification, the reserved volume and the site rule.
- **Reviewer:** [P2] attribution
  **Repair:** Already absolute in the entry (`https://github.com/CompactMods/CompactMachines`, authors Davenonymous, RobotGryphon, AdLf0208); the description prose was rewritten.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Repair verification (2026-11-11/12)

- Staged `check`: check exit 0 (`ports/_shared/evidence/repair-2026-11-11/compactmachines-check.log`)
- Embedded tests: embedded **34 passed; 0 failed** (`ports/_shared/evidence/repair-2026-11-11/compactmachines-test.log`)
- In-game: e2e **PASS** + `EXIT:0` (`ports/_shared/evidence/repair-2026-11-11/compactmachines-e2e.log`): a 7x7x7 room in a 9x9x9 shell, PSD enter/leave, a 3x3x3 room, bindings surviving a relaunch. The e2e does **not** yet stage an occupied site; the site rule is proved by the two unit tests
- `cargo test` (standalone lib), `cargo clippy --all-targets -- -D warnings` and
  `cargo fmt --check` are clean in the port; the artifacts were built twice and
  hash identically (`registry.toml` carries the sha256 above).
- Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices,rust-port


## Migration to the SDK format (2026-11-18)

Migrated from the retired `.hnmod` container (Horizon's mod-API merge #16941,
launcher ≥ 0.2.70; PR #17992 cleans up the old files) to the flat SDK package at
nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (2026-11-18) / mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, package format 6, `api = "0.2"`,
version **0.2.0**. The registry closed this port's former submission **#836** on
2026-11-18 with the format purge, so 0.2.0 supersedes it. The reference recipes
were `ports/imfast/notes.md` → "Migration to the SDK format" (the 12-step form),
`ports/naturesaura/notes.md` (Parts, a block-entity tick, commands) and
`ports/enderstorage/notes.md` (a world file, a debounced save, a `BlockPart`
type and `ItemPart` placement).

**Class + tier, and the approach.** Unchanged: class **`content`**, tier
**`deep`** (`ports/ledger.csv`; source-map row `compactmachines`). Per
`horizon-1d63e0a/docs/modpacks.md` §"Tiers" a `deep` port is about entities,
renderers, dimensions or new vanilla hooks; the machine's deep half is the
**room** (its identity, its geometry, moving a player in and out), so the slice
still carries the machine's data (carry-over) and the room's behaviour (agent
port), and the compact **dimension** stays the recorded gap. The migration
changes no rule: it is the glue layer only.

### Done in this order (the order the traps require)

1. The retired paths were **moved** (never copied) into
   `ports/_shared/evidence/compactmachines/retired-hnmod-0.1.0/` **before** the
   first `cargo horizon-mod build`: `mixins/`, `compatibility.json`,
   `rust-toolchain.toml`, `content/` (after `assets/` and `data/` moved to the
   package root), `tools/audit/`, `tools/{horizon,package,test_stage,
   test_template,stamp_license,carry_content}.py` (the `.sh` ones too),
   `tools/{hmod-load,probe-launch,probe-place}.sh`, `.github/`,
   `compactmachines.hnmod`, `PLAN.md`, and the old port `AGENTS.md`;
   `Cargo.lock` was **deleted** (never packed).
2. `src/runtime.rs` was copied with `cp` and proved with `cmp` + `sha256sum`
   against the retired file (`e6394dbdf7cb203c83442d5db81dd17fa37498e7eb330e24cd522e0b164123a4`).
3. `cargo test` ran on the new crate with **no glue at all** (`src/lib.rs` was
   `pub mod runtime;`): **34 passed, 0 failed** — the runtime tests are green
   before any glue exists, as the campaign requires.
4. Only then were `src/support.rs` (the glue) and the one `impl Hooks` written,
   the manifest, and the package built.

### File map (old `.hnmod` → new SDK package)

| Old | New |
|---|---|
| `mixins/compactmachines/horizon-mixin.toml` (`[mod]`, `[compatibility]`, 2 `[[module]]`, 15 `[[injection]]`) | `horizon-mod.toml` (id/name/version/api/side/capabilities + `[native]` game/horizon/mixins) |
| `Cargo.toml` (`[lib] path = "mixins/compactmachines/runtime.rs"`, `[workspace] members = ["tools/audit"]`) | `Cargo.toml` (`[lib] path = "src/lib.rs"`, one dependency: `horizon-mod-api` from `.horizon/sdk/`) |
| `mixins/compactmachines/runtime.rs` (the crate lib) | `src/runtime.rs` — **byte-identical**, `pub mod runtime;` at the crate root |
| `mixins/compactmachines/support.rs` (1112 lines, injected as `compactmachines_state`) | `src/support.rs` — an ordinary module, the same glue rewritten against the SDK |
| 15 per-hook helper `.rs` files | methods of `impl Hooks`, of four Parts, or a `Registrar` declaration (table below) |
| `content/` (`assets/`, `data/`, its own `horizon-mod.toml`, `compactmachines.hmod`) | package root: `assets/`, `data/` — the content half of the same `.hmod` (52 carried files, unchanged) |
| `mixins/compactmachines/data/compactmachines-content.hmod` + `embedded_content.rs` (the AE2 write-out) | **gone**: code and content are one package, so there is nothing to embed |
| `compatibility.json`, `rust-toolchain.toml`, `horizon-native.json` | **gone**: `[native]` is the pin and the launcher's toolchain builds |
| `tools/horizon.py`, `tools/package.py`/`package.sh`, `tools/audit/`, `tools/test_*.py`, `tools/stamp_license.py`, `tools/carry_content.py`, `tools/hmod-load.sh`, `tools/probe-*.sh` | **gone** (into the evidence folder); the ladder is `cargo test` + `cargo horizon-mod build/check/fits` |
| `compactmachines.hnmod` (37,922 B, 20 entries) | `compactmachines.hmod` (69,948 B, 63 entries) |

**Kept and updated:** `tools/e2e.sh` (now for a launcher-built game: `GAME=`,
optional `CONTROL_GAME=`, the same scenario and assertions, `SELFTEST=1`
still fail-capable), `FINDINGS.md`, this file, `VALIDATION.md`, `README.md`
(rewritten), `LICENSE`, `LICENSE-NOTICE.md` (rewritten for the SDK layout), and
`data/compactmachines/license/{license,notice}.txt` (regenerated from the two
root files, as the 0.1.0 content half carried them).

### Manifest mapping

- **licence, re-read for 0.2.0:** `META-INF/neoforge.mods.toml` in
  `compactmachines-neoforge-7.0.81.jar` (684,420 B, sha256 `3518f732…eade5`)
  says `license = "MIT"` — rank 0, unchanged. `precheck-mod.py` prints
  `licence=MIT rank=0`, `class=content tier=deep`, `status=ported-partial`, and
  exits 3 because the port is *already* ported-partial: this job continues it,
  it is not a new dispatch (`../_shared/evidence/compactmachines/sdk-licence-read.txt`).
  Local-only until the maintainer approves publishing (ARCHITECTURE.md §8).
- identity: `id = "compactmachines"` (also the resource namespace), `name`,
  `version = "0.2.0"` (the port's version, not upstream's 7.0.81),
  `authors = ["Davenonymous", "RobotGryphon", "AdLf0208"]`, `license`/`homepage`/
  `issues` are **not** manifest fields (the builder strips them).
- `api = "0.2"` (exact), `side = "both"` (an integrated server belongs to the
  client installation, so single player and a LAN host need it),
  `capabilities = ["registries"]` (the schema's one value; this package really
  does declare blocks and a block entity type).
- `[native] game = "26.3"`, `horizon = "0b14f8a…"`, `mixins = "e59da90…"`
  replace `[compatibility] horizon_revision` and the bundle's mixins revision
  (`5a64af93` → `e59da909`).
- `[mod] priority = 100` is gone; nothing in this slice needs ordering.

### Helper → hook table (every old injection has a home)

| Old `[[injection]]` / helper | New place | Mapping notes |
|---|---|---|
| `[[module]] runtime` | `src/runtime.rs` + `pub mod runtime;` | byte-identical; `pub` items stay reachable so nothing warns `dead_code` |
| `[[module]] state` (support.rs) | `src/support.rs` | no plan section: an ordinary module |
| `embedded-content` (`content_root`, HEAD, cancellable) | **no hook** | the package carries `assets/` and `data/` itself |
| `component-types` (`component_types`, API 65) | `Hooks::component_types` → `support::declare_components` | same three ids, before content loads |
| `block-entity` (`block_entity`, API 15) | `Registrar::block_entity_type("machine").blocks(&[machine, new_machine]).build()` | a **declaration**; a declared type starts with an empty compound, which is exactly what the old hook returned (`Compound::new()`) |
| `block-entity-ticks` (`block_entity_ticks`, API 15) | `MachinePart::block_entity_ticks` (`event.ticks = true`) | the machine ticks, as the jar's `EntityBlock` does |
| — (no 0.1.0 tick body) | `MachinePart::block_entity_tick` → `Unchanged` | the slice has no per-tick work; `Changed` would dirty the chunk every tick |
| `place-block` (`place_block`, API 14) | `ItemPart::on_block_placed_by` on `Placed` | the **item** side; attached to both machine items; `placer` replaces `native_acting_player` for the owner |
| `use-item-on` (`use_item_on`, API 13) | `BlockPart::use_item_on` on `MachineClick` (attached to both machine blocks) | `*claimed = true` → `Some(InteractionResult::Success)`; the held stack is `event.click.stack` |
| `use-item` (`use_item`, API 13) | `ItemPart::use_item` on `ShrinkingDevice` | both sides: the client half returns `None`, the server half moves the player |
| `right-click-block` (`right_click_block`, API 21) | `Hooks::right_click_block` (`HostSide`) | server arm only; `Flow::Continue` keeps the click going, as the old hook never cancelled |
| `destroy-block` (`destroy_block`, API 14) | `Hooks::break_block` | cancellable; the handler runs only when `!cancelled`, then lets the break proceed |
| `loot-drops` (`loot_drops`, API 75) | `Hooks::loot_drops` | `context.block` gives the `(pos, state)` the old `NativeLootDrops` did |
| `world-lifecycle` (`world_lifecycle`, API 3) | `Hooks::world_lifecycle` | **close phases only**: the SDK's `WorldPhase` has no open-ready arm, so the load is lazy |
| `server-tick` (`server_tick`, API 4) | `Hooks::server_tick` | `ServerTickEnd { world_running }`; the queued `/tp` is now `EntityRef::teleport_to_level` |
| `stopping` (`server_stopping`, API 44) | `Hooks::server_stopping` | flush |
| `register-commands` (`register_commands`, API 8) | `Hooks::register_commands` | the same five usages, byte for byte |
| `perform-command` (`perform_command`, API 8) | `Hooks::run_mod_command` (`CommandInvocation`) | typed literals + arguments are rebuilt into the runtime's word list, so `runtime::parse` stays the one grammar |

No hook is left without a home and no helper was silently deleted.

### Gaps — what the migration changed

| Gap | 0.1.0 | 0.2.0 |
|---|---|---|
| No player-position write | a deferred console `execute in … run tp` from `server_tick` | **closed at the API level**: `EntityRef::teleport_to_level` (typed, no operator, no command parse). Still deferred to `server_tick` so the same tick's shell build follows the arrival |
| No dimension API | rooms are `solid_wall` shells in the machine's own level at `x,z = 30000 + region·1024`, `y = 200` | unchanged |
| No logger in a package | `log::info!`/`warn!` for placement, room codes, teleports, a taken site and an unsealed room | **dropped** (recorded): the SDK builds no `log` into a mod crate; the consequences are the same (a taken site moves the room, a shell retries for 600 ticks and then gives up) |
| No `WorldOpenReady` phase | the registry loaded in the open arm | loads lazily on the first running server tick, and every store entry point calls `ensure_world` first |
| No 0.2.0 in-game run | the 0.1.0 runs stand | **the port's open gap**: `horizon-launcher` is not installed here (only `cargo-horizon-mod`, the packer), so no game carrying this package exists. `tools/e2e.sh` is ready for it (`GAME=`, `CONTROL_GAME=`, `SELFTEST=1`) and the 0.1.0 logs are marked historical (`../_shared/evidence/compactmachines/HISTORICAL-0.1.0.md`) |

Everything else in the 0.1.0 gap list (preview/upgrade screens, keybinds, the
PSD's cooldown UI, Jade/JEI/Curios, the villager, the gamerules, out-of-bounds
damage and the teleport veto, machine dyeing's tint) is unchanged by the
migration.

### Traps this migration hit (the next port must know)

1. **`WorldPhase` has only the failure and close arms.** `WorldOpenReady` does
   not exist in the SDK, so a port that loaded its world file at open must load
   lazily; and because a click can arrive before the first tick, *every* store
   entry point calls `ensure_world`, not only `server_tick`.
2. **A teleport is a handle method, not a host one.** `entity_teleport_to_level`
   appears in `host/entities.rs` but that declaration is the `#[doc(hidden)]`
   backend trait; the mod-facing call is
   `player.entity().teleport_to_level(host, dimension, pos, None)`.
3. **The typed teleport keeps the entity's motion and takes feet coordinates.**
   To keep the 0.1.0 `/tp` arrival exactly, pass `[x + 0.5, y, z + 0.5]` (block
   centre, feet on the floor) and `None` rotation.
4. **No logger.** `log` is not a dependency of a package and adding a registry
   crate is refused by the pin, so the 0.1.0 diagnostics are gone; say so
   instead of inventing a channel.
5. **Item components need a `Component` descriptor.** Read with
   `stack.get(&ValueTag(id))` and write with `stack.set(&ValueTag(id), Tag::String(…))`;
   a descriptor whose `decode` accepts every tag would read an int as a room
   code. All three of the jar's components are strings, and `decode` refuses the
   rest.
6. **One Part attached to two blocks must be attached twice.** `block_part`
   takes a key by value, so bind `let machine = r.block_key(…)` first and attach
   the click Part to *both* machine blocks; attaching to one leaves the other
   silent. Same for the two machine items' `on_block_placed_by`.
7. **`BlockUpdateFlags` cannot be combined in a `const`.** `BitOr` is not a
   `const fn`, so `const SHELL_FLAGS = A | B` does not compile; use a function
   (or the inline expression). The old numeric `3` is gone.
8. **`BlockKey` has no `Default`.** `…unwrap_or_default()` on a key does not
   compile; guard the optional registration key with `let Some(key) = … else`.
9. **An empty Part method is still a subscription.** A `use_without_item` that
   only returns `None` showed up in `uses.json` and would be called on every
   empty-hand machine click; leaving it out is not the same as implementing it.
10. **The player's verbs are on `PlayerRef`,** not on `ServerHost`:
    `player.tell`, `player.action_bar`, `player.give_stack` (`/give`'s path:
    matching stacks, then empty slots, overflow thrown), `player.position` via
    `player.entity().position(host)`.
11. **`run_mod_command` never sees the raw line.** Rebuild the word list from
    `invocation.literals` plus the typed arguments so the runtime's tested
    grammar stays the one parser; a command that parses to `Unknown` returns
    `Flow::Continue` (not `Cancel`), as the old glue did.
12. **`LootDrops.context.block` is a state, not a name.** Match
    `Some((pos, state))`, test the state's block key, and take the dimension
    from `context.dimension` (a `&str`), not from the host.
13. **A `let` and its immediate return trip clippy's `let_and_return`** inside a
    match arm (`-D warnings` is the gate).
14. **Run `cargo fmt` before the `cmp` of `runtime.rs`, and re-check every
    time.** It was already formatted at 0.1.0 and `cargo fmt` left it alone
    (`cmp` and the packaged sha256 both still `e6394dbd…23a4`), but the byte
    identity is a claim that must be re-proved after every gate.

### Upstream defects fixed

None found in this migration, and none of the 0.1.0 findings changed (the
one-block spawn is a deviation, the `c:` tags are declared by the port). One
**port** defect was fixed while rewriting the loot path: 0.1.0 removed the
content's own machine drop *before* checking that the component write succeeded,
so a stack the game refused the component on would drop nothing. 0.2.0 builds
the stack, writes the component, and only then replaces the drop — a refused
write leaves the content's own drop in place.

### Build and verify (measured 2026-11-18)

Every command ran in a `ports/tools/build-slot.sh` lease with `BUILD_LOCAL=1`
(job `compactmachines-sdk`, steps `test`, `lint`, `fmt`, `build`, `check`),
**directly in the port**: the runner's step names speak the retired
`tools/horizon.py` and only set the thread count for this package.
`CARGO_INCREMENTAL=0`, no `--target-dir`, `Cargo.lock` removed before every
build.

```
cargo test --offline                              # 38 passed; 0 failed (34 runtime + 4 glue)
cargo clippy --all-targets --offline -- -D warnings   # exit 0, 0 warnings
cargo fmt --check                                 # clean
rm -f Cargo.lock && cargo horizon-mod build       # -> target/horizon-mod/compactmachines.hmod
cargo horizon-mod build                           # again: same bytes
cargo horizon-mod check compactmachines.hmod      # exit 0
cargo horizon-mod fits compactmachines.hmod --build nightly   # exit 0
```

`check` output (verbatim):

```
compactmachines 0.2.0 (native-mod, format native-1/0b14f8acfd97fa2c750e42795249dcc981178ca4/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  69948 bytes, SHA-256 a6530b255f12c58a28a0973425b6ffc6298d6b37c45d136bde2b76d0bf73f4bf, unsigned
  native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
```

`fits` output (verbatim):

```
Compact Machines:
0b14f8a  made for
```

The archive is **63 entries**: `horizon-mod.toml`, `Cargo.toml`, `LICENSE`,
`LICENSE-NOTICE.md`, `README.md`, `assets/…` (21), `data/…` (33, the two licence
copies included), `src/lib.rs`, `src/runtime.rs`, `src/support.rs`, `uses.json`.
**No `Cargo.lock`.** `unzip -p compactmachines.hmod src/runtime.rs | sha256sum`
is `e6394dbd…23a4` — the retired file byte for byte.

The carried content is unchanged: the 52 files under `assets/` and `data/` hash
identically to the 0.1.0 content `.hmod`'s entries, except
`data/compactmachines/license/notice.txt`, which is regenerated from the
rewritten `LICENSE-NOTICE.md` (the licence text itself, `865b63ad…`, is
unchanged).

`uses.json` (`../_shared/evidence/compactmachines/sdk-uses.json`, summary in
`sdk-uses-summary.md`) is **363 surface entries**: 14 hooks, 11 `Hooks` methods,
3 Part kinds, the `registries` capability, 69 handle methods, 182 types, 21
traits, 2 macros.

| Check | Command | Result | Evidence |
|---|---|---|---|
| Runtime tests before any glue | `cargo test --offline` on `pub mod runtime;` | **34 passed** | `../_shared/evidence/compactmachines/sdk-test-runtime-before-glue.log` |
| Tests in the finished crate | `cargo test --offline` | **38 passed**, 0 failed | `sdk-test.log` |
| Lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| Formatting | `cargo fmt --check` | clean | `sdk-fmt.log` |
| Package | `cargo horizon-mod build` | 69,948 B, exit 0 | `sdk-build.log` |
| Same package twice | `cargo horizon-mod build` again | identical bytes, sha256 `a6530b25…f4bf` both times | `sdk-build-second.log`, `sdk-sha256.txt` |
| Registry check | `cargo horizon-mod check compactmachines.hmod` | exit 0 | `sdk-check.log` |
| Fits the pinned build | `cargo horizon-mod fits … --build nightly` | exit 0 | `sdk-fits.log` |
| Entry list | `unzip -Z1` | 63 entries | `sdk-entries.txt` |
| `runtime.rs` untouched | `unzip -p … src/runtime.rs \| sha256sum` | `e6394dbd…23a4` = the retired file | `sdk-runtime-sha256.txt` |
| No launcher, so no in-game run | `which horizon-launcher` | absent; `tools/e2e.sh` guards `GAME=` | `sdk-e2e-guard.txt` |

### Changelog for the resubmission (supersedes #836)

> Supersedes #836, closed on 2026-11-18 because Horizon retired the `.hnmod`
> container (#17941; PR #17992 cleans up the old files). 0.2.0 is the flat SDK
> package: `api = "0.2"`, `[native]` pinned to nightly
> `0b14f8acfd97fa2c750e42795249dcc981178ca4` and mixins
> `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package format 6, for 26.3. The
> fifteen old injections became fourteen typed hooks (`component_types`,
> `block_entity_ticks`, `block_entity_tick`, `on_block_placed_by`, `use_item_on`,
> `use_item`, `right_click_block`, `break_block`, `loot_drops`,
> `world_lifecycle`, `server_tick`, `server_stopping`, `register_commands`,
> `run_mod_command`) plus one `Registrar` block-entity declaration (the old
> `block_entity` hook) and three Parts; the `content_root` embedded-content
> injection is gone because the content half now travels in the same package.
> The deferred console `/tp` became the typed `EntityRef::teleport_to_level`, and
> the room registry loads lazily because the SDK's `WorldPhase` has no
> open-ready arm. `src/runtime.rs` and its 34 tests are unchanged, byte for byte;
> the five command usages and every readout line are unchanged. Package: 63
> entries, **69,948 B**, sha256
> `a6530b255f12c58a28a0973425b6ffc6298d6b37c45d136bde2b76d0bf73f4bf`; `check`
> and `fits` exit 0. No 0.2.0 in-game run: `horizon-launcher` is not installed
> here, so the 0.1.0 in-game evidence stands for the unchanged rules.

### Skills

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion,rust-port; BeautifulRust/rust-best-practices,rust-port

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3–§10,
`ports/_shared/pins/horizon-1d63e0a/docs/{modpacks,mods,native-mods}.md`,
`ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, this port's `notes.md`/`PLAN.md`/`FINDINGS.md`,
the reference migrations (`imfast`, `naturesaura`, `enderstorage`,
`repeatable_trial_vaults`, `framedblocks`, `laserio`, `charginggadgets`), and the
SDK's own `api-source/` (the generated `Hooks`/`Part` traits and the host area
traits) rather than guessing a signature.

## Review fixes (2026-11-18) — 0.2.1

The registry source review of PR **#1234** (`var/review/1234-compactmachines.md`) left two findings
on `src/support.rs`; both are fixed. The port's **first in-game run** — 0.2.0 never had one, so the
ladder below is new — also found and fixed three defects that reading could not see. A fixed package
is a new release: **0.2.1**, **74,888 B**, sha256
`3088104a0e02b3a8887cf09b8b7743d8b522fdbf12c554794097c4fa9cb7cc09` (the entry's `file`/`sha256`
change with it; the reviewer's missing `icons/<id>.png` item belongs to the registry entry, not the
package, and is the orchestrator's).

### The reviewer's findings

1. **"`src/support.rs:859`: First entry teleports the player before validating or building the room.
   The next build pass can discover an occupied site and relocate the room (line 894), leaving the
   player at the original destination, potentially inside terrain. The PSD exit at line 516 requires
   the player's current coordinates to still belong to a room, so it can refuse the return trip
   after relocation."**
   **Fix — the room is readied before the player moves.** `begin_entry` calls `prepare_room`, which:
   holds the room's shell chunks with this package's own ticket (`Registrar::register_ticket_controller`,
   so the site is judged on *generated* blocks instead of "no block" for a chunk nobody visited);
   waits until they report loaded; validates the whole box and **relocates while the site is taken**;
   writes the one-block shell; and only then answers `Ready`, which is the only path that records the
   entry and queues the teleport. A room that is not ready after `ENTRY_WAIT_TICKS` (200) releases its
   chunks and tells the player — the player is never moved into an unvalidated room. The 0.2.0
   build-after-arrival list (`PendingBuild`, `Teleport.build`, `SITE_TRIES`, `BUILD_RETRY_TICKS`) is
   gone, so nothing can relocate a room under a player any more, and the exit's "inside a room" check
   (unchanged) can no longer be reached from a moved room. Tickets an interrupted entry left in the
   save are dropped at the next world load by `validate_tickets`.
   **Tests (red first, then green; each proved load-bearing by a mutation):**
   `an_unbuilt_room_is_never_ready_and_a_taken_site_moves` (making an unbuilt room `Ready` fails it),
   `the_shell_is_not_written_before_its_chunks_are_loaded`,
   `pending_entries_are_one_per_player_and_bounded` (removing the cap fails it).
   **In game (fail-capable):** the e2e puts a stone in the first room's site (`30005,200,30005`) before
   the first machine is ever used. The room relocates *before* the move, the player arrives in a
   built 9×9×9 shell elsewhere (`31032`…), the stone is still there, and the PSD takes them back. On
   0.2.0's order the arrival is on the occupied site and the next assertion ("no wall 4 blocks east
   of the spawn", then the exit) fails.

2. **"`src/support.rs:646`: Entry through a bound machine records the destination room's dimension
   with the player's origin coordinates. If the bound block was moved across dimensions, the exit at
   line 529 sends the player to those coordinates in the wrong dimension."**
   **Fix:** `record_entry` writes the player's **own** dimension (`PlayerRef::dimension`, falling back
   to the clicked block's level) with their origin block. The room's level is where they arrive; it is
   never the return point. Its signature has no room dimension to pass by mistake, and the call site no
   longer has one in scope.
   **Test:** `an_entry_returns_to_the_players_own_dimension_not_the_rooms` (the room is in the
   Overworld, the click in the Nether → the history is the Nether; the 0.2.0 argument records the
   Overworld and the test fails).
   **In game:** the e2e gives a *bound* machine in the Nether (`/compactmachines give existing`), enters
   the same Overworld room from there, and the exit returns the player to the Nether machine — on 0.2.0
   the exit sends them to Overworld coordinates.

### Port defects the in-game leg found (fixed in 0.2.1)

None of these is upstream's; all three came from the 0.2.0 migration and none could be seen without a
game, which is why the brief's in-game leg exists.

1. **The carried recipes could never load.** Every ingredient was 1.21.1's `{"item": …}` / `{"tag": …}`
   object; 26.3's recipe codec rejects it (`recipes: invalid ingredient (unresolved tag or malformed
   input)`) and needs the plain string form (`"minecraft:ender_eye"`, `"#c:ingots/gold"`). All five
   recipes were converted. **In game:** the e2e's `recipe give @s compactmachines:new_machine_normal`
   answers `Unknown recipe` on 0.2.0 and `Unlocked 1 recipe(s)` on 0.2.1.
2. **Three command usages could never parse their documented argument.** `word` is
   `[0-9A-Za-z_]`, so `<template:word>` cannot carry `compactmachines:normal` and `<code:word>`
   cannot carry a room code's `-`; the dispatcher refused every line with "Expected whitespace to end
   one argument". The last argument of the three op commands is now a greedy `text`; the wordings are
   unchanged (`compactmachines give new <template>`), and the usages test pins the new kinds.
3. **The machine drop's component write path** is unchanged, but the in-game run confirmed the loot
   path (the machine item with its room code) on a break — no defect found there.

### Verification of 0.2.1 (all commands in a build-slot lease, `BUILD_LOCAL=1`, `CARGO_INCREMENTAL=0`)

| Step | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **42 passed**, 0 failed (34 runtime + 8 glue) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | **74,888 B**, sha256 `3088104a…7cc09`, byte-identical twice; 63 entries |
| registry check | `cargo horizon-mod check compactmachines.hmod` | exit 0 |
| fits | `cargo horizon-mod fits … --build nightly` | exit 0 |
| `runtime.rs` untouched | `sha256sum src/runtime.rs` | `e6394dbd…23a4` — the 0.2.0 file, byte for byte |
| in-game | `ports/tools/launcher-game.sh run compactmachines` | **PASS** + `E2E EXIT:0` (`_shared/evidence/compactmachines-e2e/e2e-launcher.log`) |
| control | same e2e with `GAME=$CONTROL_GAME` | `FAIL: the carried machine recipe did not load` + `EXIT:1` (`e2e-control.log`) |
| selftest | `SELFTEST=1` | `FAIL: no tiny wall …` + `EXIT:1` (`e2e-selftest.log`) |
| log checker | `check-e2e-logs.py compactmachines-e2e --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0` |

The e2e's own control leg (a game built without the package) still runs first and proves the ids and the
recipe are the package's. `notes.md`'s earlier "no 0.2.0 in-game run exists" statement is superseded by
these three logs.

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §0/§5/§8, `var/review/1234-compactmachines.md`,
this file, `ports/_shared/launcher-e2e.md`, `ports/_shared/build-slots-usage.md`, and the SDK's
generated `Hooks`/host area sources for `register_ticket_controller`, `chunk_ref`/`set_mod_forced`,
`validate_tickets` and the command-argument kinds.

## 26.3 dialect sweep (2026-11-21) — carried recipes and loot tables, proven in game (0.2.2)

The shared checker `ports/tools/check_261_dialect.py` (generalised from `ports/modularrouters/tools/data_shape.py`
and `ports/createaddition/tools/data_shape.py`) found the 1.21.1 forms still in the package that had shipped
at **0.2.1**; `cargo horizon-mod check`, `fits` and every unit test had passed on them, and the content
was dead in game (a recipe returns nothing; a block drops empty).

| Family | Files | 1.21.1 form that shipped | 26.3 form |
|---|---|---|---|
| recipe ingredients | none changed (the port carried no 1.21.1 ingredient); `wall` — an already-correct recipe — is the craft proof | `{"item": "…"}` / `{"tag": "…"}` | `"minecraft:…"` / `"#c:…"` |
| loot pools | 4 (`machine`, `new_machine`, `wall`, `solid_wall`): `"conditions"` array, `bonus_rolls`, `"rolls": 1.0` | `"conditions": [ … ]`, `bonus_rolls`, `"rolls": 1.0` | one `"condition": {"type": "minecraft:…"}`, no `bonus_rolls`, `"rolls": 1` |

All four blocks are `requires_tool: true` and all four are already in `minecraft:mineable/pickaxe`, so the harvest-tag leg the sweep's checker also enforces is green.

**Red, kept:** `ports/_shared/evidence/compactmachines/dialect-check-red.log` — the checker exits 1 on the pre-fix
package itself (`dialect-prefix-0.2.1.hmod`, 0.2.1, kept in the same folder), naming every file.
A reconstructed fixture carrying all three loot shapes plus a `requires_tool` block with no mineable tag is
red too (`../../morered/dialect-check-fixture-red.log`). The checker's `--selftest` fails when any shape is
accepted.

  `recipe wall.json: crafting_shaped -> {"count": 8, "item": "compactmachines:wall", "slot": 200}`; `the result reached the inventory (8 compactmachines:wall), the grid emptied, and minecraft:polished_deepslate was consumed`

  `the vanilla control dropped one, compactmachines:wall dropped 1 compactmachines:wall, and the cell is air`

The in-game leg is `tools/e2e-dialect.sh` (`ports/_shared/evidence/compactmachines/e2e-dialect.log`): `PASS` + `EXIT:0`,
and `SELFTEST=1` inverts the expectation and ends `FAIL` + `EXIT:1` (`e2e-dialect-selftest.log`).
`check-e2e-logs.py compactmachines --strict` exits 0.

**Ladder** (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`, `BUILD_LOCAL=1`):

| Step | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **42 passed**, 0 failed (`dialect-test.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` (twice) | built against **0a875da** (re-pinned from 0b14f8a), second build `cmp`-identical (`dialect-build-1.log`, `dialect-build-2.log`) |
| registry check | `cargo horizon-mod check compactmachines.hmod` | `compactmachines 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **74,833 B**, sha256 `0ce22800355b…` (`dialect-check.log`) |
| fits the pin | `cargo horizon-mod fits compactmachines.hmod --build 0a875da` | `0a875da  made for`, exit 0 (`dialect-fits-0a875da.log`) |
| fits the previous build | `… --build 0b14f8a` | `does not fit`, exit 1 (`dialect-fits-0b14f8a.log`) |
| the gate | `python3 ports/tools/verify-sdk-package.py compactmachines` | **1/1** (`dialect-gate.log`) |

Package 0.2.2: **74,833 B**, SHA-256 `0ce22800355b08221d3f8203e737d4c09db0ce2e547fdad59d95f81b7a80c161`.

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/none (no Rust change)

## Re-pin to 7ec3f5b + per-template machine recipes (2026-12-16) — 0.2.3

**Gate (first, `ports/_shared/evidence/compactmachines-repin-7ec3f5b/gate.log`).**
The notes tail carried no `## Next slice` section (`grep -n "Next slice" notes.md` → none), so the
scoped goal is the next workable Gaps/coverage row, quoted from this file: *"Per-template craftable
machines — upstream writes the template into the recipe result's item components; the normal recipe
is carried with that component … but the other seven recipes differ only in the component and were
not carried"* (FINDINGS.md:33: 12 recipes incl. `new_machine_<template>` × 8).
Licence gate: `MIT status=ported -> dispatchable` (exit 0). Dispatch gate: `OURS on main: publish
an Update, never an Add` (exit 0). Manifest before: `0.2.2` at retired pin `0a875da…` → **recut
needed**; `ports/tools/repin-port.sh compactmachines --bump patch --apply` flipped it to
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / `0.2.3` (0.2.3 verified unused: registry main head is
0.2.2 via `gh api …/mods/compactmachines.toml`, owners `["AdLf0208"]`; no open compactmachines PR).
Author repo exists (`AdLf0208/compact_machines`, registry `source`); resume-check found no prior
hosted run on `test/github-actions-compactmachines` and no in-flight local work.
Gaps re-gated at 7ec3f5b and still `blocked(<symbol>)`: dimension (no `register_dimension`/
`DimensionRegistrar` in the SDK API — only `add_level_generator`), teleport veto
(`entity_teleport` is `contract = "listen"`), PSD cooldown UI (no cooldown helper), note-block
instrument / `PushReaction` content fields (absent from the content schema).

**Landed subset.** The seven missing `new_machine_<template>` recipes, carried from the jar
(`data/compactmachines/datapacks/basic_templates/…/recipe/new_machine_*.json`), converted to the
26.3 ingredient shape (`"#c:ingots/copper"`, `"minecraft:diamond_hoe"`, …) like `normal`. Centre
ingredients per template: tiny copper, small iron, large diamond (`c:gems/diamond`, declared by
this port), giant obsidian (`c:obsidians`, declared), colossal netherite
(`c:ingots/netherite`, declared), farming diamond hoe, soaryn nether star (`c:nether_stars`,
declared). Result components are each template's `room_template` + `machine_color` (the runtime
table's hexes). TDD red first, hosted: the e2e's new all-eight recipe-load loop failed on the
pre-recipe bytes with `FAIL: the carried machine recipe new_machine_tiny did not load: {"chat":
["Unknown recipe: compactmachines:new_machine_tiny"]}` + `EXIT:1` (run 49664208942; baseline
42 tests already green at the new pin). tools/e2e.sh also now honours `REGFILTER_SELFTEST` —
gh-slice's adaptation renames the inverted-leg env (run 49666048621's SELFTEST leg passed
vacuously with `SELFTEST` unset; fixed in the harness, same pattern as pocketstorage).

**Coverage row update:** per-template craftable machines — `tested` (hosted e2e loop below:
`recipe give` unlocks all 8, each `Unlocked 1 recipe(s)`); dimension / teleport veto / cooldown UI /
note-block+Piston / preview+upgrade screens / keybinds / integrations — still `blocked(<symbol>)`
per the re-gate above.

**Verification (hosted Tier G, run 49668453092, `ROUTE_DECISION backend=github kind=full`,
branch `test/github-actions-compactmachines` @ `d819ef5dc5b755afe2515e237f93ca6490e9d207`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `42 passed; 0 failed` (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0`, 0 warnings |
| package ×2 (local bare `cargo horizon-mod build`) | byte-identical, **78,639 B**, sha256 `bc31fa3e944c902982cd2fa9400687b316e9a8fc9b1e8db8f9868a5d945c7254`, 74 entries; `check` exit 0 (`compactmachines 0.2.3 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`), `fits` exit 0 (`7ec3f5b  made for`) |
| e2e default (same hosted run) | `all 8 per-template machine recipes load: ok`; `PASS: a taken first site was relocated…` + `EXIT:0` (`../_shared/evidence/compactmachines-e2e/e2e-hosted-0.2.3.log`) |
| e2e SELFTEST (same hosted run) | `(selftest: asserting the tiny room reaches 31035, which it does not)` → `FAIL: no tiny wall at 31035,200,28984` + `EXIT:1` (`e2e-hosted-0.2.3-selftest.log`) |
| dialect | `check_261_dialect.py` exit 0 (16 recipe/loot files) |
| screenshots | none exported (`no e2e-shots artifact … harness captured no frames`); pixel/text assertions only, no visual claim |

Package 0.2.3: **78,639 B**, SHA-256 `bc31fa3e944c902982cd2fa9400687b316e9a8fc9b1e8db8f9868a5d945c7254`
(deployed at the port root; version-inside `0.2.3`). Changelog for 0.2.3: re-pin to Horizon
`7ec3f5b` (was retired `0a875da`) and carry the seven per-template `new_machine` recipes the jar
ships beside `normal`, each proven to load in game.

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Top-up slice (2026-12-16) — a crafted machine places its template's room (0.2.3, evidence-only)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before it was replaced):

> Family: **craft (don't just unlock) one per-template machine per centre tier and place it** — the
> exact gap line is this file's Gaps row now reading *"the other seven recipes … were not carried
> (and no recipe was exercised in game)"* (0.2.3 carried them and proved load; the craft+place leg is
> the remaining half). Tier fit: `deep` port's carried-content half (carry-over tier `data` inside a
> `deep` port — no new hook needed). Concrete in-game assertion: in the hosted e2e, fill a crafting
> grid with `WWW / EPS / WWW` for `tiny` (copper centre), assert inventory gains
> `compactmachines:new_machine` ×1 and the grid empties, place it, enter with the PSD, and assert
> `/compactmachines info` reads `3x3x3` — with the copper consumed (count before/after). SELFTEST
> inverts the expected template (`7x7x7`) and must end `EXIT:1`.

That is the scoped goal. Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`compactmachines: registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0).
Manifest re-measured: `0.2.3` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` → already at the campaign
pin, **no recut**. Merge state: registry `main` head is 0.2.3 (`gh api …/contents/mods/compactmachines.toml`,
owners `["AdLf0208"]`), PR #2426 (`Update compactmachines 0.2.3`) MERGED 2026-12-15T23:50:18Z; author repo
`AdLf0208/compact_machines` (default branch `main`). Resume-check: latest hosted run on
`test/github-actions-compactmachines` was 49668453092 (success, the 0.2.3 evidence); no in-flight work.

**Landed subset.** `tools/e2e.sh` now crafts the tiny machine and places it (the previous e2e only
unlocked the recipes):

- a **crafter** at `12,100,6` gets the tiny recipe's exact grid `WWW / EPS / WWW` by command
  (`item replace block … container.0-8`, copper centre at `container.4`), a redstone block above
  triggers it, and the ejected machine is collected;
- asserted: the grid holds **9 items before** and **0 after** the craft; the collected stack is the
  **only** `compactmachines:new_machine` in the inventory and its components contain
  `compactmachines:tiny`;
- the machine is placed at `12,100,0`, entered with the PSD, and `/compactmachines info` reads
  `3x3x3`; the room's code joins the relaunch store check (now **3 rooms**);
- `SELFTEST=1` inverts the expected template to `7x7x7` and must end `EXIT:1`.

**Measured harness finding (recorded, not fixed).** At this pin the crafting table's menu takes a
shift-click quick-move into its grid but drops per-slot pickup clicks: `e2e-hosted-0.2.3-table-click-probe.log`
(run 49778849406) shows a shift-click wall landing in grid slot 1 while a pickup click on a grid slot
changes nothing (the same click works on inventory slots), and the player's own 2x2 grid stayed empty
after the failed clicks, so they were not misrouted to window 0. The crafter is the same 3x3 crafting
grid with the same recipe matching, so the recipe leg runs there; the table's per-slot click is a
`blocked(pin menu click)` for harness purposes, not a mod gap.

**Verification (hosted Tier G, run 49782707281; `ROUTE_DECISION backend=github kind=full` because the
Circle token is suspended; branch `test/github-actions-compactmachines`).**

| Step | Result |
|---|---|
| fmt / clippy | `EXIT:0` / `EXIT:0`, 0 warnings |
| unit (`cargo test`) | `42 passed; 0 failed`, `EXIT:0` (the 34 runtime + 8 glue baseline intact) |
| e2e default | `crafter grid before the pulse: 9 item(s)`; `after the pulse: 0 item(s)`; `crafted tiny arrived at 31032 200 28984`; `info: Machine at 31032 200 28984 is bound to a 3x3x3 size room at S745-5AAN-SSJJ`; `store: 3 rooms`; `after relaunch: Number of registered rooms: 3`; `PASS: …` + `EXIT:0` (`compactmachines/e2e-hosted-0.2.3-craft.log`) |
| e2e SELFTEST | `(selftest: expecting 7x7x7 …)` → `FAIL: /compactmachines info gave no 7x7x7 room line …` naming the observed `3x3x3` line + `EXIT:1` (`e2e-hosted-0.2.3-craft-selftest.log`) |
| screenshots | none exported (`no e2e-shots artifact … harness captured no frames`); pixel/text assertions only, no visual claim |
| gates | `check-e2e-logs.py compactmachines --strict` 10/10; `check-slice.py compactmachines --strict` exit 0 |

**Package verdict: unchanged.** The slice changes `tools/e2e.sh` only (not packed), so the delivered
package is still 0.2.3, **78,639 B**, SHA-256 `bc31fa3e944c902982cd2fa9400687b316e9a8fc9b1e8db8f9868a5d945c7254`;
per the 2026-11-21 ruling an evidence-only slice is not a version, so there is no bump and no new
registry record.

**Coverage rows.** Per-template machine item → craft (crafter) → place → room size: **tested** (tiny, this
run; the other seven templates are load-proven, not craft-proven). Crafting-table per-slot click:
`blocked(pin menu click)` (above). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Top-up slice 2 (2026-12-16) - one crafted machine per centre tier, placed and entered (evidence-only)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before it was replaced):

> Family: **one crafted machine per centre tier, each placed and entered, asserting its room size** -
> the gap line is this file's Gaps row *"the other seven recipes differ only in the component and were
> not carried (and no recipe was exercised in game)"*: 0.2.3 carried them and this slice proved
> load+craft for `tiny`; the remaining seven (small 5x5x5 ... soaryn 45x45x45) have no craft+place leg
> yet. Tier fit: `deep` port's carried-content half (carry-over `data` inside a `deep` port, no new
> hook). Concrete in-game assertion: repeat the crafter leg with `container.4` =
> `minecraft:iron_ingot` for `small`, place and enter it, and assert `/compactmachines info` reads
> `5x5x5` (SELFTEST inverts to `3x3x3` and must end `EXIT:1`).

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`compactmachines: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured: `0.2.3` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already at
the campaign pin, **no recut**. Registry state: GitHub mirror `main` head is 0.2.3 (versions
0.2.1/0.2.3/0.2.2), **no open PR**; the GitLab mirror clone still reads 0.2.2 with no open MR;
**0.2.4 is unused** (search count 0, absent from both entries). Author repo `AdLf0208/compact_machines`
(default `main`); resume-check found the last hosted run on the branch was 49782707281 (the 0.2.3
craft slice) and no live watcher or build for this port. Evidence: `../_shared/evidence/compactmachines-topup/gate.log`.

**Landed subset.** `tools/e2e.sh` only (not packed):

- `craft_machine TEMPLATE CENTRE` generalises the proven tiny crafter leg (fresh crafter, rising-edge
  redstone pulse, 9 items before / 0 after, exactly one `compactmachines:new_machine` whose
  components contain `compactmachines:<template>`).
- `place_crafted X Z` and a `room_line WANT_SIZE` helper: the newest `/compactmachines info` line
  with `" WANT_SIZE size room"` whose room code has not been seen before, so a stale chat line from
  an earlier room can never satisfy a later assertion; each room also asserts one wall block and one
  interior air block from its spawn.
- the loop runs the seven remaining recipes: `small` iron (5x5x5), `normal` gold (7x7x7), `large`
  diamond (9x9x9), `giant` obsidian (11x11x11), `colossal` netherite (13x13x13), `farming` diamond
  hoe (21x11x21), `soaryn` nether star (45x45x45); the store and relaunch checks now expect **10**
  rooms.
- `SELFTEST=1` inverts the loop's first template (`small` -> expects `3x3x3`) instead of the tiny
  leg, so the new assertion is the one proven fail-capable; the tiny leg keeps its real 3x3x3
  expectation.

**A harness defect the first hosted run found (fixed).** Run 49854994463 failed in the Nether phase
with `FAIL: no bound machine after /compactmachines give existing` - not a mod defect: the PSD is a
one-item stack, so every entry left another PSD in a slot, the hotbar filled, and the bound machine
landed in the main inventory where `ctl select` does not look. `give_psd` now clears the PSDs before
giving one, in `enter_room` and in the Nether leg. The first run's log is kept:
`e2e-hosted-0.2.3-topup-run1-fail.log`.

**Verification (hosted, run 49866198377, `ROUTE_DECISION backend=github kind=full override=--backend`
on branch `test/github-actions-compactmachines` @ `225b8a2ad9d602024dba85ac3ecef4a8cc274284`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `42 passed; 0 failed` (`hosted-topup-unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0`, 0 warnings (`hosted-topup-fmt.log`, `hosted-topup-clippy.log`) |
| e2e default | `small`..`soaryn` each entered with `info: Machine at … is bound to a {5x5x5,7x7x7,9x9x9,11x11x11,13x13x13,21x11x21,45x45x45} size room at …`; `store: 10 rooms`; `after relaunch: Number of registered rooms: 10`; `PASS: …` + `EXIT:0` (`e2e-hosted-0.2.3-topup.log`) |
| e2e SELFTEST | `(selftest: expecting 3x3x3 from the small recipe's machine)` -> `FAIL: /compactmachines info gave no 3x3x3 room line after entering the crafted small machine: ["Machine at 31032 200 30008 is bound to a 5x5x5 size room at 0VMS-7TR8-4KJB", …]` + `EXIT:1` (`e2e-hosted-0.2.3-topup-selftest.log`) |
| earlier green (no frame) | run 49858283569, same PASS line without the screenshot |
| Circle alternative | pipeline 13, workflow `a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5` on the same branch: ladder job 6 success (42 tests), e2e job 5 **failed after 51 s** in the environment step `Pin facts / e2e root layout / env file for later steps` (`Exited with code exit status 1`) - a Circle-backend config failure, not this port's; recorded in `circle-route-fail-verdict.txt`, then GitHub was used |
| dialect | `check_261_dialect.py` unchanged, exit 0 (no data file changed) |
| gates | `check-e2e-logs.py compactmachines --strict` 14/14; `check-slice.py compactmachines --strict` exit 0; `check-skills.py --notes/--vision/--ci` exit 0; `verify-sdk-package.py compactmachines` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 f28bf7908b50747f49d8417d4826eb1cc51af550dcdad6dd31fbb4a961c9d736, verdict recorded, PNGs deleted

The frame (`e2e-shots-49866198377` artifact, mirrored to `shots-49866198377/`, read-open by the agent):
a first-person view inside the soaryn room from its spawn - a wide empty interior, the floor under the
player and the sealed solid wall all around at distance, consistent with the parsed `45x45x45 size
room` line (no breach, no missing wall). Verdict text kept in `shots-49866198377/shots-verdict.txt`;
the PNG was deleted locally after the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: e2e job 5 environment step "Pin facts / e2e root layout / env file" exit status 1 (pipeline b23e0b7e-8563-468d-b84c-6d31e5b52be1, workflow a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5); fallback github

**Package verdict: unchanged.** The slice changes `tools/e2e.sh` only (not packed), so the delivered
package is still 0.2.3, **78,639 B**, SHA-256 `bc31fa3e944c902982cd2fa9400687b316e9a8fc9b1e8db8f9868a5d945c7254`
(port root, version inside `0.2.3`); per the 2026-11-21 ruling an evidence-only slice is not a version,
so there is no bump and no new registry record. No local `cargo` ran in this slice (scripts-ghonly:
`build-slot.sh` is a refusal stub); the hosted workflow builds no package because the harness has no
root-`.hmod` precondition, and the delivered bytes were verified by `verify-sdk-package.py` instead.

**Coverage rows.** Per-template machine item -> craft (crafter) -> place -> enter -> room size:
**tested for all eight templates** (tiny in the previous slice; the seven above in this run). PSD
inventory pressure with many room entries: **tested** (the fix above). Crafting-table per-slot click:
`blocked(pin menu click)` (unchanged). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row,
`var/migration/brief-slice-xnet-topup.md` (brief shape) and the port's own `tools/e2e.sh`.

## Next slice

Family: **the nesting depth limit (5) proven in game** - the gap line is this file's Slice boundary
*"the nesting depth limit (5)"*, which is implemented and unit-tested
(`five_nested_entries_are_allowed_and_the_sixth_is_not`) but has never been entered in a real game.
Tier fit: `deep` port's room half (the room's identity and the player's entry history; no new hook).
Concrete in-game assertion: place a machine inside a room, enter it, repeat until five nested rooms
are open (feet y >= 199 in each), then click a sixth machine and assert the player **did not move**
(feet unchanged, the refusal is a no-move not a message), then leave through the chain and assert the
player is back at the first machine; `SELFTEST=1` inverts the sixth assertion (expects a move that
does not happen) and must end `EXIT:1`.

## Top-up slice 3 (2026-12-16) - the nesting depth limit (5) entered in game (evidence-only)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the nesting depth limit (5) proven in game** - the gap line is this file's Slice boundary
> *"the nesting depth limit (5)"*, which is implemented and unit-tested
> (`five_nested_entries_are_allowed_and_the_sixth_is_not`) but never entered in a real game. Tier fit:
> `deep` port's room half (room identity + entry history, no new hook). Concrete in-game assertion:
> place a machine inside a room and enter it until five nested rooms are open (feet y >= 199 in each),
> then click a sixth machine and assert the player **did not move** (feet unchanged - the refusal is a
> no-move, not a message), then leave through the chain and assert the player is back at the first
> machine; `SELFTEST=1` inverts the sixth assertion (expects a move that does not happen) and must end
> `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured: `0.2.3` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already at
the campaign pin, **no recut**. Registry state re-read at the gate: GitHub entry `main` head is 0.2.3
(versions 0.2.1/0.2.3/0.2.2; the 0.2.3 record's sha256 is the delivered package's `bc31fa3e…`), PR
**#2426** `Update compactmachines 0.2.3` **MERGED 2026-12-16T00:34:56Z**, **no open PR**; **0.2.4 is
unused** (0 occurrences in the entry). Author repo `AdLf0208/compact_machines`, branch
`test/github-actions-compactmachines` resolved. CircleCI: the token is invalid (HTTP 401, the `/me`
probe fails), and the last Circle e2e job failed in its environment step "Pin facts / e2e root layout /
env file" (exit 1) - pipeline `b23e0b7e-8563-468d-b84c-6d31e5b52be1`, workflow
`a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5`; the run therefore went to GitHub (`--backend github`).

**Landed subset.** `tools/e2e.sh` only (not packed):

- a nesting phase after the relaunch leg: a fresh tiny machine in the Overworld arena is entered, then
  four more machines are placed inside each room and clicked, each arrival proved by
  `wait_room_shift` (a *new* room spawn, not `y >= 199` alone), so five nested rooms are open;
- a sixth machine placed inside the fifth room is clicked and the player must **not move** (feet
  before/after unchanged over 40 ticks) - the depth limit's refusal is a no-move, not a message;
- the chain is left with five PSD air-uses, each landing asserted equal to the recorded spawn of the
  room above; the last asserts the Overworld click spot `18 100 2` and the first machine block;
- `SELFTEST=1` inverts only the sixth assertion (expects the move the limit forbids); the
  small-template loop keeps its real 5x5x5 expectation, so the inverted leg reaches the nesting phase
  and ends `FAIL` + `EXIT:1`.

**A harness defect the first hosted run found (fixed).** Run 49879246509 failed at
`FAIL: leaving nested depth 5 landed at 32056 200 32056, expected room 4 spawn 32056 200 31032`:
the PSD air-use that should leave was swallowed because the crosshair was on the sixth machine (a
machine click = enter, refused at the depth limit). The leave leg now aims at the ceiling first
(`ctl look 0 -90`; the `solid_wall` ceiling has no use hook, so the item use runs). The failing log is
kept as `e2e-hosted-nesting-run1-fail.log`.

**Verification (hosted run 49888830004, `ROUTE_DECISION backend=github kind=full override=--backend`,
branch `test/github-actions-compactmachines`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `42 passed; 0 failed`, `EXIT:0` (`hosted-nesting-unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0`, 0 warnings (`hosted-nesting-fmt.log`, `hosted-nesting-clippy.log`) |
| native build | `EXIT:0` (`hosted-nesting-native-build.log`) |
| e2e default | `nesting depth 1..5: entered at 32056 200 {27960,28984,30008,31032,32056}`; `sixth nested click: player stayed at 32056 200 32056 (depth limit held)`; `left depth 5..2` each to the room above's spawn; `left depth 1 back at the first machine at 18 100 2`; `PASS: …` + `EXIT:0` (`e2e-hosted-nesting.log`) |
| e2e SELFTEST | `(selftest: expecting the sixth nested machine click to move the player, which the depth limit forbids)` -> `FAIL: SELFTEST: expected a move on the sixth nested click, but the player stayed at 32056 200 32056 (the depth limit held)` + `EXIT:1` (`e2e-hosted-nesting-selftest.log`) |
| gates | `check-e2e-logs.py compactmachines --strict` exit 0; `check-slice.py compactmachines --strict` exit 0; `check-skills.py --notes/--vision/--ci` exit 0; `verify-sdk-package.py compactmachines` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 7dd89a57db1884d1ddfeb2243cb12729b4150864be8c7197360624240e04d4c1, verdict recorded, PNGs deleted

The `e2e-shots-49888830004` artifact was mirrored to `shots-49888830004/`; the frame (the soaryn room
from its spawn) was read-open against the parsed assertions, its verdict recorded in
`shots-verdict.txt`, and the PNG deleted locally. The failed run's frame was likewise read
(sha256 `b574fd63…`), given a verdict file and deleted. The nesting assertion itself is a
player-position comparison - an identical-looking frame cannot carry it - so the text log's no-move
line and its SELFTEST inversion are its evidence.

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried

**Package verdict: unchanged.** Only `tools/e2e.sh` changed (not packed), so the delivered package is
still 0.2.3, **78,639 B**, SHA-256 `bc31fa3e944c902982cd2fa9400687b316e9a8fc9b1e8db8f9868a5d945c7254`;
`verify-sdk-package.py compactmachines` re-verifies it 1/1. An evidence-only slice is not a version
(ruling 2026-11-21): no bump, no registry record.

**Coverage rows.** Nesting depth limit -> **tested** (hosted nesting phase: five entries, sixth
no-move, chain exit; SELFTEST inversion fails). PSD sneak set-spawn -> still the gap below. Everything
else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, and the prior runs' mirrored logs.

## Top-up slice 4 (2026-12-17) - the PSD's sneaking use moves the room spawn (0.2.4)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **PSD sneak-use sets the room spawn** - the gap line is this file's Gaps row *PSD "set room
> spawn" (sneaking)*: "the slice has one spawn per room (`IRoomBoundaries.defaultSpawn`) ... sneak-use
> is not special-cased; the room spawn is its centre". Tier fit: `deep` port's room half (room identity
> and the player-position glue; no new hook - `use_item_on` already carries the click and the pin
> exposes the sneak flag). Concrete in-game assertion: inside a room, sneak-use the PSD (`ctl key shift
> down` + `ctl interact <x> <y> <z> --sneak`, or the `use-item` path) at a spot two blocks off the
> centre, leave and re-enter, and assert the parsed feet equal that spot (differential: a non-sneak use
> leaves the arrival at the centre); `SELFTEST=1` inverts to the centre and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured: `0.2.3` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already
at the campaign pin, **no recut needed** (the version moved to 0.2.4 with the product change below).
Registry state re-read at the gate: GitHub entry `main` head is 0.2.3 (versions 0.2.1/0.2.3/0.2.2;
the 0.2.3 record's sha256 is the delivered package's `bc31fa3e…`), PR **#2426** `Update
compactmachines 0.2.3` **MERGED 2026-12-16T00:34:56Z**, **no open PR**; **0.2.4 is unused** (0
occurrences in the entry). Author repo `AdLf0208/compact_machines`, branch
`test/github-actions-compactmachines` resolved (`git ls-remote` head `9b6da56` at the gate; each
prepare re-cuts it). CircleCI: the token is invalid (HTTP 401, the `/me` probe fails;
`~/.cache/gh-slice/circle-ok.json` = `{"ok":"bad"}`) and its last e2e failed in the environment step
"Pin facts / e2e root layout / env file" (exit 1; pipeline
`b23e0b7e-8563-468d-b84c-6d31e5b52be1`, workflow `a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5`), so the
slice dispatched hosted with `--backend github`.

**Product change (the gap is implemented, so this slice is a version: 0.2.4).** The three top-up
slices before it were evidence-only; this one closes the Gaps row *PSD "set room spawn" (sneaking)*:

- `src/runtime.rs`: `Room` carries `spawn: Option<[i32; 3]>`; `Store::room_spawn` answers the room's
  own spawn when it still lies inside the interior and the centre otherwise; `Store::set_spawn`
  refuses an unknown room and a spot outside the interior (a spawn in the shell would arrive in a
  solid block); `Store::enter` uses it; `Store::relocate` clears it (it was a spot in the old site);
  the world file carries one `spawn <code> <x> <y> <z>` line per set spawn - an old file without one
  still loads, and a spawn naming no room is a decode warning, never fatal.
- `src/support.rs`: `leave_room` reads `PlayerRef::is_secondary_use_active` (the pin's shift-key
  read, the same one vanilla's block-use skip uses) and, when the use is sneaking inside a room,
  moves that room's spawn to the player's feet and says `rooms.compactmachines.spawnpoint_set`
  ("New spawn point set.") instead of leaving. No cooldown is started for it: nothing moves, so
  there is no enter/leave double-fire to suppress.
- Six new unit tests (48 total): the set spot is where the next entry lands; a wall spot, an outside
  spot and an unknown room are refused; the spawn survives the world file; an old file without a
  spawn line lands at the centre; a spawn naming no room is reported; a relocate clears it.

**TDD red first, hosted.** The e2e phase was pushed alone, product unchanged: run **49910079102**
failed at `FAIL: the sneaking PSD use moved the player to 22 100 2; it must stay and set the spawn
at 30010 200 32056` - the sneak use was still the ordinary leave - while the non-sneak differential
before it passed (`re-entered at the centre 30008 200 32056`). Then the product change went in.
Run 49923046979 (kept as a red ladder log) failed two of the new unit tests; systematic debugging:
the first was a field-count off-by-one (`spawn` encodes 5 fields, decode demanded 6 - the error text
named the exact line), the second was a test asserting warning *order* while decode emits the
per-line warning in the loop and the unknown-room one after it; both were fixed in the code/test (48
passed locally, clippy clean) before the final run.

**Landed subset.** `src/runtime.rs`, `src/support.rs`, `tools/e2e.sh` and the version.

- The nesting-depth phase keeps its no-move assertion; the `SELFTEST=1` inversion **moved off it** to
  the new spawn phase (the nesting assertion's fail-capability was proven in the 0.2.3 run) so
  SELFTEST reaches and fails the new assertion.
- The new phase: a fresh `normal` machine is entered (the centre spawn recorded); at centre + 2 a
  **non-sneak** PSD use leaves the room and the next entry is the centre again (the differential);
  at the same spot with `ctl key shift down` held, the use stays, says "New spawn point set." and the
  room's next entry arrives on that spot.

**Verification (hosted, run 49933776442, `ROUTE_DECISION backend=github kind=full override=--backend`,
branch `test/github-actions-compactmachines` @ `84e18c2`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `48 passed; 0 failed` (the 42 baseline + 6 new) (`hosted-spawn-unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` / `EXIT:0` (`hosted-spawn-fmt.log`, `hosted-spawn-clippy.log`, `hosted-spawn-native-build.log`) |
| e2e default | `spawn set at 30010 200 32056 while standing there`; `re-entered at the set spawn 30010 200 32056`; `PASS: …` + `EXIT:0` (`e2e-hosted-spawn.log`) |
| e2e SELFTEST | `(selftest: expecting the re-entry at the centre 30008 200 32056, which the set spawn overrides)` -> `FAIL: SELFTEST: expected the centre 30008 200 32056, but the re-entry arrived at 30010 200 32056 (the set spawn held)` + `EXIT:1` (`e2e-hosted-spawn-selftest.log`) |
| gates | `check-slice.py` / `check-e2e-logs.py` / `check-skills.py --notes/--vision/--ci` / `verify-sdk-package.py` - see the report |

Visual: headless (the exported e2e-shots frame cannot be read as an image by this agent model, so it was hashed and deleted, not judged), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried (the Circle token is HTTP 401 at the gate; its last e2e failure - environment step "Pin facts / e2e root layout / env file", pipeline b23e0b7e-8563-468d-b84c-6d31e5b52be1 - is recorded there)

**Package verdict: changed.** 0.2.4: **80,120 B**, SHA-256
`98c0f2d5d4284013abdb21c252c8e9557fcaffbbccc4710ed825056e832a7832`, built twice byte-identically and
deployed at the port root; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0
(`7ec3f5b  made for`; the `nightly` alias has no SDK in the tool's release list at this date - recorded,
not a package problem). A publish would be an **Update** of the existing entry (not done by this job).

**Coverage rows.** PSD sneak set-spawn -> **tested** (hosted spawn phase: differential, the set, the
re-entry). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, and the prior runs' mirrored logs.

## Next slice

Family: **the PSD's config read from `config/`** - the gap line is this file's jar-numbers table
*"its default `max_allowed_depth = 5`"* (with `allow_loops` and `after_use`): the limit and the other
device options are hard-coded (`MAX_ENTRY_DEPTH`), and the pin has a config dir (API 26 - no new
hook). Tier fit: `deep` port's room half, config file only. Concrete in-game assertion: write
`config/compactmachines.conf` with `max_allowed_depth = 2` before launch, enter two nested rooms,
click a third and assert the player did not move (the depth-5 default already proven), then
sneak-set a spawn in the same run to show the config did not disturb it; `SELFTEST=1` inverts the
third-click expectation and must end `EXIT:1`.

## Top-up slice 5 (2026-12-17) - the PSD's config read from `config/` (0.2.5)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section
replaced it):

> Family: **the PSD's config read from `config/`** - the gap line is this file's jar-numbers table
> *"its default `max_allowed_depth = 5`"* (with `allow_loops` and `after_use`): the limit and the other
> device options are hard-coded (`MAX_ENTRY_DEPTH`), and the pin has a config dir (API 26 - no new
> hook). Tier fit: `deep` port's room half, config file only. Concrete in-game assertion: write
> `config/compactmachines.conf` with `max_allowed_depth = 2` before launch, enter two nested rooms,
> click a third and assert the player did not move (the depth-5 default already proven), then
> sneak-set a spawn in the same run to show the config did not disturb it; `SELFTEST=1` inverts the
> third-click expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured: `0.2.4` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already
at the campaign pin, **no recut needed** (the version moved to 0.2.5 with the product change below;
the brief's "0.2.4 only if product/rules change" predates the 0.2.4 spawn slice, which was already
delivered, so the next unused version is 0.2.5). Registry state re-read at the gate: GitHub entry
`main` head is 0.2.3 (versions 0.2.1/0.2.3/0.2.2), PR **#2703** `Update compactmachines 0.2.4` is
**OPEN** (`mergedAt` null, head `submit/compactmachines-0.2.4`), and **0.2.5 is unused** (0
occurrences in the entry). Author repo `AdLf0208/compact_machines`, branch
`test/github-actions-compactmachines` resolved; `.circleci/config.yml`, `README.md`, `RECEIPT.md`,
`CONTENT.md` and `notes.md` present on it. CircleCI: the token is invalid (HTTP 401, the `/me` probe
fails; `~/.cache/gh-slice/circle-ok.json` = `{"ok":"bad"}`) and its last e2e failed in the
environment step "Pin facts / e2e root layout / env file" (exit 1; pipeline
`b23e0b7e-8563-468d-b84c-6d31e5b52be1`, workflow `a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5`), so the
slice dispatched hosted with `--backend github`.

**Product change (the gap is implemented, so this slice is a version: 0.2.5).**

- `src/runtime.rs`: `DeviceConfig { max_allowed_depth, allow_loops, after_use }` with the jar's
  defaults (`ShrinkingDeviceConfiguration`: `ALLOWED_DEPTH_DEFAULT` 5, `allow_loops` true,
  `AfterUseAction.DO_NOTHING`), its `ALLOWED_DEPTH_MIN/MAX` (1/25), a line parser (`key = value`,
  `#` comments; an unknown key, a bad value or an out-of-range depth is a warning that keeps the
  default, never fatal) and `AfterUse::id`. `Store::enter` takes the config: `max_allowed_depth`
  is the entry limit (was the `MAX_ENTRY_DEPTH` constant, still the default) and, when
  `allow_loops` is false, a room already in the player's chain is refused (`Enter::Loop`). A
  `Store::depth` readout. Six new unit tests (54 total).
- `src/support.rs`: `Core` carries the config; `ensure_world` reads
  `config/compactmachines.conf` once at world open through the pin's checked file service
  (`ConfigPath`/`ConfigFiles`, API 26 - no new hook); a missing or unreadable file is the jar's
  defaults. `record_entry` passes it to the store, and `/compactmachines info` appends
  `Device: max_allowed_depth = N, allow_loops = …, after_use = …; entries = D` as the readout.
  `after_use = damage` is a no-op on this PSD (it carries no durability, so upstream's
  `hurtAndBreak` does nothing either); `after_use = break` needs a held-stack write the leave
  hook does not expose - recorded as `blocked(no-held-stack-write)`, the value parses but only
  `do_nothing`/`damage` have an effect.

**TDD red first, hosted.** The e2e phase was pushed alone, product unchanged: run **49940706480**
failed at `FAIL: the third nested machine click moved the player from '27960 200 32056' to
'27960 200 31032'; max_allowed_depth = 2 from config/compactmachines.conf was not enforced`
(`EXIT:1`) - with the config ignored, the third click was the ordinary depth-3 entry. Then the
product change went in. The first green attempt, run **49944077301**, failed at
`FAIL: the depth-2 nested click did not move the player from 28984 200 32056; max_allowed_depth
= 2 must allow the second room`: the phase inherited one entry from the earlier phases, so the
config's depth 2 was reached one entry early. The phase now relaunches into a **fresh world**
(`CompactMachinesConfig`) where the history is empty by construction, and asserts the config
readout (`Device: max_allowed_depth = 2 …; entries = 1`) and the persisted `hist` count (1 then
2) - so a stale entry is visible, not silent.

**Landed subset.** `src/runtime.rs`, `src/support.rs`, `tools/e2e.sh`, the version and the package.

- The nesting-depth phase keeps its no-move assertion; the `SELFTEST=1` inversion **moved off it**
  (0.2.4's spawn phase) to the new config phase so SELFTEST reaches and fails the third-click
  assertion.
- The config phase: the config file is written, the game relaunched into a fresh world, two nested
  room entries are made, the third machine click must leave the player in place, then a sneaking
  PSD use sets the second room's spawn and the chain is re-entered to arrive on it.

**Verification (hosted, run 49947730139, `ROUTE_DECISION backend=github kind=full override=--backend`,
branch `test/github-actions-compactmachines` @ `4e5dd45`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `54 passed; 0 failed` (the 48 baseline + 6 new) (`hosted-config-unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` / `EXIT:0` (`hosted-config-{fmt,clippy,native-build}.log`) |
| e2e default | `Device: max_allowed_depth = 2, allow_loops = true, after_use = do_nothing; entries = 1`; `third nested click: player stayed at 30008 200 28984 (the config's depth limit 2 held)`; `spawn set at 30009 200 28984 with max_allowed_depth = 2 loaded`; `re-entered the second room at the spawn set with the config loaded: 30009 200 28984`; `PASS: …` + `EXIT:0` (`e2e-hosted-config.log`) |
| e2e SELFTEST | `(selftest: expecting the third click to move the player, which max_allowed_depth = 2 prevents)` -> `FAIL: SELFTEST: expected a move, but the third click was refused at 30008 200 28984 (the depth limit 2 held)` + `EXIT:1` (`e2e-hosted-config-selftest.log`) |
| gates | `check-slice.py` / `check-e2e-logs.py` / `check-skills.py --notes/--vision/--ci` / `verify-sdk-package.py` - see the report |

Visual: headless (the exported e2e-shots frame cannot be read as an image by this agent model, so it was hashed and deleted, not judged), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried (the Circle token is HTTP 401 at the gate; its last e2e failure - environment step "Pin facts / e2e root layout / env file", pipeline b23e0b7e-8563-468d-b84c-6d31e5b52be1 - is recorded there)

**Package verdict: changed.** 0.2.5: **82,969 B**, SHA-256
`6d48c9390b6e0ac7c1e3451b27758d1787d6892b6f1e577ee020424cbf32b42b`, built twice byte-identically and
deployed at the port root; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0
(`7ec3f5b  made for`). (The first pack of the same `src/` was 82,783 B
`b484fe03…`; the final re-pack after the README update differs only in the packed `README.md`, which
the e2e never consumes. A publish would be an **Update** of the existing entry (not done by this
job; 0.2.4's PR #2703 stays open).

The docs-final branch head was re-run end to end (run **49953501207** at `9bcc74e`): unit
`54 passed`, e2e default `PASS` + `EXIT:0`, and the SELFTEST leg the same
`FAIL: SELFTEST: expected a move, but the third click was refused at 30008 200 28984 (the depth
limit 2 held)` + `EXIT:1`.

**Coverage rows.** PSD config read from `config/` -> **tested** (hosted config phase: the file's
depth 2 enforced, the readout, the spawn set still works; unit: the parser and the store's
configured limit). `allow_loops` -> **tested (unit)** (`a_loop_is_refused_only_when_the_config_forbids_it`);
its in-game proof is the next slice below. `after_use` -> `break` **blocked(no-held-stack-write)**,
`damage` a documented no-op (no durability), `do_nothing` the default. Everything else keeps its
earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, and the prior runs' mirrored logs.

## Top-up slice 6 (2026-12-17) - allow_loops = false entered in game, and the history write it exposed (0.2.6)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section
replaced it):

> Family: **`allow_loops = false` proven in game** - the gap line is this section's coverage row
> *`allow_loops` -> tested (unit)*: the option parses and the store refuses a loop, but no in-game leg
> has shown it. Tier fit: `deep` port's room half, config file only (the same `use_item_on` path, no
> new hook). Concrete in-game assertion: in the fresh config world with `allow_loops = false` (and a
> depth high enough not to confound, e.g. the default 5), enter room A, run
> `/compactmachines give existing <codeA>`, place that machine inside A, click it and assert the
> player did not move while `entries` stays 1 (`/compactmachines info`), then relaunch with
> `allow_loops = true` and the same click moves the player into A again (`entries = 2`) - the
> differential; `SELFTEST=1` inverts the no-move expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.5` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…`
- already at the campaign pin, no recut. Registry state re-read at the gate: GitHub entry `main`
head is 0.2.3 (versions 0.2.1/0.2.3/0.2.2), PR **#2703** `Update compactmachines 0.2.5` is **OPEN**
(`mergedAt` null, branch `submit/compactmachines-0.2.4`, head `16d32f8`, carrying 0.2.5 and 0.2.4),
and **0.2.6 was unused** (0 occurrences in either entry). Author repo `AdLf0208/compact_machines`,
branch `test/github-actions-compactmachines` resolved; `.circleci/config.yml`, `README.md`,
`RECEIPT.md`, `CONTENT.md` and `notes.md` present on it. CircleCI: the token is invalid (HTTP 401;
`~/.cache/gh-slice/circle-ok.json` = `{"ok":"bad"}`) and its last e2e failed in the environment step
"Pin facts / e2e root layout / env file" (exit 1; pipeline `b23e0b7e-8563-468d-b84c-6d31e5b52be1`,
workflow `a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5`); the route probe chose GitHub natively
(`ROUTE_BACKEND=github`, GH core 85%), so no Circle attempt was made.

**A product defect the new assertion found (fixed in 0.2.6).** The first hosted run of the new leg
(run **49981675545**) failed at
`FAIL: the world file holds 1 history line(s) after the allowed loop, expected 2` while the
`/compactmachines info` readout already said `entries = 2`: `Store::enter` (in `finish_entry`) and
`Store::leave` (the PSD exit and the dropped teleport's pop) changed the persisted entry history
without setting `state.dirty`, so the file only learned about it at the next unrelated change or at
world close. A crash inside a room therefore lost the chain - and with an unbreakable shell and no
history the PSD exit does nothing, which strands the player. Fixed: every history mutation marks
the store dirty. The red is kept (run 49981675545's log; the two earlier runs 49966322281 /
49969747145 / 49978627788 were harness read races, also kept).

**Landed subset.** `src/support.rs` (the dirty fix), `horizon-mod.toml` 0.2.6, the rebuilt package,
and `tools/e2e.sh`:

- a fresh `CompactMachinesLoops` world with `allow_loops = false` (depth 5): enter room A, place a
  machine bound to A inside it, stand one block off the spawn, click it - the player must **not
  move** and the history must stay 1 (world file and readout); then the same world relaunched with
  `allow_loops = true`: the same click moves the player to A's spawn and the history becomes 2;
- `SELFTEST=1` inverts the no-move assertion (the earlier phase's inversion was removed) and its
  marker line is `(selftest, must fail) …`, the exact text the hosted SELFTEST step greps.

**Verification (hosted, run 50004521206, conclusion success, `ROUTE_DECISION backend=github
kind=full`, branch `test/github-actions-compactmachines` @ `224af03`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `54 passed; 0 failed` (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (`fmt.log`, `clippy.log`) |
| native build | `EXIT:0` (`native-build.log`) |
| e2e default | `loop click: player stayed at 30008 200 30009 (allow_loops = false held)`; `with allow_loops = true the same click entered room A again: … entries = 2`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the loop click to move the player, which allow_loops = false prevents` -> `FAIL: SELFTEST: expected a move, but the loop click was refused at 30008 200 30009 (allow_loops = false held)` + `EXIT:1` (`e2e-selftest-1.log`) |
| gates | see the report: `check-slice.py --strict`, `check-e2e-logs.py --strict`, `check-skills.py --notes/--vision/--ci`, `verify-sdk-package.py` |

Visual: screenshots read-open 1 frame(s), sha256 3dc3b8cd52484757328243bcff9c2d3cab84f8ec62b352dc5f01b3441f3635e1, verdict recorded, PNGs deleted

The frame (`e2e-shots-50004521206` artifact) is the soaryn room from its spawn, read
against the parsed `45x45x45 size room` line: a wide empty interior, floor underfoot,
sealed walls at distance, no breach - consistent with the assertion (one frame cannot
measure 45 blocks). Verdict in `../_shared/evidence/compactmachines/shots-50004521206/shots-verdict.txt`;
the PNG was deleted locally after the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried (the Circle token is HTTP 401 and its last e2e failed in the environment step, both recorded above)

**Package verdict: changed.** 0.2.6: **83,178 B**, SHA-256
`3982a97eb25d194eec92408ef9a8b1fd779d5ac0593771c22f02f27bab828f6e`, built twice byte-identically and
deployed at the port root; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0
(`7ec3f5b  made for`). A publish would be an **Update** of the existing entry (not done by this
job; PR #2703 stays as it was).

**Coverage rows.** `allow_loops` -> **tested** (hosted loop phase: the refusal with the history at
1, the differential entry with it at 2, the inverted SELFTEST leg). The entry-history persistence
-> **tested** (the store file asserted at both counts). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, and the prior runs' mirrored logs.

## Top-up slice 7 (2026-12-17) - allow_loops = false refuses a loop through an earlier room (A -> B -> A) (evidence-only)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **`allow_loops = false` refuses a loop through another room (A -> B -> A), not just a
> re-entry of the room you are in** - the gap line is the slice above's coverage row *`allow_loops` ->
> tested*: the in-game leg proved `history.iter().any(|it| it.code == code)` for the CURRENT room's
> code; a loop closed through an *earlier* room in the chain is the same line but a different history
> shape, and no leg has walked it. Tier fit: `deep` port's room half, config file only (the same
> `use_item_on` path, no new hook). Concrete in-game assertion: with `allow_loops = false` (depth 5),
> enter room A, then a machine placed inside A that is bound to a NEW room B and enter it, then place
> a machine bound to **A** inside B, click it and assert the player did not move (`entries` stays 2),
> then relaunch with `allow_loops = true` and the same click moves the player into A (`entries = 3`) -
> the differential; `SELFTEST=1` inverts the no-move expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.6` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…`
- already at the campaign pin, **no recut**. Registry state re-read at the gate (gh): GitHub entry
`main` head is 0.2.3 (versions 0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2703**
`Update compactmachines 0.2.6` is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.4`,
head `4e40afa`; it carries 0.2.6 and 0.2.5), and **0.2.7 is unused** (0 occurrences in that entry).
Author repo `AdLf0208/compact_machines`, branch `test/github-actions-compactmachines` resolved
(`a264176f` at the gate); `.circleci/config.yml`, `README.md`, `RECEIPT.md`, `CONTENT.md` and
`notes.md` present on it. CircleCI: the token is invalid (HTTP 401, the `/me` probe fails;
`~/.cache/gh-slice/circle-ok.json` = `{"ok":"bad"}`) and its last e2e failed in the environment step
"Pin facts / e2e root layout / env file" (exit 1; pipeline `b23e0b7e-8563-468d-b84c-6d31e5b52be1`,
workflow `a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5`), so the slice dispatched hosted with
`--backend github`. `check-skills.py --brief` PASS. Gate log:
`../_shared/evidence/compactmachines/loopab-gate.log`.

**Landed subset.** `tools/e2e.sh` only (not packed), a new phase after the A -> A loop phase:

- a fresh `CompactMachinesLoopsAB` world with `allow_loops = false` (depth 5): enter room A
  (`normal`), read A's code from the store, place a nested machine inside A and enter the NEW room B
  it opens (`wait_room_shift`), then place a machine bound to **A** inside B, stand one block off
  and click it: the player must **not move** over the 40-step window, and the store file and the
  `/compactmachines info` readout must both hold **2** entries;
- the same world relaunched with `allow_loops = true`: the same click enters **A** (arrival = A's
  spawn) and the history becomes **3** - the differential that proves the click reaches the machine;
- `SELFTEST=1` now inverts *this* no-move assertion (the A -> A phase's inversion was removed; it was
  proven in the 0.2.6 run), with the `(selftest, must fail)` marker the hosted leg greps.

No Rust changed: `src/runtime.rs` already refuses any code in the player's history
(`history.iter().any(|it| it.code == code)`, unit test
`a_loop_is_refused_only_when_the_config_forbids_it`), so the slice is the missing in-game history
shape. Per the 2026-11-21 ruling an evidence-only slice is not a version: no bump, no registry
record.

**A harness race the first hosted run found (fixed).** Run **50017040035** (head `ee6aefa`) failed at
`FAIL: the refused loop through B changed the entry history: ''` - the no-move assertion had held and
the store file had proved 2 history lines, but the phase read the chat reply immediately and it
arrived seconds later (`Device: … entries = 2` is in the log after the failure). The read is now the
existing polled `device_line_matching 'allow_loops = false.*entries = 2'`. The red log is kept:
`../_shared/evidence/compactmachines/e2e-hosted-loopab-run1-fail.log`.

**Verification (hosted Tier G, run 50023723516, conclusion success, `ROUTE_DECISION backend=github
kind=full override=--backend`, branch `test/github-actions-compactmachines` @ `abb914a`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `54 passed; 0 failed` (`hosted-loopab-unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` / `EXIT:0` (`hosted-loopab-{fmt,clippy,native-build}.log`) |
| e2e default | `room A: SF80-8F3F-T8TS`; `entered room B at 30008 200 28984`; `loop-through-B click: player stayed at 30008 200 28985 (allow_loops = false held)`; `info: Device: max_allowed_depth = 5, allow_loops = false, after_use = do_nothing; entries = 2`; `with allow_loops = true the same click entered room A again: 30008 200 30008 (3 entries)`; `PASS: …` + `EXIT:0` (`e2e-hosted-loopab.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the A -> B -> A loop click to move the player, which allow_loops = false prevents` -> `FAIL: SELFTEST: expected a move, but the loop-through-B click was refused at 30008 200 28985 (allow_loops = false held)` + `EXIT:1` (`e2e-hosted-loopab-selftest.log`) |

Visual: screenshots read-open 2 frame(s), sha256 78fe3335ec31ce5cc14bcb4f17a2477e17d59919092363dd445e1da89a459d4f 16f78c6cb2422f5a9ceffddbfbcaa093e70806eb54efcb2df24759b258aaf947, verdict recorded, PNGs deleted

Both frames (`e2e-shots-50023723516` and `e2e-shots-50017040035`) are the soaryn room from its
spawn: a wide empty interior, floor underfoot, sealed solid wall at distance, no breach - consistent
with the parsed `45x45x45 size room` line (one frame cannot measure 45 blocks; the size line and the
wall/air probes are the assertion). Verdicts in `../_shared/evidence/compactmachines/shots-50023723516/shots-verdict.txt`
and `shots-50017040035/shots-verdict.txt`; the PNGs were deleted locally after the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried (the Circle token is HTTP 401 and its last e2e failed in the environment step, both recorded above)

**Package verdict: unchanged.** Only `tools/e2e.sh` changed (not packed), so the delivered package is
still 0.2.6, **83,178 B**, SHA-256
`3982a97eb25d194eec92408ef9a8b1fd779d5ac0593771c22f02f27bab828f6e`;
`verify-sdk-package.py compactmachines` re-verifies it 1/1. `README.md` is a **packed** file, so it
was deliberately not edited (an edit without a rebuild fails the gate's "package matches the tree");
`RECEIPT.md` and this file are port docs and were updated. No PR was opened or touched.

**Coverage rows.** `allow_loops` -> **tested** for both history shapes (the A -> A phase in 0.2.6 and
this A -> B -> A phase: the refusal with `entries` at 2, the differential entry at 3, the inverted
SELFTEST leg). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/none (no Rust change)

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row,
the brief `var/migration/brief-slice-compactmachines-topup.md`, and the prior runs' mirrored logs.

## Top-up slice 8 (2026-12-17) - a room first opened from a Nether machine lives in the Nether (evidence-only)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **a room made from a machine in another dimension lives in that dimension** - the gap line is
> this file's Gaps row *"No dimension API"*: rooms are shells at `(30000 + region·1024, y=200)` and every
> in-game room so far was entered from the Overworld (the Nether leg only re-entered an existing
> Overworld room through a bound machine), so the store's `dim` field is untested for a room first
> opened in the Nether. Tier fit: `deep` port's room half (the room's identity in a level, no new
> hook - the shell, the tickets and the teleport all take the room's dimension already). Concrete
> in-game assertion: in the Nether arena, place a machine and enter it with the PSD: assert the
> arrival dimension is `minecraft:the_nether`, that a wall probe and an interior air block agree with
> the room size, and that the PSD exit returns the player to the Nether machine; relaunch and re-enter
> by `/compactmachines teleport <code>` to show the room persisted in that dimension; `SELFTEST=1`
> inverts the expected dimension (Overworld) and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.6` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…`
- already at the campaign pin, **no recut**. Registry state re-read at the gate (gh): GitHub entry
`main` head is 0.2.3 (versions 0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2703**
`Update compactmachines 0.2.6` is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.4`,
head `4e40afa`; it carries 0.2.6 and 0.2.5), and **0.2.7 is unused** (0 occurrences in that entry).
Author repo `AdLf0208/compact_machines`, branch `test/github-actions-compactmachines` resolved
(`63e92e3` at the gate; re-cut by prepare to `94a9706`); `.circleci/config.yml`, `README.md`,
`RECEIPT.md`, `CONTENT.md` and `notes.md` present on it. CircleCI: the token is invalid (HTTP 401,
the `/me` probe fails; `~/.cache/gh-slice/circle-ok.json` = `{"ok":"bad"}`) and its last e2e failed in
the environment step "Pin facts / e2e root layout / env file" (exit 1; pipeline
`b23e0b7e-8563-468d-b84c-6d31e5b52be1`, workflow `a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5`), so the
slice dispatched hosted with `--backend github`. `check-skills.py --brief` PASS. Gate log:
`../_shared/evidence/compactmachines-dimension/gate.log`.

**Pin surfaces re-derived at the gate.** `DimensionsRegistrar`/`add_dimension` (with
`add_chunk_generator`, `add_preset_spawn_center`) **now exists** in the pin's mod API
(`horizon-mod-api/src/parts/dimensions.rs`), so the Gaps row *"No dimension API"* is superseded as a
reason: the compact dimension is a registrable feature now, and it remains unported (a separate,
larger slice - this one is about an existing vanilla level). `entity_teleport` is still
`contract = "listen"` (the teleport-veto gap is unchanged), and `EntityRef::teleport_to_level`,
`Host::level(&str)` and `PlayerRef::dimension` are present - the three surfaces this slice's room
needs.

**Landed subset.** `tools/e2e.sh` only (not packed), a new final phase after the A -> B -> A loop
phase:

- a fresh `CompactMachinesNether` world; the Nether arena (forceload, netherrack floor, air, the
  player tp'd there) - a `normal` machine placed at `0 70 0` and clicked with the PSD;
- the arrival is asserted in `minecraft:the_nether`, with the normal template's probes (the shell 4
  east of the spawn, interior air 3 east, floor one below, ceiling 7 above), and the store line
  `room <code> normal 1 …` is read back with field 8 = `minecraft:the_nether`;
- the PSD exit returns the player to the Nether machine (`minecraft:the_nether`, x/z within 2 of it);
- a relaunch and `/compactmachines teleport <code>`: the arrival is again the Nether room (the
  dimension and the y >= 199 floor), and the shell is still there;
- `SELFTEST=1` now inverts *this* dimension assertion (the A -> B -> A phase's inversion was removed;
  it was proven in run 50023723516), with the `(selftest, must fail)` marker the hosted leg greps.

No Rust changed: the glue already takes the room's dimension everywhere (`create_room` stores the
clicked level, `prepare_room` holds the tickets and writes the shell in it, the teleport targets
`room.dim`, the exit records the player's own dimension), and `Store::room_at` is dimension-checked -
so the slice is the missing in-game proof, not a fix. Per the 2026-11-21 ruling an evidence-only
slice is not a version: no bump, no registry record.

**Verification (hosted Tier G, run 50040140486, conclusion success, `ROUTE_DECISION backend=github
kind=full override=--backend`, branch `test/github-actions-compactmachines` @ `94a9706`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `54 passed; 0 failed` (`hosted-netherdim-unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (`hosted-netherdim-fmt.log`, `hosted-netherdim-clippy.log`) |
| native build | `EXIT:0` (`hosted-netherdim-native-build.log`) |
| e2e default | `arrived at 30008 200 30008 in minecraft:the_nether`; `Nether room code: 4SFW-NXRH-J9ZQ`; `store: room 4SFW-NXRH-J9ZQ ... minecraft:the_nether (the dimension is persisted)`; `left to 0 70 2 in minecraft:the_nether`; `re-entered by command at 30008 200 30008 in minecraft:the_nether`; `PASS: …` + `EXIT:0` (`e2e-hosted-netherdim.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the room opened from a Nether machine in the Overworld, which it is not` -> `FAIL: SELFTEST: expected the Overworld, but the room opened from a Nether machine arrived in minecraft:the_nether at 30008 200 30008` + `EXIT:1` (`e2e-hosted-netherdim-selftest.log`) |

Visual: headless (the exported e2e-shots frame cannot be read as an image by this agent model, so it was hashed and deleted, not judged), no frames, no visual claim

The `e2e-shots-50040140486` artifact was mirrored to `shots-50040140486/` (sha256
`33f4d955…a099`); the frame is the soaryn room from its spawn, but a frame of the identical sealed
shell in either dimension could not carry the dimension claim anyway (it is read from
`ctl state`'s `.dimension` and the `ctl block` probes). The verdict is recorded in
`shots-50040140486/shots-verdict.txt`; the PNG was deleted locally after the hash record.

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried (the Circle token is HTTP 401 and its last e2e failed in the environment step, both recorded at the gate)

**Package verdict: unchanged.** Only `tools/e2e.sh` changed (not packed), so the delivered package is
still 0.2.6, **83,178 B**, SHA-256
`3982a97eb25d194eec92408ef9a8b1fd779d5ac0593771c22f02f27bab828f6e`;
`verify-sdk-package.py compactmachines` re-verifies it 1/1. `README.md` is packed and was not
edited; `RECEIPT.md` and `CONTENT.md` are port docs and were updated. No PR was opened or touched.

**Coverage rows.** A room first opened from a machine in another vanilla level -> **tested** (hosted
Nether phase: the arrival dimension, the wall/air/floor/ceiling probes, the persisted store line, the
exit back to the machine, the command re-entry after a relaunch, the inverted SELFTEST leg). The
compact dimension itself -> still `not ported` (its registration API now exists at the pin - see the
gap row). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/none (no Rust change)

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row,
the brief `var/migration/brief-slice-compactmachines-topup.md`, and the prior runs' mirrored logs.

## Top-up slice 8 (2026-12-17) - the compact dimension itself: every room lives in compactmachines:compact_world (0.2.7)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the compact dimension itself, registered at the pin** - the gap line is this file's Gaps
> row *"No dimension API"*, whose reason this slice retired: `DimensionsRegistrar::add_dimension` (with
> `add_chunk_generator` and `DimensionSettings`) exists at `7ec3f5b`, yet every room is still a
> `solid_wall` shell inside a vanilla level. Tier fit: `deep` (a dimension is the tier's own material -
> `DimensionSettings`, a chunk generator, a level id). Concrete in-game assertion: register a
> `compactmachines:compact_world` level (a void/flat generator), make a machine's room live in it, and
> assert on entry that `ctl state`'s `.dimension` is `compactmachines:compact_world`, the room's wall/air
> probes match, and the PSD exit returns the player to the machine in the Overworld; `SELFTEST=1`
> inverts the expected dimension (Overworld) and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.6` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` -
already at the campaign pin, no recut. Registry state re-read at the gate: GitHub entry `main` head is
0.2.3 (versions 0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2703** (`Update compactmachines
0.2.6`) is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.4`, head `4e40afa`, carrying
0.2.6 and 0.2.5), and **0.2.7 was unused**. Author repo `AdLf0208/compact_machines`, branch
`test/github-actions-compactmachines` resolved; `.circleci/config.yml`, `README.md`, `RECEIPT.md`,
`CONTENT.md` and `notes.md` present on it. CircleCI: the token is invalid (HTTP 401;
`~/.cache/gh-slice/circle-ok.json` = `{"ok":"bad"}`) and its last e2e failed in the environment step
"Pin facts / e2e root layout / env file" (exit 1; pipeline `b23e0b7e-8563-468d-b84c-6d31e5b52be1`);
the slice dispatched with `--backend github`. Pin surfaces re-derived at `7ec3f5b`:
`DimensionsRegistrar::{add_dimension, add_chunk_generator}` + `DimensionSettings` + `ChunkGenerator`/
`ChunkAccess` exist (`horizon-mod-vocab/src/parts/dimensions.rs`, `world/dimension.rs`,
`world/chunk_generator.rs`), the pin's own `horizon-mod-dimension-game` example registers a level and
a generator, and `entity_teleport` stays listen-only.

**The product finding the hosted runs made (fixed in 0.2.7).** The first hosted run of the new leg
(run **50050956479**, red on purpose) failed exactly at
`FAIL: the room opened from an Overworld machine is not in compactmachines:compact_world: minecraft:overworld`
+ `EXIT:1` (ladder green) - the assertion was red against 0.2.6, as TDD requires. With the
dimension registered and the room stored in it, the next two runs (**50057426535**, **50064333300**)
stalled the entry: the store line read `room … normal 0 … compactmachines:compact_world` (`built = 0`)
and the server-side shell probe at the room's site answered nothing. Cause, read in the pin's own
source (not guessed): a mod's block write reaches only the level **in place** -
`native_set_block_caused` refuses `dimension != self.dim.id()` (`native_hooks/shared.rs`) - so the
shell of a room in a parked compact level could never be written while the player waited in the
Overworld. Fixed: `prepare_room` keeps validating the site (chunk tickets, block read, relocate)
exactly as before, but when the level is not in place it records the room in `Core.ready_to_build`
and the new `level_tick_post` hook writes the shell during the compact level's own tick (the level is
in place then; the held tickets keep it ticking), then releases the tickets. The entry still moves
the player only into a **built** room (`Step::Ready`), so the 2026-11-18 review invariant is
unchanged. A second fix: the level is opened from `server_tick` with
`execute in compactmachines:compact_world run time query gametime` when nothing has visited it yet
(a restart has it closed, so the first entry after a restart would otherwise wait forever).
Run **50071655884** then had the full e2e and the inverted SELFTEST green but the ladder red on
`cargo fmt --check` (three rustfmt hunks in the new code); they were reformatted and run
**50077047451** is the green record below.

**Landed subset.** `src/support.rs` (the dimension and its generator, the room's home, the deferred
write, the level open), `src/lib.rs` (the `level_tick_post` hook), `horizon-mod.toml` 0.2.7, the
hosted-built package and `tools/e2e.sh` (the compact-dimension phase and the dimension assertions of
the earlier phases re-targeted to the compact level; the Nether-room phase now proves the room in the
compact dimension with the exit still returning to the Nether machine; the SELFTEST inversion moved
to the new phase; a `diag_rooms` failure dump prints the newest store lines, the action bar and a
server-side shell probe).

**Verification (hosted, run 50077047451, conclusion success, `ROUTE_DECISION backend=github
kind=full override=--backend`; branch `test/github-actions-compactmachines` @ `ace69be`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `55 passed; 0 failed` (the 54 baseline + the settings guard) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (`fmt.log`, `clippy.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = f01c5166…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=85882` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| native build | `EXIT:0` (`native-build.log`) |
| e2e default | `arrived at … in compactmachines:compact_world`; `the room lives in the compact dimension`; `store: room J6MB-5A6P-DSS8 … compactmachines:compact_world (the dimension is persisted)`; `left to 0 100 2 in minecraft:overworld`; `re-entered by command at 30008 200 30008 in compactmachines:compact_world`; Nether leg `store: room R36J-STZY-AH9Y … compactmachines:compact_world`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the room from an Overworld machine in the Overworld, which it is not` -> `FAIL: SELFTEST: expected the Overworld, but the room opened from an Overworld machine arrived in compactmachines:compact_world at 30008 200 30008` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict` 0; `check-e2e-logs.py --strict` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: headless (this agent model cannot read the exported e2e frame as an image in this session), no frames read, no visual claim

The `e2e-shots-50077047451` artifact was mirrored to `shots-50077047451/`; its one frame
(`compactmachines-soaryn-room.png`, sha256
`05f8cd817d9e35edda1345984bd7c999bdc01a9cc60798eb899fb29e495ffa7e`) was hashed and deleted
unjudged - the dimension claim is carried by the parsed assertions (`ctl state`'s `.dimension`, the
`ctl block` shell/air probes and the store line), which a frame of an identical sealed shell could
not carry anyway. Verdict text kept in `shots-50077047451/shots-verdict.txt`.

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried

The green run itself was push-triggered on the test branch: the shared GitHub API secondary limit
(403, masked by `gh-slice.sh dispatch` as "branch … not found") blocked `workflow_dispatch`, so the
docs commit was pushed without `[skip ci]` and the branch's own `on.push` triggered the workflow -
the same workflow and bytes a dispatch would run. The CircleCI state above is why no Circle attempt
was made.

**Package verdict: changed.** 0.2.7: **85,882 B**, SHA-256
`f01c516675eaa43a628dfa879c246140699dac4b6e69ebc3e18024dc6fd735b1`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2703 stays as it was).

**Coverage rows.** A room's own level -> **tested** (hosted: the arrival dimension
`compactmachines:compact_world`, the wall/air/floor/ceiling probes, the persisted store line, the
exit back to the Overworld machine, the relaunch + `/compactmachines teleport` re-entry; the
Nether-origin leg re-asserts the same level with the exit to the Nether). The compact dimension
registered at the pin -> **tested** (the level opens, generates, holds a player, and its room shell is
written there). The jar's dimension type/filler/biome (48-tall `machine_void_air`, fixed time) ->
`not ported` (next slice). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row,
the brief `var/migration/brief-slice-compactmachines-topup.md`, and the prior runs' mirrored logs.

## Top-up slice 9 (2026-12-17) - the jar's own compact_world data: the 48-tall machine_void_air level, the machine biome, and the room grid inside it (0.2.8)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the jar's own compact_world data** - the gap line is this section's Gaps row: *"Still
> missing from the jar's dimension: its own data (the 48-tall flat layer of `machine_void_air`, the
> `machine` biome, fixed time 18000, `min_y` 0 / height 48)"*. The port registers a void level with the
> Overworld's build shape; the jar carries `data/compactmachines/dimension/compact_world.json` (a flat
> generator, a 48-tall layer of `compactmachines:machine_void_air`), `dimension_type/compact_world.json`
> (height 48, min_y 0, no ceiling, fixed time 18000) and `worldgen/biome/machine.json` (FINDINGS §2).
> Tier fit: `deep` (the dimension half this slice just landed - `DimensionSettings` fields, the chunk
> generator's terrain, a carried biome). It needs one ruling first: the jar's 48-tall level cannot hold
> the room grid at y=200, so either the grid's y moves inside the jar's height (a `runtime.rs` change,
> against its byte-identical rule - decide explicitly) or the port documents the jar's shape as stale
> against its own code. Concrete in-game assertion: after the carry, `execute in
> compactmachines:compact_world run execute if block <x> <filler y> <z> compactmachines:machine_void_air
> run say` answers at a spot no room built, `ctl state`'s day time stays 18000 across `ctl wait 40`
> (fixed time), and a room still enters with its probes; `SELFTEST=1` inverts the filler assertion and
> must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured: `0.2.8` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already
at the campaign pin, **no recut** (the version moved to 0.2.8 with the product change below).
Registry state re-read at the gate with `gh` (the brief's snapshot was stale): GitHub entry `main`
head is **0.2.7** (versions 0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2703** `Update
compactmachines 0.2.7` **MERGED 2026-12-17T19:01:10Z** (head `3b740b3`), **no open PR**, and
**0.2.8 unused** (0 occurrences in that entry). Author repo `AdLf0208/compact_machines`, branch
`test/github-actions-compactmachines`; `.circleci/config.yml`, `README.md`, `RECEIPT.md`,
`CONTENT.md` and `notes.md` present on it. CircleCI: the token is invalid (HTTP 401; the `/me` probe
fails, `~/.cache/gh-slice/circle-ok.json` = `{"ok":"bad"}`) and its last e2e failed in the
environment step "Pin facts / e2e root layout / env file" (exit 1; pipeline
`b23e0b7e-8563-468d-b84c-6d31e5b52be1`, workflow `a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5`), so the
slice dispatched hosted with `--backend github`. `check-skills.py --brief` PASS. Gate log:
`../_shared/evidence/compactmachines/jarworld-gate.log`.

**Pin surfaces re-derived at the gate.** `DimensionSettings` has `min_y`/`height`/`logical_height`,
`has_skylight`/`has_ceiling`, `generator`, `biome` (with `BiomeSourceKind::Fixed`),
`has_fixed_time`, `day_cycle` and the bed/raid gameplay fields
(`horizon-mod-vocab/src/world/dimension.rs:92-260`); `ChunkGenerator`/`ChunkAccess` let a mod write
its terrain (`horizon-mod-vocab/src/world/chunk_generator.rs`); `Registrar::register_chunk_generator`
and `register_dimension` exist. The game's `DimensionFacts` carries only `has_fixed_time` (a flag)
plus `default_clock`/`timelines` - 26.3 has **no numeric fixed_time**
(`horizon-world/src/dimension_type.rs:111`), so the jar's 18000 maps to the flag plus
`day_cycle = "none"`. `execute if biome` is implemented
(`game/administration/commands/execute.rs:1192`, reading the loaded chunk's biome cells);
`/locate biome` reads `EndState::locator` (`commands/mod.rs:3903`) and found no biome in the hosted
run (recorded below).

**The room-grid y ruling (explicit decision).** The jar's dimension type is **48 tall** (`min_y` 0,
`height` 48, `logical_height` 48, read from `data/compactmachines/dimension_type/compact_world.json`
in the jar) and its generator is 48 layers of `machine_void_air`
(`data/compactmachines/dimension/compact_world.json`); the port's grid was at y=200, outside it. The
two options were (a) move the grid inside the jar's height - a `src/runtime.rs` change, against the
port's "runtime.rs is byte-identical" habit - or (b) keep y=200 and document the jar's shape as
stale. Ruling: **(a)**. The jar's own room code is the evidence: `RoomRegistrarData.getNextBoundaries`
(`neoforge-main/src/main/java/dev/compactmods/machines/room/RoomRegistrarData.java:55-59`, commit
`83eaf43a`, fetched and read at the gate) takes the region centre with y=0
(`MathUtil.getCenterWithY(region, 0)`) and then
`AABBAligner.floor(template.getZeroBoundaries().move(floor), 0)` - the shell bottom is y=0 and the
interior floor y=1. The jar's 48 is therefore not stale against its own code; y=200 was this port's
deviation. `ROOM_BASE` is now `[30_000, 1, 30_000]`: the interior floor y=1, the shell floor y=0, and
the tallest (soaryn) shell y=0..46 inside height 48. The port's `AGENTS.md` byte-identity sentence was
updated with the ruling.

**Landed subset.** `data/` (the jar's `machine_void_air` declared from the air template - invisible,
no item - and its `worldgen/biome/machine.json` carried with the 26.3 dialect fix `carvers: {}` ->
`[]`), `src/support.rs` (the `CompactGenerator` that fills the level with `machine_void_air`,
`compact_settings()` with the jar's dimension-type fields, `machine_void_air` in the air-like set a
room's site accepts, the generator and dimension registration), `src/runtime.rs` (`ROOM_BASE` y=1
with its geometry test), `horizon-mod.toml` 0.2.8 and the description, `README.md`, the hosted-built
package, and `tools/e2e.sh`:

- the new final phase: in a column no room built (`30002,30002`), `machine_void_air` at y=0 and y=47
  and nothing at y=48 (the 48-tall layer; the `if block` reply is parsed so an error echo never
  counts as a match);
- `execute if biome` at the room's spawn matches `compactmachines:machine` and **not**
  `minecraft:plains` (the differential); `/locate biome` replies are recorded - they find nothing,
  even plains, at this pin;
- the `day_time` readback is recorded, not asserted (the pin has no numeric fixed_time and the
  readback was absent at that read);
- the room grid inside the level: re-entered by command, spawn y=1, shell floor y=0, wall 4 east,
  interior air 3 east, ceiling y=8;
- `SELFTEST=1` now inverts **this** filler assertion (the compact-dimension assertion's inversion was
  removed - it was proved in run 50077047451), so the inverted leg reaches and fails the new
  assertion instead of stopping earlier.

**Verification (hosted Tier G, run 50157786761, conclusion success, `ROUTE_DECISION backend=github
kind=full override=--backend`, branch `test/github-actions-compactmachines` @ `cdcb0ab`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `55 passed; 0 failed` (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = ffa6ec8d…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=88005` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| e2e default | `machine_void_air fills y=0..47, and y=48 is outside the level`; `execute if biome 30008 1 30008 compactmachines:machine: matched`; `… minecraft:plains: not matched (the differential)`; `re-entered at 30008 1 30008 in compactmachines:compact_world`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the compact level to be plain air at y=47, which the jar's machine_void_air layer is not` -> `FAIL: SELFTEST: expected plain air at y=47, but the jar's 48-tall machine_void_air layer is there` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict` 0; `check-e2e-logs.py --strict` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

An earlier run of the same harness, **50143479978**, was also green (same PASS/SELFTEST lines), but the
branch it built had been re-cut from `main` by `gh-slice.sh prepare`, which does not copy `README.md`,
so its package packed the stale README and `verify-sdk-package.py` answered `differs: README.md -
rebuild from the final tree`. Per the 2026-12-17 ruling the README was committed to the test branch and
the hosted workflow re-run (no host-side rebuild); 50157786761 is the record above.

Visual: screenshots read-open 2 frame(s), sha256 295eb7b64d84dc5f44cc7edba17c1d9f0eae21361bb3e1f15c5703ca2cd01b7b 26743d5110c76a3384c65e1bb39340e74e66b4fef9aebbf0d92064be9449ca9f, verdict recorded, PNGs deleted

Both frames (`e2e-shots-50143479978` and `e2e-shots-50157786761`) are the soaryn room from its spawn,
read-open against the parsed assertions: a wide flat floor of the dark shell block underfoot, the shell
walls far away on every side (the magenta band of the soaryn template's #7B2FBE colour), no breach and
no missing wall, with the room's own chat lines in frame (`Internal Size: 45 x 45 x 45 …`, `Machine at
30008 1 27960 is bound to a 45x45x45 size room …`). They are consistent with the parsed assertions -
no discrepancy. One frame cannot measure 45 blocks, so the size line and the wall/air probes remain the
assertion. Verdicts in `../_shared/evidence/compactmachines/shots-50143479978/shots-verdict.txt` and
`shots-50157786761/shots-verdict.txt`; the PNGs were deleted locally after the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried (the Circle token is HTTP 401 at the gate and its last e2e failed in the environment step, both recorded above)

**Package verdict: changed.** 0.2.8: **88,005 B**, SHA-256
`ffa6ec8db6ed4050025ab84f323ce59773f57ba91dcb670611f9b7bc6e0a4734`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; no PR was opened or touched).

**Coverage rows.** The jar's compact_world data -> **tested** (hosted: the 48-tall `machine_void_air`
layer at y=0/47 with y=48 outside, the `machine` biome by `execute if biome` with the plains
differential, the room grid at y=1 with its floor/ceiling probes). The numeric fixed time 18000 ->
**not expressible at the pin** (`has_fixed_time` is a flag; the `day_time` readback is recorded, not
assertable). `/locate biome` -> **recorded** (the pin's `LocateCommand` finds no biome in the hosted
run). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row,
the brief `var/migration/brief-slice-compactmachines-topup.md`, the jar's dimension files, the
upstream `RoomRegistrarData.java`, and the prior runs' mirrored logs.

## Top-up slice 10 (2026-12-18) - the jar's per-template floor block: farming's grass_block in its room (0.2.9)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the jar's per-template floor block, carried into the room** - the gap line is this file's
> Slice boundary: *"the room generator's structures/floors beyond the shell"*. The jar's template data
> declares a floor for `farming` (`"floor": {"Name": "minecraft:grass_block", "Properties": {"snowy":
> "false"}}`, `data/compactmachines/datapacks/basic_templates/.../room_templates/farming.json`; the
> other seven declare none), and the port's shell writes `solid_wall` for every floor. Tier fit:
> `deep` port's room half (the shell build and the template table; no new hook). Concrete in-game
> assertion: enter a `farming` machine, and `execute if block <x> <interior floor y> <z>
> minecraft:grass_block run say` answers at the spawn column while the `normal` room's same position
> answers `compactmachines:solid_wall` (the differential), with the spawn still standing on that
> floor; `SELFTEST=1` inverts the farming expectation to `solid_wall` and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.8` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` -
already at the campaign pin, **no recut** (the version moved to 0.2.9 with the product change below).
Registry state re-read at the gate with `gh`: GitHub entry `main` head is **0.2.7** (versions
0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update compactmachines 0.2.8` is
**OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`, head `a101b66`), and **0.2.9 was
unused** (0 occurrences in that entry). Author repo `AdLf0208/compact_machines`, branch
`test/github-actions-compactmachines` resolved (its head at the gate was the 0.2.8 record commit
`f6faffa`); `.circleci/config.yml`, `README.md`, `RECEIPT.md`, `CONTENT.md` and `notes.md` present on
it. CircleCI: the token is invalid (HTTP 401; `/me` fails, `~/.cache/gh-slice/circle-ok.json` =
`{"ok":"bad"}`) and its last e2e failed in the environment step "Pin facts / e2e root layout / env
file" (exit 1; pipeline `b23e0b7e-8563-468d-b84c-6d31e5b52be1`, workflow
`a6d790af-4f77-4cfe-a1f9-e55eae0ff8a5`), so the slice dispatched hosted with `--backend github`.
`check-skills.py --brief` PASS. Gate log: `../_shared/evidence/compactmachines-floor/gate.log`.

**The jar re-derived at the gate** (the pack jar sha256
`3518f73228c6eae5829ac087e8644a8b06c8a3b494b9f411958b8d33771eade5`,
`compactmachines-neoforge-7.0.81.jar`): of the eight
`data/compactmachines/datapacks/basic_templates/data/compactmachines/compactmachines/room_templates/*.json`,
only `farming.json` declares `"floor": {"Name": "minecraft:grass_block", "Properties": {"snowy":
"false"}}`; `normal.json` (and the other six) declare only `color` + `dimensions`. Upstream semantics
re-read at commit `83eaf43a` (`core-api/.../room/template/RoomTemplate.java:39`,
`core-api/.../api/CompactMachines.java:168`): `RoomTemplate.optionalFloor` is written over
`BlockSpaceUtil.getWallBounds(innerBounds, Direction.DOWN)`, and a template with a floor also moves
its default spawn up one. The port already puts the feet on the interior floor (recorded deviation),
so the spawn stands on the carried floor.

**Landed subset.** `src/runtime.rs` (`Template::floor()` - farming `minecraft:grass_block`, the other
seven `None`; `RoomBox::is_floor()` - the layer under the interior across its footprint; two unit
tests), `src/support.rs` (`room_state` carries the template; `build_shell` resolves the template's
floor block state and writes it on the interior floor layer instead of `solid_wall`, the other
templates unchanged; a declared floor the world cannot resolve fails the step and retries),
`horizon-mod.toml` 0.2.9 + description, `README.md`, `CONTENT.md`, the hosted-built package, and
`tools/e2e.sh`:

- a new final phase: a fresh `farming` machine placed at `4 100 0` and entered with the PSD; the
  spawn is asserted at `y=1` (feet on the floor) and the block at the spawn column's interior floor
  (`y=0`) is `minecraft:grass_block`;
- the differential: `/compactmachines teleport <normal room code>` and the same position (spawn
  column, interior floor) is `compactmachines:solid_wall` - the normal template declares no floor;
- `SELFTEST=1` now inverts **this** floor assertion (expects `solid_wall`; the filler inversion was
  removed - it was proven in run 50157786761), with the `(selftest, must fail)` marker the hosted
  SELFTEST leg greps.

The subset is honest: the jar's floor is applied by the port to the interior footprint at the
interior floor layer (upstream's DOWN wall-bounds stream is the same visible floor), and a room that
was already built keeps its floor (`built` is persisted; no rebuild). The jar's `structures` half of the generator is `not ported`: the jar carries no structure templates (0 `.nbt` files) and no basic template declares one.

**Red-first (hosted).** The farming phase was added before the product change and run hosted: run
**50167642424** failed exactly at
`FAIL: expected minecraft:grass_block at 30008,0,28984; got compactmachines:solid_wall` + `EXIT:1`
(ladder green), against the previous 0.2.8 package. Its red e2e log is mirrored in
`../_shared/evidence/github-actions-probes/compactmachines/run-50167642424/`.

**Verification (hosted Tier G, run 50192891430, conclusion success, `ROUTE_DECISION backend=github
kind=full override=--backend` (route said sengi), branch `test/github-actions-compactmachines` @
`226562b`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `57 passed; 0 failed` (the 55 baseline + the two floor tests) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 0c547b88…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=89035` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| e2e default | `farming arrived at 30008 1 28984 in compactmachines:compact_world`; `block(30008,0,28984) = minecraft:grass_block: ok`; `the farming template's floor block is under the spawn, and the spawn stands on it`; `normal re-entered by command at 30008 1 30008 in compactmachines:compact_world`; `the normal template declares no floor: the same position is the shell block`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the farming room's floor to be solid_wall, which the jar's grass_block floor is not` -> `FAIL: expected compactmachines:solid_wall at 30008,0,28984; got minecraft:grass_block` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict` 0; `check-e2e-logs.py --strict` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 dd045bbe62334c223ba71d4f854906102ddb232623c88d7970355533a05b1f9a, verdict recorded, PNGs deleted

The frame (`e2e-shots-50192891430`, mirrored to `../_shared/evidence/compactmachines/shots-50192891430/`) is the soaryn room from its spawn: a wide flat floor of the shell block underfoot, the magenta soaryn wall band far away on every side, no breach; the chat lines in frame name the room `Z1MF-HNWS-88RX`, `Internal Size: 45 x 45 x 45` and the device line (`max_allowed_depth = 5, allow_loops = true, entries = 1`). Consistent with the parsed assertions - no discrepancy. The harness screenshots the soaryn room only, so the farming floor claim is not in the frame; it is carried by the `ctl block` probes and the inverted SELFTEST. The red run's frame (sha256 `6bbba5cd…`) was read-open the same way. Verdicts in both `shots-verdict.txt` files; the PNGs were deleted locally after the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried (the Circle token is HTTP 401 and its last e2e failed in the environment step, both recorded at the gate)

**Package verdict: changed.** 0.2.9: **89,035 B**, SHA-256
`0c547b889c12ae67d3c9b26932319f11afe64781f86efbbeddaf11616522bd3b`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** The jar's per-template floor block -> **tested** (hosted farming phase: the
`grass_block` at the spawn column's interior floor, the spawn standing on it, the normal-room
differential `solid_wall`, the inverted SELFTEST leg). The `snowy=false` property -> written as the
block's default state (the jar's declared state is the default). The jar's `structures` half of the
room generator -> `not ported` (the jar carries no structure templates and no basic template declares
structures). A room built before 0.2.9 -> `not ported` (its floor stays as built: `built` is
persisted and the shell is never rebuilt). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/tools/LOCAL-BUILD-GUARD.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the brief `var/migration/brief-slice-compactmachines-topup.md`, the jar's room_templates, the upstream `RoomTemplate.java`/`CompactMachines.java`, and the prior runs' mirrored logs.

## Top-up slice 11 (2026-12-19) - out-of-bounds damage in the compact level (0.2.10)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **out-of-bounds damage in the compact level** - the gap line is this file's Gaps row *"OOB
> damage and teleport veto"* (the damage half; the veto stays blocked on the listen-only
> `entity_teleport`). Tier fit: `deep` port's room half (a room-boundary rule over a player's tick and
> incoming damage; no new dimension surface). Concrete in-game assertion: in `compactmachines:compact_world`
> `/tp` the player to a spot outside the room's shell (machine_void_air, no room), `ctl wait 60`, and
> assert `ctl state`'s health dropped; the control inside the room keeps its health across the same
> wait; `SELFTEST=1` inverts the outside expectation (health unchanged) and must end `EXIT:1`. The
> brief re-derives the jar's exact rule (the gamerule and the damage amount) from the upstream source
> before implementing it.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.9` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` -
already at the campaign pin, **no recut** (the version moved to 0.2.10 with the product change).
Registry state re-read at the gate with `gh`: GitHub entry `main` head is **0.2.7** (versions
0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update compactmachines 0.2.9` is
**OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`, head `611af14`), and **0.2.10 was
unused** (0 occurrences in that entry). Delivered package at the gate: **89,035 B**, sha256
`0c547b889c12ae67d3c9b26932319f11afe64781f86efbbeddaf11616522bd3b` (0.2.9). Author repo
`AdLf0208/compact_machines`. CircleCI: the token is invalid (HTTP 401) and its last e2e failed in the
environment step, so the slice ran hosted with GitHub primary. Gate log:
`../_shared/evidence/compactmachines-oob/gate.log`.

**The jar's rule, re-derived at 83eaf43a** (the jar's source commit, read from the public
`ports/_shared/upstream/compactmachines` clone fetched by full sha): `VoidAirBlock.entityInside`
runs server-side, in the compact level only, for a `ServerPlayer`. With `CMGameRules.DAMAGE_OOB_PLAYERS`
(the jar's `compactmachines.damage_oob`, **default true**), `tryDamagingAdventurousPlayer` returns
early for **creative or spectator**, adds `CONFUSION` (nausea), `MOVEMENT_SLOWDOWN` (slowness) and
`BLINDNESS` for `5 * 20` ticks each **only when the player has no confusion**, and then, while
`getHealth() > 1`, hurts for `getHealth() - 1` with `damageSources().fellOutOfWorld()`
(`minecraft:out_of_world`) - so a player is left on half a heart, never killed by it. The same handler
then calls `PlayerUtil.handlePlayerMaybeEscaped`, which teleports the player to their respawn point
(or the Overworld spawn) unless the game mode's `allow_survival_oob` / `allow_creative_oob` /
`allow_spectator_oob` rule allows them; that escape half is **not** in this slice (the teleport-veto
area) and no rule for it is registered.

**Landed subset.** `src/runtime.rs` (`DAMAGE_OOB_DEFAULT`, `OOB_EFFECT_TICKS`, `OOB_EFFECTS`,
`oob_damage(health)` and `oob_damages(in_void_air, exempt_game_mode, damage_rule)`, each with its
test - both were already in the tree from the interrupted session that started this slice: hosted
unit red **50275634083** (57 passed, 2 failed, exactly those two) then green **50276898997**
(59 passed)), `src/support.rs` (`DAMAGE_OOB_KEY`/`OOB_EFFECT_KEYS`): the rule
is registered in `declare` as `compactmachines:damage_oob` in the mod's own `player` category (the
jar's dot id cannot be a rule id at this pin) with default true, the three effect keys are requested,
and `player_tick` runs the rule from the player's post-tick: in `compactmachines:compact_world`,
feet block `machine_void_air`, the rule on, not creative/spectator - then the effects (only without
nausea) and the `minecraft:out_of_world` hurt for `health - 1`. `src/lib.rs` adds the
`player_tick_post` hook. Why the tick and not the block's `entity_inside`: at this pin
`BlockPart::entity_inside` has no health, game-mode or game-rule read (its event is state/pos/entity
id plus the queued writes), while the player's post-tick has all of them; both run every tick the
player is inside the block, and the feet block is exactly the filler contact. `horizon-mod.toml`
and `Cargo.toml` are **0.2.10**, `README.md` describes the rule and what remains a gap, and
`tools/e2e.sh` has the OOB phase (below).

**Red-first (hosted).** The in-game phase was pushed against the rule with no glue: run
**50419627020** (ladder success, e2e failure) failed exactly at
`FAIL: the OOB player's health did not drop with damage_oob = true: 20.0 -> 20.0` + `EXIT:1` (the
`gamerule compactmachines:damage_oob false` line was refused then: "Incorrect argument for command").
The first glue had a compile red: run **50424599018** (clippy, `-D warnings`) on
`unused import: PlayerTickPostEvent` - fixed by moving the hook body into support (`player_tick`
takes the event). The first successful ladder then found a **harness** defect: run **50425189857**
(ladder success, package built) failed at
`FAIL: damage_oob = false still damaged the OOB player: health 1.0 -> 3.3333334922790527`: the
player was teleported into the filler **before** the rule was switched off, so the ten ticks to the
read had already hurt them to half a heart, and natural regeneration then raised it. The phase now
switches the rule off **before** the move, turns `natural_regeneration` off for the phase, asserts
"no drop" (a drop being the failure) rather than equality, heals before the on leg and asserts the
jar's landing on half a heart.

**Verification (hosted Tier G, run 50427647351, conclusion success, `ROUTE_DECISION backend=github
kind=full`, branch `test/github-actions-compactmachines` @ `63da802`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `59 passed; 0 failed` (the 57 baseline + the two OOB tests) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 7bcd5648712cdcf2ba5956b4d45ce940df0ca92b73145035934787d2af08b0d6`, `BUILD_CMP=identical`, `PACKAGE_SIZE=92186` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| e2e default | `inside the room (30008 1 30008) in survival: health 20.0 -> 20.0`; `out of bounds at 30028 20 30028 in compactmachines:compact_world, standing in compactmachines:machine_void_air`; `damage_oob = false for 60 ticks at the OOB spot: health 20.0 -> 20.0`; `damage_oob = true: health 20.0 -> 1.0; effects: {"effects":{"active":[{"amplifier":0,"duration":40,"id":"nausea"},{"amplifier":0,"duration":40,"id":"slowness"},{"amplifier":0,"duration":40,"id":"blindness"}],"thrown":[]},"health":1.0}`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the OOB player's health to stay at 20.0 while damage_oob is on, which it does not` -> `FAIL: SELFTEST: expected no drop, but the OOB player's health fell from 20.0 to 1.0 (the damage rule held)` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict` 0; `check-e2e-logs.py --strict` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 7d07923a9b5dd9b0a972e3e3a9b254cc7e9506100385ca87b046943e562cfbb4, verdict recorded, PNGs deleted

The frame (`e2e-shots-50427647351`, mirrored to `../_shared/evidence/compactmachines/shots-50427647351/`)
is the soaryn room from its spawn: a wide flat floor of the shell block underfoot, the magenta
soaryn wall band far away on every side, sealed with no breach; its chat lines name the room
`1083-WW4Q-7JRV`, `Internal Size: 45 x 45 x 45` and the device line
(`max_allowed_depth = 5, allow_loops = true, after_use = do_nothing; entries = 1`), consistent with
the parsed assertions - no discrepancy. One frame cannot measure 45 blocks and the frame is not of
the OOB spot, so the out-of-bounds claim is carried by the parsed health/effect assertions and the
inverted SELFTEST leg, not by the image. Verdict in `shots-50427647351/shots-verdict.txt`; the PNG
was deleted locally after the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend for the recorded run: no other backend tried (an earlier formatting-red attempt ran on groundbox, run 50424314860)

**Package verdict: changed.** 0.2.10: **92,186 B**, SHA-256
`7bcd5648712cdcf2ba5956b4d45ce940df0ca92b73145035934787d2af08b0d6`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. The harness-red run's
package (50425189857) is the same bytes - only `tools/e2e.sh` changed after it. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** Out-of-bounds damage in the compact level -> **tested** (hosted OOB phase: the
control inside the room, the rule off with no drop, the rule on with the hurt to half a heart and the
three effects, the inverted SELFTEST leg). The escape teleport and its `allow_*_oob` rules ->
**blocked(no-teleport-veto)** for the same handler's other half (recorded, not registered);
`damage_psd_on_exit` -> **blocked(no-held-stack-write)**. Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`,
`ports/_shared/github-actions-pipeline.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, the jar, the upstream
`VoidAirBlock.java`/`CMGameRules.java`/`PlayerUtil.java` at `83eaf43a`, and the prior runs' mirrored
logs.

## Next slice

Family: **the escape teleport half of the out-of-bounds handler** - the gap line is this section's
coverage row *"The escape teleport and its `allow_*_oob` rules -> blocked(no-teleport-veto)"*: the
jar's `PlayerUtil.handlePlayerMaybeEscaped` teleports a player found in the filler to their respawn
point (or the Overworld spawn) unless the game-mode's rule allows them, with
`allow_survival_oob` false but `allow_creative_oob`/`allow_spectator_oob` true by default. This is a
mod-initiated move (`EntityRef::teleport_to_level`), not the veto (cancelling someone else's
teleport), which stays blocked on the listen-only `entity_teleport`. Tier fit: `deep` port's room
half (a player-position write from the tick; three more rules). Concrete in-game assertion: in the
compact level set `/spawnpoint` to a known Overworld spot, put a survival player in the filler with
`compactmachines:allow_survival_oob false`, `ctl wait 20`, and assert `ctl state` position is that
spot in `minecraft:overworld` while a creative player stays in the filler and a survival player with
the rule true stays too (the two differentials); `SELFTEST=1` inverts the survival escape and must
end `EXIT:1`. The OOB damage phase must set `allow_survival_oob true` (or run after the escape
phase's differential) once the escape exists, or it would be teleported out before its damage
assertions.


## Top-up slice 12 (2026-12-19) - the escape teleport half of the OOB handler (0.2.11)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the escape teleport half of the out-of-bounds handler** - the gap line is this section's
> coverage row *"The escape teleport and its `allow_*_oob` rules -> blocked(no-teleport-veto)"*: the
> jar's `PlayerUtil.handlePlayerMaybeEscaped` teleports a player found in the filler to their respawn
> point (or the Overworld spawn) unless the game-mode's rule allows them, with
> `allow_survival_oob` false but `allow_creative_oob`/`allow_spectator_oob` true by default. This is a
> mod-initiated move (`EntityRef::teleport_to_level`), not the veto (cancelling someone else's
> teleport), which stays blocked on the listen-only `entity_teleport`. ... `SELFTEST=1` inverts the
> survival escape and must end `EXIT:1`. The OOB damage phase must set `allow_survival_oob true` (or
> run after the escape phase's differential) once the escape exists, or it would be teleported out
> before its damage assertions.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.10` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…`
- already at the campaign pin, **no recut** (the version moved to 0.2.11 with the product change
below). Registry state re-read at the gate with `gh`: GitHub entry `main` head is **0.2.7**
(versions 0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update compactmachines 0.2.10`
is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`, head `d6e91c6`), and **0.2.11 was
unused** (0 occurrences in that entry). Delivered package at the gate: **92,186 B**, sha256
`7bcd5648…b0d6` (0.2.10). Author repo `AdLf0208/compact_machines`; the test branch head at the gate
was `63da802`. No live owner (no `compactmachines` entry in the active-jobs registry). CircleCI: the
token is still HTTP 401, so GitHub was primary. Gate log:
`../_shared/evidence/compactmachines-escape/gate.log`.

**The jar's rule, re-derived at the gate** (source clone `ports/_shared/upstream/compactmachines`,
read in place; the three files are byte-identical at `83eaf43a`, the commit the findings name, and at
the clone's head `9353542`): `VoidAirBlock.entityInside` runs the damage half when
`CMGameRules.DAMAGE_OOB_PLAYERS` is on, then **always** calls
`PlayerUtil.handlePlayerMaybeEscaped(player, rules)`: it picks the game mode's rule (ADVENTURE and
SURVIVAL -> `allow_survival_oob` default **false**; CREATIVE -> `allow_creative_oob` default
**true**; SPECTATOR -> `allow_spectator_oob` default **true**) and, when the rule is off, calls
`teleportPlayerToRespawnOrOverworld`: the level is the respawn dimension (Overworld when the game has
no such level), the position is the centre of that level's shared spawn, replaced by the centre of
the player's respawn position when they have one, and `changeDimension` moves them. **Reading
recorded:** with no respawn point, vanilla's `getRespawnDimension` is the player's current level, so
the jar would re-place them at the compact level's own spawn; the port teleports to the
**Overworld** spawn instead, the documented intent ("respawn point or the Overworld spawn"), because
the compact spawn is inside the filler and would re-trigger every tick. The port passes feet
coordinates (block centre x/z), the port's teleport convention, not the jar's `atCenterOf` y+0.5.

**Landed subset.** `src/runtime.rs` (`OobMode`, `EscapeRules` with the jar's defaults,
`EscapeRules::allows`, `oob_escapes` - one new unit test, 60 total), `src/support.rs` (`OobMode`
from `GameMode` (adventure shares survival's rule), `rule_bool`, the escape half of `player_tick`
after the damage half, `escape_player` - respawn point with its dimension, else the Overworld
spawn, via `EntityRef::teleport_to_level`; the three `allow_*_oob` rules registered in the mod's
`player` category with the jar's defaults), `horizon-mod.toml` 0.2.11 + description, `Cargo.toml`
0.2.11, `README.md`, and `tools/e2e.sh`:
- the OOB damage phase sets `allow_survival_oob true` first (the escape would otherwise move its
  player before the damage assertions) and its `SELFTEST` inversion moved to the new phase;
- a new final phase: `/spawnpoint` in the Overworld at `12 100 4`, then into the filler column -
  survival with `allow_survival_oob = false` arrives at `12 100 4` in `minecraft:overworld`;
  a creative player (`allow_creative_oob = true`) stays at `30028 20 30028` in
  `compactmachines:compact_world`, and so does a survival player with the rule true (the two
  differentials); `SELFTEST=1` inverts the survival escape.

**Red-first (hosted).** The unit test was pushed against stubs (`todo!()` in `allows`): the first
attempt, run **50432441072**, was a compile red (`E0015` - a formatting `todo!` is not const; the stub
lost its `const`), superseded; run **50432885492** (groundbox) then failed exactly at the new test -
`59 passed; 1 failed`, `the_oob_escape_follows_the_game_modes_own_rule` panicking
`not yet implemented: RED: the survival escape rule` - with the e2e job skipped (`needs: ladder`).
The in-game assertion's fail-capability is the inverted SELFTEST leg below.

**Harness defects the runs found (fixed).**
1. Run **50433715953** (push-triggered) failed `cargo fmt --check` (`EXIT:1`) on six hunks of the new
   code: hand-written compact lines where rustfmt's default widths (60/18) break them. Fixed by
   applying rustfmt's exact diff (the log is the formatter's own output; no local rustfmt ran - the
   host-side toolchain guard forbids it).
2. Run **50434226955** (ladder success, e2e failure) failed in the OOB damage phase:
   `damage_oob = true: health 1.0 -> 1.0` + `FAIL: the OOB player's health did not drop with
   damage_oob = true: 1.0 -> 1.0`. The "before" health `h4` was read *after* the rule went on, so a
   server tick between the command and the read already dealt the `health - 1` hurt. The harness now
   reads `h4` before switching the rule on (`d3ef150`).

**Verification (hosted Tier G, run 50437144676, conclusion success; push-triggered on
`test/github-actions-compactmachines` after the shared REST secondary limit refused
`workflow_dispatch` - the earlier dispatch run 50432441072 carried
`ROUTE_DECISION backend=github kind=full` and the same workflow and bytes; branch head `d3ef150`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `60 passed; 0 failed` (the 59 baseline + the escape test) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (`fmt.log`, `clippy.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = a05d2763…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=94646` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `survival, allow_survival_oob = false: 12 100 4 in minecraft:overworld`; `creative, allow_creative_oob = true: 30028 20 30028 in compactmachines:compact_world`; `survival, allow_survival_oob = true: 30028 20 30028 in compactmachines:compact_world`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the survival player to stay in the filler, which allow_survival_oob = false does not allow` -> `FAIL: SELFTEST: expected the player to stay in the compact level, but the escape moved them to minecraft:overworld at 12 100 4 (the survival rule held)` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict` 0; `check-e2e-logs.py --strict` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 ce9aa79f67e4801bb1c4ca84b4218ffb69f2e73ae87f84eac00b0042617acdd2, verdict recorded, PNGs deleted

The frame (`e2e-shots-50437144676`, mirrored to `../_shared/evidence/compactmachines/shots-50437144676/`) is the soaryn room from its spawn, read-open by the agent: the checkered shell floor underfoot, the sealed shell with the magenta soaryn band (#7B2FBE) at distance, no breach, and the chat lines naming room `8TTL-YRX8-JJ65`, `Internal Size: 45 x 45 x 45` and the device line (`max_allowed_depth = 5, allow_loops = true, after_use = do_nothing; entries = 1`) - consistent with the parsed assertions, no discrepancy. The escape claim itself is a position/dimension assertion plus its SELFTEST inversion, which a frame cannot carry. Verdict text in `shots-50437144676/shots-verdict.txt`; the PNG was deleted locally after the record.

CI: backend=github (push-triggered run 50437144676 on ubuntu-24.04 after the shared REST secondary limit refused workflow_dispatch; the earlier dispatch run 50432441072 printed ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Package verdict: changed.** 0.2.11: **94,646 B**, SHA-256
`a05d276321af2efcd84812677f1afc6a033888c3f8baa565ad335792fe1031d0`, built twice byte-identically by the
hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size verification;
`cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an **Update** of the
existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** The escape teleport and its `allow_*_oob` rules -> **tested** (hosted escape phase:
the survival escape to the respawn point with the dimension asserted, the creative differential, the
survival-with-rule-true differential, the inverted SELFTEST leg; unit test for the mode -> rule
mapping). The teleport **veto** (cancelling another mod's teleport) -> still `blocked(listen-only
entity_teleport)`: this slice is the mod's own move, not the veto. The jar's other call site of the
same function, `PlayerEventHandler.onPlayerJoinedServer` (a player who joins already out of bounds) ->
`not ported` (the same rule; the filler handler is the one this slice ports). `damage_psd_on_exit` ->
still `blocked(no-held-stack-write)`. Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row,
the brief `var/migration/brief-slice-compactmachines-topup.md`, the jar, the upstream
`VoidAirBlock.java`/`PlayerUtil.java`/`CMGameRules.java` at `83eaf43a`, and the prior runs' mirrored
logs.


## Top-up slice 13 (2026-12-19) - the join-time escape half of the OOB handler (0.2.12)

**Gate (first).** The notes tail carried a `## Next slice` (abridged here; the brief carries it in full, and this section replaced it):

> Family: **the join-time escape half of the same handler** ... on join the jar checks whether a
> player in the compact dimension is outside every room and runs `handlePlayerMaybeEscaped` with the
> same `allow_*_oob` rules this slice proved from the filler handler ... Concrete in-game assertion:
> in a fresh world set `/spawnpoint` to a known Overworld spot, tp a survival player into the filler
> at `30028 20 30028` in `compactmachines:compact_world`, quit and relaunch that world, and after the
> join assert `ctl state` position is that respawn spot in `minecraft:overworld` (with
> `allow_survival_oob` false), while a creative player left there is still in the filler after the
> relaunch (`allow_creative_oob` true - the differential); `SELFTEST=1` inverts the survival
> expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.11` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…`
- already at the campaign pin, **no recut** (the version moved to 0.2.12 with the product change).
Registry state re-read at the gate with `gh`: GitHub entry `main` head is **0.2.7** (versions
0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update compactmachines 0.2.11` is
**OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`, head `b1a5511`), and **0.2.12 was
unused** (0 occurrences in that entry). Delivered package at the gate: **94,646 B**, sha256
`a05d2763…31d0` (0.2.11). Author repo `AdLf0208/compact_machines`; no live owner (no
`compactmachines` entry in the active-jobs registry or active runs). The GitHub queue was saturated,
so the dispatch admission refused `workflow_dispatch` (`circuit-open: queue-stalled`), and every
recorded run is push-triggered on `test/github-actions-compactmachines`. Jar kept as evidence:
`ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar` (684,420 B, `PlayerEventHandler`,
`PlayerUtil` and `VoidAirBlock` classes present).

**The jar's rule, re-derived at 83eaf43a** (read in place in the public
`ports/_shared/upstream/compactmachines` clone): `PlayerEventHandler.onPlayerJoinedServer`
(`PlayerEvent.PlayerLoggedInEvent`) acts for a `ServerPlayer` in the compact dimension only: it
finds the room by chunk; **no room** -> `PlayerUtil.handlePlayerMaybeEscaped`; a room but the
player's bounding box does not intersect `room.boundaries().innerBounds()` -> the same call; else it
sets `CURRENT_ROOM_CODE`/`CURRENT_ROOM_DEBUG_INFO` on the player. The helper is the one the filler
handler runs: the game mode's `allow_survival_oob` (survival and adventure, default false),
`allow_creative_oob` (default true) or `allow_spectator_oob` (default true), and
`teleportPlayerToRespawnOrOverworld` when the rule is off.

**Landed subset.** `src/runtime.rs` (`oob_join_escapes(in_a_room, mode, rules)` - outside a room
and the mode's rule off - one new unit test, 61 total), `src/support.rs` (`escape_rules` factored
out of `player_tick`, shared by the new `player_logged_in`: in the compact level, the feet position
looked up in the registry (`Store::room_at`); outside every room, the same mode -> rule decision,
then the same `escape_player`), `src/lib.rs` (`player_logged_in` hook), `horizon-mod.toml` 0.2.12 +
description, `Cargo.toml` 0.2.12, `README.md`, `CONTENT.md`, and `tools/e2e.sh`:
- the room lookup is the feet block inside a room's interior, the port's registry question, where
  the jar asks whether the bounding box intersects the inner bounds (recorded);
- the jar's attachment half (`CURRENT_ROOM_CODE`/`CURRENT_ROOM_DEBUG_INFO`) is not ported: the
  port keeps no player attachment, so only the escape half is here.
- a new final phase relaunches the world three times from a **water column** outside every room
  (the OOB column, non-filler feet block, so the per-tick handler cannot act on it; a plain filler
  spot would be escaped by the tick handler even without the join hook, so it could not fail):
  survival with `allow_survival_oob = false` joins and lands on the respawn point `12 100 4` in the
  Overworld, while a creative player and a survival player with the rule true stay in the compact
  level after their own relaunches.

**Red-first (hosted).** Run **50442762716** was a `cargo fmt --check` red on the new test's
hand-formatted asserts (superseded). Run **50444743334** was the real red: `60 passed; 1 failed`,
`the_join_escape_runs_only_outside_a_room_and_only_when_the_mode_is_not_allowed` panicking
`not yet implemented: RED: the join-time escape`, with the e2e job skipped (`needs: ladder`).

**Harness defects the runs found (fixed).**
1. Run **50445611147** (ladder success, package built) failed
   `FAIL: no shell block above the room spawn (y=49 is minecraft:air)`: `ctl block` reads the
   **player's current dimension**, and the phase scanned while the player stood in the Overworld.
   The phase now stands in the compact level before reading the column.
2. Run **50447612280** failed `FAIL: the player left the shell before the relaunch: 30008 6 30008`:
   a player embedded in the shell is pushed out into the filler by the game's collision, which
   would let the per-tick handler confound the join leg. The phase was redesigned around a water
   column (a non-filler block that supports the player, no push-out): the tick handler's
   `machine_void_air` check cannot match, so only the join call site can move the player.

**Verification (hosted Tier G, run 50449651141, conclusion success, branch head `427979f`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `61 passed; 0 failed` (the 60 baseline + the join test), `EXIT:0` (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 7df7a55b31bde20f400d59f05f1f26614adb4ebaba29ae18e8eaf0c5a91c0758`, `BUILD_CMP=identical`, `PACKAGE_SIZE=95919` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| e2e default | `placed in the water column at 30028 25 30028 (outside every room, not the filler)`; `after the relaunch, survival with allow_survival_oob = false: 12 100 4 in minecraft:overworld`; `after the relaunch, creative with allow_creative_oob = true: 30028 23 30028 in compactmachines:compact_world`; `after the relaunch, survival with allow_survival_oob = true: 30028 23 30028 in compactmachines:compact_world`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | the run's inversion is the filler phase's (the join phase is after it): `(selftest, must fail) expecting the survival player to stay in the filler, which allow_survival_oob = false does not allow` -> `FAIL: SELFTEST: expected the player to stay in the compact level, but the escape moved them to minecraft:overworld at 12 100 4 (the survival rule held)` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict` 0; `check-e2e-logs.py --strict` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 d50708d07dafd1604cbafdff8afab918adafcad73796dfc7755bf2c8110e8efc, verdict recorded, PNGs deleted

The frame (`e2e-shots-50449651141`, mirrored to `../_shared/evidence/compactmachines/shots-50449651141/`)
is the soaryn room from its interior, read-open by the agent: the wide dark checkered shell floor
underfoot, the magenta soaryn wall band (#7B2FBE) at the right, no breach, and chat lines naming room
`LW9V-MW2D-37BF`, `Internal Size: 45 x 45 x 45`, the machine at `30008 1 27960` bound to that room,
and the device line (`max_allowed_depth = 5, allow_loops = true, after_use = do_nothing; entries = 1`)
- consistent with the parsed assertions, no discrepancy. The join claim itself is a
position/dimension assertion and its differentials, which a frame cannot carry. Verdict in
`shots-50449651141/shots-verdict.txt`; the PNG was deleted locally after the record.

CI: backend=github (ROUTE_DECISION backend=github kind=full printed by the dispatch attempt, which the queue admission then refused - circuit-open, GH queued backlog; the recorded runs are push-triggered on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.12: **95,919 B**, SHA-256
`7df7a55b31bde20f400d59f05f1f26614adb4ebaba29ae18e8eaf0c5a91c0758`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** The jar's join-time call site (`PlayerEventHandler.onPlayerJoinedServer`) ->
**tested** (hosted join phase: survival escaped to the respawn point, creative and survival-with-
rule-true stayed after their relaunches; unit: the outside-a-room x mode-rule decision). The room
attachment half of that handler (`CURRENT_ROOM_CODE`/`CURRENT_ROOM_DEBUG_INFO`) -> `not ported` (the
port keeps no player attachment; its client consumer, the preview screen, is not ported either).
The teleport **veto** -> still `blocked(listen-only entity_teleport)`. `damage_psd_on_exit` ->
still `blocked(no-held-stack-write)`. Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`,
`ports/_shared/github-actions-pipeline.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, the jar inventory, the upstream
`PlayerEventHandler.java`/`PlayerUtil.java`/`VoidAirBlock.java` at `9353542` (byte-identical at
`83eaf43a`), the SDK's `player_logged_in` hook declaration, and the prior runs' mirrored logs.

## Top-up slice 14 (2026-12-19) - the jar's join-time room attachment (0.2.13)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the jar's join-time room attachment** - the gap line is this section's coverage row
> *"The room attachment half of that handler (`CURRENT_ROOM_CODE`/`CURRENT_ROOM_DEBUG_INFO`) -> not
> ported"*: when a player joins inside a room the jar records the room's code and its owner/debug
> info on the player, which the preview screen and the room commands read. Tier fit: `deep` port's
> room half (player attachment data, no dimension surface). Concrete in-game assertion: extend
> `/compactmachines info` to prefer the attachment and assert that, after a relaunch inside a known
> room, it names that room's code and owner while a player outside every room gets no attachment;
> `SELFTEST=1` inverts the code expectation and must end `EXIT:1`. The SDK's typed
> `AttachmentStore` (`store`/`saved`/`decoded`) is the surface; the client preview that consumes it
> stays not ported.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.12` at `horizon = 7ec3f5b46c…` / `mixins =
e59da909…` - already at the campaign pin, **no recut** (the version moved to 0.2.13 with the product
change below). Registry state re-read at the gate with `gh`: GitHub entry `main` head is **0.2.7**
(versions 0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update compactmachines
0.2.12` is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`), and **0.2.13 was
unused** (0 occurrences in that entry). Delivered package at the gate: **95,919 B**, sha256
`7df7a55b…0758` (0.2.12). Author repo `AdLf0208/compact_machines`; no live owner (no
`compactmachines` entry in the active-jobs registry). Every run of this slice was **push-triggered**
on `test/github-actions-compactmachines` (no dispatch was needed: `prepare`'s push starts the
workflow); `gh-slice.sh route compactmachines --kind full --dry-run` printed `ROUTE_BACKEND=github`
at GH core 82 % (Groundbox at capacity, Sengi unavailable, Circle token invalid). Gate log:
`../_shared/evidence/compactmachines-attachment/gate.log`.

**The jar re-derived at the gate.** `ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar`
(684,420 B, 457 entries) carries `dev/compactmods/machines/player/PlayerEventHandler.class` and
`room/RoomHelper.class`. The source read is the public clone `ports/_shared/upstream/compactmachines`
(head `9353542`; `PlayerEventHandler.java`/`PlayerUtil.java`/`VoidAirBlock.java` byte-identical at
`83eaf43a`, the commit the findings name).

**The jar's rule, re-derived.** `PlayerEventHandler.onPlayerJoinedServer` acts for a `ServerPlayer`
in the compact dimension: no room by chunk (or a room whose inner bounds do not intersect the
player's box) runs `handlePlayerMaybeEscaped`; else it sets
`CMDataAttachments.CURRENT_ROOM_CODE` (a `String`, default null) and
`CURRENT_ROOM_DEBUG_INFO` (`RoomDebugInformation(room.code, room owner)`, default `("", NIL_UUID)`,
**synced** with a stream codec) on the player. `RoomHelper` writes the same two at room entry and the
code at exit; the client debug overlay reads the debug info (owner face + "Current Room"), and
`RoomUpgradeUIMapping` reads the code. The SDK surface is the typed `AttachmentStore`
(`store`/`saved`/`decoded`, `AttachmentType<T>`, `Holder::Player(u128)`) - re-derived at the gate in
`ports/_shared/sdk/7ec3f5b/api-source/crates/horizon-mod-runtime/src/attachments.rs` and exported by
`mod_api` (`AttachmentCodec`, `AttachmentType`, `Holder`, …).

**Landed subset.** `src/runtime.rs` (`RoomDebugInfo { code, owner }` with `from_room` - the
attachment is exactly the room the feet are in, code and owner as the store holds them - `is_set`,
and `attachment_line(code, debug)`: the readout prints the owner only when the debug info names the
same room, else `owner unknown`, never another room's owner; two unit tests), `src/support.rs`
(`CURRENT_ROOM_CODE: AttachmentType<Option<String>>` and `CURRENT_ROOM_DEBUG_INFO:
AttachmentType<RoomDebugInfo>` with NBT codecs - the jar's two attachment keys - written by
`player_logged_in` when the player joins inside a room and **removed** when they join outside every
room; `/compactmachines info` prints the attachment as its `Attachment: room <code>, owner <uuid>`
line through `attachment_line`), `horizon-mod.toml` 0.2.13 + description, `Cargo.toml` 0.2.13,
`README.md`, `CONTENT.md`, and `tools/e2e.sh`.

- The room line above the attachment line stays the feet lookup on purpose: the attachment can lag
  between a room exit and the next join (the jar's own debug info is never rewritten on exit), so
  making it the room line's only source would print a room the player is not in. The attachment
  line is the attachment's own readout, and only it can name the room a join recorded plus its
  owner.
- **Recorded deviations:** the jar's handler only touches the attachments in the compact dimension
  and never clears them, so a stale code can outlive a session; the port removes them on a join
  outside every room. `sync: false` for both - the jar syncs the debug info to the client overlay
  and the upgrade UI, and neither client consumer is ported.
- The jar's `RoomDebugInformation` stores the owner as a UUID; the port's saved form is the room
  code plus the owner's u128 as a decimal string (internal data, read back by its own codec).

**Red-first (hosted).**
1. Run **50456330075** was a `cargo fmt --check` red on three hand-formatted test lines (rustfmt's
   struct-literal width 18 and fn-call width 60); the formatter's exact diff was applied. Kept.
2. Run **50457509713** is the TDD red: `fmt EXIT:0`, `unit.log`: **61 passed; 2 failed** - exactly
   `the_join_attachment_names_the_feet_room` and
   `the_attachment_line_prints_an_owner_only_for_the_room_it_names` (stubs) - and the e2e job
   skipped by `needs: ladder`.

**Compile/harness defects the runs found (fixed).**
1. Run **50460447569**: an `E0308` compile red - `CURRENT_ROOM_CODE`'s value type is
   `Option<String>`, so `get_existing` answers `Option<Option<String>>`; the read flattens it.
2. Run **50461192023** (ladder green, package built and deployed): the e2e failed at
   `FAIL: no playerdata file in CompactMachinesDimension` - the pin keeps the player's saved file
   at `players/data/<uuid>.dat` (`PlayerDataStorage`'s directory), not `playerdata/`. The harness
   now reads that directory and asserts the attachment's owner names one of the saved player files.
3. Run **50464708083** (ladder + e2e success) still had the SELFTEST leg inverted on an *older*
   assertion (the filler escape), so this slice's assertion was not the one proven fail-capable.
   That older inversion was removed (it was proven in run 50437144676) and the final run below is
   the record.

**Verification (hosted Tier G, run 50469208245, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `74a2344`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `63 passed; 0 failed` (the 61 baseline + 2 attachment tests) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = e1baed877bf815d98d088b317193a61cce46c0134d6bfe2b9a9e7a2e45418197`, `BUILD_CMP=identical`, `PACKAGE_SIZE=99221` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `the attachment named room K1QP-VY7W-K2LY, owner 8e8319ab-741a-3bd3-89e0-64e2785069c4 (the player)`; `joined outside every room: no attachment line`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the attachment to name a room the player is not in` -> `FAIL: the attachment named room '3AHY-HH5R-H0XX', expected '0000-0000-0000' (the player joined inside 3AHY-HH5R-H0XX)` + `EXIT:1` (`e2e-selftest.log`) |

Visual: screenshots read-open 1 frame(s), sha256 ac266cd72d9d896e169661795888d73f617d5f9920130efff0fd4cd0983eab32, verdict recorded, PNGs deleted

The `e2e-shots-50469208245` artifact was mirrored to `shots-50469208245/`; the frame is the soaryn
room from its spawn, read-open by the agent: the dark checkered shell floor underfoot, the magenta
soaryn wall band (#7B2FBE) far away on the right, sealed with no breach, and chat lines naming room
`1320-124R-FVTL`, `Internal Size: 45 x 45 x 45` and the device line (`entries = 1`) - consistent
with the parsed assertions, no discrepancy. One frame cannot measure 45 blocks, and the attachment
claim is a code/owner read from the attachment (the frame predates that phase), so the text log and
the inverted SELFTEST leg carry it. The previous green run's frame
(`shots-50464708083/`, sha256 `20aa13d6…b600a`) was read-open and judged the same way. Verdicts in
both `shots-verdict.txt` files; the PNGs were deleted locally after the records.

CI: backend=github (push-triggered runs on test/github-actions-compactmachines; `gh-slice.sh route compactmachines --kind full --dry-run` printed ROUTE_BACKEND=github at GH core 82%); single backend: no other backend tried

**Package verdict: changed.** 0.2.13: **99,221 B**, SHA-256
`e1baed877bf815d98d088b317193a61cce46c0134d6bfe2b9a9e7a2e45418197`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** The join-time room attachment (`CURRENT_ROOM_CODE`/`CURRENT_ROOM_DEBUG_INFO` of
`PlayerEventHandler.onPlayerJoinedServer`) -> **tested** (hosted: after a relaunch inside a known
room the `Attachment:` line named that room and the player's uuid as its owner; a join outside every
room printed no attachment line; the inverted SELFTEST leg failed on the code expectation; unit:
`from_room` and the agreement rule of the readout). The attachment's entry/exit writes
(`RoomHelper`) -> `not ported` (next slice below). The client preview/overlay consumers -> `not
ported` (client half). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`,
`ports/_shared/github-actions-pipeline.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, the jar inventory, the upstream
`PlayerEventHandler.java`/`RoomHelper.java`/`CMDataAttachments.java`/`RoomDebugInformation.java` at
`9353542`, the SDK's `attachments.rs` and `mod_state.rs`, and the prior runs' mirrored logs.

## Next slice

Family: **the attachment's room entry/exit writes** - the gap line is this section's coverage row
*"The attachment's entry/exit writes (`RoomHelper`) -> `not ported`"*: the port sets the attachment
only on join, while the jar's `RoomHelper.teleportPlayerIntoRoom` writes both attachments at entry
and the code at exit, so after a PSD entry (no relaunch) the readout can still name the last joined
room. Tier fit: `deep` port's room half (the same attachments, no new hook - `finish_entry` and
`leave_room` already run). Concrete in-game assertion: click a machine bound to room A from the
Overworld (no relaunch) and assert `/compactmachines info` names A; enter a nested room B and assert
it names B; leave once and assert it names A again, leave again and assert no attachment line; with
`SELFTEST=1` inverting the after-exit expectation, ending `EXIT:1`.

## Top-up slice 15 (2026-12-19) - the attachment's room entry/exit writes (0.2.14)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the attachment's room entry/exit writes** - the gap line is this report's coverage row
> *"The attachment's entry/exit writes (`RoomHelper`) -> `not ported`"*: the port sets the attachment
> only on join, while the jar writes both at entry and the code at exit, so after a PSD entry (no
> relaunch) the readout can still name the last joined room. Tier fit: `deep` port's room half (the
> same attachments, no new hook - `finish_entry` and `leave_room` already run). Concrete in-game
> assertion: click a machine bound to room A from the Overworld (no relaunch) and assert
> `/compactmachines info` names A; enter a nested room B and assert it names B; leave once and assert
> it names A again, leave again and assert no attachment line; `SELFTEST=1` inverts the after-exit
> expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). `precheck-mod.py` exit 3 (already ported - a continuation, not a new dispatch). Manifest
re-measured: `0.2.13` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already at the campaign pin,
**no recut** (the version moved to 0.2.14 with the product change below). Registry state re-read at
the gate with `gh`: GitHub entry `main` head is **0.2.7** (versions 0.2.7/0.2.1/0.2.3/0.2.2, owners
`["AdLf0208"]`), PR **#2779** `Update compactmachines 0.2.13` is **OPEN** (`mergedAt` null, branch
`submit/compactmachines-0.2.8`, head `5f307c0`), and **0.2.14 was unused** (0 occurrences in that
entry). Delivered package at the gate: **99,221 B**, sha256 `e1baed87…8197` (0.2.13). Author repo
`AdLf0208/compact_machines`; no live owner (no `compactmachines` entry in the active-jobs listing).
Every run of this slice is **push-triggered** on `test/github-actions-compactmachines` (`prepare`'s
push starts the workflow); `gh-slice.sh active` at the gate showed GH_ACTIVE_JOBS=16 under the 20
limit, GH core 98 % - GitHub primary. Gate log: `../_shared/evidence/compactmachines-entryexit/gate.log`.

**The jar re-derived at the gate.** `ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar`
(684,420 B) carries `dev/compactmods/machines/room/RoomHelper.class` and
`player/PlayerEventHandler.class`. Source read in place at the public clone
`ports/_shared/upstream/compactmachines` (head `9353542`; the files are byte-identical at `83eaf43a`,
the commit the findings name): `RoomHelper.teleportPlayerIntoRoom` sets `CURRENT_ROOM_CODE`, the last
entry point and `CURRENT_ROOM_DEBUG_INFO` (the room code + the room's owner) after the dimension
change (`RoomHelper.java:72-75`); `teleportPlayerOutOfRoom` sets only the code, to
`lastHistory.roomCode()` - the room just exited (`:101`); `PlayerEventHandler.onPlayerJoinedServer`
writes both on a join inside a room (`:57-58`), and `RoomEventHandler.entityJoined` writes both when
a player entity joins the compact level (`:54-55`). A dimension change away from compact resets the
entry history but leaves the attachments (`PlayerUtil.resetPlayerHistory`, `PlayerUtil.java:24-28`).

**Landed subset.** `src/runtime.rs` (`Store::current_room` - the room at the top of a player's entry
chain, i.e. after a leave the room returned into - one new unit test, 64 total), `src/support.rs`
(`finish_entry` writes both attachments on a successful entry; `leave_room` writes them after the pop
to the parent room, or removes them when the chain is empty), `horizon-mod.toml` 0.2.14 + description,
`Cargo.toml` 0.2.14, `README.md`, and `tools/e2e.sh`:

- the exit write **names the room returned into**, where the jar keeps the exited room's code: the
  port's readout must not name a room the player is not in (its join write already follows that
  rule) - a recorded deviation, not a defect claim;
- the new final phase runs in a **fresh world** (`CompactMachinesAttachment`): the entry chain is
  per player and persisted, and the earlier phases left four entries in the old chain, which would
  confound the last exit's "no attachment". It enters a fresh `normal` machine (room A), leaves,
  re-clicks the now bound machine from the Overworld (no relaunch), nests a `tiny` machine (room B),
  then leaves once (back to A) and once more (the Overworld);
- every read is a marked info reply (`info_reply` reverses the newest-first chat buffer and reads
  from the marker to the Device line), and `SELFTEST=1` now inverts **this** phase's after-first-exit
  assertion (the join attachment inversion was removed - it was proven in run 50469208245), with the
  `(selftest, must fail)` marker the hosted leg greps.

**Red-first (hosted).**
1. Run **50474051942** was a `cargo fmt --check` red on the new test's one-line `assert_eq!`
   (rustfmt's fn-call width); the formatter's exact diff was applied. Kept.
2. Run **50475469982** is the TDD red: `fmt.log` EXIT:0, `unit.log` **64 tests, 63 passed; 1 failed** -
   exactly `the_attachment_names_the_room_the_entry_chain_is_in` panicking `an entry names the room
   entered; left: None right: Some("FQX8-G0WJ-Y23L")` (the stub `current_room` returns `None`), and
   the e2e job skipped by `needs: ladder`.

**Harness defects the first green attempts found (fixed).**
1. `ctl messages` lists chat **newest first**. The first marked read therefore scanned backwards:
   run **50476752575** (ladder green, package built and deployed) aborted silently at an unguarded
   room-line read (`EXIT:1`, no `FAIL:` in the log), and run **50480034793** failed at
   `FAIL: the info reply named no 7x7x7 room A: Internal Size: 7 x 7 x 7  DFVP-9Z4S-3Y22` (an old
   line past the marker plus a stale Device line). Fixed by reversing the chat array before the
   marker scan and guarding the code reads; an `ERR` trap now names the line and command of any
   future `set -e` abort instead of ending silently. Both red logs are kept under their run dirs.

**Queue (recorded, not a failure).** Run 50487692700 waited about an hour in the GitHub Actions queue
(34 queued campaign runs, the free tier's 20-job concurrency saturated); the watcher marked it
`queued-stalled` twice and it ran once scheduled. No re-dispatch was made.

**Verification (hosted Tier G, run 50487692700, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `1700837`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `64 passed; 0 failed`, `EXIT:0` (the 63 baseline + the chain test) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 54d00099…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=99923` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| e2e default | `room A: KYZW-86PW-4Q1T`; `entered A from the Overworld (no relaunch): the attachment named KYZW-86PW-4Q1T`; `entered the nested room B (1SL4-Q4W1-Q370): the attachment named 1SL4-Q4W1-Q370`; `left the nested room: the attachment named KYZW-86PW-4Q1T again`; `left room A: no attachment line`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the attachment after the first exit to name a room the player is not in` -> `FAIL: after leaving the nested room the attachment named '5VN9-MDPM-D65K', expected '0000-0000-0000' (the player is back in 5VN9-MDPM-D65K)` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict` 0; `check-e2e-logs.py --strict` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 dd2b00e4495c610ba2b555aed7e2a3681ec857234b664ccaf3149ab7bb815410, verdict recorded, PNGs deleted

The frame (`e2e-shots-50487692700`, mirrored to `shots-50487692700/`) is the soaryn room from its
spawn, read-open by the agent: the dark checkered shell floor underfoot, the magenta soaryn wall band
(#7B2FBE) at distance, sealed with no breach, and chat lines naming the room `TJLY-27D6-93VZ`,
`Internal Size: 45 x 45 x 45`, the `Machine at … bound to a 45x45x45 size room` line, the
`Attachment: room TJLY-27D6-93VZ, owner 96ee405a-…` line and the device line (`entries = 1`) -
consistent with the parsed assertions, no discrepancy. One frame cannot measure 45 blocks, and the
entry/exit claim is a code read plus its SELFTEST inversion, which a frame cannot carry. Verdict in
`shots-50487692700/shots-verdict.txt`; the PNG was deleted locally after the record.

CI: backend=github (push-triggered runs on test/github-actions-compactmachines; gh-slice.sh active at the gate showed GH_ACTIVE_JOBS=16 < 20, GH core 98%, so GitHub was primary); single backend: no other backend tried

**Package verdict: changed.** 0.2.14: **99,923 B**, SHA-256
`54d00099c0f46d687c0a20f33651510bdd9bac752fbc95267a78721ab856d9c0`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** The attachment's room entry/exit writes (`RoomHelper`'s entry pair, and the code at
exit) -> **tested** (hosted entry/exit phase: the entry from a bound machine with no relaunch, the
nested entry, the exit naming the parent, the last exit leaving none; the inverted SELFTEST leg;
unit: the chain read). The join-time attachment stays **tested** (0.2.13). The jar's
`RoomEventHandler.entityJoined` write -> `not ported` (next slice candidate). The client
preview/overlay consumers -> `not ported` (client half). `damage_psd_on_exit` ->
still `blocked(no-held-stack-write)`; the teleport veto -> still `blocked(listen-only entity_teleport)`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/build-slots-usage.md`,
`ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row,
the brief `var/migration/brief-slice-compactmachines-topup.md`, the jar inventory, the upstream
`RoomHelper.java`/`PlayerEventHandler.java`/`RoomEventHandler.java`/`PlayerUtil.java` at `9353542`,
the SDK's `attachments.rs` and `PlayerRef`, and the prior runs' mirrored logs.

## Next slice

Family: **the entry history is reset when the player leaves the compact dimension** - the gap line is
this section's read of the jar: `PlayerUtil.resetPlayerHistory` runs from
`RoomEventHandler.onPlayerChangedDimension` when a player changes to a level that is not compact
(the port keeps the chain: this slice's phase started with `entries = 4` from earlier phases and had
to relaunch into a fresh world). Tier fit: `deep` port's room half (the chain's lifecycle; the pin
has `hook:player_changed_dimension`, so no new API is needed). Concrete in-game assertion: enter a
room from a machine, then `/execute in minecraft:overworld run tp` the player out, and assert
`/compactmachines info`'s `Device: …; entries = 0` (and the world file's `hist` lines for that player
are gone); the differential keeps the player inside the compact level and asserts `entries = 1`.
`SELFTEST=1` inverts the reset expectation (expects 1) and must end `EXIT:1`.

## Top-up slice 16 (2026-12-19) - the entry history reset on a dimension change out of the compact level (0.2.15)

**Gate (first).** The notes tail carried the `## Next slice` quoted at the end of the previous
section (the family this section implements). Licence gate: `compactmachines: MIT  status=ported ->
dispatchable` (exit 0). Dispatch gate: `licence -> MIT: ok`; `registry -> OURS on main
(status=ported): publish an Update, never an Add` (exit 0). `precheck-mod.py` exit 0 (already
ported - a continuation). Manifest re-measured at the gate: `0.2.14` at
`horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already at the campaign pin, **no recut** (the
version moved to 0.2.15 with the product change below). Registry state re-read with `gh`: GitHub
entry `main` head is **0.2.7** (versions 0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR
**#2779** `Update compactmachines 0.2.14` is **OPEN** (`mergedAt` null, branch
`submit/compactmachines-0.2.8`), and **0.2.15 was unused** (0 occurrences in that entry).
Delivered package at the gate: **99,923 B**, sha256 `54d00099…d9c0` (0.2.14). No live owner (no
`compactmachines` entry in the active-jobs listing). Every run was **push-triggered** on
`test/github-actions-compactmachines` (`prepare`'s push starts the workflow).

**The jar's rule, re-derived at the gate** (public clone `ports/_shared/upstream/compactmachines`,
head `9353542`; byte-identical at `83eaf43a`, the commit FINDINGS names):
`RoomEventHandler.entityChangedDimensions` (`EntityTravelToDimensionEvent`): only a
`ServerPlayer`, and only when the destination level is **not** compact, runs
`PlayerUtil.resetPlayerHistory(sp)` - it removes the `LAST_ROOM_ENTRYPOINT` attachment, clears the
player's entry points from the history and saves. The pin's `player_changed_dimension` hook
reports the move after it landed, so the port runs the reset on the arrival; the effect (a fresh
chain outside the compact level) is the same.

**Landed subset.** `src/runtime.rs` (`Store::reset_history(player)` - forgets the whole entry
chain and answers whether anything was forgotten; the new unit test
`a_dimension_change_out_of_the_compact_level_forgets_the_entry_chain`, **65 total**),
`src/support.rs` (`player_changed_dimension`: a move whose destination is
`compactmachines:compact_world` is ignored - the jar's `isLevelCompact` guard - otherwise the
chain is reset and the store marked dirty so the removal reaches the file even when nothing else
changes), `src/lib.rs` (the `player_changed_dimension` hook), `horizon-mod.toml` 0.2.15 +
description, `Cargo.toml` 0.2.15, `README.md`, `CONTENT.md`, and `tools/e2e.sh`:

- a fresh `CompactMachinesReset` world: a `normal` machine is entered (`Device: …; entries = 1`,
  and the world file holds one `hist` line for the player), then a teleport **inside** the
  compact level keeps the chain (the differential: not a dimension change), then
  `execute in minecraft:overworld run tp` moves the player out: the readout is `entries = 0` and
  the world file holds no `hist` line for that player;
- `SELFTEST=1` inverts the reset expectation (expects `entries = 1` after the move out), with the
  `(selftest, must fail)` marker the hosted leg greps, so the inverted leg fails on the new
  assertion.

**Red-first (hosted).** Run **50498704533** (head `58d1b0e`) was the TDD red: `cargo test` failed
exactly at `runtime::tests::a_dimension_change_out_of_the_compact_level_forgets_the_entry_chain`
- `64 passed; 1 failed` - and the e2e job was skipped by `needs: ladder`. Then the product change
went in.

**Verification (hosted Tier G, run 50499286609, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `1b72b3a`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `65 passed; 0 failed` (the 64 baseline + the reset test) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (`fmt.log`, `clippy.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = dadb3d4a…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=100931` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| e2e default | `entered room A at 30008 1 30008 (entries = 1)`; `a teleport inside the compact level kept the chain (entries = 1)`; `left the compact level: entries = 0 and no history lines`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the entry history to survive a dimension change out of the compact level` -> `FAIL: after leaving the compact level the history readout was 'Device: max_allowed_depth = 5, allow_loops = true, after_use = do_nothing; entries = 0', expected entries = 1` + `EXIT:1` (`e2e-selftest.log`) |

Visual: screenshots read-open 1 frame(s), sha256 87fc960c59306490f08d7d892edbe43b9a4b72c16dd31aa2bf7225a0340509da, verdict recorded, PNGs deleted

The frame (`e2e-shots-50499286609`, mirrored to `shots-50499286609/`) is the soaryn room from its
spawn, read-open by the agent: the dark checkered shell floor underfoot, the magenta soaryn wall
band (#7B2FBE) far away on every side, sealed with no breach, and chat lines naming room
`53LZ-3THF-KPZD`, `Internal Size: 45 x 45 x 45`, the machine bound to that room, the
`Attachment: room 53LZ-3THF-KPZD, owner …` line and the device line (`entries = 1`) - consistent
with the parsed assertions, no discrepancy. The reset claim itself is a readout/world-file
assertion plus its SELFTEST inversion, which one frame cannot carry. Verdict in
`shots-50499286609/shots-verdict.txt`; the PNG was deleted locally after the record.

CI: backend=github (push-triggered runs on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.15: **100,931 B**, SHA-256
`dadb3d4ac996aeb1fe0a3d5b65e763654d1da530e6b1ffda7a587b6489f8e249`, built twice byte-identically
by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** The entry history's reset on a dimension change out of the compact level
(`RoomEventHandler.entityChangedDimensions` -> `PlayerUtil.resetPlayerHistory`) -> **tested**
(hosted reset phase: the entry, the in-level differential, the reset in the readout and the world
file; the inverted SELFTEST leg; unit: the chain reset). The jar's `LAST_ROOM_ENTRYPOINT`
attachment removal -> n/a (the attachment is not ported; the store's history is the entry points,
and the reset clears it). `RoomEventHandler.entityJoined`'s attachment write -> `not ported`
(next slice below). The client preview/overlay consumers -> `not ported` (client half).
`damage_psd_on_exit` -> still `blocked(no-held-stack-write)`; the teleport veto -> still
`blocked(listen-only entity_teleport)`. Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`,
`ports/_shared/github-actions-pipeline.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, the jar inventory, the upstream
`RoomEventHandler.java`/`PlayerUtil.java` at `9353542`, and the prior runs' mirrored logs.

## Top-up slice 17 (2026-12-19) - the attachment's level-join write (RoomEventHandler.entityJoined) (0.2.16)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the attachment's level-join write (`RoomEventHandler.entityJoined`)** - the gap line is
> this report's coverage row *"`RoomEventHandler.entityJoined`'s attachment write -> `not ported`"*:
> when a player entity joins the compact level (a `/tp`, a command, a dimension change), the jar looks
> the room up by chunk and sets `CURRENT_ROOM_CODE`/`CURRENT_ROOM_DEBUG_INFO`, so the readout names the
> room even though no machine was clicked and no relaunch happened; the port only writes them at
> login, entry and exit. Tier fit: `deep` port's room half (the same attachments;
> `player_changed_dimension` now exists and reports the arrival in the compact level). Concrete
> in-game assertion: in the compact level, `/tp` the player into a known room's interior (no machine
> click, no relaunch) and assert `/compactmachines info`'s `Attachment:` line names that room's code
> and owner, then `/tp` them into a second room and assert it names the second; `SELFTEST=1` inverts
> the second room's expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). `precheck-mod.py` exit 3 (already ported - a continuation, not a new dispatch). Manifest
re-measured at the gate: `0.2.15` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already at the
campaign pin, **no recut** (the version moved to 0.2.16 with the product change below). Registry state
re-read at the gate with `gh`: GitHub entry `main` head is **0.2.7** (versions 0.2.7/0.2.1/0.2.3/0.2.2,
owners `["AdLf0208"]`), PR **#2779** `Update compactmachines 0.2.15` is **OPEN** (`mergedAt` null,
branch `submit/compactmachines-0.2.8`), and **0.2.16 was unused** (0 occurrences in that entry).
Delivered package at the gate: **100,931 B**, sha256 `dadb3d4a…e249` (0.2.15). No live owner (no
`compactmachines` entry in the active-jobs listing). `gh-slice.sh active` at the gate:
GH_ACTIVE_JOBS=18 under the 20 limit - GitHub primary. Runs are **push-triggered** on
`test/github-actions-compactmachines` (`prepare`'s push starts the workflow).

**The jar's rule, re-derived at the gate** (public clone `ports/_shared/upstream/compactmachines`,
head `9353542`; `RoomEventHandler.java` byte-identical at `83eaf43a`, the commit FINDINGS names):
`RoomEventHandler.entityJoined` (`EntityJoinLevelEvent`) acts in the compact level only, for a
`ServerPlayer` joins: it finds the room by chunk and, when one is there, sets
`CURRENT_ROOM_CODE` and `CURRENT_ROOM_DEBUG_INFO` (the code + `room.getData(ROOM_OWNER)`); the
non-player branch cancels a join outside a room (recorded gap below). The pin's surface
re-derived: `player_changed_dimension` (an arrival from another level, after it landed - "Not
heard: a move within a level (`/tp` …)"), `player_teleported` (`/tp`/`/teleport`, inside the level
or into another one, with the feet after the move), `entity_join_level` (cancellable; the mob veto
half). The player's feet in the room's interior is the port's room question (`Store::room_at`), as
the join handler already uses.

**Landed subset.** `src/runtime.rs` (`Store::join_attachment(pos, dim)` - the room there as a
`RoomDebugInfo`, nothing outside every room; the new unit test
`a_level_join_attaches_the_room_at_the_arrival_and_nothing_outside_it`, **66 total**),
`src/support.rs` (`attach_at` - the level-join write shared by both hooks; `player_teleported`:
an arrival in the compact level records the room at the arrival; `player_changed_dimension`: an
arrival in the compact level does the same instead of only resetting history outside it),
`src/lib.rs` (the `player_teleported` hook), `horizon-mod.toml` 0.2.16 + description, `Cargo.toml`
0.2.16, `README.md`, `CONTENT.md`, the hosted-built package and `tools/e2e.sh`:

- a fresh `CompactMachinesJoin` world: room A is made by a machine click and room B by a nested
  machine inside A (both codes known);
- `/tp` into A's interior with no machine click and no relaunch: the `Attachment:` line names A,
  and its owner is the player's uuid (the one the join phase proved against the saved player file);
- `/tp` into B's interior (a move inside the compact level - no dimension change): the line names
  B. `SELFTEST=1` inverts that second expectation (it must still name A), so the inverted leg fails
  on the new assertion; the history-reset phase's inversion was removed (it was proven in run
  50499286609).

**Red-first (hosted).** Run **50549363123** (head `1dc7675`) is the TDD red on the harness + test
bytes with the product unchanged: `fmt.log` EXIT:0, `unit.log` **65 passed; 1 failed** - exactly
`a_level_join_attaches_the_room_at_the_arrival_and_nothing_outside_it` (the stub answered `None`) -
and the e2e job was skipped by `needs: ladder`.

**A formatter red the first green attempt found.** Run **50550380121** failed at `cargo fmt --check`
on one hunk of the new `player_teleported` (the `let pos = [...]` array, rustfmt's fn-call width);
the formatter's exact diff was applied (no host-side rustfmt ran - the guard forbids it).

**Verification (hosted Tier G, run 50551395712, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `0713dbb`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `66 passed; 0 failed` (the 65 baseline + the join test) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (0 warnings) (`fmt.log`, `clippy.log`) |
| native build | `EXIT:0` (`native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = f9394d81…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=101946` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `room A: W1KD-9RAK-0VBJ (spawn 30008 1 30008)`; `room B: NNH0-86QS-9HSM (spawn 30008 1 28984)`; `/tp into room A: the attachment named W1KD-9RAK-0VBJ`; `the attachment named room W1KD-9RAK-0VBJ, owner e8f82ad1-9b87-3fe5-b0a9-fd2e30366d97 (the player)`; `/tp into room B: the attachment named NNH0-86QS-9HSM`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the level-join attachment to still name room A after the /tp into room B` -> `FAIL: after the /tp into room B the attachment named 'VN7D-7L5T-VM2W', expected 'H0WJ-BJ4B-GZKD'` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict` 0; `check-e2e-logs.py --strict` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 eb76bf54d8942c0da5bffb924a5b9f284293ed3e58bb86cbb5ee627e835d4c74, verdict recorded, PNGs deleted

The frame (`e2e-shots-50551395712`, mirrored to `shots-50551395712/`) is the soaryn room from its
interior, read-open by the agent: the dark checkered shell floor underfoot, the magenta soaryn wall
band (#7B2FBE) at the right, sealed with no breach, and chat lines naming room `VR32-VXZL-D912`,
`Internal Size: 45 x 45 x 45`, the bound machine, the `Attachment: room VR32-VXZL-D912, owner …`
line and the device line (`entries = 1`) - consistent with the parsed assertions, no discrepancy.
One frame cannot measure 45 blocks, and the level-join claim is a code/owner read from the
attachment (the frame predates that phase), so the text log and the inverted SELFTEST leg carry it.
Verdict in `shots-50551395712/shots-verdict.txt`; the PNG was deleted locally after the record.

CI: backend=github (push-triggered runs on test/github-actions-compactmachines; `gh-slice.sh active` at the gate showed GH_ACTIVE_JOBS=18 < 20, GH core high, so GitHub was primary); single backend: no other backend tried

**Package verdict: changed.** 0.2.16: **101,946 B**, SHA-256
`f9394d8190240c753f1b9f0ebfeab712878ec8b720ba087244bbbfa2005e2ae0`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** `RoomEventHandler.entityJoined`'s attachment write -> **tested** (hosted
level-join phase: the /tp into A naming it with the player's owner, the /tp into B naming B, the
inverted SELFTEST leg; unit: the lookup inside/outside the interior and across dimensions). The
jar's non-player veto half of the same handler (a mob joining outside a room is cancelled) -> still
a recorded gap for the pre-spawn half (`FinalizeSpawn` has no hook), though the pin's cancellable
`entity_join_level` may carry the join-veto half - the next slice below. The teleport veto ->
still `blocked(listen-only entity_teleport)`. `damage_psd_on_exit` -> still
`blocked(no-held-stack-write)`. Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`,
`ports/_shared/github-actions-pipeline.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, the jar inventory, the upstream
`RoomEventHandler.java` at `9353542`, the SDK's `player_changed_dimension`/`player_teleported`/
`entity_join_level` hook declarations, and the prior runs' mirrored logs.

## Next slice

Family: **the non-player join veto of the same handler** - the gap line is this section's coverage
row *"The jar's non-player veto half of the same handler (a mob joining outside a room is
cancelled)"*: `RoomEventHandler.entityJoined`'s else branch cancels a non-player entity joining the
compact level outside every room (`evt.setCanceled(true)`), and the pin's `entity_join_level` is
cancellable (`Flow::Cancel` keeps it out, told for items, orbs, mobs and the rest). Tier fit: `deep`
port's room half (the room lookup + one cancellable hook, no dimension surface). Concrete in-game
assertion: in the compact level, `/summon minecraft:cow` at a filler spot outside every room and
assert `ctl entities 32 cow` counts 0 (the join was vetoed), while `/summon minecraft:cow` inside a
known room's interior counts 1 (the differential); `/summon minecraft:item` style entities follow the
same rule, and `/summon` inside the room is untouched; `SELFTEST=1` inverts the outside expectation
(it must count 1) and must end `EXIT:1`. The pre-spawn half (`FinalizeSpawn`/`checkSpawn`) stays a
recorded gap - no hook at the pin.

## Top-up slice 18 (2026-12-20) - the non-player join veto (RoomEventHandler.entityJoined's else branch) (0.2.17)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the non-player join veto of the same handler** - the gap line is this section's coverage
> row *"The jar's non-player veto half of the same handler (a mob joining outside a room is
> cancelled)"*: `RoomEventHandler.entityJoined`'s else branch cancels a non-player entity joining
> the compact level outside every room (`evt.setCanceled(true)`), and the pin's `entity_join_level`
> is cancellable (`Flow::Cancel` keeps it out, told for items, orbs, mobs and the rest). Tier fit:
> `deep` port's room half (the room lookup + one cancellable hook, no dimension surface). Concrete
> in-game assertion: in the compact level, `/summon minecraft:cow` at a filler spot outside every
> room and assert `ctl entities 32 cow` counts 0 (the join was vetoed), while `/summon
> minecraft:cow` inside a known room's interior counts 1 (the differential); `/summon
> minecraft:item` style entities follow the same rule, and `/summon` inside the room is untouched;
> `SELFTEST=1` inverts the outside expectation (it must count 1) and must end `EXIT:1`. The
> pre-spawn half (`FinalizeSpawn`/`checkSpawn`) stays a recorded gap - no hook at the pin.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.16` at `horizon = 7ec3f5b46c…` / `mixins =
e59da909…` - already at the campaign pin, **no recut** (the version moved to 0.2.17 with the
product change below). Registry state re-read at the gate with `gh`: GitHub entry `main` head is
**0.2.7** (versions 0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update
compactmachines 0.2.16` is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`, head
versions up to 0.2.16), and **0.2.17 was unused**. Delivered package at the gate: **101,946 B**,
sha256 `f9394d8190240c753f1b9f0ebfeab712878ec8b720ba087244bbbfa2005e2ae0` (0.2.16). No live owner (no
`compactmachines` entry in the active-jobs listing). `gh-slice.sh route compactmachines --kind full`
at the gate: `ROUTE_BACKEND=github` as the queued fallback (GH active 30 >= 20; Cloudflare
ineligible for slice kinds; Sengi credits-exhausted; Groundbox quota-exhausted; CircleCI token
invalid/suspended) - no other backend was tried; the dispatches ran on GitHub
(`ROUTE_ADMISSION backend=github allowed=yes reason=github-ok`, running 12-14/20 at dispatch time).

**The jar's rule, re-derived at the gate** (public clone `ports/_shared/upstream/compactmachines`,
head `9353542`; `RoomEventHandler.java` byte-identical at `83eaf43a`, the commit FINDINGS names):
`RoomEventHandler.entityJoined` acts in the compact level only, server side (`isLevelCompact` +
`!isClientSide`). For a `ServerPlayer` it finds the room by chunk and sets the two attachments
(slice 17). Every other entity takes the else branch:
`if (!positionInsideRoom(ent, ent.position())) evt.setCanceled(true);` - and `positionInsideRoom`
is the room at the entity's chunk whose `innerBounds().contains(target)` (false outside the
compact level). The pin's surface re-derived: `entity_join_level` is cancellable
(`contract = "cancel"`, `out = "canceled"`, `version = 2`); its event gives `dimension`, `entity`,
`kind`, `pos: [f64; 3]`, `loaded_from_disk`, `cancelled`, and the hook doc says "Set `canceled` to
keep it out: it is taken back out as if never added, and a `/summon` of it fails". `finalize_spawn`
(the pre-spawn half) now exists at this pin as well, but its family is not this slice.

**Landed subset.** `src/runtime.rs` (`Store::join_vetoes(pos, dim, is_player)` - the jar's rule: a
non-player is kept out when no room of `dim` holds `pos` inside its interior; the new unit test
`only_a_non_player_outside_every_room_is_kept_out`, **67 tests total**), `src/support.rs`
(`entity_join_level`: the compact-level guard, the player exemption, the floored position, the
store's veto -> `Flow::Cancel`), `src/lib.rs` (the `entity_join_level` hook), `horizon-mod.toml`
0.2.17 + description, `Cargo.toml` 0.2.17, `README.md`, `CONTENT.md`, the hosted-built package and
`tools/e2e.sh`:

- after the level-join phase (the player stands in room B), a cow is summoned inside room B's
  interior: the join is allowed (count 1, the differential);
- the cow is removed and the same summon runs 20 blocks from room B's spawn (still in B's own
  1024-block region - one room per region - so outside every room) on a stone floor: the join is
  vetoed (count 0);
- `SELFTEST=1` inverts the outside expectation (it must count 1), so the inverted run fails on the
  veto assertion. The level-join phase's own inversion was removed (it was proven in run
  50551395712), as the history-reset one was in slice 17.

**Red-first (hosted).** Run **50566204602** (head `48679b3`) is the TDD red with the product
unchanged (a stub `join_vetoes` answering `false`): `fmt.log` EXIT:0, `unit.log` **66 passed; 1
failed** - exactly `only_a_non_player_outside_every_room_is_kept_out` (panicked at "the shell is
outside the interior") - and the e2e job was skipped by `needs: ladder`. An earlier red, run
50565007674 (head `050739d`), carried the same test with a fixture that named the compact dimension
for the room's inside case; `store_with_room` creates its room in `minecraft:overworld`, so the
test was corrected and re-run red (50566204602) before any implementation.

**A formatter red the first green attempt found.** Run **50566843127** (head `2c68752`) failed at
`cargo fmt --check` on the new hook's `if veto { … } else { … }` (rustfmt wants it on one line at
this width); the formatter's exact diff was applied (no host-side rustfmt ran - the guard forbids
it).

**Verification (hosted Tier G, run 50567463193, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `e051995`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `67 passed; 0 failed` (the 66 baseline + the veto test) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (0 warnings) (`fmt.log`, `clippy.log`) |
| native build | `EXIT:0` (`native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 62fa7c33…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=103045` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `/summon inside room B: 1 cow (the join was allowed)`; `/summon outside every room: 0 cow(s) (the join was vetoed)`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the cow summoned outside every room to survive the join veto` -> `FAIL: after /summon outside every room the compact level held 0 cow(s), expected 1 (the non-player join veto)` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 74277d914ec4062a74294a41db9b64e5753606009c2731a82e2b243161fb89e8, verdict recorded, PNGs deleted

The frame (`e2e-shots-50567463193`, mirrored to `shots-50567463193/`) is the soaryn room from its
interior, read-open by the agent: the dark checkered shell floor underfoot, the magenta soaryn wall
band (#7B2FBE) at the right, sealed with no breach, and chat lines naming room `WDF3-F276-0KFM`,
`Internal Size: 45 x 45 x 45`, the bound machine, the `Attachment: room WDF3-F276-0KFM, owner …`
line and the device line (`max_allowed_depth = 5, allow_loops = true, after_use = do_nothing;
entries = 1`) - consistent with the parsed assertions, no discrepancy. One frame cannot measure 45
blocks, and the join veto is a server-side count, not a visual; the text log and the inverted
SELFTEST leg carry those. Verdict in `shots-50567463193/shots-verdict.txt`; the PNG was deleted
locally after the record (hash kept in `shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full; push-triggered runs on test/github-actions-compactmachines; the gate route was the GitHub queued fallback - GH active 30 >= 20 - and no other backend was tried); single backend: no other backend tried

**Package verdict: changed.** 0.2.17: **103,045 B**, SHA-256
`62fa7c33837351ce2278ff859304fb6d32ab76a3215f37da0e6187cc59c2c55b`, built twice byte-identically
by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** The jar's non-player veto half of `RoomEventHandler.entityJoined` -> **tested**
(hosted veto phase: the cow outside every room kept out, the same summon inside a room allowed, the
inverted SELFTEST leg; unit: the interior, the shell, another dimension and the player exemption).
The pre-spawn half (`FinalizeSpawn`/`checkSpawn`) -> still a recorded gap in this slice (the hook
exists at this pin; the next slice below re-gates it). The teleport veto -> still
`blocked(listen-only entity_teleport)`. `damage_psd_on_exit` -> still `blocked(no-held-stack-write)`
at its last gate; the pin now has server inventory reads/writes (`server_player_inventory` /
`server_move_inventory_stack`), so the next slice re-gates it. Everything else keeps its earlier
row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`,
`ports/_shared/github-actions-pipeline.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, the jar inventory, the upstream
`RoomEventHandler.java` at `9353542`, the SDK's `entity_join_level` hook declaration, and the
prior runs' mirrored logs.

## Top-up slice 19 (2026-12-20) - the jar's pre-spawn veto (RoomEventHandler.checkSpawn) (0.2.18)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the jar's pre-spawn veto (`RoomEventHandler.checkSpawn`)** - the gap line is this
> section's coverage row *"The pre-spawn half (`FinalizeSpawn`/`checkSpawn`)"*: the jar sets
> `evt.setSpawnCancelled(true)` when a mob is about to spawn in the compact level outside every room,
> and the pin now HAS `finalize_spawn` (`spawn_cancelled`, `cancel`, `dimension`, `pos`, read-only
> host). Tier fit: `deep` port's room half (the same room lookup + one cancellable hook). Concrete
> in-game assertion: in the compact level, a `minecraft:spawner` outside every room (its entity set
> with `/data merge block`) counts 0 cows with `ctl entities 32 cow`, while the same spawner inside a
> room counts 1 (the differential); `SELFTEST=1` inverts the outside expectation and must end
> `EXIT:1`. If the spawner NBT cannot be written, a cow spawn egg used outside (`ctl use-item`,
> reason `spawn_egg`) is the fallback. Second candidate to re-gate first: `damage_psd_on_exit`
> against `server_player_inventory`/`server_move_inventory_stack` (assert the held PSD's durability
> drop or its disappearance on exit).

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.17` at `horizon = 7ec3f5b46c…` / `mixins =
e59da909…` - already at the campaign pin, **no recut** (the version moved to 0.2.18 with the product
change below). Registry state re-read at the gate with `gh`: GitHub entry `main` head is **0.2.7**
(versions 0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update compactmachines
0.2.17` is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`), and **0.2.18 was
unused** (0 occurrences in that entry). Delivered package at the gate: **103,045 B**, sha256
`62fa7c33…c55b` (0.2.17); the jar as evidence is
`ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar` (684,420 B, sha256
`3518f732…eade5`, `RoomEventHandler` present). No live owner (no `compactmachines` entry in the
active-jobs registry). `gh-slice.sh active` at the gate: GH_ACTIVE_JOBS=18 under the 20 limit -
GitHub primary. Every run of this slice is **push-triggered** on
`test/github-actions-compactmachines` (`prepare`'s push starts the workflow).

**The jar's rule, re-derived at the gate** (public clone `ports/_shared/upstream/compactmachines`,
head `9353542`; `RoomEventHandler.java` byte-identical at `83eaf43a`, the commit FINDINGS names):
`RoomEventHandler.checkSpawn(FinalizeSpawnEvent)` reads the target as `evt.getX/getY/getZ`, returns
early when the entity's level is not compact, and otherwise calls
`if (!positionInsideRoom(ent, target)) evt.setSpawnCancelled(true);` - `positionInsideRoom` is the
room at the entity's chunk whose `innerBounds().contains(target)` (false outside the compact level).
The pin's surface re-derived: `finalize_spawn` now exists (`hooks/finalize_spawn.rs`), contract
`cancel`, host `read`, fields `dimension`, `kind`, `reason`, `pos`, `spawner`, `difficulty`,
`spawn_cancelled`, `mob`, `edits`, `group`, `cancelled`. Its doc distinguishes the two cancels:
`Flow::Cancel` skips finalization but **the mob still spawns uninitialised**, while `spawn_cancelled`
stops the spawn - the jar's `setSpawnCancelled(true)` is the latter.

**Landed subset.** `src/runtime.rs` (`Store::spawn_vetoes(pos, dim)`: a mob spawning where no room
of `dim` holds the position inside its interior is cancelled; the new unit test
`a_mob_spawning_outside_every_room_is_cancelled`, **68 tests total**), `src/support.rs`
(`finalize_spawn`: the compact-level guard, the floored position, the store's veto ->
`event.spawn_cancelled |= veto`; the host is the read-only one, so the registry is read as already
loaded - the running server's tick loads it before any mob spawns, and an unloaded registry leaves
the spawn alone rather than cancelling everything), `src/lib.rs` (the `finalize_spawn` hook),
`horizon-mod.toml` 0.2.18 + description, `Cargo.toml` 0.2.18, `README.md`, `CONTENT.md`, the
hosted-built package and `tools/e2e.sh`:

- after the join-veto phase (the player in room B), a `minecraft:spawner` is placed one block off
  the player inside room B with its data set on the block itself (`setblock … minecraft:spawner{NBT}`,
  then the brief's `/data merge block`): one cow spawned (the differential) - the spawner path is
  `SpawnSource::Block`, and the mob is finalized before it ever joins;
- the spawner is removed, the cows killed, and the same spawner placed 20 blocks away outside every
  room: no cow spawned (the spawn was cancelled);
- `SELFTEST=1` inverts the outside expectation (it must count 1), so the inverted run fails on this
  assertion; the join-veto phase's own inversion was removed (it was proven in run 50567463193).

**Red-first (hosted).** Run **50572337554** (head `8c8ee2a`) is the TDD red with the product
unchanged (a stub `spawn_vetoes` answering `false`): `fmt.log` EXIT:0, `unit.log` **67 passed; 1
failed** - exactly `a_mob_spawning_outside_every_room_is_cancelled` (`the shell is outside the
interior`) - and the e2e job was skipped by `needs: ladder`.

**Harness defects the green attempts found (fixed).**
1. Run **50572875362** was a `cargo fmt --check` red: the added `FinalizeSpawnEvent` import made the
   `use mod_api::{…}` line long enough that rustfmt re-wrapped the whole block; the formatter's exact
   diff (its own log output) was applied - no host-side rustfmt ran (the guard forbids it).
2. Run **50573542801** (ladder success, package deployed) failed the in-game leg at
   `FAIL: the spawner inside room B spawned 0 cow(s), expected 1 (the differential)`. The plain cow
   spawn rules (a spawnable floor and light) were the likely refuser and their exact cause was not
   isolated; the leg now sets the spawner's own `custom_spawn_rules` (`block_light_limit` /
   `sky_light_limit` 0..15, which replaces the species rules), writes the data atomically with the
   block, and prints the spawner's saved `Delay`/`SpawnData.entity.id` and the nearby entity types on
   the way to any failure. The same run's frame was read and the log kept.

**Verification (hosted Tier G, run 50576902496, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `36b0aa4`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `68 passed; 0 failed` (the 67 baseline + the spawn veto test) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = a1054552…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=104434` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `spawner inside room B: 1 cow (the spawn was allowed)`; `spawner outside every room: 0 cow(s) (the spawn was cancelled)`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the cow from the spawner outside every room to survive the pre-spawn veto` -> `FAIL: the spawner outside every room spawned 0 cow(s), expected 1 (the pre-spawn veto)` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 e4836cae68f999e79247ea21d26ec0f42ebd19cce688148f3d6911dcb331b416, verdict recorded, PNGs deleted

The frame (`e2e-shots-50576902496`, mirrored to
`../_shared/evidence/compactmachines/shots-50576902496/`) is the soaryn room from its spawn,
read-open by the agent: the dark checkered shell floor underfoot, the magenta soaryn wall band
(#7B2FBE) at the right and at distance, sealed with no breach, and chat lines naming room
`45WR-53N0-48KD`, `Internal Size: 45 x 45 x 45`, the machine bound to that room, the
`Attachment:` line and the device line (`entries = 1`) - consistent with the parsed assertions, no
discrepancy. One frame cannot measure 45 blocks, and the pre-spawn claim is a server-side spawner
count, which a frame cannot carry; the text log and the inverted SELFTEST leg carry it. Verdict in
`shots-50576902496/shots-verdict.txt`; the PNG was deleted locally after the record (hash kept in
`shots-manifest.txt`).

CI: backend=github (push-triggered runs on test/github-actions-compactmachines; `gh-slice.sh active` at the gate showed GH_ACTIVE_JOBS=18 < 20, GH core high, so GitHub was primary); single backend: no other backend tried

**Package verdict: changed.** 0.2.18: **104,434 B**, SHA-256
`a105455242dd6b87157e17b18bcd561b2a01f24945fca118b1b723db5f12221c`, built twice byte-identically
by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be an
**Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** The jar's pre-spawn veto (`RoomEventHandler.checkSpawn` on `FinalizeSpawnEvent`)
-> **tested** (hosted spawner phase: one cow inside room B, none outside every room, the inverted
SELFTEST leg; unit: the interior, the shell, another dimension). The spawner path
(`SpawnSource::Block`) -> **tested** (the phase drives a real spawner). The two cancels' difference
(`spawn_cancelled` vs `cancel`) -> **recorded** (the port uses `spawn_cancelled`, the jar's
`setSpawnCancelled`). The teleport veto -> still `blocked(listen-only entity_teleport)`.
`damage_psd_on_exit` / `after_use = damage|break` -> still `blocked(no-held-stack-write)` at its
last gate; the pin has `server_player_inventory`/`server_move_inventory_stack`, so the next slice
re-gates it. Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`,
`ports/_shared/github-actions-pipeline.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, the jar inventory, the upstream
`RoomEventHandler.java` at `9353542`, the SDK's `finalize_spawn` hook declaration and the pin's spawner
code, and the prior runs' mirrored logs.

## Top-up slice 20 (2026-12-20) - the PSD's after-use action on a successful exit (0.2.19)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section
replaced it):

> Family: **`after_use = break` (and `damage_psd_on_exit`) against the pin's server inventory
> writes** - the gap line is this section's coverage row *"`damage_psd_on_exit` / `after_use =
> damage|break` -> still `blocked(no-held-stack-write)`"*: `server_player_inventory` and
> `server_move_inventory_stack` now exist at the pin, so the leave hook's missing held-stack write
> may be expressible. Re-gate both symbols first (exact greps), then implement the jar's
> `AfterUseAction.BREAK` (the PSD is consumed) and `DAMAGE_PSD_ON_EXIT` (the PSD wears). Tier fit:
> `deep` port's room half (the leave path + one inventory write; no new dimension surface).
> Concrete in-game assertion: with `after_use = break` in `config/compactmachines.conf`, enter a
> room with the PSD and leave it, then assert the PSD is gone from `ctl inventory` while the same
> run with `after_use = do_nothing` still holds it (the differential); `SELFTEST=1` inverts the
> break expectation and must end `EXIT:1`. If the symbols cannot reach the held stack, record
> `blocked(<symbol>)` again with the gate evidence - an honest stop is a complete result.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). `precheck-mod.py` exit 3 (already ported - a continuation, not a new dispatch). Manifest
re-measured: `0.2.18` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already at the campaign
pin, **no recut** (the version moved to 0.2.19 with the product change below). Registry state
re-read with `gh`: GitHub entry `main` head is **0.2.7** (versions 0.2.7/0.2.1/0.2.3/0.2.2, owners
`["AdLf0208"]`), PR **#2779** `Update compactmachines 0.2.18` is **OPEN** (`mergedAt` null, branch
`submit/compactmachines-0.2.8`), and **0.2.19 was unused** (0 occurrences in that entry). Delivered
package at the gate: **104,434 B**, sha256 `a1054552…221c` (0.2.18). No live owner (no
`compactmachines` entry in the active-jobs registry). `gh-slice.sh route compactmachines --kind
full` at the gate: `ROUTE_BACKEND=github` (GH active 15/20, GH core 96 %) - GitHub primary; every
run of this slice is **push-triggered** on `test/github-actions-compactmachines` (`prepare`'s push
starts the workflow). Gate log: `../_shared/evidence/compactmachines-after-use/gate.log`.

**The jar's rule, re-derived at the gate** (public clone `ports/_shared/upstream/compactmachines`,
head `9353542`; `PersonalShrinkingDevice.java` byte-identical at `83eaf43a`, the commit FINDINGS
names): `use()` fails an off-hand use; inside the compact dimension a sneaking use sets the room
spawn, else `RoomHelper.teleportPlayerOutOfRoom(...)` and, **when the exit succeeded and the
`damage_psd_on_exit` rule is on**, `handleSuccessfulAtomicShift(stack, player, config)` runs:
`DAMAGE` -> `stack.hurtAndBreak(1, …)` (skipped for `hasInfiniteMaterials`), `BREAK` ->
`stack.consume(1, player)` + `breakItemEffect` (skipped for infinite materials), `DO_NOTHING` ->
nothing. `CMGameRules`: `damage_psd_on_exit` is a PLAYER-category boolean, **default false**.
`Shrinking.PERSONAL_SHRINKING_DEVICE` is `stacksTo(1)` with **no durability**, so the DAMAGE arm
does nothing upstream too.

**Upstream defect fixed.** `MachineTranslations.NOT_A_MACHINE_BLOCK` is `Component.empty()` at
`9353542`, so `/compactmachines rebind|unbind <pos>` on a block that is not a bound machine
refused with an empty failure - the command seemed to do nothing. The port answers
`No bound machine at <x> <y> <z>` (a user notices which position was refused), proven in game by
the unbind of `5 100 5`.

**The pin surfaces re-derived.** `server_player_inventory` and `server_move_inventory_stack` both
exist at `7ec3f5b` (`horizon-mod-vocab/src/host/players.rs:58,71`, `PlayersServerHost`), with
`PlayerInventoryKind`/`Snapshot`/`Move`/`Error` in `entity/player_data.rs`. Measured in this
slice: `server_player_inventory` **refuses inside a use hook** with
`PlayerInventoryError::SwappedOut` - "the player's inventory is swapped out" (run 50592828922's
diagnostic) - and `server_move_inventory_stack` only moves one complete stack between
inventories (same-inventory refused), so it cannot destroy the used stack. The mod-facing
held-stack surfaces that do work are `LivingRef::hand_item` (the read),
`LivingRef::set_hand_item` (the empty write) and `LivingRef::hurt_and_break` (vanilla's wear);
`host.player_set_inventory_slot` exists only on the backend trait `PlayersBackendMut` (measured
`E0599` in run 50584357723). The slice therefore reads with `hand_item` and writes with
`set_hand_item`/`hurt_and_break`, and the two brief-named symbols are recorded as measured.

**Landed subset.** `src/runtime.rs` (`AfterUseEffect::{Nothing, Damage, Consume}` and
`after_use_effect(rule_on, infinite_materials, after_use)` - the jar's gate x exemption x action;
one new unit test, **69 total**), `src/support.rs` (`DAMAGE_PSD_ON_EXIT_KEY`, the rule registered in
`declare` as `compactmachines:damage_psd_on_exit` in the mod's `player` category with the jar's
default false, and `consume_device` called from a successful `leave_room`: the rule read, the
creative exemption, the hand read-back, then `hurt_and_break` (damage) or `set_hand_item(None)`
(break)), `horizon-mod.toml` 0.2.19 + description, `Cargo.toml` 0.2.19, `README.md`,
`CONTENT.md`, the hosted-built package and `tools/e2e.sh`:
- the after-use phase: config `after_use = break`, a fresh world, a normal machine entered; with
  the rule off (the jar's default) a survival exit keeps the PSD; with `damage_psd_on_exit true`
  the next survival exit consumes it; relaunched with `after_use = do_nothing` (rule still on) the
  exit keeps it - each leave asserting the player really left the room;
- `SELFTEST=1` inverts the break expectation (the PSD must survive) and must end `EXIT:1`; the
  pre-spawn phase's inversion was removed (it was proven in run 50576902496).

**TDD red (hosted).** Run **50582945435** (head `ada51fb`): `fmt.log` EXIT:0, `unit.log` **68
passed; 1 failed** - exactly `the_device_is_consumed_only_by_break_with_the_rule_on` panicking
`not yet implemented: RED: the device's after-use effect` - and the e2e job was skipped by
`needs: ladder`.

**Runs that found defects (all kept; the record is the final run below).**

| run | head | what it found |
|---|---|---|
| 50581588373 | `ee7e8c6` | fmt red: the new test's `assert_eq!` lines (rustfmt's vertical form applied) |
| 50582945435 | `ada51fb` | **TDD red** (above) |
| 50583455175 | `063287d` | fmt red: `device_config`'s method chain (chain width) |
| 50584357723 | `19adeec` | compile red `E0599`: `player_set_inventory_slot` is not on `&mut dyn ServerHost` (backend-only) |
| 50585694961 | `956dfc4` | ladder green, package deployed; e2e red: the device line did not read `after_use = break` - the phase polled without asking (`say "compactmachines info"` was missing) |
| 50588607881 | `7744fb1` | e2e red: with the rule on and `after_use = break` the PSD was not consumed (1 left) |
| 50591367080 | `ac7151b` | fmt red on the diagnostic lines |
| 50592828922 | `aa764d6` | e2e red with the diagnostic: `effect=Consume rule=true infinite=false`, then `the inventory read refused: the player's inventory is swapped out` |
| 50595165640 | `aeac1e9` | **green with the diagnostic lines** (kept, not the record: the diagnostic was removed after it) |

**Verification (hosted Tier G, run 50598018567, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `48b2737`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `69 passed; 0 failed` (the 68 baseline + the after-use test) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (0 warnings) (`fmt.log`, `clippy.log`) |
| native build | `EXIT:0` (`native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 31a99cb5…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=106552` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `exit with damage_psd_on_exit off: the PSD is kept`; `exit with damage_psd_on_exit on: 0 PSD(s) (after_use = break consumed it)`; `exit with after_use = do_nothing: the PSD is kept`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the PSD to survive an exit with after_use = break and damage_psd_on_exit on, which consumes it` -> `FAIL: after the exit with damage_psd_on_exit on and after_use = break the inventory held 0 PSD(s), expected 1 (the PSD is consumed)` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 5770dc9944759deef649325fe2e2c033140b90ec10517b42dbd936ecea83b173, verdict recorded, PNGs deleted

The frame (`e2e-shots-50598018567`, mirrored to `../_shared/evidence/compactmachines/shots-50598018567/`)
is the soaryn room from its spawn, read-open by the agent: a wide empty interior, the dark
checkered shell floor underfoot, the magenta soaryn wall band (#7B2FBE) at the right and at
distance, sealed with no breach; its chat lines name the room `R6AW-6P47-0MY1`, `Internal Size: 45
x 45 x 45`, the bound machine, the `Attachment:` line and the device line (`after_use = do_nothing;
entries = 1`). Consistent with the parsed assertions, no discrepancy. One frame cannot measure 45
blocks, and the after-use claim is a server-side inventory count plus its SELFTEST inversion,
which the frame does not carry (the soaryn screenshot runs earlier in the harness). Verdict in
`shots-50598018567/shots-verdict.txt`; the PNG was deleted locally after the record.

CI: backend=github (push-triggered runs on test/github-actions-compactmachines; `gh-slice.sh route compactmachines --kind full` at the gate printed ROUTE_BACKEND=github at GH active 15/20 and GH core 96 %, so GitHub was primary); single backend: no other backend tried

**Package verdict: changed.** 0.2.19: **106,552 B**, SHA-256
`31a99cb589e25d8f091a8441b1dc7f033b5c2f4a9047a6be29e81582f37027b8`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish would be
an **Update** of the existing entry (not done by this job; PR #2779 was not touched).

**Coverage rows.** `damage_psd_on_exit` (the jar's rule gating the PSD's after-use action) ->
**tested** (hosted after-use phase: kept with the rule off, consumed with `after_use = break` and
the rule on, kept with `after_use = do_nothing` after a relaunch; the inverted SELFTEST leg; unit:
the rule x exemption x action table). `after_use = damage` -> **recorded** (the arm runs
`hurt_and_break`; the PSD has no durability, so nothing wears - the jar's own `hurtAndBreak` is
the same no-op). The two brief-named symbols -> **measured and recorded**: `server_player_inventory`
exists but refuses in a use hook (`SwappedOut`); `server_move_inventory_stack` exists but cannot
destroy a stack. Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's
`docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0,
`ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`,
`ports/_shared/github-actions-pipeline.md`, the source-map row, the brief
`var/migration/brief-slice-compactmachines-topup.md`, the jar's
`PersonalShrinkingDevice`/`Shrinking`/`CMGameRules` at `9353542`, the SDK's `PlayersServerHost`,
`player_data`, `living` write and `Hand` declarations, and the prior runs' mirrored logs.

## Top-up slice 21 (2026-12-20) - the PSD's cooldown as the pin's real item cooldown (0.2.20)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the PSD's cooldown as the real item cooldown** - the gap line is this file's jar-numbers
> table *"its 25-tick cooldown after each shift (kept server-side - the pin has no helper to put a
> cooldown on a mod item)"*: the port keeps the cooldown in server memory, and the pin now has the
> mod-facing `PlayerRef::set_item_cooldown(group, ticks)` (plus `remove_item_cooldown`,
> `has_item_cooldown` and `item_cooldown_percent` - re-derived at `7ec3f5b`). Tier fit: `deep`
> port's room half (the same enter/leave path, one player write; no new hook). Concrete in-game
> assertion: after a PSD entry (or exit) `/compactmachines info` prints the PSD's cooldown from
> `has_item_cooldown`/`item_cooldown_percent` (> 0) and a second click within it does not move the
> player, while after `ctl wait 30` the readout shows none and the same click moves them (the
> differential); `SELFTEST=1` inverts the second-click expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: `0.2.19` at `horizon = 7ec3f5b46c…` / `mixins =
e59da909…` - already at the campaign pin, **no recut** (the version moved to 0.2.20 with the
product change below). Registry state re-read at the gate with `gh`: GitHub entry `main` head is
**0.2.7** (versions 0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update
compactmachines 0.2.19` is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`), and
**0.2.20 was unused** (0 occurrences in that entry). Delivered package at the gate: **106,552 B**,
sha256 `31a99cb589e25d8f091a8441b1dc7f033b5c2f4a9047a6be29e81582f37027b8` (0.2.19). No live owner
(no `compactmachines` entry in the active-jobs registry). `gh-slice.sh active` at the gate:
GH_ACTIVE_JOBS=17 under the 20 limit - GitHub primary. Runs are **push-triggered** on
`test/github-actions-compactmachines` (`prepare`'s push starts the workflow). Gate log:
`../_shared/evidence/compactmachines-cooldown/gate.log`.

**The jar's rule, re-derived at the gate** (public clone `ports/_shared/upstream/compactmachines`,
head `9353542`; `RoomHelper.java` byte-identical at `83eaf43a`, the commit FINDINGS names):
`RoomHelper.teleportPlayerIntoRoom` (`RoomHelper.java:64`) and `teleportPlayerOutOfRoom` (`:96`)
both run `player.getCooldowns().addCooldown(Shrinking.PERSONAL_SHRINKING_DEVICE.get(), 25)` - a
**25-tick cooldown on the device at every shift**. The PSD is `stacksTo(1)` with no durability and
its carried item definition declares no `use_cooldown` component, so vanilla's cooldown group is
the item id itself (`compactmachines:personal_shrinking_device`).

**The pin surfaces re-derived.** `PlayerRef::has_item_cooldown(host, group) -> Option<bool>`
(`ItemCooldowns.isOnCooldown`, `horizon-mod-vocab/src/host/players.rs:507`),
`item_cooldown_percent -> Option<f32>` (`getCooldownPercent(group, 0)`, `:512`),
`set_item_cooldown(&mut dyn ServerHost, group, ticks) -> bool` (`ItemCooldowns.addCooldown`,
`:1339`) and `remove_item_cooldown` (`:1344`). The item-use hook's doc says "Cooldown items are
skipped": the game itself skips the PSD's air use while it cools, so the port's own check is what
covers the machine click (`use_item_on` is not cooldown-gated).

**Landed subset.** `src/runtime.rs` (`PSD_COOLDOWN_TICKS: i32 = 25`, moved here from the glue;
`device_on_cooldown(Option<bool>)` - the click rule; `cooldown_line(Option<bool>, Option<f32>)` -
`Cooldown: <percent> (<n> of 25 ticks left)` or `Cooldown: none`; two new unit tests, **71
total**), `src/support.rs` (the in-memory `cooldown: HashMap<u128, u64>`, its clears and
`on_cooldown`/`start_cooldown` removed; `psd_group`/`psd_cooling`/`start_psd_cooldown` at the same
call sites - the machine click's swallow, the leave check and start, `begin_entry` at the click,
`finish_entry` on arrival; `/compactmachines info` prints the Cooldown line before the Device
line), `horizon-mod.toml` 0.2.20 + description, `Cargo.toml` 0.2.20, `README.md`, `CONTENT.md`,
`RECEIPT.md`, the hosted-built package, and `tools/e2e.sh` (the cooldown phase; the SELFTEST
inversion moved to it from the after-use phase, which was proven in run 50598018567).

**TDD red first, hosted.** Run **50604035081** (`64efdfc`): `unit.log` **69 passed; 2 failed** -
exactly `a_click_is_swallowed_only_while_the_item_cooldown_runs` (the stub answered false) and
`the_cooldown_readout_prints_the_pins_percent_and_none_when_it_ends` (the stub answered none) -
and the e2e job was skipped by `needs: ladder`.

**A harness defect the first green attempt found (fixed).** Run **50604906402** (`ab30287`) had
the ladder green and the package deployed, then failed the e2e at `FAIL: the cooldown still runs
after 30 ticks: '… Cooldown: 0.92 (23 of 25 ticks left)'`: `cooldown_readout` ran inside a
`$(...)`, so its remembered last line lived in a subshell and the second read accepted the first
line again (the fresh `Cooldown: none` is in the same log seconds later). The function now writes
globals (`LAST_COOL`, `COOL`) and the caller reads `$COOL`.

**Verification (hosted Tier G, run 50607792345, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `7a35f7a`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `71 passed; 0 failed` (the 69 baseline + the 2 new) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = ede9c4b8…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=107941` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `cooldown right after the exit: … Cooldown: 0.96 (24 of 25 ticks left)`; `a click inside the cooldown: player stayed at 2 100 2`; `cooldown after 30 ticks: … Cooldown: none`; `after the cooldown the same click entered the room`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the machine click inside the 25-tick cooldown to enter the room, which the item cooldown prevents` -> `FAIL: SELFTEST: expected a move, but the click inside the cooldown left the player at 2 100 2 (the cooldown held)` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 1 frame(s), sha256 13fff446a052a99d2a560539ec93e8e317a58f6a78e6e263ef5edebe94ae22ee, verdict recorded, PNGs deleted

The frame (`e2e-shots-50607792345`, mirrored to
`../_shared/evidence/compactmachines/shots-50607792345/`) is the soaryn room from inside, read-open
by the agent: the dark checkered shell floor underfoot, the magenta soaryn wall band (#7B2FBE) at
the right, sealed with no breach; its chat lines name room `W6Q7-04BJ-XT22`, `Internal Size: 45 x
45 x 45`, the machine bound to it, the `Attachment:` line, `Cooldown: none` and the device line
(`entries = 1`). Consistent with the parsed assertions - no discrepancy. `Cooldown: none` is the
expected state at that phase (the soaryn entry was long before); the cooldown claim itself is the
log's 0.96 -> none sequence with the swallowed click and its SELFTEST inversion, which a frame
cannot carry. Verdict in `shots-50607792345/shots-verdict.txt`; the PNG was deleted locally after
the record (hash kept in `shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried (the Circle token is HTTP 401 at the gate and its last e2e failed in the environment step, both recorded above)

**Package verdict: changed.** 0.2.20: **107,941 B**, SHA-256
`ede9c4b852fcd645ed1ce1aa2dee5666a867450110f322225d5db25ef574c268`, built twice byte-identically
by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0 (`7ec3f5b  made
for`). A publish would be an **Update** of the existing entry (not done by this job; PR #2779 was
not touched).

**Coverage rows.** The PSD's 25-tick cooldown -> **tested** (hosted cooldown phase: the running
readout right after an exit, the swallowed machine click with no move, the none readout after 30
ticks, the same click entering - the differential; the inverted SELFTEST leg; unit: the click
rule and the readout). The cooldown's client UI -> **tested-by-construction** (it is the game's own
item cooldown, drawn by the client; the frame shows `Cooldown: none` at a phase after it ended).
`remove_item_cooldown` -> unused (the jar never removes it early). Everything else keeps its
earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar inventory, the upstream `RoomHelper.java`/`PersonalShrinkingDevice.java` at 9353542, the SDK's `players.rs` cooldown declarations, and the prior runs' mirrored logs.


## Top-up slice 22 (2026-12-20) - the jar's room commands: eject, rebind, unbind (0.2.21)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the jar's remaining room commands (`eject`, `rebind`, `unbind`)** - the gap line is
> FINDINGS §1's command inventory (the jar has `teleport`, `eject`, `rebind`, `unbind`, `rooms`,
> `give …`, `upgrades`, `enable-basic-templates`) against the port's five usages
> (`rooms|info|give new|give existing|teleport`): `eject` moves a player out of a room (the mod's
> own move, `EntityRef::teleport_to_level`), and `rebind`/`unbind` change what a placed machine
> opens. Tier fit: `deep` port's room half (the machine binding and a player move; no new hook).
> Concrete in-game assertion: place a machine bound to room A, run `/compactmachines rebind
> <codeB>` and click it: the entered room is B (its size line); `/compactmachines unbind` and the
> same click makes a fresh room (a new code, not B); inside a room `/compactmachines eject` lands
> the player back at the machine (`ctl state` position), while a player with no entry history
> ejects to the Overworld spawn; `SELFTEST=1` inverts the rebind expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: **0.2.20** at `horizon = 7ec3f5b46c…` / `mixins =
e59da909…` - already at the campaign pin, **no recut** (the version moved to 0.2.21 with the
product change below). Registry state re-read at the gate with `gh`: the GitHub entry `main` head
is **0.2.7** (versions 0.2.7/0.2.1/0.2.3/0.2.2, owners `["AdLf0208"]`), PR **#2779** `Update
compactmachines 0.2.20` is **OPEN** (`mergedAt` null, branch `submit/compactmachines-0.2.8`), and
**0.2.21 was unused**. Delivered package at the gate: **107,941 B**, sha256
`ede9c4b852fcd645ed1ce1aa2dee5666a867450110f322225d5db25ef574c268` (0.2.20). No live owner (no
`compactmachines` entry in the active-jobs registry; `gh-slice.sh active` at the gate:
GH_ACTIVE_JOBS=17 under the 20 limit - GitHub primary). Runs are push-triggered on
`test/github-actions-compactmachines`. Gate log: `../_shared/evidence/compactmachines-commands/gate.log`.

**The jar's rule, re-derived at the gate** (`unzip -l` on
`ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar` lists `CMEjectSubcommand`,
`CMRebindSubcommand` and `CMUnbindSubcommand`; behaviour read from the public clone
`ports/_shared/upstream/compactmachines` at `9353542`):
- `CMEjectSubcommand`: `eject` (self, everyone) and `eject <player>` (gamemaster) clear the
  player's entry history and run `PlayerUtil.teleportPlayerToRespawnOrOverworld` - the respawn
  point when one is set, else the Overworld spawn (a `changeDimension`, **not** a return to the
  machine: the notes-tail wording "back at the machine" is not what the jar does, and the artefact
  wins).
- `CMRebindSubcommand`: `rebind <pos> <bindTo>` (gamemaster) needs a
  `BoundCompactMachineBlockEntity` at `pos` and does `machine.setConnectedRoom(roomCode)` when
  the room exists; a missing room is only logged, with no user message.
- `CMUnbindSubcommand`: `unbind <pos>` (gamemaster) needs the same block entity and sets the
  block to `Machines.Blocks.UNBOUND_MACHINE`.
- `MachineTranslations.NOT_A_MACHINE_BLOCK` is `Component.empty()` in this commit - a failure
  with no message (the upstream defect fixed below).

**The pin surfaces re-derived.** `CommandArgumentValue::BlockPos([i32; 3])` and
`Player(PlayerRef)` exist (`horizon-mod-vocab/src/command/mod.rs`), so the jar's position and
player arguments are typed usages; `Command::op(usage, level)` carries the gamemaster level. The
store already had `bind_machine`/`unbind_machine`/`reset_history`, and `escape_player` is the
respawn-or-Overworld move the out-of-bounds handler already uses.

**Landed subset.** `src/runtime.rs` (the `Command` variants `Eject { target: Option<u128> }`,
`Rebind { pos, code }`, `Unbind { pos }`; the `parse` arms; `parse_uuid` - the shape-validated
inverse of `hyphenate_uuid`; `parse_pos` - three words as a block position; three new unit tests,
**73 total**), `src/support.rs` (the four usages - `eject` public, `eject <player>` and
`rebind`/`unbind` at level 2; `words_of` rebuilds a `block_pos` as three words and a player as
their hyphenated UUID; the three command arms; `escape_player` now answers its destination for
the eject reply; `no_bound_machine` is the refusal line), `horizon-mod.toml` 0.2.21 + description,
`Cargo.toml` 0.2.21, `README.md`, `CONTENT.md`, `tools/e2e.sh` (the room-commands phase and the
SELFTEST inversion moved to it from the cooldown phase, which keeps its assertion unconditionally).

**TDD red first, hosted.** Run **50615278459** (`591f621`): `unit.log` **70 passed; 3 failed** -
exactly the three new tests (`runtime::tests::the_room_command_lines_parse`,
`runtime::tests::uuid_hyphenation_is_vanillas`,
`support::tests::a_block_pos_argument_rebuilds_the_position_words`) - and the e2e job was skipped
by `needs: ladder`. The two earlier pushes (50613364261, 50614512874) were rustfmt-only ladder
failures (the enum variants and two test layouts), fixed before that clean red.

**A harness defect the green attempt found (fixed).** Run **50617812190** (`0b71064`) had the
ladder green and the package deployed, then failed the e2e at `FAIL: the rebound room is not B's
3x3x3: Attachment: room RHQV-B0L5-BMGM, …`: the `grep` for the room code also matched the
`Attachment:` line and `tail -1` selected it. The rebind itself had worked - the room line named B
with its 3x3x3 size. The three code greps now select ` size room at <code>`.

**Verification (hosted Tier G, run 50620031035, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `e24cd76`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `73 passed; 0 failed` (the 71 baseline + the 2 new; the parse test is one of them) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = e9ef57ee…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=110776` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `room A: L95Z-2N8W-PWM1 (normal, 7x7x7)`; `room B: FY0Z-XQFA-YADF (tiny, 3x3x3)`; `before the rebind: machine A opened room L95Z-2N8W-PWM1`; `Machine at 0 100 0 is bound to room FY0Z-XQFA-YADF`; `after the rebind: machine A opened room FY0Z-XQFA-YADF (Machine at 30008 1 28984 is bound to a 3x3x3 size room at FY0Z-XQFA-YADF)`; `Machine at 0 100 0 is unbound (was FY0Z-XQFA-YADF)`; `block(0,100,0) = compactmachines:new_machine: ok`; `after the unbind: a fresh room FB43-Y2F7-MN81`; `eject with no respawn point: 0 100 4 in minecraft:overworld`; `eject cleared the entry chain and landed at the Overworld spawn`; `eject @s with a respawn point: 2 100 6 in minecraft:overworld`; `Room [ZZZZ-ZZZZ-ZZZZ] could not be found.`; `No bound machine at 5 100 5`; `the refused rebind left the machine bound to room FB43-Y2F7-MN81`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting machine A to keep opening room TPBK-4208-K1Z1, which the rebind changed to J4HX-D5T6-6NJX` -> `FAIL: SELFTEST: expected the rebind not to take effect, but the click entered room J4HX-D5T6-6NJX` + `EXIT:1` (`e2e-selftest.log`) |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 2 frame(s), sha256 b7e334dc1cb12627432f5096d41ab0bec87c97b6520a6bb05ae7b18d6cceeb29, e86bcb1f2b3cd36d80f53bcd3b1a75e51c80daf1aa7477637a8afb861262c35e, verdict recorded, PNGs deleted

The two frames (`e2e-shots-50620031035`, mirrored to `../_shared/evidence/compactmachines/shots-50620031035/`) were read-open by the agent. The rebound-room frame is the inside of the tiny room the rebound machine opened: a sealed small enclosure, the dark checkered shell floor underfoot and the magenta wall band at the right, no sky or breach; its chat lines name `Machine at 30008 1 28984 is bound to a 3x3x3 size room at FY0Z-XQFA-YADF`, `Attachment: room FY0Z-XQFA-YADF` and `entries = 1`. The soaryn frame is the vast dark checkered floor stretching to the horizon with the magenta soaryn wall band (#7B2FBE) at the right, sealed; its lines name `Internal Size: 45 x 45 x 45 FW2Y-4NTW-8Q6Y`, the machine bound to a 45x45x45 room and `entries = 1`. Both are consistent with the parsed assertions - no discrepancy. Verdict in `shots-50620031035/shots-verdict.txt`; the PNGs were deleted locally after the record (hashes kept in `shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Package verdict: changed.** 0.2.21: **110,776 B**, SHA-256
`e9ef57eef763469ea60ac8989336357afe1d49420183a3e333930f930193ad45`, built twice
byte-identically by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after
sha256/size verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0
(`7ec3f5b  made for`). A publish would be an **Update** of the existing entry (not done by this
job; PR #2779 was not touched).

**Coverage rows.** `/compactmachines eject [player]` -> **tested** (hosted room-commands phase:
no respawn point lands at the Overworld spawn and clears the entry chain; with a respawn point
the target form lands there). `/compactmachines rebind <pos> <room>` -> **tested** (the machine
opened room A before and room B after, by code and size; a missing room is refused and changes
nothing). `/compactmachines unbind <pos>` -> **tested** (the block became `new_machine` and the
next click made a fresh room distinct from A and B; a non-machine position is refused).
`/compactmachines upgrades` and `/compactmachines enable_basic_templates` -> **not ported**: the
jar's room-upgrade datapack is empty and the port's templates are always available, so there is
nothing for either command to act on (the gap table's row).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar inventory (`unzip -l` for the command classes), the upstream `command/{CMEject,CMRebind,CMUnbind,Commands}.java` and `util/PlayerUtil.java` at 9353542, the SDK's `command/mod.rs` argument values, and the prior runs' mirrored logs.

## Next slice

Family: **the jar's remaining command words: `upgrades` and `enable_basic_templates`** - the gap
line is FINDINGS §1's command inventory (`upgrades`, `enable-basic-templates`) against the
port's usages (nine after 0.2.21). The jar's `RoomUpgradesSubcommand` applies/removes
`RoomUpgradeComponentType`s on the held item, and `EnableBasicTemplatesSubcommand` enables the
built-in `basic_templates` datapack when no template is registered - a `deep` port's item-component
half, or an honest `blocked(...)`: the jar's upgrade datapack is **empty** and the port always has
all eight templates, so a faithful port is mostly the refusal/readout surface (an op `upgrades`
that answers "no upgrades are registered" and the component registry if the pin can carry it).
Concrete in-game assertion: `/compactmachines upgrades add <id>` on a held machine item names no
registered upgrade and changes no component (`ctl inventory` before/after), while
`/compactmachines enable_basic_templates` answers "already available" because all eight templates
resolve (`/compactmachines give new <template>` keeps working); if the pin cannot carry the
upgrade component type, record `blocked(no-room-upgrade-registry)` with the exact symbol grep.

## Top-up slice 23 (2026-12-20) - the jar's last command words: upgrades and enable_basic_templates (0.2.22)

**Gate (first).** The notes tail carried the `## Next slice` above (quoted verbatim at dispatch).
Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). `precheck-mod.py compactmachines` exits **3** with "already ported - not a new dispatch"
- the continuation-slice case, since this is a top-up of an existing port, not a new one.
Manifest re-measured at the gate: **0.2.21** at `horizon = 7ec3f5b46c…` / `mixins = e59da909…`
(already the campaign pin, no recut). Registry state re-read with `gh`: `mods/compactmachines.toml`
on `main` has **0.2.20** as its newest version, `0.2.21` is not on main, and there is no open
`submit/compactmachines-*` PR (`gh pr list --state open --search compactmachines` returns `[]`),
so **0.2.22** is the next unused version. Delivered package at the gate: **110,776 B**, sha256
`e9ef57eef763469ea60ac8989336357afe1d49420183a3e333930f930193ad45` (0.2.21). No live owner (no
`compactmachines` entry in the active-jobs registry; `gh-slice.sh active` at the gate:
`GH_ACTIVE_JOBS=17` under the 20 limit - GitHub primary).

**The jar's rule, re-derived at the gate** (`unzip -l` on
`ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar` lists
`command/RoomUpgradesSubcommand.class` and `command/EnableBasicTemplatesSubcommand.class`; the
behaviour was read from the public clone `ports/_shared/upstream/compactmachines` at `9353542`):

- `RoomUpgradesSubcommand`: `upgrades` requires `CMFeatureFlags.ROOM_UPGRADES.isSubsetOf(
  cs.enabledFeatures())` **and** gamemaster permission. `add <upgrade: resource location>`
  looks the id up in `RoomUpgradeComponentType.REGISTRY_KEY`: an unknown id returns 0
  silently; a known one the held item fails `canApplyTo` on answers "That upgrade cannot be
  applied to the held item."; otherwise the upgrade instance is appended to the held item's
  `UPGRADE_LIST_COMPONENT` (created when absent). `remove <room: string>` then reads the
  argument named `upgrade` - an **upstream defect**: the argument it declares is `room`, so the
  read throws instead of removing anything. The only two types registered in code are
  `compactmachines:tree_cutter` (item predicate `#minecraft:axes`) and
  `compactmachines:chunk_loader`, both `requiredFeatures(ROOM_UPGRADES)`; the room-upgrade item
  datapack is **empty** in the jar (no upgrade item files in `unzip -l`).
- `EnableBasicTemplatesSubcommand`: `enable_basic_templates` requires gamemaster **and**
  `RoomTemplateHelper.getTemplates(...).findAny().isEmpty()` - it is only *registered* when no
  template exists. It inserts the `basic_templates` pack into the selected list, reloads the
  packs and answers "Enabled basic templates, restart game to sync changes."; when the pack is
  already selected it answers "Already enabled, restart game to sync changes."

**The pin surfaces re-derived (the exact greps behind the coverage rows).**
- A component *name* is carryable: the `component_types` hook registers namespaced NBT
  component types before content loads
  (`ports/_shared/sdk/7ec3f5b/api-source/crates/horizon-mod-vocab/src/hooks/component_types.rs:13`).
- A world's feature flags are **read-only**: `FeatureFlags` (`world/types.rs:700`) is a level's
  `enabled_features` set with `contains`/`iter`, read through `Host::level_enabled_features`
  (`host/levels.rs:707`); `grep -rn 'register.*[Ff]eature'` over `api-source/crates` finds only
  `register_feature_type` (the worldgen feature types), so a mod cannot declare its own flag.
  The jar's `META-INF/feature_flags.json` lists `compactmachines:room_upgrades`; there is no
  native-mod equivalent, so no world this port runs can turn the flag on.
- The room-side half does not exist: `RoomUpgradeComponentType` is the mod's own registry of
  **code objects** (constructor + codec + item predicate + event gathering, upstream
  `room/upgrade/RoomUpgrades.java`), consumed by `RoomUpgradeEventHandlers.onLevelTick` from a
  room's upgrade inventory - the port has no upgrade inventory, menu or processor (the upgrade
  screen is already recorded `not ported`). A component the port could write would be inert.
- `basic_templates` is a data pack of `room_templates`, machine recipes and advancements
  (`unzip -l`): the port already carries all eight machine recipes and all eight templates in
  code, so there is no pack to enable. The pin can read packs (`DatapackHandle`,
  `world/datapack_registry_set.rs`) and a mod can register a whole bundled pack
  (`add_pack_finders`, `hooks/add_pack_finders.rs`), but there is no PackRepository
  selection/reload surface (`grep -rn 'PackRepository\|selected_packs\|reload_packs'
  api-source` is empty), so the jar's enable-at-runtime branch is not expressible anyway.

**Landed subset.** `src/runtime.rs` (the `Command` variants `UpgradesAdd { id }`,
`UpgradesRemove { id }`, `EnableBasicTemplates`; the three `parse` arms; one new unit test,
**74 total**), `src/support.rs` (the three usages at op level 2; the refusal `No room upgrades
are registered (<id>); nothing changed.`; the readout `Basic templates are already available: all
8 room templates are built in.`; and the pinned usage-list test updated), `horizon-mod.toml`
0.2.22 + description, `Cargo.toml` 0.2.22, `README.md`, `CONTENT.md`, and `tools/e2e.sh` (the
upgrades phase; the SELFTEST inversion moved to it from the rebind phase, which now asserts
unconditionally).

**TDD red first, hosted.** Run **50627563352** (`b956418`): fmt `EXIT:0`; `unit.log` **73
passed; 1 failed** - exactly the new test
`runtime::tests::the_remaining_command_words_parse` (`left: Unknown right: UpgradesAdd { id:
"compactmachines:tree_cutter" }`); the e2e job was skipped by `needs: ladder`.

**Two real defects the next attempts exposed (both fixed).** Run **50628528645**: ladder green,
package deployed, then the e2e failed at `FAIL: no upgrades add refusal: [..., "Incorrect
argument for command", ...]` - the runtime parse arms and the reply arms were in, but the three
usages were never pushed in `declare_commands`, so the dispatcher had no `upgrades` node. Run
**50632174049**: the ladder failed on the port's own pinned test
`support::tests::the_command_usages_are_the_0_1_0_ones` - exactly its job: the usages were
declared but the pinned list was not updated (the test passed in the red run because nothing had
changed yet, which is why the red-first cycle matters).

**Verification (hosted Tier G, run 50633556367, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `d9aeb3f`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `74 passed; 0 failed` (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 11fc9689…41b3`, `BUILD_CMP=identical`, `PACKAGE_SIZE=112033` |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) |
| e2e default | `No room upgrades are registered (compactmachines:tree_cutter); nothing changed.`; `upgrades add changed no component: {"components":"{\"compactmachines:machine_color\":\"#FBF236\",\"compactmachines:room_template\":\"compactmachines:normal\"}","count":1,"item":"compactmachines:new_machine"}`; `No room upgrades are registered (compactmachines:chunk_loader); nothing changed.`; `Basic templates are already available: all 8 room templates are built in.`; `give new tiny still works: the template component is on the item`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting upgrades add to change the held machine item, which it leaves alone` -> `FAIL: SELFTEST: expected upgrades add to change the held item, but no component changed` + `EXIT:1` (`e2e-selftest.log`) |
| screenshot gate | `SHOT_GATE=PASS run=50633556367 mod=compactmachines frames=3` |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 3 frame(s), sha256 cf9cd0c965d6ece214f44937b6ad30035b00880ed9f8fe53df82edff7b0336a0, cdacaecd97dacec65ef0aa52bec7be6f9a742f0b6f2dec6b59fcc3b3681757a3, eccb81b171f71e11bd070c269b3e8c164f721376f2030fb3c54a5291f3b16472, verdict recorded, PNGs deleted

The three frames (`e2e-shots-50633556367`, mirrored to
`../_shared/evidence/compactmachines/shots-50633556367/`) were read-open by the agent. The
soaryn frame is the vast dark checkered floor to the horizon with the magenta (#7B2FBE) wall band
at the right, sealed; its chat names `Internal Size: 45 x 45 x 45 KWPL-56JX-M0NN`, the machine
bound to a 45x45x45 room, `Attachment: room KWPL-56JX-M0NN, owner 875a027d-…`, `Cooldown: none`
and `entries = 1`. The rebound-room frame is the inside of the small sealed room the rebound
machine opened (dark checkered floor, thick ceiling, magenta band), its chat naming
`Machine at 30008 1 28984 is bound to a 3x3x3 size room at 4N0L-PKN9-HTKT`, the attachment for
the same room and `entries = 1`. The upgrades-readout frame shows the held machine item in
hotbar slot 1 and the two refusal lines plus the readout line quoted above - the item's icon is
present and no upgrade component line appears anywhere. All three agree with the parsed
assertions; no discrepancy. Verdict in `shots-50633556367/shots-verdict.txt`; the PNGs were
deleted locally after the record (hashes kept in `shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Package verdict: changed.** 0.2.22: **112,033 B**, SHA-256
`11fc9689413421167291056d19c8fd8c05829be7f7d8ba40875d3567804441b3`, built twice
byte-identically by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after
sha256/size verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0
(`7ec3f5b  made for`). A publish would be an **Update** of the existing entry (not done by this
job).

**Coverage rows.** `/compactmachines upgrades add <upgrade>` -> **tested** (hosted upgrades
phase: the refusal names the requested id and the held item's components are byte-identical
before and after; the SELFTEST inversion expected a change and exited 1).
`/compactmachines upgrades remove <upgrade>` -> **tested** (the same refusal with its own id).
`/compactmachines enable_basic_templates` -> **tested** (the readout says all eight templates are
already available, and `give new tiny` still gives its template item).
The room-upgrade registry, its upgrade items and their room-side processing ->
**blocked(no-room-upgrade-registry)**: the pin registers a component *name* but the jar's upgrade
types are code objects gated behind a feature flag no world can enable here, their room-side
inventory/menu/processors do not exist in the port, and the jar's upgrade item datapack is empty
(the greps above). The `basic_templates` datapack enable branch -> **not ported**: the port has no
such pack (its eight templates and eight machine recipes are code), so the jar's enable branch is
unreachable and its readout is the surface covered above.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar inventory (`unzip -l` for the command and upgrade classes and the `basic_templates` pack), the upstream `command/{RoomUpgradesSubcommand,EnableBasicTemplatesSubcommand,Commands}.java` and `room/upgrade/RoomUpgrades.java` at 9353542, the SDK's `command/mod.rs` argument values and feature-flag/pack surfaces, and the prior runs' mirrored logs.

## Next slice

Family: **the jar's `rooms` subcommands the port does not carry: `rooms summary` and
`rooms find chunk|connected_to|player`** - the gap line is the upstream
`CMRoomsSubcommand.make()` (`summary`) and `CMFindRoomSubcommand.create()` (`find`) against the
port's single `compactmachines rooms` word. Tier fit: a `deep` port's command/store half - all
three find forms read state the port already keeps (the room store's site and dimension, a placed
machine's binding, the player's room at their feet), plus the pin's `column_pos` argument. The
jar's `find connected_to` needs a bound machine block entity at a position and `find player` a
player in the compact dimension; both refusals are part of the family. Concrete in-game
assertion: after creating two rooms A and B, `/compactmachines rooms summary` answers the count
(2), `/compactmachines rooms find chunk <A's chunk x z>` names A and `<B's>` names B while a
chunk with no room is refused, `/compactmachines rooms find connected_to <machine A pos>` names A
and a non-machine position is refused, `/compactmachines rooms find player @s` inside A names A
and from the Overworld is refused, and `SELFTEST=1` inverts the summary count (expects 3) and must
end `EXIT:1`.

## Top-up slice 24 (2026-12-20) - the jar's rooms subcommands: summary and find (0.2.23)

**Gate (first).** The notes tail carried the `## Next slice` above (quoted verbatim at dispatch).
Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). `precheck-mod.py compactmachines` exits **0** with "DO NOT DISPATCH - already ported"
(the continuation-slice case: this is a top-up of an existing port, not a new one). Manifest
re-measured at the gate: **0.2.22** at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` (already the
campaign pin). Registry state re-read with `gh`: `mods/compactmachines.toml` on `main` has
**0.2.20** as its newest version, and open PR **#3333** ("Update compactmachines 0.2.22", head
`submit/compactmachines-0.2.21`) carries **0.2.22**, so **0.2.23** is the next unused version.
Delivered package at the gate: **112,033 B**, sha256
`11fc9689413421167291056d19c8fd8c05829be7f7d8ba40875d3567804441b3` (0.2.22).

**The jar's rule, re-derived at the gate** (the classes are in
`ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar`; the behaviour was read from the
public clone `ports/_shared/upstream/compactmachines` at `9353542`):

- `CMRoomsSubcommand.make()`: the `rooms` literal has `summary` (and `find`); `summary` answers
  `CommandTranslations.ROOM_COUNT` with `roomRegistrar(server).count()` - the port answers the same
  key with its store's room count. Upstream's own FIXME says the count is not per dimension.
- `CMFindRoomSubcommand.create()`: `find chunk <column_pos>` answers
  `Room at chunk %s has ID: %s` from `chunkManager().findRoomByChunk(chunkPos.toChunkPos())`, or
  `Room not found at chunk: %s` (the column position is what is printed, though the lookup is by
  chunk); `find connected_to <block_pos>` reads the block at the position - a non-machine block is
  `MachineTranslations.NOT_A_MACHINE_BLOCK` (whose component is empty), a machine block entity
  that is not a `BoundCompactMachineBlockEntity` answers `Does not appear to be a bound machine
  block.`, and a bound one answers `RoomTranslations.MACHINE_ROOM_INFO` (`Machine at %1$s is bound
  to a %2$s size room at %3$s`); `find player <player>` refuses a player who is not in
  `CompactDimension.LEVEL_KEY` (`PLAYER_NOT_IN_COMPACT_DIM`, whose fallback is the empty string)
  and otherwise answers `PLAYER_ROOM_INFO` (`Player '%1$s' is inside room %2$s.`) or
  `UNKNOWN_ROOM_BY_PLAYER_CHUNK` (`Room not found at chunk: %s`) from the player's chunk.
- `GraphChunkManager.findRoomByChunk` maps a room to **every chunk of its outer AABB**
  (`MathUtil.getChunksFromAABB(outerBounds)`), not only the centre chunk.

**Landed subset.** `src/runtime.rs` (the `Command` variants `RoomsSummary`,
`FindChunk { x, z }`, `FindConnectedTo { pos }`, `FindPlayer { player }`; the four `parse` arms;
`Store::room_in_chunk` - the outer-box chunk span of a room, the jar's chunk graph - and
`Store::room_of_machine` - the room a binding opens, nothing for a pending machine or a lost
code; three new unit tests, **77 total**), `src/support.rs` (four new usages at op level 0, as
upstream declares no `requires`; the `words_of` `ColumnPos` arm; the four dispatch arms; the
`machine_room_line` helper the `info` arm now shares, and `code_in_chunk`/`template_of`; the
pinned usage-list test updated), `src/lib.rs` and `src/support.rs` doc comments, `horizon-mod.toml`
0.2.23 + description, `Cargo.toml` 0.2.23, `README.md`, `CONTENT.md`, and `tools/e2e.sh` (the
rooms-find phase; the SELFTEST inversion moved to it from the upgrades phase, which now asserts
unconditionally).

**TDD red first, hosted.** Two earlier attempts were ladder-red before the test could run: run
**50640657461** failed at fmt (two rustfmt diffs in the hand-written test code - no local rustfmt
is licensed on the host), and run **50641489035** failed at compile (`E0004`: the new `Command`
variants made the `support.rs` match non-exhaustive; the red commit then carried four no-op arms
as its compile scaffold). Run **50642028545** (`3a10e3b`) is the red: fmt `EXIT:0`; `unit.log`
**74 passed; 3 failed** - exactly the three new tests
(`a_chunk_names_the_room_whose_shell_covers_it`, `a_machine_names_the_room_it_is_bound_to`,
`the_rooms_subcommands_parse`); the e2e job was skipped by `needs: ladder`.

**The green attempts.** Run **50643322842** was cancelled: it was queued when the final bytes
(docs in the package) were pushed, and the workflow's concurrency group cancels the superseded
run. Run **50644648104** failed at compile (`E0308`: the `find player` match mixed `Text` and
`String`; the `None` arm now wraps its line in `Text::literal`). Run **50647863828** is the
green.

**Verification (hosted Tier G, run 50647863828, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `d8f5ac6`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `77 passed; 0 failed` (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 3b7f91e1…2da5`, `BUILD_CMP=identical`, `PACKAGE_SIZE=114609` |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) |
| e2e default | `Number of registered rooms: 2`; `Room at chunk [30008, 30008] has ID: P62F-ZYZV-QZW0`; `Room at chunk [30008, 28984] has ID: 0PJ4-D0DQ-TTQR`; `Room not found at chunk: [0, 0]`; `Machine at 0 100 0 is bound to a 7x7x7 size room at P62F-ZYZV-QZW0`; `No bound machine at 5 100 5`; `Player 'Player88473' is inside room P62F-ZYZV-QZW0.`; `Player 'Player88473' is not in the compact dimension.`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the summary to count one room more than the two this world has` -> `FAIL: SELFTEST: expected the summary to count 3 rooms, got 2` + `EXIT:1` (`e2e-selftest.log`) |
| screenshot gate | `SHOT_GATE=PASS run=50647863828 mod=compactmachines frames=4` |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 4 frame(s), sha256 50fccc017891db61444ea9475b3a236202f6ec0fa12b57c15ad9cd5b79828764, 0459123753e6e266f11d6b4c6ae1fc31835aafa0f892f68534bce78a085c3979, c7a9c255e53d7cf255ee7a84ce42a712057af502ef74f0128262e358db7ebb0d, de7eab62700ec6abe7012bdb589fc73e72e07b07f11023424d1b3f91e566cc11, verdict recorded, PNGs deleted

The four frames (`e2e-shots-50647863828`, mirrored to
`../_shared/evidence/compactmachines/shots-50647863828/`) were read-open by the agent. The soaryn
frame is the vast dark checkered floor to the horizon with the magenta (#7B2FBE) wall band; its
chat names `Internal Size: 45 x 45 x 45`, the machine bound to a 45x45x45 room at
`5AFA-FA5U-Q6PV`, that room's attachment and owner, `Cooldown: none` and `entries = 1`. The
rebound-room frame is the inside of the small sealed room the rebound machine opened, its chat
naming `Machine at 30008 1 28984 is bound to a 3x3x3 size room at 6Z11-96KF-K7M0`, the same
room's attachment and `entries = 1`. The upgrades-readout frame shows the Overworld arena with
the two `No room upgrades are registered (...); nothing changed.` refusals, the
`Basic templates are already available…` readout and the held machine item in hotbar slot 1 with
no upgrade component line. The rooms-find frame is a room interior whose chat carries
`Machine at 0 100 0 is bound to a 7x7x7 size room at P62F-ZYZV-QZW0`,
`No bound machine at 5 100 5` and `Player 'Player88473' is inside room P62F-ZYZV-QZW0.` - the
parsed assertions of the new phase, visible. All four agree with the parsed assertions; no
discrepancy. Verdict in `shots-50647863828/shots-verdict.txt`; the PNGs were deleted locally
after the record (hashes kept in `shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Package verdict: changed.** 0.2.23: **114,609 B**, SHA-256
`3b7f91e1fe31f2772d7af969f49bdba9bba73cad95538916fd4300ab87732da5`, built twice
byte-identically by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after
sha256/size verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0
(`7ec3f5b  made for`). A publish would be an **Update** of the existing entry (not done by this
job).

**One harness cosmetic found by the run and fixed after it.** The PASS line's `` `rooms` `` was
inside a double-quoted `echo`, so the shell ran `rooms` as a command (`tools/e2e.sh: line 2717:
rooms: command not found` in `e2e-human.log`) and printed the word empty. The tree now says the
plain word; no assertion, gate or package byte depends on the PASS text, so the recorded run
stands as the slice's evidence.

**Coverage rows.** `/compactmachines rooms summary` -> **tested** (the summary counted the two
rooms of a fresh world, and the SELFTEST inversion expected 3 and exited 1).
`/compactmachines rooms find chunk <x> <z>` -> **tested** (each room was named from its own
column and the empty chunk [0, 0] was refused). `rooms find connected_to <pos>` -> **tested**
(machine A named room A; a non-machine block was refused with the position). `rooms find player
<player>` -> **tested** (inside room A it named A, and from the Overworld it was refused as not
in the compact dimension). The jar's player-target forms of `give` and `teleport` -> **not
ported** (the next slice below). `findRoomByChunk`'s per-dimension caveat -> **not ported**: the
jar has one compact dimension and its count is global (its own FIXME); the port's store is
global too, one room per site across every level.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0+§9, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, `README.md`, `CONTENT.md`, `RECEIPT.md`, the jar inventory (`unzip -l` for the `command/rooms/` classes), the upstream `command/rooms/{CMRoomsSubcommand,CMFindRoomSubcommand}.java`, `room/spatial/GraphChunkManager.java`, `command/{Commands,CMGiveMachineSubcommand,CMTeleportSubcommand,SpawnSubcommand}.java`, `i18n/{CommandTranslations,RoomTranslations}.java` at 9353542, the SDK's `command/mod.rs` argument values and the `column_pos` kind, and the prior runs' mirrored logs.


## Top-up slice 25 (2026-12-20) - the jar's player-target forms of give and teleport (0.2.24)

**Gate (first).** The brief named the family (the notes tail was an empty `## Next slice` header at dispatch); it is FINDINGS §1's command inventory line *"`give new <template>` / `give existing <room-code>` (with an optional player)"* and `teleport` against the port's usages, which carried no player target. Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate: `licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0). Manifest at the gate: **0.2.23** at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` (already the campaign pin, no recut; the version moved to 0.2.24 with the product change). Delivered package at the gate: **114,609 B**, sha256 `3b7f91e1…2da5` (0.2.23). Registry state re-read with `gh`: `mods/compactmachines.toml` on `main` has **0.2.20** as its newest version (owners `["AdLf0208"]`), open PR **#3333** `Update compactmachines 0.2.23` (branch `submit/compactmachines-0.2.21` on the fork `AdLf0208/horizon-mods`) carries up to **0.2.23**, so **0.2.24** is the next unused version. No live owner (0 `compactmachines` entries in `~/.cache/gh-slice/active-jobs`). Gate log: `../_shared/evidence/compactmachines-target/gate.log`.

**The jar's rule, re-derived at the gate** (public clone `ports/_shared/upstream/compactmachines`, head `9353542`; the two command files are byte-identical at `83eaf43a`, the commit FINDINGS names):

- `CMGiveMachineSubcommand.make()`: `give` requires GAMEMASTERS and has the source-player branches `give new <template>` / `give existing <room>` (`src.getPlayerOrException()`), plus `giveSpecificPlayer = Commands.argument("player", EntityArgument.player())` with the same two branches under it, executed by `giveNewMachineSpecificPlayer` / `giveExistingRoomSpecificPlayer` - both call the same `createAndGiveNewMachine`/`createAndGiveExistingRoom` with the resolved target instead of the source.
- `CMTeleportSubcommand.make()`: `tp` requires GAMEMASTERS; `teleport <room>` uses the source player, and `teleport <player> <room>` resolves `EntityArgument.getPlayer(ctx, "player")` and calls the same `teleportToRoom`.

**The pin surfaces re-derived.** `CommandArgumentValue::Player(PlayerRef)` (`horizon-mod-vocab/src/command/mod.rs:74`), the `<name:player>` usage kind (`players` + `single`, `native_server/argument_kinds.rs`), and `PlayersHost::player(uuid)` resolving any online player. The invocation's `literals` and `arguments` are two separate lists (arguments in parse order), so the glue rebuilds the typed line.

**The dispatcher's branch order (a platform finding).** `register_dispatcher` walks each tree level's children as a `serde_json::Map`, which is a `BTreeMap` unless `preserve_order` is enabled - and the pin enables only `raw_value` (`horizon-client/Cargo.toml`; no `indexmap` in `Cargo.lock`). Same-position argument branches are therefore tried **alphabetically by argument name**, and `parse_nodes` keeps the first fully-read valid potential (stable sort). With the plain form's argument named `code`, the greedy `text` of `teleport <code>` swallowed `@s <room>` ("Unknown or incomplete command", run 50665239947). The code argument is now named `room` (the jar's own name), so `player` < `room`: the selector branch is tried first, and the plain form still parses (the player branch needs a room after the name). `give` was never affected: at its node the `new`/`existing` literals are preferred over the player argument. The ordering constraint is commented at `declare_commands`.

**Landed subset.** `src/runtime.rs` (the `Command` variants `GiveNew`, `GiveExisting`, `Teleport` carry `target: Option<u128>`; the `parse` arms `["give", <uuid>, "new", <template>]`, `["give", <uuid>, "existing", <room>]` and `["teleport", <uuid>, <room>]` beside the source forms; the new test `the_player_target_forms_parse`, **78 tests total**), `src/support.rs` (the three usages `give <player:player> new <template:text>`, `give <player:player> existing <room:text>`, `teleport <player:player> <room:text>` at level 2; `command_player` resolving the typed target or the source; the three dispatch arms; `give` now takes the recipient and answers the source; `words_of` puts a leading player argument back between the literals), `horizon-mod.toml` 0.2.24 + description, `Cargo.toml` 0.2.24, `README.md`, `CONTENT.md` and `tools/e2e.sh`.

**TDD red first, hosted.** Run **50657133230** (`e9d4b99`): fmt `EXIT:0`; `unit.log` **77 passed; 1 failed** - exactly `runtime::tests::the_player_target_forms_parse`, panicking `left: Unknown right: GiveNew { target: Some(7), template: Tiny }` - and the e2e job was skipped by `needs: ladder`. The first red attempt, run **50655288636** (`7961d48`), was a `cargo fmt --check` red on the new test's one-line `assert_eq!` (fn-call width 60), fixed with the formatter's exact diff and kept.

**Runs that found defects (all kept; the record is the final run).**

| run | head | what it found |
|---|---|---|
| 50655288636 | `7961d48` | fmt red on the new test's assert (superseded) |
| 50657133230 | `e9d4b99` | **TDD red** (above) |
| 50660795690 | `e7c94b3` | fmt red: `USAGE_GIVE_EXISTING_PLAYER` wraps, the two give-player tuples go vertical |
| 50663285120 | `0e152aa` | unit red: the test expected `Unknown` for `teleport <uuid> ZZZZ-ZZZZ-ZZZZ`, a valid code shape (the store checks existence, not the parser) - the expectation was wrong, the target arm worked |
| 50665239947 | `5cdcbb5` | ladder green, package deployed; e2e red: `FAIL: teleport @s KVYX-WPPH-32RL moved nobody into a room` - the dispatcher's alphabetical branch order (above) |
| 50668891178 | `2494cbd` | ladder green, package deployed; e2e red: `FAIL: the empty player selector was not refused by the dispatcher: Only one player is allowed, but the provided selector allows more than one` - `@a` is a multi-player selector; `@p[tag=…]` is the single-player empty one |

**Verification (hosted Tier G, run 50672583578, conclusion success, push-triggered on `test/github-actions-compactmachines` @ `2494cbd`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `78 passed; 0 failed` (the 77 baseline + the target-forms test) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = cb5a1bf141319943dbc05d4cddc365905e16611785923e2f985f408dd93720b8`, `BUILD_CMP=identical`, `PACKAGE_SIZE=116356` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `give @s new compactmachines:tiny: one new_machine whose room_template is tiny`; `give @s existing KVYX-WPPH-32RL: one machine carrying A's room_code`; `teleport @s KVYX-WPPH-32RL: arrived at 30008 1 30008, the info room line names A`; `Room [ZZZZ-ZZZZ-ZZZZ] could not be found.` with the feet unchanged; `No player was found` for `@p[tag=zzz_no_such_tag]`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting teleport @s to leave the player in the Overworld, which it does not` -> `FAIL: SELFTEST: expected the player to stay in the Overworld, but teleport @s arrived in a room at 30008 1 30008` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=50672583578 mod=compactmachines frames=5` |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 5 frame(s), sha256 bca701b83fedcdd809501a2ec107c075de546f56efe7e51aefe197dcbed0a04d, 8593f4f61683862a8597963a67f0d171438d73e244f4b60fc6eacdda9177471c, 394a80eb05b281095f6a4822d789c20bddac2e5b3ec40adf51924ce9d167af64, 6e92a9fe59116b1b611f37e4a0c781b9c6c647038294a52592e517c88dcdecf3, 3f6e802a2b23abc72b43b50f5e4f297a2f5acd88930aeb5176db4e44830ff0dc, verdict recorded, PNGs deleted

The five frames (`e2e-shots-50672583578`, mirrored to `shots-50672583578/`) were read-open by the agent. The target-forms frame is the inside of the small room `teleport @s` entered: the dark checkered shell and the magenta band, sealed; its chat carries `Attachment: room 50KT-TBFK-F022, owner …`, `Cooldown: none`, the device line (`entries = 1`), `Room [ZZZZ-ZZZZ-ZZZZ] could not be found.` and the red `No Player was found` - exactly this slice's parsed assertions, visible. The other four are the phases the run also executed (soaryn 45x45x45, the rebound 3x3x3, the upgrades readout, the rooms-find readout) and each agrees with its parsed lines. No discrepancy. Verdicts in `shots-50672583578/shots-verdict.txt`; the PNGs were deleted locally after the record (hashes kept in `shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full; push-triggered runs on test/github-actions-compactmachines - the dispatch admission refused workflow_dispatch with the queue backlog at cap, so the push-triggered twin ran); single backend: no other backend tried

**Package verdict: changed.** 0.2.24: **116,356 B**, SHA-256 `cb5a1bf141319943dbc05d4cddc365905e16611785923e2f985f408dd93720b8`, built twice byte-identically by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0 (`7ec3f5b  made for`). A publish would be an **Update** of the existing entry (not done by this job; PR #3333 was not touched).

**Coverage rows.** `/compactmachines give <player> new <template>` -> **tested** (hosted: `@s` got exactly one tiny machine). `/compactmachines give <player> existing <room>` -> **tested** (the machine carried A's code). `/compactmachines teleport <player> <room>` -> **tested** (the arrival at y=1 and the info room line naming A; the inverted SELFTEST leg fails on it). An unknown room in the target form -> **tested** (refused, no move). A player argument matching nobody online -> **tested** (the dispatcher's `No player was found`). A target **other than the source** -> **not testable in this harness** (one client only): the resolution is the same `host.player(uuid)` the `eject <player>` leg already proved in game, and the argument's typing is proved by the dispatcher refusal. Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar inventory, the upstream `command/{CMGiveMachineSubcommand,CMTeleportSubcommand}.java` at 9353542, the SDK's `command/mod.rs` argument values, the pin's `horizon-command` dispatcher and `serde_json` manifest, and the prior runs' mirrored logs.

## Top-up slice 26 (2026-12-20) - the machine's piston push reaction (0.2.25)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the machine's piston push reaction (`PushReaction.IGNORE`)**, the open half of this
> file's Gaps row *"The machine's note-block instrument (`COW_BELL`) and `PushReaction.IGNORE`"*:
> the content block declaration now has `push_reaction: Option<PushReaction>`
> (`horizon-mod-vocab/src/content/content_declarations.rs:33-34`, re-gated at 7ec3f5b), so the
> jar's `PushReaction.IGNORE` on both machine blocks is expressible; the note-block instrument is
> re-gated in the same slice and recorded if still absent. Tier fit: a `deep` port's carried-content
> half (one content field, no new hook). Concrete in-game assertion: place a machine beside a
> piston aimed at it, power the piston, and assert the machine is still at its position (a `ctl
> block` read) while a stone block in the same rig moves (the differential); `SELFTEST=1` inverts
> the machine expectation (it must move) and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). `precheck-mod.py compactmachines` exits 3 ("already ported" - a continuation, not a new
dispatch). Manifest at the gate: **0.2.24** at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` -
already at the campaign pin, **no recut** (the version moved to 0.2.25 with the product change).
Registry state re-read with `gh`: the GitHub entry `main` head is **0.2.20** (versions
0.2.20/0.2.19/0.2.18/…, owners `["AdLf0208"]`), open PR **#3333** `Update compactmachines 0.2.24`
(branch `submit/compactmachines-0.2.21`) carries up to 0.2.24, and **0.2.25 was unused**.
Delivered package at the gate: **116,356 B**, sha256
`cb5a1bf141319943dbc05d4cddc365905e16611785923e2f985f408dd93720b8` (0.2.24). No live owner (no
`compactmachines` entry in the active-jobs registry). `gh-slice.sh route compactmachines --kind
full` at the gate: `ROUTE_BACKEND=github` (`GH_ACTIVE_JOBS=19`, queued backlog >= 20; Cloudflare
ineligible for slice kinds; Sengi credits-exhausted; Groundbox quota-exhausted; CircleCI token
invalid/suspended), runner `ubuntu-24.04`; the runs are **push-triggered** on
`test/github-actions-compactmachines`. Gate log: `../_shared/evidence/compactmachines-push/gate.log`.

**The jar's rule, re-derived at the gate** (public clone `ports/_shared/upstream/compactmachines`,
head `9353542`): `Machines.java:29-34` has one `MACHINE_BLOCK_PROPS` with
`.instrument(NoteBlockInstrument.COW_BELL)` (line 31) and `.pushReaction(PushReaction.IGNORE)`
(line 32), and both `new_machine` (line 41) and `machine` (line 44) are built from it.

**The pin surfaces re-derived.** The content block declaration carries
`push_reaction: Option<PushReaction>` (`horizon-mod-vocab/src/content/content_declarations.rs:34`);
the JSON spelling of `PushReaction.IGNORE` is `"IGNORE_ENTITY"` (the constant names are
`SCREAMING_SNAKE_CASE`; `horizon-mod-package/src/content.rs` has its own test looping
PUSH_PULL/PUSH/POPPED/IMMOVEABLE/IGNORE_ENTITY). **The note-block instrument is still not
expressible** (the re-gate): `grep instrument` finds 0 hits in the declaration struct and 0 in the
package content schema; the engine has the fact (`horizon-world/src/level/data.rs:74 pub
instrument: u8`) but no mod declaration writes it. The pin's `note_block_play` hook can change a
playing note block's instrument, but that is a behaviour slice, not the declaration, and is out of
this carried-content half. The Gaps row keeps the instrument half.

**Landed subset.** `data/compactmachines/horizon/block/{machine,new_machine}.json`
(`"push_reaction": "IGNORE_ENTITY"`), `src/support.rs` (the declaration test
`the_machine_blocks_ignore_pistons_as_the_jar_does`, reading the two packed files with
`include_str!` - the constructionstick pattern), `tools/e2e.sh` (the piston phase; the SELFTEST
inversion moved to it from the player-target phase, which was proven in run 50672583578),
`horizon-mod.toml` 0.2.25 + description, `Cargo.toml` 0.2.25, `README.md`, `CONTENT.md`,
`RECEIPT.md`, the hosted-built package.

- the piston phase: a piston aimed at a `new_machine` and an identical piston aimed at a stone
  block, both powered by a redstone block; the stone is pushed one block east (the differential
  that proves the rig is powered) while the machine stays at its position;
- `SELFTEST=1` inverts the machine expectation (it must move), with the `(selftest, must fail)`
  marker the hosted leg greps.
- **Recorded:** at this pin a machine's own mod block entity already keeps a piston from moving it
  (`PistonBaseBlock.isPushable`'s block-entity rule, which `IGNORE_ENTITY` shares with the
  default), so the in-game leg proves the end-to-end observable but cannot by itself distinguish
  the declared reaction; the declaration test is what pins the field.

**TDD red first, hosted.** Run **50683038620** (`62818b3`): `fmt.log` EXIT:0, `unit.log` **78
passed; 1 failed** - exactly `support::tests::the_machine_blocks_ignore_pistons_as_the_jar_does` -
and the e2e job was skipped by `needs: ladder`. Then the declaration and the version went in.

**Verification (hosted Tier G, run 50684269573, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `3ce93f8`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `79 passed; 0 failed` (the 78 baseline + the declaration test) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 11afe5ad…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=117100` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `the piston pushed the stone: 11,100,12 is now minecraft:piston_head`; `the machine at 11,100,10 stayed: compactmachines:new_machine (the piston did not push it)`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the piston to push the machine, which its IGNORE_ENTITY reaction prevents` -> `FAIL: SELFTEST: expected the machine to move, but it stayed at 11,100,10 (the push reaction held)` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=50684269573 mod=compactmachines frames=5` |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 5 frame(s), sha256 6d3e0b64717457d2de834d0a72c4b2cccf09e62e24360dd095679700f78437be 309124e7b0969105f44721701b2aafd64b04179d6a85e88cf12848532b6b6baa b4d557b32a865bf02f0091613907d97c912acfe6be51f7ae20553fbf9ad6ec22 44d8513dfd3309ae777791bdc9c090b35ee2c6a7dc95af00b8553578bb8398fb 2b0a4f3baf4cebdc7902a13f1af35a7eb9319ae0fe3856c956a20a2ff806a056, verdict recorded, PNGs deleted

The five frames (`e2e-shots-50684269573`, mirrored to
`../_shared/evidence/compactmachines/shots-50684269573/`) were read-open by the agent and each
agrees with the parsed assertions of the same run, no discrepancy: the soaryn frame is the vast
checkered floor with the magenta band, sealed, its chat naming the 45x45x45 room `52Y6-3XKK-5LN0`,
the bound machine, the attachment and the device line; the target-forms frame is inside a small
sealed room whose attachment names `72BH-N925-P542`, with the unknown-room refusal and the red
`No Player was found`; the rebound-room frame is the sealed 3x3x3 room `0005-093X-42B6`; the
rooms-find frame carries `Machine at 0 100 0 is bound to a 7x7x7 size room at 72BH-N925-P542`,
`No bound machine at 5 100 5` and `Player 'Player09478' is inside room 72BH-N925-P542.`; the
upgrades-readout frame shows both `No room upgrades are registered (...); nothing changed.`
refusals and the `Basic templates are already available…` readout. The piston phase captures no
frame of its own: its claim is a server-side block read plus the inverted SELFTEST, which a frame
of the arena could not measure. Verdicts in `shots-50684269573/shots-verdict.txt`; the PNGs were
deleted locally after the record (hashes kept in `shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full; GH queued routing at GH_ACTIVE_JOBS=19 and a backlog >= 20, push-triggered runs on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.25: **117,100 B**, SHA-256
`11afe5ad7bbe3621bb71ddbb254f861e00ef083e2e31b9cb90e9e7e954168f4e`, built twice byte-identically
by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification; `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0 (`7ec3f5b  made
for`). A publish would be an **Update** of the existing entry (not done by this job; PR #3333 was
not touched).

**Coverage rows.** The machine blocks' piston push reaction (`PushReaction.IGNORE`, declared as
`IGNORE_ENTITY`) -> **tested** (hosted piston phase: the machine stayed under a powered piston while
an identical piston pushed its stone one block east - the differential; the inverted SELFTEST leg;
unit: both packed declarations carry the field). The note-block instrument (`COW_BELL`) -> **still
not expressible** (no declaration field at 7ec3f5b; the `note_block_play` hook is a future
behaviour route, not this declaration). Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar inventory, the upstream `machine/Machines.java` at 9353542, the SDK's `content_declarations.rs` and `content.rs`, and the prior runs' mirrored logs.

## Top-up slice 27 (2026-12-21) - the machine's block entity as a read source beside the world file (0.2.26)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the machine's block entity as a readable source (the Gaps row "Block entity reads")** -
> the pin has `native_with_mod_block_entity` (API 18) now, so a placed machine's own saved compound
> (its room code and template) can be read instead of trusting only the world file. Tier fit: `deep`
> port's room half (the machine binding, no new dimension surface). Concrete in-game assertion: place
> a bound machine for room A, stop the world and delete its `rooms.dat` line, relaunch and click it:
> it still opens A (`/compactmachines info` names A) because the code came from the block entity,
> while a `new_machine` with no stored code makes a fresh room (the differential); `SELFTEST=1`
> inverts the A expectation and must end `EXIT:1`. Re-gate API 18's exact read surface first and record
> the ruling that makes the block entity a read source beside the world file.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: **0.2.25** at `horizon = 7ec3f5b46c…` / `mixins =
e59da909…` - already at the campaign pin, **no recut** (the version moved to 0.2.26 with the product
change below). Registry state re-read with `gh` at the gate: the GitHub entry `main` head is
**0.2.20** (owners `["AdLf0208"]`), open PR **#3333** `Update compactmachines 0.2.25` (branch
`submit/compactmachines-0.2.21`, head `141d25a6`) carries 0.2.21..0.2.25, so **0.2.26 is the next
unused version**. Delivered package at the gate: **117,100 B**, sha256
`11afe5ad7bbe3621bb71ddbb254f861e00ef083e2e31b9cb90e9e7e954168f4e` (0.2.25). No live owner (no
`compactmachines` entry in the active-jobs registry). `gh-slice.sh route compactmachines --kind
full` at the gate: `ROUTE_BACKEND=github` (the GH queued fallback; Cloudflare ineligible for slice
kinds; Sengi credits-exhausted; Groundbox quota-exhausted; CircleCI token invalid/suspended). Runs are
**push-triggered** on `test/github-actions-compactmachines`. Gate log:
`../_shared/evidence/compactmachines-blockentity/gate.log`.

**The pin surface re-derived at the gate (the exact read surface).** The old gap row said *"a hook
cannot read another block entity's saved compound at an arbitrary position"*; the pin now has the
block-entity host area (`horizon-mod-vocab/src/host/block_entities.rs`, reached through `Host`, so
also from `ServerHost`):
- `fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef>` (`:11`) - any
  block entity in a loaded chunk of an open level ("An entity taken out for its tick cannot be read
  in that tick");
- `BlockEntityRef::data(host) -> Option<Compound>` (`:58`, `BlockEntity.saveWithoutMetadata`), plus
  its identity reads (`kind`, `position`, `level`, `name`, `viewers`, `data_slots`, `item_slot`);
- the writes `BlockEntityRef::merge_data(host, Compound)` (`:116`, the `/data merge block` path) and
  `replace_data(host, Compound)` (`:126`, the saved payload replaced, identity and position kept),
  `set_changed` (`:136`).
The engine's `native_with_mod_block_entity` (`horizon-client/src/game/native_hooks/shared.rs:2278`)
is the internal helper behind this surface (it acts on a mod block entity at a position and marks
the chunk changed).

**The ruling (why the block entity is a read source beside the world file).** The world file stays
the authority: it holds the room records (site, template, dimension, owner, spawn), every player's
entry history and each machine's binding, and it is what every readout in this port already answers
from. The machine's block entity is a **copy of its binding** (the jar's own design: its
`BoundCompactMachineBlockEntity` saves `room_code` + `owner`, its unbound one `template_id`), so it
is read **only when the file names nothing for that machine** - a crash between a bind and the next
save, a lost file - and what it says is adopted back into the file. When both know the machine, the
file wins (a stale block copy can never override it). It is not a substitute for the room record:
the block carries the binding, not the room's site/owner/dimension, so a lost **room** line is
still lost.

**The jar's rule, re-derived at the gate** (`ports/_shared/licence-cache/compactmachines-neoforge-7.0.81.jar`
684,420 B; source clone `ports/_shared/upstream/compactmachines` head `9353542`):
`IBoundCompactMachineBlockEntity.NBT_OWNER = "owner"`, `NBT_ROOM_CODE = "room_code"`;
`IUnboundCompactMachineBlockEntity.NBT_TEMPLATE_ID = "template_id"`; `BoundCompactMachineBlockEntity`
saves/loads both in `saveAdditional`/`loadAdditional`. The port writes the same keys.

**Landed subset.** `src/runtime.rs` (`MACHINE_ROOM_CODE_KEY`/`MACHINE_TEMPLATE_KEY`/
`MACHINE_OWNER_KEY`; `binding_from_saved(room_code, template_id, owner)` - a valid code is a bound
machine, else a known template a pending one, anything unreadable none, never a guess;
`Store::machine_binding(key, saved)` - the file's entry or the adopted saved copy; two new unit
tests, **81 total**), `src/support.rs` (`saved_machine` - the handle read and decode;
`machine_data`; `remember_machine` - the write, `replace_data` so the other kind's key is cleared;
`stored_binding`; `machine_binding` - the read and the adoption marked dirty; the writes at
placement, at every click, at `rebind`, the clear at `unbind`; the reads in the click, the
no-device click, `rebind`, `unbind` and `rooms find connected_to`), `horizon-mod.toml` 0.2.26 +
description, `Cargo.toml` 0.2.26, `README.md`, `CONTENT.md`, and `tools/e2e.sh` (the new final phase).

- The e2e phase: a `normal` machine is placed, entered (room A), its code read; `data get block`
  prints `room_code: "<A>"` from the block entity itself; the machine's line is deleted from
  `rooms.dat`, the world is relaunched, and a click still opens A (the info room line names it)
  and the store adopts the code again;
- Differential 1: a machine carrying nothing makes a fresh 3x3x3 room.
- Differential 2: a `tiny` machine whose **pending** line was deleted still makes a 3x3x3 room
  from the block's `template_id` (the fallback a bare click would give is `normal`'s 7x7x7).
- `SELFTEST=1` inverts the A expectation (it expects no room A line), so the inverted leg fails on
  the new assertion; the piston phase's inversion was removed (it was proven in run 50684269573).

**TDD red first, hosted.** Run **50710427584** (`668e914`): `fmt.log` EXIT:0, `unit.log`
**79 passed; 2 failed** - exactly
`runtime::tests::a_machines_saved_data_means_what_the_jar_saved` and
`runtime::tests::a_machines_saved_code_is_read_only_when_the_world_file_lost_it`, both panicking at
their `todo!()` stubs - and the e2e job skipped by `needs: ladder`.

**A formatter red and a queue stall (both recorded).** Run **50712113400** (`efd046e`) failed at
`cargo fmt --check` on three hunks of the new support code (the owner insert, the `stored_binding`
chain, the `rebind` write); the formatter's exact diff was applied by hand (no local rustfmt ran -
the guard forbids it). The next run, **50713682870**, waited in the GitHub Actions queue past the
watcher's 1800 s queue-age limit (it was marked `queued-stalled`; the ladder then ran green and the
e2e job got a runner) - a backlog delay, not a failure: no re-dispatch was made, the watcher was
re-attached and the run completed.

**Verification (hosted Tier G, run 50713682870, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `fdb1288d0c18b2c7397618547dde4e7ff57e92f0`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `81 passed; 0 failed` (the 79 baseline + the 2 new) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = f3adb40a…c3297`, `BUILD_CMP=identical`, `PACKAGE_SIZE=120177` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` (`compactmachines 0.2.26 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`) / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `room A: A8VY-ASQT-S6KX`; `data get block 0 100 0: … {room_code: "A8VY-ASQT-S6KX", x: 0, y: 100, z: 0, id: "compactmachines:machine"}`; `deleted the machine line of A from the world file`; `after the store line was deleted: Machine at 30008 1 30008 is bound to a 7x7x7 size room at A8VY-ASQT-S6KX`; `the store adopted the block entity's binding again`; `a machine with no stored code made a fresh room WK17-LTJX-3187`; `deleted the pending line of the tiny machine at 8,100,0`; `after the pending line was deleted: the block's template made Machine at 31032 1 28984 is bound to a 3x3x3 size room at 459J-5N28-PZ6S`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the machine whose store line was deleted to open a fresh room, which its block entity's code prevents` -> `FAIL: SELFTEST: expected no room Q2H2-N91L-X3Q5 line, but the machine opened it: Machine at 30008 1 30008 is bound to a 7x7x7 size room at Q2H2-N91L-X3Q5` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=50713682870 mod=compactmachines frames=5`; `screenshot gate: 5 PNG frame(s) captured in the default e2e leg` |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 5 frame(s), sha256 a97b0e299e4de7b95bea4538b09c997b4380d23947a10a697861acc8dad4bffc c07fa6e6d3824573faf792c710ea4b463cc6f7a4490ec65e2ec8569974d35c79 a7568ce51a35dcbc36f72af12669b53ecf162f3c0ba19918208dfc69d6eeacab b2a60a5c08b2020007ed15407f7cba30abd4926489e575f55517f0112bd71a5d 788c2d0db153e9134d0d8d52fd22be09962164f1acb670a7e0532853f581f0d9, verdict recorded, PNGs deleted

The five frames (`e2e-shots-50713682870`, mirrored to `../_shared/evidence/compactmachines/shots-50713682870/`)
were read-open by the agent against the parsed assertions of the same run; all agree, no discrepancy:
the soaryn room (45x45x45 `D1T0-JF80-9G6Q`, sealed, the magenta band, the attachment and the device
line), the rooms-find readout (`Machine at 0 100 0 is bound to a 7x7x7 size room at WZ11-K4RX-WFPJ`,
`No bound machine at 5 100 5`, `Player 'Player70264' is inside room WZ11-K4RX-WFPJ.`), the rebound
3x3x3 room `9QRL-0J8Z-5ZH2`, the upgrades readout (both refusals + the eight-templates line) and the
target-forms room (`WZ11-K4RX-WFPJ` with its owner, the unknown-room refusal and the red
`No Player was found`). The block-entity phase captures no frame of its own: its claim is a saved
compound read, a world-file edit and a player position, which a frame cannot carry. Verdicts in
`shots-50713682870/shots-verdict.txt`; the PNGs were deleted locally after the record (hashes in
`shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full; the gate route was the GitHub queued fallback, push-triggered runs on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.26: **120,177 B**, SHA-256
`f3adb40a613ea131c458391fd63036ba4317d018384edc3a237caf01109c3297`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification (`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b`
exit 0. A publish would be an **Update** of the existing entry (not done by this job; PR #3333 was
not touched).

**One harness cosmetic found by the run and fixed after it (the 0.2.23 precedent).** The final
`PASS:` summary line was not extended with the new phase; the phase's own echo lines and the
inverted SELFTEST leg in the same log are its evidence, and the tree now names the phase in the
summary. No assertion, gate or package byte depends on the PASS text, so the recorded run stands.

**Coverage rows.** The machine block entity as a read source -> **tested** (hosted: the saved
`room_code` read by `data get block`, the click after the world file's line was deleted opening its
room, the store's re-adoption, the template differential, the inverted SELFTEST leg; unit: the saved
data's meaning and the file-wins rule). The Gaps row *"Block entity reads"* -> **closed for the
machine binding** (the room record itself is still file-only: site, owner, dimension and spawn are
not in the block). The machine's drop path still reads only the store -> the next slice below.
Everything else keeps its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar inventory, the upstream `machine/block/*CompactMachineBlockEntity*.java` at 9353542, the SDK's `host/block_entities.rs` and the generated `BlockEntityRef` handle, and the prior runs' mirrored logs.

## Top-up slice 28 (2026-12-21) - the machine's drop reads its block entity (0.2.27)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section
replaced it):

> Family: **the machine's drop reads its block entity** - the gap line is this entry's coverage row
> *"The machine's drop path still reads only the store"*: `loot_drops` takes the binding from the
> store (or the in-memory `broken` map), so a machine broken after its store line was lost drops a
> plain machine item with no room code, while its block entity still knows it. [...]
> Concrete in-game assertion: delete a bound machine's store line, break the machine, and assert
> the dropped item carries the room code (inventory component read), while a machine with its store
> line intact drops the same item (the differential) and a machine with no block data drops a plain
> one; `SELFTEST=1` inverts the first expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: **0.2.26** at `horizon = 7ec3f5b46c…` / `mixins =
e59da909…` - already at the campaign pin, no recut. Registry state re-read with `gh` at the gate:
the GitHub entry `main` head is **0.2.20** (owners `["AdLf0208"]`, 11 versions), open PR **#3333**
`Update compactmachines 0.2.25` (branch `submit/compactmachines-0.2.21`) carries 0.2.21..0.2.25, so
**0.2.27 is the next unused version** (0.2.26 is the delivered port package, not on main or the PR).
Delivered package at the gate: **120,177 B**, sha256
`f3adb40a613ea131c458391fd63036ba4317d018384edc3a237caf01109c3297` (0.2.26). No live owner: the only
`compactmachines` job in the active-jobs registry is this slice's own session. `gh-slice.sh route
compactmachines --kind full` at the gate: `ROUTE_BACKEND=github` (the GH queued fallback: GH circuit
open on a stalled queued run, Sengi credits-exhausted, Groundbox quota-exhausted, Cloudflare
ineligible for slice kinds, CircleCI token invalid/suspended). Runs are push-triggered on
`test/github-actions-compactmachines`. Gate log: `../_shared/evidence/compactmachines-drop/gate.log`.

**The pin surface re-derived at the gate (the choice between `loot_drops` and `block_drops`).**
`surface.json` at 7ec3f5b has both hooks, and their documented shapes decide it:
- `loot_drops` (API 75) is a loot-table event: it has the loot context (block state and position)
  and **no block entity**, and it is never asked for a level-side break ("Player, explosion and mob
  block loot passes through `loot_drops` first; level-side breaks are not asked `loot_drops`").
- `block_drops` (v2) carries `dimension, pos, state, breaker, breaker_entity, block_entity:
  Option<BlockEntityRef>, tool, drops: &mut Vec<ItemDrop>, experience, cancelled`. Its doc: "For a
  player's break the removal has already taken the block entity out of the world, so its saved
  data, read before the removal (its `CustomName` too), is held through the event:
  `level.block_entity_data(entity)` reads it, and the handle is stale (reads refuse) once the event
  ends". It fires on the player's break, mob breaks, explosions **and every level-side
  `Block.dropResources`**. `LevelHost::block_entity_data(&self, entity) -> Option<Compound>` is the
  read.
- The engine proves the data is really held: `live_block_entity` reads the saved compound only
  when a `block_drops` listener is registered, `player_block_dropped` calls
  `block_entities.hold_broken(...)` around the event and `release_broken()` after it (also on a
  listener panic) (`horizon-client/src/game/native_hooks/exp_drop.rs:153-197`).

**The ruling: the drop moves into `block_drops`.** `loot_drops` cannot solve the gap by
construction: it has no block entity, and a break the level makes (piston, `/setblock destroy`,
explosion) never reaches it. `block_drops` is the pin's NeoForge `BlockDropsEvent`, the hook the
jar's own loot function models (`copy_components`, `source: block_entity`), and it edits the drop
list in place. The world file stays the first read (the same ruling as every other machine read:
it is the authority, and `break_block` hands the binding over in `broken` before unbinding it);
the block entity's saved compound is the fallback, so a machine whose store line was lost still
drops its room. `loot_drops` is removed: one writer, one hook.

**The jar's rule, re-derived at the gate** (jar `data/compactmachines/loot_table/blocks/
{machine,new_machine}.json`): `copy_components` with `source: block_entity`, including
`minecraft:custom_name`, `compactmachines:machine_color` and `compactmachines:room_code` (machine)
or `:room_template` (new_machine). This port's carried loot tables keep only the plain item (the
pin's loot cannot copy mod block-entity components); the code hook does the copying.

**Landed subset.** `src/runtime.rs` (`drop_binding(file, saved)` - the file's entry first, the
block's saved copy second; `drop_component(&binding)` - the room code of a bound machine or the
`compactmachines:<template>` of an unbound one; **five new unit tests, 86 total**),
`src/support.rs` (`MACHINE_ITEM_KEY` captured at register - `block_drops` gets a `LevelHost` with
no registry lookup, so the machine is matched in the drops list by the key; `binding_of_data`
shared by the in-world read and the event's saved-data read; `block_drops` - the file's binding
(`broken` then store + unbind), the event's `block_entity_data` fallback, then the component
written into every matching `ItemDrop` stack; `loot_drops` removed), `src/lib.rs` (the hook
swapped, the table row updated), `horizon-mod.toml` 0.2.27 + description, `Cargo.toml` 0.2.27,
`README.md`, `CONTENT.md`, and `tools/e2e.sh` (the new final phase, and the SELFTEST inversion
moved here from the block-entity phase).

- The e2e phase: a bound machine at 0,100,0 (room A), its line deleted from `rooms.dat`, the world
  relaunched, then broken in survival with a hotbar pickaxe (a creative break never drops - the
  engine's drop branch is `if !creative` - and the machine requires a correct tool): the dropped
  machine carries A's code.
- Differential 1: a machine whose line is intact drops an item carrying B's code.
- Differential 2: a `setblock` machine block with no saved binding and no file line drops a plain
  `new_machine` (no room code, no template).
- `SELFTEST=1` inverts the first expectation (it expects the dropped machine to lose the code);
  the inverted leg fails on it.

**TDD red first, hosted.** Run **50724952075** (`a6dfaed`): `fmt.log` EXIT:0, `unit.log`
**81 passed; 5 failed** - exactly `a_bound_machines_drop_carries_its_room_code`,
`a_drop_with_no_binding_anywhere_is_plain`,
`a_drops_binding_is_the_blocks_saved_copy_when_the_file_lost_it`,
`a_drops_binding_is_the_world_files_when_it_names_one` and
`an_unbound_machines_drop_carries_its_template`, all panicking at their `todo!()` stubs - and the
e2e job skipped by `needs: ladder`.

**Two hosted reds before the green, both recorded.** Run **50727196192** (`a4aed57`) failed at
`cargo fmt --check` on two hunks (the `mod_api` import list, whose line reached exactly 100
columns, and the `let key` tuple, which rustfmt keeps vertical past its 60-column call width); the
formatter's exact diff was applied by hand (no local rustfmt ran - the guard forbids it). Run
**50737459239** (`305e107`) passed the whole ladder but failed the e2e phase at
`the pickaxe is not in the hotbar`: `/give` had put the pickaxe in the main inventory. The phase now
writes it into `hotbar.0` with `item replace` and selects slot 1. The queue was congested all
afternoon: four runs were marked `queued-stalled` at the watcher's 1800 s limit and re-attached
(a backlog delay, not a failure - no re-dispatch was made).

**Verification (hosted Tier G, run 50753301032, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `b19050890af18bab1c3a59328a9b6c2ad2350c07`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `86 passed; 0 failed` (the 81 baseline + the 5 new) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = fe940c04…84ef94`, `BUILD_CMP=identical`, `PACKAGE_SIZE=121318` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `break 0 100 0: … "drops":{"compactmachines:machine":1} …`; `the drop carries room A's code: RGZV-8Y50-1XM0`; `differential room B: VZSH-5FXY-K4TJ`; `the machine with its line intact dropped an item carrying B's code: VZSH-5FXY-K4TJ`; `a machine with no block data dropped a plain new_machine`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the broken machine's drop to lose its room code, which its block entity carries` -> `FAIL: SELFTEST: expected no AG6W-84RM-H23G code on the dropped machine, but it carries it: {…"compactmachines:room_code":"AG6W-84RM-H23G"…}` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=50753301032 mod=compactmachines frames=5`; `screenshot gate: 5 PNG frame(s) captured in the default e2e leg` |
| gates | `check-slice.py --strict --shots` 0; `check-e2e-logs.py --strict --shots` 0; `check-skills.py --notes --strict` 0; `--vision` report/notes 0; `--ci` report/notes 0; `verify-sdk-package.py` 1/1 |

Visual: screenshots read-open 5 frame(s), sha256 b1d47a100df8959942cc4410c7c457dcfd708455a58dc1a8eb1387e04f72e48b 42b8d258e021461553b2a12d5c89fec6adb64e7939814b11c19a3e3232ebf04f f79fb3938267f80d0aed32af3230f485d4bb3aebf7f45afc8bd171cd25e70b17 c9930c214e65b6d945a42f061c65665f45b858302fde49059e6e18e56e8d80e8 9766b73c11871cc38c26e39dd2a6ab7eb04f364d87b461347de5e72ceedfb428, verdict recorded, PNGs deleted

The five frames (`e2e-shots-50753301032`, mirrored to
`../_shared/evidence/compactmachines/shots-50753301032/`) were read-open by the agent against the
parsed assertions of the same run; all agree, no discrepancy: the soaryn room (45x45x45
`JJ90-WF3V-0NAK`, sealed, the magenta band, the attachment and the device line), the rooms-find
readout (`Machine at 0 100 0 is bound to a 7x7x7 size room at F02H-4W2H-9061`,
`No bound machine at 5 100 5`, `Player 'Player27473' is inside room F02H-4W2H-9061.`), the rebound
3x3x3 room `2JHX-L45X-90X0`, the upgrades readout (both refusals + the eight-templates line) and the
target-forms room (`F02H-4W2H-9061` with its owner, the unknown-room refusal and the red
`No Player was found`). The drop phase captures no frame of its own: its claim is an item
component on a dropped stack, which a frame cannot carry. Verdicts in
`shots-50753301032/shots-verdict.txt`; the PNGs were deleted locally after the record (hashes in
`shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full; the gate route was the GitHub queued fallback, push-triggered runs on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.27: **121,318 B**, SHA-256
`fe940c042661a4b951222fe938170c367d9268d546b2abac688c6d1e6984ef94`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification (`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b`
exit 0. A publish would be an **Update** of the existing entry (not done by this job; PR #3333 was
not touched).

**Coverage rows.**

| Jar family | Status |
|---|---|
| a broken machine's drop copies the block entity's components | **tested** for the binding (hosted: the code from the block after the file's line was deleted, the file's code with the line intact, the plain machine with no data, the inverted SELFTEST leg; unit: the file-first rule and the component per binding) |
| the jar's `machine_color` on the drop | **not ported** - the block entity saves no colour in this port (the Gaps row "Machine dyeing and the coloured renderer"); the next slice |
| `minecraft:custom_name` on the drop | **not ported** - the port has no machine-naming surface |

The Gaps row *"Block entity reads"* is closed for the machine's binding, its click path and its
drop (0.2.26/0.2.27). The machine's drop path no longer reads only the store. Everything else keeps
its earlier row.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar inventory and its machine loot tables, the upstream `machine/block/*CompactMachineBlockEntity*.java` at 9353542, the SDK's `surface.json` (`block_drops` v2, `loot_drops`), `hooks/block_drops.rs`, `world/types.rs` (`LevelHost`), `item/types.rs` (`ItemDrop`) and `block/types.rs` (`BlockEntityRef`), the engine's `native_hooks/exp_drop.rs` and `blocks/player_destroy.rs`, and the prior runs' mirrored logs.


## Next slice

Family: **the machine's drop carries the jar's `machine_color` too** - the gap line is the Gaps row
*"Machine dyeing and the coloured renderer"* and this entry's coverage row: the jar's loot
`copy_components` includes `compactmachines:machine_color` beside the room code/template, and this
port's block entity saves only the binding, so the dropped item loses the colour the machine showed.
Tier fit: `deep` port's room half (the drop path and the block entity's saved fields; no new
dimension surface). Concrete in-game assertion: break a bound machine whose store line was deleted,
and assert the dropped item carries both `compactmachines:room_code: <A>` and
`compactmachines:machine_color: #RRGGBB` of A's template, while a `tiny` machine's drop carries the
tiny colour (the differential) and `SELFTEST=1` inverts the code expectation and must end `EXIT:1`.

## Top-up slice 29 (2026-12-21) - the machine's drop carries its colour (0.2.28)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the machine's drop carries the jar's `machine_color` too** - the gap line is the Gaps row
> *"Machine dyeing and the coloured renderer"* and this entry's coverage row: the jar's loot
> `copy_components` includes `compactmachines:machine_color` beside the room code/template, and this
> port's block entity saves only the binding, so the dropped item loses the colour the machine showed.
> Tier fit: `deep` port's room half (the drop path and the block entity's saved fields; no new
> dimension surface). Concrete in-game assertion: break a bound machine whose store line was deleted,
> and assert the dropped item carries both `compactmachines:room_code: <A>` and
> `compactmachines:machine_color: #RRGGBB` of A's template, while a `tiny` machine's drop carries the
> tiny colour (the differential) and `SELFTEST=1` inverts the code expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Registry state re-read with `gh` at the gate: the entry `main` head is **0.2.20** (owners
`["AdLf0208"]`, 11 versions); open PR **#3333** `Update compactmachines 0.2.26` (branch
`submit/compactmachines-0.2.21`, head `8a2474d0`) carries 0.2.21..0.2.26 (17 versions), so **0.2.28
is the next unused version** (0.2.27 is the delivered port package, on neither). Delivered package at
the gate: **121,318 B**, sha256 `fe940c042661a4b951222fe938170c367d9268d546b2abac688c6d1e6984ef94`
(0.2.27). No live owner: the only `compactmachines` job in the active-jobs registry is this slice's
own session. `gh-slice.sh route compactmachines --kind full` at the gate: `ROUTE_BACKEND=github`
(the GH queued fallback: GH circuit open on a stalled queued run 50764071113, GH queued backlog 54;
Sengi credits-exhausted; Groundbox quota-exhausted; Cloudflare ineligible for slice kinds; CircleCI
token invalid/suspended), `GH_ACTIVE_JOBS=12` of 20. The dispatch admission refused to create a new
run (`ROUTE_ADMISSION ... allowed=no reason=circuit-open`), but the push-triggered run on
`test/github-actions-compactmachines` already existed and was watched instead - no re-dispatch.

**The jar's rule, re-derived at the gate** (jar `data/compactmachines/loot_table/blocks/{machine,new_machine}.json`;
source clone `ports/_shared/upstream/compactmachines` at 9353542):
- both loot tables are `copy_components` with `source: block_entity`, including
  `minecraft:custom_name`, `compactmachines:machine_color` and `compactmachines:room_code` (machine)
  / `:room_template` (new_machine);
- the colour is the block's `CMDataAttachments.MACHINE_COLOR` attachment
  (`CMDataComponents.KEY_MACHINE_COLOR = "machine_color"`), whose codec is `MachineColor.CODEC` -
  the hex `#RRGGBB` form (an int is only its read alternative) - and whose default is white
  (`MachineColors.WHITE`);
- `CompactMachineBlock.setPlacedBy` writes the placed item's colour (or white);
  `BoundCompactMachineBlockEntity.setConnectedRoom` writes the room's `defaultMachineColor`
  (white when the room is unknown); `Machines.Items.boundToRoom(code, color)` and
  `forNewRoom(template)` write the item's colour; `CMGiveMachineSubcommand.createAndGiveExistingRoom`
  uses `room.defaultMachineColor()`.

**Landed subset.** `src/runtime.rs` (`MACHINE_COLOR_KEY`, `DEFAULT_MACHINE_COLOR`, `machine_color` -
the hex codec read, normalised uppercase, white for anything unreadable; `binding_color` - a bound
machine's room template colour (white when unknown), a pending one's template colour;
`drop_components` - the binding's component plus `machine_color`; **three new unit tests, 89
total**), `src/support.rs` (`machine_data` writes `machine_color` beside the binding;
`remember_machine` takes the colour; `machine_colour`; the writes at placement (the item's colour),
at every click (the room's template), at `rebind` (the target room's template) and the clear at
`unbind`; `give existing` writes the room's template colour as the jar does; `block_drops` reads the
saved colour from the held block-entity compound and writes both components), `horizon-mod.toml`
0.2.28 + description, `Cargo.toml` 0.2.28, `README.md`, `CONTENT.md`, and `tools/e2e.sh` (the drop
phase's colour assertions).

- The e2e phase: a bound machine at 0,100,0 (room A, normal) is broken in survival with its
  world-file line deleted; the dropped machine carries A's code **and** `#FBF236`.
- Differential 1: the tiny machine (room B) drops `#C95B13` with B's code.
- Differential 2: a machine with no block data still drops a plain `new_machine` (it is not the
  bound item's drop, so no colour is written on it).
- `SELFTEST=1` inverts the code expectation; the inverted leg fails on it.

**TDD red first, hosted.** Run **50776352492** (`d897059`): `fmt.log` EXIT:0, `unit.log` **86
passed; 3 failed** - exactly the three new tests
(`a_machines_drop_carries_its_binding_and_its_colour`,
`a_machines_colour_is_read_as_the_jar_writes_it`,
`a_machines_binding_names_the_colour_of_its_template`), all panicking at their `todo!()` stubs - and
the e2e job skipped by `needs: ladder`.

**Formatter reds (recorded).** Run **50772402212** (`aeaab80`) failed at `cargo fmt --check` on two
hunks of the new runtime tests (the `drop_components` signature and a long `assert_eq!`); the
formatter's exact diff was applied by hand (no local rustfmt ran - the guard forbids it). Run
**50778956336** (`08c4236`, the first green attempt) failed at `cargo fmt --check` on two support
hunks (the import list packing and the `event.block_entity` chain, which rustfmt breaks); its exact
diff was applied by hand too, and run 50781765763 followed.

**Verification (hosted Tier G, run 50781765763, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `6ce03a0f225b3d6a14f76c9d047333544e7a5376`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `89 passed; 0 failed` (the 86 baseline + the 3 new) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = cc583fac…5ccd23`, `BUILD_CMP=identical`, `PACKAGE_SIZE=123010` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` (`compactmachines 0.2.28 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`) / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `break 0 100 0: … "drops":{"compactmachines:machine":1} …`; `the drop carries room A's code and colour: RQV5-LA9M-VY2X #FBF236`; `differential room B: K3W1-JS1H-4830`; `the machine with its line intact dropped an item carrying B's code and colour: K3W1-JS1H-4830 #C95B13`; `a machine with no block data dropped a plain new_machine`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the broken machine's drop to lose its room code, which its block entity carries` -> `FAIL: SELFTEST: expected no AG2M-7WWJ-4J3L code on the dropped machine, but it carries it: {…"compactmachines:machine_color":"#FBF236","compactmachines:room_code":"AG2M-7WWJ-4J3L"…}` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=50781765763 mod=compactmachines frames=5`; `screenshot gate: 5 PNG frame(s) captured in the default e2e leg` |

Visual: screenshots read-open 5 frame(s), sha256 628d077aecab550f90a898a368ea27665cf23f8b5d362ce71e5be31792349555 5b78ff1cf763c4318d87fb866dc554c49196499d84eb6ee8bfb0feffe4953d47 84159e237249ab74fcb1593807a4b68da517cce3b076b3fab498c0b22dbcd7b6 c5f3568edb332e0937b496d047158c76db5eaebbd4c61d8f2146423dfd699bf9 c989ce6b61ba7cbf692f2cc092946a0df1bab82eee32b0e55f6724ea3c714970, verdict recorded, PNGs deleted

The five frames (`e2e-shots-50781765763`, mirrored to
`../_shared/evidence/compactmachines/shots-50781765763/`) were read-open by the agent against the
parsed assertions of the same run; all agree, no discrepancy: the soaryn room (45x45x45
`7QZ1-X26H-23VK`, sealed, the magenta band, the attachment and the device line), the rooms-find
readout (`Machine at 0 100 0 is bound to a 7x7x7 size room at ZHVH-2QT1-L0W1`, `No bound machine at
5 100 5`, `Player 'Player23744' is inside room ZHVH-2QT1-L0W1.`), the rebound 3x3x3 room
`H6W6-75TK-J20K`, the upgrades readout (both refusals + the eight-templates line) and the
target-forms room (`ZHVH-2QT1-L0W1` with its owner, the unknown-room refusal and the red
`No Player was found`). The drop phase captures no frame of its own: its claim is an item component
on a dropped stack, which a frame cannot carry. Verdicts in
`shots-50781765763/shots-verdict.txt`; the PNGs were deleted locally after the record (hashes in
`shots-manifest.txt`).

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; the gate route was the GitHub queued fallback, push-triggered runs on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.28: **123,010 B**, SHA-256
`cc583fac94f73109108f2a1eb3c572d9f293fd0d06efe38097abfde5325ccd23`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification (`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b`
exit 0. A publish would be an **Update** of the existing entry (not done by this job; PR #3333 was
not touched).

**Coverage rows.**

| Jar family | Status |
|---|---|
| the jar's `machine_color` on the drop | **tested** (hosted: the dropped machine after the lost-line break carried `#FBF236` with A's code, the tiny differential carried `#C95B13`, the inverted SELFTEST leg; unit: the saved colour read, the binding's template colour, the drop's component pair) |
| `minecraft:custom_name` on the drop | **not ported** - the port has no machine-naming surface |

The Gaps row *"Machine dyeing and the coloured renderer"* keeps its dye half: the machine's colour
now travels (item, block entity, drop), but the jar's dye interaction and the client tint are still
not ported.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar's machine/new_machine loot tables, the upstream block entities and `MachineColor`/`CMDataComponents`/`CompactMachineBlock`/`Machines`/`CMGiveMachineSubcommand`, and the prior runs' mirrored logs.

## Next slice

Family: **the unbound machine's drop carries its colour and template too** - the other half of this
family: the jar's `new_machine` loot table copies `machine_color` and `room_template` from the
unbound block entity, but this port's `block_drops` only writes into the bound `machine` item's
drop, so a broken `new_machine` loses its template and colour. Tier fit: `deep` port's room half
(the drop path; no new dimension surface). Concrete in-game assertion: place a `tiny` `new_machine`
at 4,100,0 (its block entity saves `template_id` and `#C95B13`), break it in survival, and assert the
dropped `new_machine` carries `compactmachines:room_template: compactmachines:tiny` **and**
`compactmachines:machine_color: #C95B13` (the inventory's component string), while a `setblock`
machine with no saved data drops one carrying `#FFFFFF` (the jar's attachment default; the
differential) and `SELFTEST=1` inverts the template expectation and must end `EXIT:1`.

## Top-up slice 30 (2026-12-21) - the unbound machine's drop carries its colour and template (0.2.29)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section replaced it):

> Family: **the unbound machine's drop carries its colour and template too** - the other half of this
> family: the jar's `new_machine` loot table copies `machine_color` and `room_template` from the
> unbound block entity, but this port's `block_drops` only writes into the bound `machine` item's
> drop, so a broken `new_machine` loses its template and colour. [...]
> Concrete in-game assertion: place a `tiny` `new_machine` at 4,100,0 (its block entity saves
> `template_id` and `#C95B13`), break it in survival, and assert the dropped `new_machine` carries
> `compactmachines:room_template: compactmachines:tiny` **and**
> `compactmachines:machine_color: #C95B13` (the inventory's component string), while a `setblock`
> machine with no saved data drops one carrying `#FFFFFF` (the jar's attachment default; the
> differential) and `SELFTEST=1` inverts the template expectation and must end `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured at the gate: **0.2.28** at `horizon = 7ec3f5b46c…` / `mixins = e59da909…`
- already at the campaign pin, no recut (the version moved to 0.2.29 with the product change below).
Delivered package at the gate: **123,010 B**, sha256
`cc583fac94f73109108f2a1eb3c572d9f293fd0d06efe38097abfde5325ccd23` (0.2.28). Registry state re-read
with `gh` at the gate: the entry `main` head is **0.2.20** (owners `["AdLf0208"]`, 11 versions), open
PR **#3333** `Update compactmachines 0.2.27` is **OPEN** (branch `submit/compactmachines-0.2.21`,
head `9f05469`), and the dispatch warning says 0.2.28 is queued on it too, so **0.2.29 is the next
unused version**. No live owner: no `compactmachines` entry in the active-jobs registry at the gate.
`gh-slice.sh route compactmachines --kind full` at the gate: `ROUTE_BACKEND=github` (the GitHub
queued fallback: a backend circuit open on a stalled queued run with 60 queued runs; Sengi
credits-exhausted; Groundbox quota-exhausted; Cloudflare ineligible for slice kinds; CircleCI token
invalid/suspended). The dispatch admission refused to create a new run
(`ROUTE_ADMISSION ... allowed=no reason=circuit-open`), so the push-triggered run on
`test/github-actions-compactmachines` was watched instead - no re-dispatch.

**The jar's rule, re-derived at the gate** (jar `data/compactmachines/loot_table/blocks/new_machine.json`):
`copy_components` with `source: block_entity` includes `minecraft:custom_name`,
`compactmachines:machine_color` and `compactmachines:room_template`. The unbound block entity
(`UnboundCompactMachineEntity`, FINDINGS.md:28) holds the template id and colour; this port saves
them as `template_id` + `owner` + `machine_color` at placement and reads them back through the
held block-entity compound in `block_drops`. The colour is the attachment with a white default, so
it is copied even when nothing was saved; the template is only there when the block holds it.

**Landed subset.** `src/runtime.rs` (`unbound_drop_components` - the template of a pending binding
plus the colour, white when nothing readable is saved; **three new unit tests, 92 total**),
`src/support.rs` (`NEW_MACHINE_ITEM_KEY` captured at register - `block_drops` gets a `LevelHost`
with no registry lookup - and `block_drops` now writes into the dropped `new_machine` item as well:
the file/saved binding's template and the saved colour), `horizon-mod.toml` 0.2.29 + description,
`Cargo.toml` 0.2.29, `README.md`, `CONTENT.md`, and `tools/e2e.sh` (the unbound drop phase, the
white-default differential, and the SELFTEST inversion moved there from the bound machine's drop).

- The e2e phase: a placed tiny `new_machine` at 4,100,0 (unclicked, so it stays unbound) is broken in
  survival with a hotbar pickaxe after the held stack is cleared; the dropped `new_machine` carries
  `compactmachines:room_template: compactmachines:tiny` and `compactmachines:machine_color: #C95B13`.
- Differential: a `setblock` `new_machine` with no saved data drops one carrying `#FFFFFF` and no
  template or code (the jar's colour attachment always has a value; the template does not).
- `SELFTEST=1` inverts the template expectation; the inverted leg fails on it.

**TDD red first, hosted.** Run **50799728736** (`84fc841`): `fmt.log` EXIT:0, `unit.log` **89 passed;
3 failed** - exactly `a_drop_with_no_saved_data_is_the_jars_white_default`,
`an_unbound_drop_never_carries_a_room_code` and
`an_unbound_machines_drop_carries_its_template_and_colour`, all panicking at their `todo!()` stubs -
and the e2e job skipped by `needs: ladder`.

**Verification (hosted Tier G, run 50808658297, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `8fed7a9ccd6a08e785ebd8ef73d2b1aaa912db3e`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `92 passed; 0 failed` (the 89 baseline + the 3 new) (`unit.log`) |
| fmt / clippy / native build | `EXIT:0` / `EXIT:0` (0 warnings) / `EXIT:0` (`fmt.log`, `clippy.log`, `native-build.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 5d38bdab…6c1d`, `BUILD_CMP=identical`, `PACKAGE_SIZE=123791` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` (`compactmachines 0.2.29 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`) / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `a machine with no block data dropped a plain new_machine carrying #FFFFFF`; `the unbound machine's drop carries its template and colour: compactmachines:tiny #C95B13`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the broken unbound machine's drop to lose its template, which its block entity carries` -> `FAIL: SELFTEST: expected no compactmachines:tiny template on the dropped new_machine, but it carries it: {…"compactmachines:machine_color":"#C95B13","compactmachines:room_template":"compactmachines:tiny"…}` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=50808658297 mod=compactmachines frames=5` |

Visual: screenshots read-open 5 frame(s), sha256 13309e1bc0847f28eb9bda0e7f6a0f80906bb0717088c6261c2879c4f5f9bcde 95c02567152991665d9f22cdd9f1d02aaca83261f44a30045a2d05857c65916e 34f81241fc02bc41420819f1ee8b214972ded8d34305eff8a2ed305aab125963 f6eb0a5b9f2985ea771c3265ff8eb74ac4baa82a237bec64456ad88812461e9f 2d008fe58fc15210f327a3362d6e7f6ebdc820959a46e3d7bbe4116eac49d643, verdict recorded, PNGs deleted

The five frames (`e2e-shots-50808658297`, mirrored to
`../_shared/evidence/compactmachines/shots-50808658297/`) were read-open; no frame disagrees with
its leg's parsed assertions. Provenance recorded in `shots-verdict.txt`: both legs share one
`SHOT_DIR`, so the two ungated captures (the soaryn room `GFA7-279L-F8M5` at 45x45x45 and the
rebound `0S5Z-QG0K-XRN6` at 3x3x3) are the SELFTEST leg's frames, while the three gated ones
(rooms-find `7SWD-QPQ1-JTLW` with `Player54046`, the upgrades readout and the target forms) are the
default leg's. The drop phase captures no frame: its claim is an item component on a dropped
stack. The PNGs were deleted locally after the hashes were recorded.

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; the gate route was the GitHub queued fallback, push-triggered runs on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.29: **123,791 B**, SHA-256
`5d38bdabd520b07d77403b3132787c1e129595b6c707602ba2cb275639bb6c1d`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification (`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b`
exit 0. A publish would be an **Update** of the existing entry (not done by this job; PR #3333 was
not touched).

**Coverage rows.**

| Jar family | Status |
|---|---|
| the jar's `room_template`/`machine_color` on the unbound machine's drop | **tested** (hosted: the tiny template + #C95B13 from the block entity, the white default with no saved data, the inverted SELFTEST leg; unit: the template+colour pair, the white default, a bound copy never writing a room code) |
| `minecraft:custom_name` on the drop | **not ported** - the port has no machine-naming surface |

The Gaps row *"Machine dyeing and the coloured renderer"* keeps its dye half: the colour now
travels on both machine items' drops, but the jar's dye interaction and the client tint are still
not ported.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§6, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/remote-build.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the jar's `new_machine` loot table, `tools/e2e.sh`, `src/runtime.rs`, `src/support.rs` and the prior runs' mirrored logs.

## Next slice

Family: **the jar's dye interaction sets a machine's colour** - the gap line is this file's Gaps row
*"Machine dyeing and the coloured renderer"*: the colour now travels (item, block entity, drop) but
a player's dye use on a machine is not ported. Tier fit: `deep` port's room half (a `use_item_on`
path on the machine blocks; the component already exists). Concrete in-game assertion: place a
`normal` `new_machine`, use `minecraft:red_dye` on it, break it in survival, and assert the dropped
item carries the dye's hex instead of the template's `#FBF236`, while the same machine without the
dye keeps `#FBF236` (the differential) and `SELFTEST=1` inverts the dyed expectation and must end
`EXIT:1`. The jar's dye table (`MachineColors`) and which items it accepts are re-derived at the
gate.

## Top-up slice 31 (2026-12-22) - a dye sets a machine's colour (0.2.30)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before it was superseded):

> Family: **the jar's dye interaction sets a machine's colour** - the gap line is this file's Gaps row
> *"Machine dyeing and the coloured renderer"*: the colour now travels (item, block entity, drop) but
> a player's dye use on a machine is not ported. Tier fit: `deep` port's room half (a `use_item_on`
> path on the machine blocks; the component already exists). Concrete in-game assertion: place a
> `normal` `new_machine`, use `minecraft:red_dye` on it, break it in survival, and assert the dropped
> item carries the dye's hex instead of the template's `#FBF236`, while the same machine without the
> dye keeps `#FBF236` (the differential) and `SELFTEST=1` inverts the dyed expectation and must end
> `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest at the gate: `0.2.29` at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already
at the campaign pin, no recut (the version moved to 0.2.30 with the product change below).
Registry state re-read with `gh`: entry `main` head is **0.2.20** (owners `["AdLf0208"]`, 11
versions), **no open PR** on the registry mirror, so **0.2.30 is unused** (and 0.2.28/0.2.29 are the
port's own undelivered packages). Delivered package at the gate: **123,791 B**, sha256
`5d38bdabd520b07d77403b3132787c1e129595b6c707602ba2cb275639bb6c1d` (0.2.29). Author repo
`AdLf0208/compact_machines`; the only `compactmachines` job in the active-jobs registry was this
slice's own run.

**The jar's rule, re-derived at the gate** (jar `data/…/loot_table` and
`CompactMachineBlock.tryDyingMachine`; source clone `ports/_shared/upstream/compactmachines`, head
`9353542`, `CompactMachineBlock.java` byte-identical at `83eaf43a`):
`CompactMachineBlock.tryDyingMachine(level, pos, player, dye, mainItem)` runs for a `DyeItem` used on
a machine block: `MachineColor.fromDyeColor(dye.getDyeColor())` - and
`MachineColor.fromDyeColor` is `fromARGB(color.getFireworkColor())`
(`core-api/…/machine/MachineColor.java:45`) - is written to the block entity's `MACHINE_COLOR`
attachment, synced, and `mainItem.shrink(1)` runs unless the player is creative; it answers
`CONSUME` (`FAIL` when the block entity is not a compact machine). The default attachment is
`MachineColors.WHITE`. The pin's authoritative firework table is
`horizon-items/src/firework.rs`'s `DYE_FIREWORK_COLORS` (16 entries, white to black); the port's
table is that table, entry for entry (verified mechanically).

**Landed subset.** `src/runtime.rs` (`dye_color` - the 16 dye items to their `#RRGGBB` firework
colour, nothing else; the two unit tests were written red first), `src/support.rs`
(`machine_click` routes a held dye to the new `dye_machine` before the PSD branch: the block
entity's saved compound gets `machine_color`, `replace_data` writes it, `consume_dye` shrinks the
held stack by one outside creative through `set_hand_item`; `right_click` lets the dye click through
to `use_item_on`), `horizon-mod.toml` 0.2.30 + description, `Cargo.toml` 0.2.30, `README.md`,
`CONTENT.md`, and `tools/e2e.sh` (the dye phase: a `normal` machine dyed with red dye; exactly one
dye consumed; its survival break's drop carries `#B3312C`; the same machine without the dye keeps
`#FBF236` (the differential); `SELFTEST=1` inverts the dyed expectation). The harness already
captured frames (`--offscreen`, `ctl screenshot`, `SHOT_DIR`), so no capture was added.

**TDD red first, hosted.** Run **50937530153** (`cc8b1645`): `fmt.log` EXIT:0, `unit.log`
**92 passed; 2 failed** - exactly `a_dye_item_is_its_firework_colour` and
`nothing_but_a_dye_item_dyes_a_machine`, both panicking at `src/runtime.rs:807` "not yet
implemented" (the `todo!()` stub) - and the e2e job skipped by `needs: ladder`. The run was push-triggered
on `test/github-actions-compactmachines` and was awaited, not re-dispatched.

**Defects the runs found (both kept, fixed in the tree).**
1. Run **50942501589** (`4c391f1`): ladder red at `cargo clippy -- -D warnings` -
   `manual_unwrap_or_default` on `dye_machine`'s `match entity.data { Some(data) => data, None =>
   Compound::new() }`; fixed with clippy's exact suggestion `unwrap_or_default()`. `fmt` EXIT:0,
   `unit` 94 passed (the dye table's tests pass).
2. Run **50964420598** (`2e6604a`): ladder green, package built and deployed, e2e red at
   `FAIL: the dyed machine's drop carried no dye colour #B3312C` - the dropped machine *did* carry
   `#B3312C`, but the creative placement's held stack was still in the inventory (`#FBF236`), so the
   "exactly one `new_machine`" assertion counted two. Fixed by clearing the held
   `compactmachines:new_machine` after each placement, the precedent the unbound-drop phase already
   records.

**Verification (hosted Tier G, run 50976065125, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `3ae5c0f`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `94 passed; 0 failed` (the 92 baseline + the two dye tests) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (0 warnings) (`fmt.log`, `clippy.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 7604dadd…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=125023` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| e2e default | `the red dye on the normal machine consumed exactly one dye`; `the dyed machine's drop carries the dye's colour: #B3312C`; `the differential without the dye kept the template colour #FBF236`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the dyed machine's drop to keep the template colour #FBF236, which the dye replaced` -> `FAIL: SELFTEST: expected no #B3312C on the dropped machine, but it carries it: {…"compactmachines:machine_color":"#B3312C","compactmachines:room_template":"compactmachines:normal"…}` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=50976065125 mod=compactmachines frames=5` |

Visual: screenshots read-open 5 frame(s), sha256 f30fe39376deaec2b68e87b9a9cee23c7dbd00ea7789ee2d2275c7a0ca7fef96 aa7b71b38963e82ed424de865617a84de1afe822257d61cf3337a174ecc5115e afbd193b462d13b6d7d391cc5cfd3956defe5b97afff5f3f81a35734a61b2373 6df8cefc5f2ea91f14eca7422560352a1bd18945d4a83ce128f3947e423659d8 6c54b830be6c7afad5e1880299d05954031836285a685196ca22cc4f87f4b900, verdict recorded, PNGs deleted

The five frames (`e2e-shots-50976065125`, mirrored to
`../_shared/evidence/compactmachines/shots-50976065125/`) were read-open by the agent against the
parsed assertions of the same run; all agree, no discrepancy: the soaryn room (45x45x45
`7KMW-B0NB-0L5T`, sealed, the magenta band, the attachment and the device line), the rebound 3x3x3
room `80WV-J4RW-KF5B`, the rooms-find readout (`Machine at 0 100 0 … 7x7x7 … JZX4-0LH0-KZXJ`,
`No bound machine at 5 100 5`, `Player 'Player49710' is inside room JZX4-0LH0-KZXJ.`), the upgrades
readout (both refusals + the eight-templates line) and the target-forms room (`JZX4-0LH0-KZXJ` with
its owner, the unknown-room refusal and the red `No Player was found`). The dye phase captures no
frame of its own: its claim is an item component on a dropped stack plus the inverted SELFTEST leg.
Verdicts in `shots-50976065125/shots-verdict.txt`; the PNGs were deleted locally after the record
(hashes in `shots-manifest.txt`).

CI: backend=github (ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04 from the route probe at record time - availability-aware selection at github 15/20 while sengi was 7/8; push-triggered run 50976065125 on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.30: **125,023 B**, SHA-256
`7604dadd022f63a73ca03d53a5f320947ce0681db510f2d7dda567cda9d0d944`, built twice byte-identically by the
hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size verification
(`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b` exit 0. A publish
would be an **Update** of the existing entry (not done by this job; no PR was opened or touched).

**Coverage rows.**

| Jar family | Status |
|---|---|
| a dye used on a machine sets `machine_color` (both machine blocks' `tryDyingMachine`) | **tested** (hosted: red dye consumed by exactly one, the broken drop carried `#B3312C`, the undyed differential kept `#FBF236`, the inverted SELFTEST leg; unit: the 16-item table and the non-dye refusals) |
| the creative exemption (`!player.isCreative()`) | **not asserted in game** - the phase dyes in survival only; the branch is the jar's own condition in `consume_dye` |
| the client tint layers (the coloured renderer) | **not ported** - a client renderer feature; the model's tint is not driven |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§6/§9, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/modpacks.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the brief `var/migration/brief-slice-compactmachines-topup.md`, the pin's `horizon-items/src/firework.rs`, the upstream `CompactMachineBlock`/`MachineColor`/`MachineColors` at `9353542`, the port's `src/{runtime,support,lib}.rs` and `tools/e2e.sh`, and the prior runs' mirrored logs.

## Top-up slice 32 (2026-12-22) - the machine model is tinted by its colour (0.2.31)

**Gate (first).** The notes tail carried no `## Next slice`; the orchestrator's brief
`var/migration/brief-slice-compactmachines-topup.md` and the previous report's `## Next slice` named the
family: **the machine model's tint driven from `machine_color`** (the Gaps row *"The coloured
renderer"*). Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch
gate: `licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Registry state re-read with `gh` at the gate: entry `main` head **0.2.29** (owners
`["AdLf0208"]`), **no open PR**, so **0.2.31 is the next unused version** (0.2.30 was already queued by
the orchestrator at the batch tail and was **not** touched - its snapshot and changelog are untouched).
Manifest at the gate: 0.2.30 at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` - already at the
campaign pin, no recut. Delivered package at the gate: 125,023 B, sha256 `7604dadd…d944` (0.2.30).
Author repo `AdLf0208/compact_machines`, branch `test/github-actions-compactmachines`.

**The pin surface re-derived at the gate (the brief's premise did not survive it).** The brief named
the block-tint resolver registry (`horizon-mod-vocab/src/block/block_tint.rs`,
`BlockTintSource::color(state, metadata)`) as the route. It cannot carry this feature: the machine's
colour lives in its **block entity**, and a tint source never sees one - the pin's
`BlockAndTintGetter` is a region of block states, fluids and light
(`horizon-client-render/src/mesher/mod_tint.rs`, `Region`; `block_tint.rs` itself: "Block entities
are not part of the region"). The closest supported surface is the block entity renderer:
`BlockEntityPart::block_entity_submit` is handed the client copy of the block entity
(`BlockEntitySubmitEvent::entity.nbt`) and a `BlockEntityDrawContext` whose `cube(from, to, faces,
tint)` draws sprite boxes with a tint; `block_entity_update_tag` is what sends that client copy;
`block_entity_view_distance` sizes the draw. The jar's rule is re-derived from
`MachineColors.java` (source clone `ports/_shared/upstream/compactmachines`, head `9353542`):
`MachineColors.BLOCK` answers the block entity's `MACHINE_COLOR` for tint index 0 and its
`DEFAULT` (white) for every other index, and `MachineColors.ITEM` answers the stack's
`machine_color` component for index 0.

**Landed subset.** `src/runtime.rs` (`tint_rgb` - the hex codec as `0xRRGGBB`, white for anything
unreadable, so the model's tint layers never guess; one new unit test, **95 total**), `src/support.rs`
(`MachinePart::block_entity_update_tag` sends `machine_color` from the block entity's saved
compound; `block_entity_submit` draws the tint cube with the saved colour and the overlay cube white
(the jar's `DEFAULT`), full-bright with the frame's light restored afterwards, then `keep()` so the
geometry is redrawn only when the block entity changes; `block_entity_view_distance` = 128), a new
`assets/compactmachines/models/block/machine/block.json` (the border element only - the tint and
overlay layers are drawn from the block entity) with both blockstates repointed (the item model keeps
the full three-layer model), `horizon-mod.toml` 0.2.31 + description, `Cargo.toml` 0.2.31,
`README.md`, `CONTENT.md`, and `tools/e2e.sh` + `tools/check_tint_frame.py`:
- the tint phase (last): a `normal` machine at 0,100,0 dyed red and a second at 2,100,0 left undyed,
  the inventory cleared, F1 pressed (HUD, chat and hand hidden), one `--offscreen` frame captured;
- `tools/check_tint_frame.py` parses the PNG (stdlib) and counts the red-dyed family against the
  template-yellow family - both must be present (200+ pixels each);
- `SELFTEST=1` inverts the dyed expectation (no red pixel) and must end `EXIT:1`; the dye phase's own
  inversion was removed (its fail-capability was proven in run 50976065125).

**TDD red first, hosted.** Run **50988490967** (`0da06c3`, GitHub): `fmt.log` EXIT:0, `unit.log`
**94 passed; 1 failed** - exactly `a_machines_tint_is_its_colour_as_rgb` panicking at
`src/runtime.rs:787` "not yet implemented: the machine model tint" - and the e2e job skipped by
`needs: ladder`. A first push, run **50987744416**, was red at `cargo fmt --check` on that test's
`assert_eq!` (the formatter's exact diff applied by hand).

**Defects the runs found (all kept, all fixed in the tree).**
1. Run **50989716949** (`a1c41ac`): compile red, `E0277: JavaString: From<String>` at
   `support.rs:1276` (`Tag::String(color.into())` with an owned `String`); fixed with
   `color.as_str().into()`.
2. Run **50990355167** (`6f2c2cb`): ladder and package green (127,988 B `40f59110…`), e2e red at
   `FAIL: the machines' frames were not tinted: tint frame 1280x720: red=14983 yellow=0`. Its frame
   was read-open: two **black** machine cubes, and the red pixels came from the chat text and the
   first-person arm, not the machines. Two findings: (a) the frame must be clean - the inventory is
   cleared and F1 hides the HUD/chat/hand before the capture; (b) the drawn layers were unlit - the
   light of a solid block's own cell is none, so the tint was multiplied by a near-zero lightmap;
   fixed with `set_light(0xF0F0)` around the coloured layers and the frame's light restored after
   them (the `enderstorage`/`dimstorage` precedent for readout geometry).

**Verification (hosted Tier G, run 50998794109, conclusion success,
`ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404`,
push-triggered on `test/github-actions-compactmachines`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `95 passed; 0 failed` (the 94 baseline + the tint test) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (0 warnings) (`fmt.log`, `clippy.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 774dd56d…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=128210` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| e2e default | `the red dye on the normal machine consumed exactly one dye`; `tint frame 1280x720: red=14566 yellow=13554`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the red-dyed machine's frame to be untinted, which its #B3312C colour tints` -> `FAIL: SELFTEST: expected no red machine pixels, but the dyed machine's frame is red (the tint held): tint frame 1280x720: red=12220 yellow=11224` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=50998794109 mod=compactmachines frames=6` |

Visual: screenshots read-open 6 frame(s), sha256 8141e3b01f065c8db7fddd5cd268b9e05b23bd8a04b81c75c871c1b79c1ff7f6 44e03c39cd8bb4641a2fac99e154dae47ec1e7f9d2fb6b32b8b03ce877f63101 11b09217e0fdd312c9ce33a407515e7fa3c3e043c5f464e077603648f0357c0b 6fd06c9926815bbde8f7bba45e4ec900f56d0d32722eb354347a917990114a48 abe9d9adcb1953e2ae372d015125cbd823239c211253285b29288b68035ffbde 91e0b7fd3212c703a337585591d0ca6f2720e85376bc27c13e329d2d4fca417e, verdict recorded, PNGs deleted

The six frames (`e2e-shots-50998794109`, mirrored to
`../_shared/evidence/compactmachines/shots-50998794109/`) were read-open against the parsed assertions
of the same run; no discrepancy: **the tint frame** shows two machine blocks side by side on the stone
arena floor - the left one red (#B3312C family) and the right one yellow (#FBF236 family), each with
its dark border frame and the green overlay mark, HUD/chat/hand hidden - matching `red=14566
yellow=13554`; the other five are the run's usual frames (the soaryn room `FWY9-34P0-HD71` at
45x45x45 sealed with its magenta band and device line; the rebound 3x3x3 room `W4DY-58JX-TRHL`; the
rooms-find readout naming `TJ4B-7W3Y-12M3` with the `No bound machine at 5 100 5` refusal and
`Player 'Player42159' is inside room …`; the upgrades readout with both refusals and the
eight-templates line; the target-forms room with the unknown-room refusal and the red
`No Player was found`). Verdicts in `shots-50998794109/shots-verdict.txt`; the PNGs were deleted
locally after the record (hashes in `shots-manifest.txt`).

CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404; the gate route selected Sengi by availability-aware least utilization while GitHub was at capacity 20/20; push-triggered run 50998794109 on test/github-actions-compactmachines); single backend: no other backend tried

**Package verdict: changed.** 0.2.31: **128,210 B**, SHA-256
`774dd56d92fa1d651b09dc9a0670f3fc1641ceda7589f205482627dba9f17380`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification (`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b`
exit 0. A publish would be an **Update** of the existing entry (not done by this job; no PR was opened
or touched).

**Coverage rows.**

| Jar family | Status |
|---|---|
| the machine block's tint layers from `machine_color` (the jar's `MachineColors.BLOCK`, tint index 0) | **tested** (hosted: one frame of a red-dyed machine beside an undyed one, the parsed red/yellow pixel counts, the inverted SELFTEST leg; unit: the hex codec as RGB with the white fallback) |
| the overlay layer (tint index 1, the jar's white `DEFAULT`) | **drawn white** - no separate assertion (it is the model's second tint index; the frame shows its green mark) |
| the machine item model's tint (the jar's `MachineColors.ITEM`) | **not ported** - the item model's tint layers are not driven |
| the block-tint-source route for a machine's colour | **blocked(no-block-entity-in-tint)** - the pin's `BlockAndTintGetter` region holds no block entities; the block entity renderer is the closest supported surface and is what this slice uses |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the brief `var/migration/brief-slice-compactmachines-topup.md`, the pin's `block/block_tint.rs`, `hooks/{register_block_tint_sources,block_entity_submit,block_entity_update_tag,standalone_models}.rs` and `mesher/mod_tint.rs`, the upstream `MachineColors.java`/`MachineClientEvents.java` at `9353542`, the port's `src/{runtime,support,lib}.rs`, `tools/e2e.sh` and the prior runs' mirrored logs.

## Top-up slice 33 (2026-12-22) - the machine item model is tinted by its colour (0.2.32)

**Gate (first).** The notes tail carried no `## Next slice` of its own; the dispatch (and the
previous report's `## Next slice`) named the family: **the machine item model's tint from its
`machine_color` component** - the remaining half of the Gaps row *"The coloured renderer"*. Licence
gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Registry state re-read with `gh` at the gate: entry `main` head **0.2.29**, PR **#3606**
`Update compactmachines 0.2.30` **OPEN** on `submit/compactmachines-0.2.30` (it carries 0.2.30 only;
the queued 0.2.30/0.2.31 changelogs and snapshots were **not** touched), so **0.2.32 is the next
unused version**. Manifest at the gate: 0.2.31 at `horizon = 7ec3f5b46c…` / `mixins = e59da909…` -
already at the campaign pin, no recut. Delivered package at the gate: **128,210 B**, sha256
`774dd56d…7380` (0.2.31). Author repo `AdLf0208/compact_machines`, branch
`test/github-actions-compactmachines`.

**The jar's rule, re-derived at the gate** (source clone `ports/_shared/upstream/compactmachines`,
head `9353542`): `client/machine/MachineColors.java`'s `ITEM` is
`(stack, pTintIndex) -> stack.is(MachineConstants.MACHINE_ITEM) ? (pTintIndex == 0 ?
stack.getOrDefault(CMDataComponents.MACHINE_COLOR, MachineColors.WHITE).rgb() : DEFAULT) : DEFAULT`
with `DEFAULT = 0xFFFFFFFF`; `MachineColor.rgb()` is `FastColor.ARGB32.color(r, g, b)` - **opaque
ARGB** - and `MACHINE_ITEM` is the `compactmachines:machine` item tag (both machine items, which
the port carries). So tint index 0 is the stack's `machine_color`, every other index white.

**The pin surface re-derived at the gate.** `Hooks::register_item_tint_sources` (collect,
`context = "registration"`, out `sources`: push `<mod id>:<path>` once at start before resources
load) and `Hooks::item_tint_source` (client listen: `source`, `config` as the entry's `Tag`,
`stack`, `bundle_selected`, `color` to set as ARGB) are stamped
(`horizon-mod-vocab/src/hooks/{register_item_tint_sources,item_tint_source}.rs`); a
`minecraft:model`'s `tints` entry whose type is registered becomes `TintSource::Mod` in
`horizon-assets/src/item_model.rs`, its list position the `tintindex` it colours, and the port's
`register_item_tint_sources` reaches `horizon_assets::item_model::register_tint_sources`
(`game/modding/mods/mod.rs`). The machine items had **no** `assets/compactmachines/items/*.json`
client item definitions (the pin resolves item models only from that folder); both are added.

**Landed subset.** `src/runtime.rs` (`item_tint_argb` - the `machine_color` component as opaque
ARGB, white for none/unreadable, over the existing `tint_rgb` and `machine_color`; one new unit
test, **96 total**), `src/support.rs` (`ITEM_TINT_SOURCE = "compactmachines:machine_color"`,
`declare_item_tint_sources` and `item_tint` reading the stack's `machine_color` through the
existing `ValueTag` component descriptor), `src/lib.rs` (the two hooks),
`assets/compactmachines/items/{machine,new_machine}.json` (a `minecraft:model` node naming the
port's `item/` model and one `tints` entry of this mod's source - tint index 0; index 1 keeps the
jar's white `DEFAULT`), `horizon-mod.toml` 0.2.32 + description, `Cargo.toml` 0.2.32, `README.md`,
`CONTENT.md`, and `tools/e2e.sh` + `tools/check_tint_frame.py`:
- the item-tint phase (last): two normal machines are placed, one dyed red; both are broken in
  survival with the pickaxe in hotbar slot 9, so their drops land in hotbar.0 (`#B3312C`) and
  hotbar.1 (`#FBF236`), asserted by component before the frame; the hand is emptied and one
  `--offscreen` frame is captured with the HUD visible;
- `check_tint_frame.py` gains `item-red`/`item-no-red`, which count the red and yellow families in
  the hotbar band only (the bottom 80 rows), a threshold of 20 pixels each;
- `SELFTEST=1` inverts the red item's expectation (no red) and must end `EXIT:1`; the block-tint
  phase's inversion was removed (proven in run 50998794109).

**TDD red first, hosted.** Run **51009166809** (`3a78019`, push-triggered, GitHub): `fmt.log`
EXIT:0, `unit.log` **95 passed; 1 failed** of 96 - exactly
`a_machine_items_tint_is_its_component_as_opaque_argb` panicking at `src/runtime.rs:799`
("not yet implemented: RED: the machine item's tint") - and the e2e job skipped by
`needs: ladder`. The same tree with the rule implemented is the green run below.

**Verification (hosted Tier G, run 51012467127, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `eb582e4`, GitHub-hosted `ubuntu-24.04`).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `96 passed; 0 failed` (the 95 baseline + the item tint test) (`unit.log`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (0 warnings) (`fmt.log`, `clippy.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 4601fe23…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=129985` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`) |
| e2e default | `hotbar.0 carries #B3312C and hotbar.1 #FBF236`; `tint frame 1280x720: red=711 yellow=700`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the red-dyed machine item's hotbar icon to be untinted, which its #B3312C component tints` -> `FAIL: SELFTEST: expected no red hotbar pixels, but the red-dyed item's icon is red (the tint held): tint frame 1280x720: red=711 yellow=700` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=51012467127 mod=compactmachines frames=7` |

Visual: screenshots read-open 7 frame(s), sha256 c6c6781b1ca36769fc0f363d28ad4bd55d107d03c8af2fddffb5dcf40f015057 92c2137445387f25155469f835c65fd891c813dcb5ecf458541f1701b3b24722 f8a489ceffba6d25300d0c315c8a7c1acca5365e3146f09ab290c2f8ddac5420 0d2ab96fe79cf145ab5011811dd16de41db4f01e0d335e9bebcdc42b9ffd269e 5da667e94f2c293a54d694a9e4d9d0e4de76006d74a0c1413e434fcfaa10efe7 28032858bfdb4da3f30a25672c615ada7e0b3761587c47c0b1da277f6f791eee 857e260af6e69fc645341082ae7520fa7f0d6579b8b91376d77af46c69e8274b, verdict recorded, PNGs deleted

The seven frames (`e2e-shots-51012467127`, mirrored to
`../_shared/evidence/compactmachines/shots-51012467127/`) were read-open against the parsed
assertions of the same run; no discrepancy: **the item-tint frame** shows hotbar slot 0 with a red
machine cube and slot 1 with a yellow one (the rest empty, an empty slot selected), matching
`red=711 yellow=700` and the component asserts; the block-tint frame shows the red machine beside
the yellow one (`red=14567 yellow=13559`); the other five are the run's usual frames (the soaryn
room `3WYZ-NZYS-MZ6B` at 45x45x45; the rebound 3x3x3 room `NMJ5-RLXW-LT1V`; the rooms-find readout
naming `D8JP-TBJ5-Y4Y6` with the `No bound machine at 5 100 5` refusal and the inside-room line; the
upgrades readout with both refusals and the eight-templates line; the target-forms room with the
unknown-room refusal and the red `No Player was found`). Verdicts in
`shots-51012467127/shots-verdict.txt`; the PNGs were deleted locally after the record (hashes in
`shots-manifest.txt`).

CI: backend=github (push-triggered run 51012467127 on the author repo's test branch, GitHub-hosted `ubuntu-24.04`; no route override - `gh-slice.sh active` at the gate showed GH at its 20-job concurrency limit, and a push-triggered workflow runs on the default runner); single backend: no other backend tried

**Package verdict: changed.** 0.2.32: **129,985 B**, SHA-256
`4601fe234fc09872b9e38f338da1922de7e0da5d58d79c9dc9bf2b6789950a7c`, built twice byte-identically by
the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification (`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build 7ec3f5b`
exit 0. A publish would be an **Update** of the existing entry (not done by this job; no PR was
opened or touched).

**Coverage rows.**

| Jar family | Status |
|---|---|
| the machine item model's tint from `machine_color` (the jar's `MachineColors.ITEM`, tint index 0) | **tested** (hosted: one hotbar frame with a red-dyed item (#B3312C) and a normal one (#FBF236), the parsed red/yellow pixel counts, the inverted SELFTEST leg; unit: the opaque ARGB rule with the white fallback) |
| the overlay layer (tint index 1, the jar's white `DEFAULT`) | **drawn white** - no separate assertion (the same index the block half records) |
| the jar's `MACHINE_ITEM` tag guard | **equivalent by construction** - only the two machine items' definitions name this mod's tint source, so no other item reaches it |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, `ports/compactmachines/AGENTS.md`, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/build-slots-usage.md`, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, `FINDINGS.md`, the brief `var/migration/brief-slice-compactmachines-topup.md`, the pin's `hooks/{register_item_tint_sources,item_tint_source}.rs`, `horizon-assets/src/item_model.rs` (`TintSource`/`ItemModelNode`), the upstream `MachineColors.java`/`MachineColor.java`/`MachineConstants.java` at `9353542`, the port's `src/{runtime,support,lib}.rs`, `tools/e2e.sh`, `tools/check_tint_frame.py` and the prior runs' mirrored logs.

## Top-up slice 34 (2026-12-25) - re-cut to ee172b7 and the cow-bell note-block instrument (0.2.33)

**Gate (first).** The notes tail carried no `## Next slice` of its own; the brief quoted the older
dye family, already shipped as 0.2.30/0.2.31/0.2.32. Licence gate:
`compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Registry `main` head read through `gh`: **0.2.31** (owners `["AdLf0208"]`), no open PR
for this id, so **0.2.33 is the next unused version** (0.2.32 was built and deployed locally but
never published). Manifest at the gate: `0.2.32` at `horizon = 7ec3f5b46c…` / `game = "26.3"` —
re-cut with `ports/tools/repin-port.sh compactmachines --bump patch --apply` (exit 0) to `0.2.33`,
`game = "26.4.1"`, `horizon = ee172b7b26ebc080a62d0914363e5e3c4de68c84`,
`mixins = 4b21053b491513f3991272cca1898e39889de06c` and `.horizon/sdk/` staged from
`ports/_shared/sdk/ee172b7/`.

**The jar's rule and the pin surface, re-derived at the gate.** `FINDINGS.md` §2 and
`neoforge-main/.../machine/block/CompactMachineBlock.java` (upstream head `9353542`): both machine
blocks set `.instrument(NoteBlockInstrument.COW_BELL)` beside `PushReaction.IGNORE`. At `ee172b7`,
`horizon-mod-vocab/src/content/content_declarations.rs:46` adds
`BlockProperties.instrument: Option<NoteInstrument>` (`#[wire(since = 3)]`),
`horizon-mod-package/src/content.rs:203-205` deserializes `"COW_BELL"`, and
`horizon-client/src/mod_content.rs:2377-2390` writes it to the gameplay facts row, so a note block
above a machine displays `instrument=cow_bell`.

**Landed subset.** `"instrument": "COW_BELL"` in
`data/compactmachines/horizon/block/{machine,new_machine}.json`, the manifest description clause,
`Cargo.toml` 0.2.33, `tools/e2e.sh` (`PIN_BIN`/`RES` defaults re-pointed to `horizon-ee172b7` /
`26.4.1`, plus the note-block phase and its `SELFTEST=1` inversion), and one new unit test
`a_machine_declares_the_cow_bell_note_instrument` in `src/runtime.rs` (**97 total**).

**TDD red first, hosted.** Run **51674993717** (`4efbafd`) failed `fmt --check` EXIT:1 on a
wrapped line; fixed and re-pushed as `b2f6d14`. Run **51676826205** (`b2f6d14`): `fmt.log`
EXIT:0, `unit.log` **96 passed; 1 failed** of 97 — exactly
`a_machine_declares_the_cow_bell_note_instrument` panicking at `src/runtime.rs:3444`
(`machine.json must declare COW_BELL`), `EXIT:101`; e2e skipped by `needs: ladder`.

**Verification (hosted Tier G, run 51677414281, conclusion success, push-triggered on
`test/github-actions-compactmachines` @ `ebc6aa3`, GitHub-hosted `ubuntu-24.04`, game 26.4.1).**

| Step | Result |
|---|---|
| unit (`cargo test`) | `97 passed; 0 failed` (`unit.log`, `EXIT:0`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (0 warnings) (`fmt.log`, `clippy.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 31851b4d…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=131069`, `SDK_PIN=ee172b7b26eb…` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`, `package-fits.log`: `ee172b7 made for`) |
| e2e default | `interact 0 101 0 west: … "state":"minecraft:note_block[instrument=cow_bell,note=1,powered=false]"`; stone control `instrument=basedrum,note=1`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the note block on new_machine to read instrument=harp …` → `FAIL: SELFTEST: expected the note block on new_machine to read instrument=harp (selftest: must fail), got '… instrument=cow_bell,note=1,powered=false'` + `EXIT:1` (`e2e-selftest.log`) |
| shot gate | `SHOT_GATE=PASS run=51677414281 mod=compactmachines frames=7` |

Visual: screenshots read-open 7 frame(s), sha256 78e8c0644e1413e43f25e4678cb59d5253ae4289cf11ee2d0c62a5e3c74d1865 5cbdc75325bac843b1d8ab0bce45ee292b9d4d7bbfebc73d2fcdaf04588944bd 45b704354306825f396ff1f7c70b132c33029b35d73ee41acd02d83e24b658c9 d8f7cb7c3ae65edf2484584a293116296c2168e0abe6d7e6415281acb0b0bb61 060d106c5d2c4796113dd8d0b6f18f90aeb52b6d40047c10c2e2133456af4c3c c05bb80929ea2b459a483ddca317fd235fbd89965a5de824d55a97a01e96b8dd 14b1e406d748cbe0da5ff981884b4b4a4ef2ebcef635c529f5c27090fb9918b4, verdict recorded, PNGs deleted

The seven frames (`e2e-shots-51677414281`, mirrored to
`../_shared/evidence/compactmachines/shots-51677414281/`) were read-open against the parsed
assertions of the same run; no discrepancy: the item-tint frame shows hotbar slot 0 red and slot 1
yellow; the block-tint frame shows the red-dyed machine beside the yellow one with green overlay
marks; the soaryn-room frame reads `Internal Size: 45 x 45 x 45 GWNW-7F2Y-M7R4`; the other four
show the rebound-room, rooms-find, target-forms and upgrades readouts. Verdicts and hashes are in
`shots-51677414281/shots-verdict.txt` and `shots-manifest.txt`; the PNGs were deleted locally.
The note-instrument assertion is a state readout, not a visual claim.

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 51677414281 on the author repo's test branch, GitHub-hosted `ubuntu-24.04`); single backend: no other backend tried

CF: publication `python3 var/autopilot/publish.py compactmachines 0.2.33` opened **PR #3997** (`Update compactmachines 0.2.33`; versions `['0.2.33', '0.2.31', …]`). Cloudflare release validation on that exact published asset:
`ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=compactmachines version=0.2.33 build=64cd7c56-6c28-4b55-9fa0-f9ac9015a8dd trigger=push_event outcome=success version_id=69e6e5da-bd4f-4702-98c4-23cac1697927 sha256=31851b4d07d76ea2e7dbb4af9e92fa23a4c060703ace29f00b70440c03cd3d4c size=131069`
`BUILD_UUID=64cd7c56-6c28-4b55-9fa0-f9ac9015a8dd`
`VERSION_ID=69e6e5da-bd4f-4702-98c4-23cac1697927`
`LIVE_VALIDATION=PASS mod=compactmachines version=0.2.33 sha256=31851b4d07d76ea2e7dbb4af9e92fa23a4c060703ace29f00b70440c03cd3d4c size_bytes=131069`
`EXIT:0`

**Package verdict: changed.** 0.2.33: **131,069 B**, SHA-256
`31851b4d07d76ea2e7dbb4af9e92fa23a4c060703ace29f00b70440c03cd3d4c`, built twice byte-identically
by the hosted ladder and deployed to the port root by `gh-slice.sh mirror` after sha256/size
verification (`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build ee172b7`
exit 0. Published as an **Update** of the existing entry in PR #3997.

**Coverage rows.**

| Jar family | Status |
|---|---|
| the machine note-block instrument (`COW_BELL`) | **tested** (hosted: note block on `new_machine` reads `instrument=cow_bell,note=1` while the stone control stays `basedrum`, inverted SELFTEST `EXIT:1`; unit: the `COW_BELL` declaration in both block JSONs) |
| `minecraft:custom_name` on the machine drop | **not ported** - no machine-naming surface (next slice candidate) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Top-up slice 35 (2026-12-25) - `minecraft:custom_name` through the machine block entity back onto the drop (0.2.34)

**Gate (first).** The notes tail carried a `## Next slice` (quoted verbatim before this section
replaced it):

> Family: **carry `minecraft:custom_name` from a machine item through its block entity and back onto the drop/pick-block** — the remaining coverage row *"`minecraft:custom_name` on the drop -> not ported"*, whose jar evidence is `BoundCompactMachineBlock.java:52` (`be.getCustomName().ifPresent(cn -> stack.set(DataComponents.CUSTOM_NAME, cn))`) and `UnboundCompactMachineEntity.java:89` (`this.customName = tag.read("CustomName", ...)`). Tier fit: `deep` port's room half (`block_drops` and the placed-item component already in hand). Concrete in-game assertion: give an unbound `new_machine` carrying `minecraft:custom_name` with a distinct text, place it, break it in survival, and assert the dropped item's components carry that same custom name while a placed plain machine's drop carries none (the differential), with `SELFTEST=1` inverting the named-drop expectation and ending `EXIT:1`.

Licence gate: `compactmachines: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Registry state re-read at the gate with `gh`: `main` head **0.2.31** (owners
`["AdLf0208"]`), PR **#3997** `Update compactmachines 0.2.33` **OPEN** (carries 0.2.33), and
**0.2.34 unused** (0 occurrences in the entry). Manifest at the gate already at the campaign pin:
`0.2.33` at `game = "26.4.1"`, `horizon = ee172b7b26ebc080a62d0914363e5e3c4de68c84`,
`mixins = 4b21053b491513f3991272cca1898e39889de06c` - **no recut** (the version moved to 0.2.34
with the product change below). Author repo `AdLf0208/compact_machines`, branch
`test/github-actions-compactmachines`; hosted evidence under
`../_shared/evidence/github-actions-probes/compactmachines/run-51707961566/`.

**The jar's rule re-derived at the gate (upstream `ports/_shared/upstream/compactmachines`,
commit `9353542`).** `UnboundCompactMachineEntity.java:38,51,68,75,89` reads
`DataComponents.CUSTOM_NAME` in `applyImplicitComponents` (so `Level` applies the placed item's
components onto the block entity), saves that text component as the BE's `"CustomName"` in
`saveAdditional`/`loadAdditional`, and returns it from `customName()`;
`BoundCompactMachineBlock.java:52` (`getCloneItemStack`) and `UnboundCompactMachineBlock.java:54`
copy it back onto the picked item; `BoundCompactMachineBlockEntity.java:43,54,70,78` does the same
for the bound block entity. At `ee172b7` the pin has `ItemStack::get/set` over a `Component`
descriptor (`horizon-mod-vocab/src/item/item_stack.rs:495-511`), `text_to_nbt` is the component's
NBT form (`native_text_nbt.rs:18-53`: a plain literal is the NBT string, a styled name a
compound), and `block_drops` (v2) carries `block_entity_data` - the surface this slice needs.

**Landed subset.** `src/runtime.rs` (`CUSTOM_NAME_COMPONENT = "minecraft:custom_name"`,
`CUSTOM_NAME_KEY = "CustomName"`, and the unit test
`a_machine_forwards_its_custom_name_from_item_to_block_entity_to_drop`), `src/support.rs`
(`CustomNameTag` component descriptor; `custom_name_of_data`; `machine_data(..., custom_name)`
writes `"CustomName"`; `remember_machine(..., custom_name)` preserves a saved name when a room
click/rebind/dye passes `None`; `place_machine` reads `event.stack.get(&CUSTOM_NAME)` and saves it
on the placed block entity; `block_entity_update_tag` sends `"CustomName"` with the colour;
`block_drops` sets the vanilla `minecraft:custom_name` component on both machine drops from the
block entity's saved `"CustomName"`, named or not), one glue test
`a_machines_custom_name_round_trips_through_its_block_entity` (**99 unit tests total**),
`horizon-mod.toml` 0.2.34 + description clause, `Cargo.toml` 0.2.34, and `tools/e2e.sh`:
- a new final phase (`CompactMachinesCustomName`): give a `new_machine` with
  `minecraft:custom_name="Bedroom Vault Machine"` and the normal template, place it at `0 100 0`,
  assert `data get block 0 100 0 CustomName` answers that text, break it in survival with a
  pickaxe, and assert the dropped `new_machine` carries `minecraft:custom_name` with that text;
  then place a plain machine, break it, and assert its drop carries no `minecraft:custom_name`
  (the differential);
- `SELFTEST=1` now inverts **this** named-drop assertion (the note-block inversion was removed -
  it was proven in run 51677414281), with the `(selftest, must fail)` marker the hosted SELFTEST
  leg greps.
`README.md` (packed) was deliberately left unchanged so the delivered package stays byte-identical
to the tree (`verify-sdk-package.py` "package matches the tree"); `CONTENT.md` (not packed) notes
the custom name.

**TDD red first, hosted.** Unit red: run **51687215028** (push, `test/github-actions-compactmachines`
@ `17e8433`): `fmt.log` EXIT:0, `unit.log` **97 passed; 1 failed** of 98 - exactly
`runtime::tests::a_machine_forwards_its_custom_name_from_item_to_block_entity_to_drop` panicked at
`src/runtime.rs:3373` (`not yet implemented: RED: the jar's minecraft:custom_name / CustomName
round-trip`), EXIT:101; e2e skipped by `needs: ladder`. In-game red (product still 0.2.33; only the
two names + test were added): run **51689651869** (`fa4b22d`), ladder success (97 passed; package
131,334 B sha `94c87ed2…`), e2e failed exactly at
`data get block 0 100 0 CustomName: {"chat":["Found no elements matching CustomName"],"ok":true}` ->
`FAIL: the placed machine's block entity did not save CustomName=Bedroom Vault Machine` + EXIT:1
(`mirrored: ports/_shared/evidence/github-actions-probes/compactmachines/run-51689651869/`).

**Attempts on the green tree.** Run **51694430368** (`380edeb`) failed the ladder on
`cargo fmt --check` (one import-order hunk in `src/support.rs:37`: `CUSTOM_NAME_*` sorts before
`Command as RoomCommand`), EXIT:1, e2e skipped; formatted and re-pushed as `e599764`. Run
**51697300095** (`e599764`): ladder success (99 passed, fmt/clippy EXIT:0, package 132,481 B sha
`55decc90…` deployed), e2e failed at a **pre-existing** phase, not the new one:
`FAIL: the chain exit left the player inside a room (feet 30008 -100 30008)` (config phase, after
the two PSD exits the player was at the parent room's x/z but had fallen below its floor; the diff
against the red run contains only the custom-name glue, and the same phase passed in the red run
and in every earlier slice run). Treated as a harness/chunk-load timing flake; the **same bytes**
were re-dispatched with `gh workflow run test-pipeline.yml --ref test/github-actions-compactmachines
-f runner_label=ubuntu-24.04` as run **51707961566**, which is green below.

**Verification (hosted Tier G, run 51707961566, conclusion success, workflow_dispatch on
`test/github-actions-compactmachines` @ `e599764bf86102171625b1e73a06fecc3c21cc1c`,
GitHub-hosted `ubuntu-24.04`, game 26.4.1).**

| Step | Result |
|---|---|
| unit (`cargo test`) | **99 passed; 0 failed** (the 97 baseline + the runtime rule test + the glue round-trip test) (`unit.log`, `EXIT:0`) |
| fmt / clippy | `EXIT:0` / `EXIT:0` (0 warnings) (`fmt.log`, `clippy.log`) |
| package x2 | `BUILD1_SHA256 = BUILD2_SHA256 = 55decc90…`, `BUILD_CMP=identical`, `PACKAGE_SIZE=132481`, `SDK_PIN=ee172b7b26eb…` (`package-build.log`, `package-2.log`, `package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`package-check.log`: `compactmachines 0.2.34 (native-mod, format native-1/ee172b7…/4b21053b…, for 26.4.1)`; `package-fits.log`: `ee172b7  made for`) |
| e2e default | `given new_machine carries minecraft:custom_name=Bedroom Vault Machine`; `data get block 0 100 0 CustomName: … has the following block data: "Bedroom Vault Machine"`; `the placed machine's block entity saved CustomName=Bedroom Vault Machine`; `the broken named machine dropped a new_machine carrying Bedroom Vault Machine`; `the plain machine's drop carried no minecraft:custom_name (the differential)`; `PASS: …` + `EXIT:0` (`e2e-human.log`) |
| e2e SELFTEST | `(selftest, must fail) expecting the named machine's drop to carry no custom_name, which the block entity copies onto it` -> `FAIL: SELFTEST: the named machine's drop carried minecraft:custom_name=Bedroom Vault Machine, so the inverted claim held and the named-drop assertion is vacuous` + `EXIT:1` (`e2e-selftest.log`; the guard fired because the drop carried the name, i.e. the inverted no-name claim failed as intended) |
| shot gate | `SHOT_GATE=PASS run=51707961566 mod=compactmachines frames=7` (`verdict.txt`, `shot-gate.txt`) |

Visual: screenshots read-open 7 frame(s), sha256 f7dd40fe8d603e74fd017161adfd2876ec48d6e7edfa50170b69fe577bf2bd26 82a955667298899bca7ec2e1bcc3223afff0f15f1782dd3e1da6114b7e99fb49 8052f8f7afba79bb6143bd3c80a0521423271228af1309e709f16d190b3efb94 43f7e85700fc343715da26b221bf9012ec801a0c9eb9de2ea6aa83d4880b5115 15a69fdeefd4353bf6022308a1819aac743e8ac4849d79c7b494549c5af0249d d4a4cd0c12bddb89591d046a03db6fc9aa4ff52fa0f1165ee47a0bc4ea0fc132 b3332171e43248c82f0b10b338e0a25dc62df12f136c7687058673eefd902fb0, verdict recorded, PNGs deleted

The seven frames (`e2e-shots-51707961566`, mirrored to
`../_shared/evidence/compactmachines/shots-51707961566/`) were read-open against the parsed
assertions of the same run; no discrepancy: the item-tint frame shows hotbar slot 0 red and slot
1 yellow; the machine-tint frame shows the red machine beside the yellow one; the soaryn-room
frame reads `Internal Size: 45 x 45 x 45  K623-0XZ5-P54R`; the rebound-room frame reads the
3x3x3 room `9L5T-1PH6-Z6A4`; the rooms-find frame reads the 7x7x7 room `4J02-D4KY-MTT5`, `No
bound machine at 5 100 5` and `Player 'Player04167' is inside room 4J02-D4KY-MTT5.`; the
target-forms frame shows `Room [ZZZZ-ZZZZ-ZZZZ] could not be found.` and `No player was found`;
the upgrades frame shows both `No room upgrades are registered … nothing changed.` refusals and
`Basic templates are already available: all 8 room templates are built in.` Verdict and hashes
are in `shots-51707961566/shots-verdict.txt` and `shots-manifest.txt`; the PNGs were deleted
locally. The custom-name claim is a text/component assertion in the same e2e log, not a visual
claim (no custom-name frame was captured; the harness screenshots the seven existing readouts).
Residual PNGs from the earlier failed runs (`shots-50964420598`, `shots-51689651869`,
`shots-51697300095`) were swept and their sha256 + sizes recorded in
`../_shared/evidence/SCREENSHOT-HASHES.txt`.

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; route availability-aware least-utilization selected github 18/20; re-dispatched by `gh workflow run test-pipeline.yml` as run 51707961566 on the author repo's test branch); single backend: no other backend tried

**Package verdict: changed.** 0.2.34: **132,481 B**, SHA-256
`55decc90a5c5b0919efda592f45cd4a953944ec9b705e7f7f754095c16a46835`, built twice byte-identically
by the hosted ladder and deployed at the port root by `gh-slice.sh mirror` after sha256/size
verification (`package-deployed.txt`); `cargo horizon-mod check` exit 0, `fits --build ee172b7`
exit 0. Published as an **Update** of the existing entry (see CF block below).

**Coverage rows.**

| Jar family | Status |
|---|---|
| `minecraft:custom_name` from a machine item through its block entity `"CustomName"` and back onto the drop (both machine kinds) | **tested** (hosted: named `new_machine` placed -> `data get block … CustomName` = the text -> survival break -> drop carries `minecraft:custom_name` = the text; plain machine's drop carries none; inverted SELFTEST `EXIT:1`; unit: the names + the glue round-trip) |
| custom name preserved across a room click / rebind / dye (the block entity keeps its saved `"CustomName"`) | **implemented** in `remember_machine` (preserved when the caller passes `None`); not asserted by a dedicated in-game leg (the click path re-writes the block entity with the preserved name) |
| pick-block (`getCloneItemStack` with the custom name) | **not ported** - `block_clone_item`/`clone_item_stack` hooks exist at `ee172b7`; next slice candidate |
| everything earlier | keeps its earlier row |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Read at the boot step: `AGENTS.md`, `ARCHITECTURE.md` §3-§10, this file, the pin's `docs/{modpacks,mods,native-mods}.md`, `ports/_shared/AGENT_MOD_STRUCTURE.md` §0, `ports/_shared/github-actions-pipeline.md`, the source-map row, the ledger row, the upstream `UnboundCompactMachineEntity.java` / `BoundCompactMachineBlock.java` / `UnboundCompactMachineBlock.java` / `BoundCompactMachineBlockEntity.java` at commit `9353542`, the SDK `item_stack.rs` (`Component`, `get`/`set`), `native_text_nbt.rs`, `hooks/{block_clone_item,client_pick,clone_item_stack}.rs`, the port's `src/{runtime,support}.rs` and `tools/e2e.sh`, and the prior runs' mirrored logs.

## Next slice

Family: **pick-block (`getCloneItemStack`) for both machine blocks via the `block_clone_item`/`clone_item_stack` hooks** - the gap line is this section's coverage row *"pick-block (`getCloneItemStack` with the custom name) -> not ported"*; the jar's `BoundCompactMachineBlock.java:47-62` and `UnboundCompactMachineBlock.java:44-64` return the item carrying the room code/template, colour and `CustomName`, and `ee172b7` has both `block_clone_item` (`hooks/block_clone_item.rs`: first response owns the result, empty/unregistered suppresses picking) and server-side `clone_item_stack` (`hooks/clone_item_stack.rs`, `include_data` true for Ctrl+pick). Tier fit: `deep` port's room half (the binding/colour/name read paths are already in hand in `support.rs`). Concrete in-game assertion: in creative, place a bound dyed named machine (and a plain unbound one as the differential), aim at it and middle-click pick (`ctl mouse middle click`), then assert the picked hotbar item is `compactmachines:machine` carrying the room code, `machine_color` #B3312C and `minecraft:custom_name` = the given text while the plain machine picks a plain `new_machine` with no `custom_name`; `SELFTEST=1` inverts the named pick expectation and must end `EXIT:1`.
