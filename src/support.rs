//! Game-side glue for Compact Machines slice 1 (a machine that owns a room).
//!
//! [`crate::runtime`] is the pure truth: the jar's eight room templates, room codes, the
//! 1024-block region spiral, a room's shell geometry and the store of rooms/machines/history with
//! its world file. This module is the only place that reads the game and writes it back: the
//! machine block entity, the two machine items' components, the Personal Shrinking Device's
//! clicks, the deferred teleports, the shell build, the world file and the commands.
//!
//! The room rules are unchanged from the retired `.hnmod` port; only the transport is new. The
//! pin has no dimension API, so a room is still a sealed `solid_wall` shell in the reserved block
//! range of the machine's own level (`ROOM_BASE` + 1024 per region). What changed with the SDK:
//! the deferred teleport is the typed `entity_teleport_to_level` instead of a console `/tp` (so it
//! needs no operator and no command parse), and the room registry loads lazily on the first
//! running server tick because the SDK's `WorldPhase` has no open-ready arm.
//!
//! Diagnostics are the recorded loss: the SDK has no logger a package may reach, so the 0.1.0
//! `log::info!`/`log::warn!` lines are dropped (`notes.md`, migration trap 4).

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::{
    ActiveEffect, AttachmentCodec, AttachmentError, AttachmentType, BlockClick, BlockDropsEvent,
    BlockEntityPart, BlockEntitySubmitEvent, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockEntityUpdateTagEvent, BlockEntityViewDistanceEvent, BlockKey,
    BlockPart, BlockState, BlockUpdateFlags, BoolGameRuleKey, BreakBlockEvent, ChunkAccess,
    ChunkGenerator, ClientHost, Command, CommandArgument, CommandArgumentValue, CommandSource,
    Component, Compound, ConfigPath, CubeFace, DimensionSettings, EffectKey, EntityJoinLevelEvent,
    FinalizeSpawnEvent, Flow, GameMode, Holder, Host, HostSide, Identifier, InteractionResult,
    ItemKey, ItemPart, ItemStack, ItemTintSourceEvent, LevelHost, LevelRef, OnBlockPlacedByEvent,
    PlayerRef, PlayerTickPostEvent, Registrar, RightClickBlockEvent, RunModCommandEvent,
    ServerHost, ServerTickEvent, ServerTickPhase, Tag, Text, TicketController, TicketOwner,
    UseItemEvent, UseItemOnEvent, ValidateTicketsEvent, WorldLifecycleEvent, WorldPhase,
};

use crate::runtime::{
    Binding, CUSTOM_NAME_COMPONENT, CUSTOM_NAME_KEY, Command as RoomCommand, DAMAGE_OOB_DEFAULT,
    DEFAULT_MACHINE_COLOR, DeviceConfig, Enter, EscapeRules, MACHINE_COLOR_COMPONENT,
    MACHINE_COLOR_KEY, MACHINE_OWNER_KEY, MACHINE_ROOM_CODE_KEY, MACHINE_TEMPLATE_KEY,
    OOB_EFFECT_TICKS, OOB_EFFECTS, OobMode, PSD_COOLDOWN_TICKS, ROOM_CODE_COMPONENT,
    ROOM_TEMPLATE_COMPONENT, Rng, RoomBox, RoomDebugInfo, Store, Template, attachment_line,
    binding_color, binding_from_saved, cooldown_line, device_on_cooldown, drop_binding,
    drop_components, dye_color, hyphenate_uuid, item_tint_argb, machine_color, oob_damage,
    oob_damages, oob_escapes, oob_join_escapes, tint_rgb, unbound_drop_components,
};

/// The machine block (a machine bound to a room).
const MACHINE: &str = "compactmachines:machine";
/// The machine block a fresh item places (unbound until the device is used).
const NEW_MACHINE: &str = "compactmachines:new_machine";
/// The Personal Shrinking Device.
const PSD: &str = "compactmachines:personal_shrinking_device";
/// The unbreakable shell block a room is built from.
const SOLID_WALL: &str = "compactmachines:solid_wall";
/// The block entity type this mod declares; both machine blocks hold it.
const MACHINE_TYPE: &str = "machine";
/// The room registry, beside the world so a backup carries it.
const STORE_DIR: &str = "compactmachines";
const STORE_FILE: &str = "rooms.dat";
/// The compact dimension every room lives in: upstream has one compact world, not a
/// dimension per machine.
const COMPACT_WORLD: &str = "compactmachines:compact_world";
/// The compact dimension's chunk generator, registered in [`declare`]: the jar's
/// flat level, 48 layers of `machine_void_air`.
const COMPACT_GENERATOR: &str = "compactmachines:void";
/// The jar's filler block for the compact level (`VoidAirBlock`, an `AirBlock`): the
/// whole level is this, and a room is carved into it.
const MACHINE_VOID_AIR: &str = "compactmachines:machine_void_air";
/// The jar's one compact-world biome (`data/.../worldgen/biome/machine.json`).
const MACHINE_BIOME: &str = "compactmachines:machine";
/// The PSD's options, in the game's `config/` folder (owned by this mod's id).
const CONFIG_FILE: &str = "compactmachines.conf";
/// The machine model's two tinted sprites (the carried model's tint and overlay
/// elements): the block entity draws them with the machine's colour, because a
/// block tint source cannot read a block entity at this pin.
const TINT_SPRITE: &str = "compactmachines:block/machine/tint";
const OVERLAY_SPRITE: &str = "compactmachines:block/machine/overlay";
/// How far a machine's block entity draws: the block model is only the
/// machine's frame (the coloured layers are drawn from the block entity), so
/// the draw reaches past vanilla's 64 blocks.
const MACHINE_DRAW_DISTANCE: f64 = 128.0;
/// Write at most once a second; a crash loses at most that much.
const SAVE_INTERVAL_TICKS: u64 = 20;
/// A room that is not ready this long (its chunks never load, or every site it tries is taken)
/// stops holding its player: the player is told and stays where they are, never moved into an
/// unbuilt room.
const ENTRY_WAIT_TICKS: u32 = 200;
/// How many players may wait for a room at once. A click from a player already waiting
/// replaces their own entry, so one player cannot grow the queue.
const MAX_PENDING_ENTRIES: usize = 8;
/// The 0.1.0 command wordings, unchanged: the e2e's scenarios and the published README name
/// them, so a rename here is a user-visible break. The *argument kinds* had to change: a
/// `word` is `[0-9A-Za-z_]`, so it can carry neither the `:` of `compactmachines:normal` nor the
/// `-` of a room code (`XXXX-XXXX-XXXX`), and the dispatcher refused every documented line with
/// "Expected whitespace to end one argument" (found by this port's first in-game run). The last
/// argument is a greedy text, which carries both.
const USAGE_ROOMS: &str = "compactmachines rooms";
/// The jar's `rooms` subcommands (`CMRoomsSubcommand` / `CMFindRoomSubcommand`),
/// all level 0 upstream (neither subcommand declares a `requires`).
const USAGE_ROOMS_SUMMARY: &str = "compactmachines rooms summary";
const USAGE_ROOMS_FIND_CHUNK: &str = "compactmachines rooms find chunk <chunk:column_pos>";
const USAGE_ROOMS_FIND_CONNECTED_TO: &str =
    "compactmachines rooms find connected_to <pos:block_pos>";
const USAGE_ROOMS_FIND_PLAYER: &str = "compactmachines rooms find player <player:player>";
const USAGE_INFO: &str = "compactmachines info";
const USAGE_GIVE_NEW: &str = "compactmachines give new <template:text>";
const USAGE_GIVE_EXISTING: &str = "compactmachines give existing <room:text>";
const USAGE_TELEPORT: &str = "compactmachines teleport <room:text>";
/// The jar's player-target forms: `CMGiveMachineSubcommand`'s
/// `giveSpecificPlayer` branch (`give <player> new|existing …`) and
/// `CMTeleportSubcommand`'s second branch (`teleport <player> <room>`). The
/// typed `player` argument resolves a selector to one online player.
const USAGE_GIVE_NEW_PLAYER: &str = "compactmachines give <player:player> new <template:text>";
const USAGE_GIVE_EXISTING_PLAYER: &str =
    "compactmachines give <player:player> existing <room:text>";
const USAGE_TELEPORT_PLAYER: &str = "compactmachines teleport <player:player> <room:text>";
/// The jar's room commands (`CMEjectSubcommand` / `CMRebindSubcommand` /
/// `CMUnbindSubcommand`). `eject` alone is everyone's; the target form and the
/// two machine edits are gamemaster commands, as upstream's `requires` are.
const USAGE_EJECT: &str = "compactmachines eject";
const USAGE_EJECT_PLAYER: &str = "compactmachines eject <player:player>";
const USAGE_REBIND: &str = "compactmachines rebind <pos:block_pos> <code:text>";
const USAGE_UNBIND: &str = "compactmachines unbind <pos:block_pos>";
/// The jar's last two command words (`RoomUpgradesSubcommand` /
/// `EnableBasicTemplatesSubcommand`), both gamemaster commands upstream.
const USAGE_UPGRADES_ADD: &str = "compactmachines upgrades add <upgrade:text>";
const USAGE_UPGRADES_REMOVE: &str = "compactmachines upgrades remove <upgrade:text>";
const USAGE_ENABLE_BASIC_TEMPLATES: &str = "compactmachines enable_basic_templates";

/// Registration keys, so a hot path compares block identity instead of allocating a name.
static MACHINE_KEY: OnceLock<BlockKey> = OnceLock::new();
static NEW_MACHINE_KEY: OnceLock<BlockKey> = OnceLock::new();
static SOLID_WALL_KEY: OnceLock<BlockKey> = OnceLock::new();
static VOID_AIR_KEY: OnceLock<BlockKey> = OnceLock::new();
static PSD_KEY: OnceLock<ItemKey> = OnceLock::new();
/// The machine item's registry key. `block_drops` gets a [`LevelHost`], which has
/// no registry lookup, so the key is captured where it is resolvable (register)
/// to find the machine in the drops list.
static MACHINE_ITEM_KEY: OnceLock<ItemKey> = OnceLock::new();
/// The unbound machine item's registry key, for the same reason: its drop carries
/// the template and colour its block entity saved.
static NEW_MACHINE_ITEM_KEY: OnceLock<ItemKey> = OnceLock::new();
/// This package's own chunk-ticket controller (registered once, in `register`).
static TICKETS: OnceLock<TicketController> = OnceLock::new();
/// The out-of-bounds rule, `compactmachines:damage_oob` (the jar's
/// `compactmachines.damage_oob`, default true), registered once in [`declare`].
static DAMAGE_OOB_KEY: OnceLock<BoolGameRuleKey> = OnceLock::new();
/// The escape half's three rules (`CMGameRules`' `allow_*_oob`): a player in the
/// filler stays only if their game mode's rule is on. The jar's defaults are in
/// [`EscapeRules::DEFAULTS`]; registered once in [`declare`].
static ALLOW_SURVIVAL_OOB_KEY: OnceLock<BoolGameRuleKey> = OnceLock::new();
static ALLOW_CREATIVE_OOB_KEY: OnceLock<BoolGameRuleKey> = OnceLock::new();
static ALLOW_SPECTATOR_OOB_KEY: OnceLock<BoolGameRuleKey> = OnceLock::new();
/// The PSD-damage rule, `compactmachines:damage_psd_on_exit` (the jar's
/// `compactmachines.damage_psd_on_exit`, default false), registered once in
/// [`declare`]: it gates the PSD's own after-use action on a successful exit.
static DAMAGE_PSD_ON_EXIT_KEY: OnceLock<BoolGameRuleKey> = OnceLock::new();
/// The three effects the out-of-bounds rule gives, in the jar's order
/// ([`OOB_EFFECTS`]: nausea first, whose presence suppresses the rest).
static OOB_EFFECT_KEYS: OnceLock<[EffectKey; 3]> = OnceLock::new();

/// The jar's `CURRENT_ROOM_CODE` / `CURRENT_ROOM_DEBUG_INFO` player attachments
/// (`CMDataAttachments`): the room the join handler found the player in, kept on
/// the player. The jar's preview overlay and room-upgrade UI are their client
/// readers; this port reads them from `/compactmachines info` (the client half
/// stays not ported). `sync: false`: nothing on a client reads them here.
static CURRENT_ROOM_CODE: AttachmentType<Option<String>> = AttachmentType {
    namespace: "compactmachines",
    name: "current_room_code",
    default: no_room_code,
    codec: Some(AttachmentCodec {
        encode: encode_room_code,
        decode: decode_room_code,
    }),
    copy_on_death: false,
    sync: false,
};
static CURRENT_ROOM_DEBUG_INFO: AttachmentType<RoomDebugInfo> = AttachmentType {
    namespace: "compactmachines",
    name: "current_room_debug_info",
    default: RoomDebugInfo::default,
    codec: Some(AttachmentCodec {
        encode: encode_debug_info,
        decode: decode_debug_info,
    }),
    copy_on_death: false,
    sync: false,
};

/// The jar's default for `CURRENT_ROOM_CODE` is null.
fn no_room_code() -> Option<String> {
    None
}

/// A compound field by its UTF-8 key (the map is keyed by Java's UTF-16
/// `JavaString`), the idiom the other ports use.
fn tag_of<'a>(nbt: &'a Compound, key: &str) -> Option<&'a Tag> {
    let units: Vec<u16> = key.encode_utf16().collect();
    nbt.iter()
        .find(|(name, _)| name.0 == units)
        .map(|(_, tag)| tag)
}

/// `CURRENT_ROOM_CODE`'s saved form: the code under one key (absent = null).
fn encode_room_code(code: &Option<String>) -> Result<Compound, AttachmentError> {
    let mut out = Compound::new();
    if let Some(code) = code {
        out.insert("room_code".into(), Tag::String(code.as_str().into()));
    }
    Ok(out)
}

fn decode_room_code(data: &Compound) -> Result<Option<String>, AttachmentError> {
    match tag_of(data, "room_code") {
        Some(Tag::String(code)) => Ok(Some(code.to_string_lossy())),
        None => Ok(None),
        _ => Err(AttachmentError::Decode),
    }
}

/// `CURRENT_ROOM_DEBUG_INFO`'s saved form (`RoomDebugInformation.CODEC`): the
/// room code and the owner.
fn encode_debug_info(info: &RoomDebugInfo) -> Result<Compound, AttachmentError> {
    let mut out = Compound::new();
    out.insert("room_code".into(), Tag::String(info.code.as_str().into()));
    let owner = info.owner.to_string();
    out.insert("owner".into(), Tag::String(owner.as_str().into()));
    Ok(out)
}

fn decode_debug_info(data: &Compound) -> Result<RoomDebugInfo, AttachmentError> {
    let code = match tag_of(data, "room_code") {
        Some(Tag::String(code)) => code.to_string_lossy(),
        _ => return Err(AttachmentError::Decode),
    };
    let owner = match tag_of(data, "owner") {
        Some(Tag::String(owner)) => owner
            .to_string_lossy()
            .parse::<u128>()
            .map_err(|_| AttachmentError::Decode)?,
        None => 0,
        _ => return Err(AttachmentError::Decode),
    };
    Ok(RoomDebugInfo { code, owner })
}

/// `Block.UPDATE_ALL` (`UPDATE_NEIGHBORS | UPDATE_CLIENTS`), what a placed block uses.
fn shell_flags() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

// ---------------------------------------------------------------------------
// The three item components a machine carries, plus its vanilla custom name
// ---------------------------------------------------------------------------

/// The item components a machine item carries: the template a `new_machine` opens, the room a
/// bound `machine` opens, and the colour the jar's recipes write.
const ROOM_TEMPLATE: ValueTag = ValueTag(ROOM_TEMPLATE_COMPONENT);
const ROOM_CODE: ValueTag = ValueTag(ROOM_CODE_COMPONENT);
const MACHINE_COLOR: ValueTag = ValueTag(MACHINE_COLOR_COMPONENT);

/// One string-valued component: the SDK reads and writes components through a [`Component`]
/// descriptor, and all three of the jar's carry a plain string.
struct ValueTag(&'static str);

impl Component for ValueTag {
    type Value = Tag;

    fn id(&self) -> &str {
        self.0
    }

    /// A value that is not a string is not this component: the stack reads as an unbound machine
    /// rather than being guessed at.
    fn decode(&self, value: &Tag) -> Option<Tag> {
        matches!(value, Tag::String(_)).then(|| value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// The vanilla `minecraft:custom_name` text component (`DataComponents.CUSTOM_NAME`): a plain
/// literal is an NBT string, a styled name a compound (`ComponentSerialization`'s NBT form).
/// The jar reads it off a placed machine item, saves it as the block entity's `"CustomName"`,
/// and copies it back onto the drop (`UnboundCompactMachineEntity.java:38,51,68,75,89`,
/// `BoundCompactMachineBlock.java:52`, `UnboundCompactMachineBlock.java:54`).
struct CustomNameTag;

impl Component for CustomNameTag {
    type Value = Tag;

    fn id(&self) -> &str {
        CUSTOM_NAME_COMPONENT
    }

    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

const CUSTOM_NAME: CustomNameTag = CustomNameTag;

/// The device's declaration, before content loads: the three component ids the machine items use.
pub fn declare_components(types: &mut Vec<String>) {
    types.push(ROOM_TEMPLATE_COMPONENT.to_owned());
    types.push(ROOM_CODE_COMPONENT.to_owned());
    types.push(MACHINE_COLOR_COMPONENT.to_owned());
}

/// A stack's string component, if it carries one.
fn stack_component(stack: &ItemStack, component: &ValueTag) -> Option<String> {
    match stack.get(component)? {
        Tag::String(text) => Some(text.to_string_lossy()),
        _ => None,
    }
}

/// Write a string component into a stack's component patch; whether the stack took it.
fn write_component(stack: &mut ItemStack, component: &ValueTag, value: &str) -> bool {
    stack.set(component, Tag::String(value.into())).is_ok()
}

/// A machine item's room code, when it carries one.
fn stack_room_code(stack: &ItemStack) -> Option<String> {
    stack_component(stack, &ROOM_CODE)
}

/// A machine item's template, when it carries one (`normal` when missing).
fn stack_template(stack: &ItemStack) -> Template {
    stack_component(stack, &ROOM_TEMPLATE)
        .and_then(|text| Template::from_id(&text))
        .unwrap_or(Template::Normal)
}

// ---------------------------------------------------------------------------
// The machine item's model tint (the jar's `MachineColors.ITEM`)
// ---------------------------------------------------------------------------

/// The item tint source this mod registers for the machine items' model (the
/// jar's `MachineColors.ITEM`): a `minecraft:model`'s `tints` entry of this
/// type colours its `tintindex` with [`item_tint`].
pub const ITEM_TINT_SOURCE: &str = "compactmachines:machine_color";

/// The tint sources a machine item's model may name: this mod's colour source
/// (the jar's `MachineColors.ITEM`).
pub fn declare_item_tint_sources(sources: &mut Vec<String>) {
    sources.push(ITEM_TINT_SOURCE.to_owned());
}

/// A machine item's tint: the stack's `machine_color` component as opaque
/// ARGB, white when it carries none (the jar's `MachineColors.ITEM` for tint
/// index 0; the model's other tint index gets the jar's white `DEFAULT`).
pub fn item_tint(event: &mut ItemTintSourceEvent<'_>) {
    if event.source != ITEM_TINT_SOURCE {
        return;
    }
    event.color = item_tint_argb(stack_component(event.stack, &MACHINE_COLOR).as_deref());
}

// ---------------------------------------------------------------------------
// The port's state
// ---------------------------------------------------------------------------

/// A teleport queued for the next server tick's end.
struct Teleport {
    player: u128,
    dim: String,
    pos: [i32; 3],
}

/// A room entry waiting for its destination to be ready. The player is **not** moved until the
/// room is validated and built: a later pass can then never move the room out from under them.
struct PendingEntry {
    player: u128,
    code: String,
    /// Where the player came from: their own position and **their own** dimension.
    origin: [i32; 3],
    origin_dim: String,
    waited: u32,
}

/// What one preparation step of an unbuilt room must do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The room is built and its site is final: the player may be moved.
    Ready,
    /// Its shell's chunks are not loaded (or a write failed): try again next tick.
    Wait,
    /// Its site is taken: move the room to the next free one, then try again.
    Relocate,
    /// Its site is loaded and free: write the shell.
    Build,
    /// The room no longer exists (or no site is left): drop the entry.
    Gone,
}

/// What preparation must do, from the room's state and its site. The one rule the entry path
/// must keep: an unbuilt room is never `Ready`, so nothing is ever moved into a site the next
/// pass may abandon.
fn step(built: bool, loaded: bool, blocked: bool) -> Step {
    if built {
        return Step::Ready;
    }
    if !loaded {
        return Step::Wait;
    }
    if blocked { Step::Relocate } else { Step::Build }
}

/// Whether a waiting entry has waited too long.
fn entry_expired(waited: u32) -> bool {
    waited >= ENTRY_WAIT_TICKS
}

/// Queue an entry, or replace the same player's own. A full queue refuses the newest player
/// rather than growing without a bound.
fn admit(pending: &mut Vec<PendingEntry>, entry: PendingEntry) -> bool {
    if let Some(own) = pending
        .iter_mut()
        .find(|waiting| waiting.player == entry.player)
    {
        *own = entry;
        return true;
    }
    if pending.len() >= MAX_PENDING_ENTRIES {
        return false;
    }
    pending.push(entry);
    true
}

struct Core {
    world: Option<PathBuf>,
    /// The PSD's options, read from `config/compactmachines.conf` at world open.
    config: DeviceConfig,
    store: Store,
    rng: Rng,
    /// Teleports to run at the next tick's end.
    teleports: Vec<Teleport>,
    /// Entries waiting for their room to be validated and built.
    entries: Vec<PendingEntry>,
    /// The binding of a machine that just broke, for its item's drop.
    broken: HashMap<(String, [i32; 3]), Binding>,
    /// Rooms whose site is validated and whose shell only the compact level's own
    /// tick can write (a write to a level that is not in place is refused).
    ready_to_build: HashSet<String>,
    dirty: bool,
    ticks: u64,
    last_save: u64,
}

impl Default for Core {
    fn default() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0x5eed_1234, |elapsed| elapsed.as_nanos() as u64);
        Core {
            world: None,
            config: DeviceConfig::DEFAULTS,
            store: Store::new(),
            rng: Rng::new(seed),
            teleports: Vec::new(),
            entries: Vec::new(),
            broken: HashMap::new(),
            ready_to_build: HashSet::new(),
            dirty: false,
            ticks: 0,
            last_save: 0,
        }
    }
}

/// `Hooks: Send + Sync`, so the state is a `Mutex`, never a `RefCell`.
static CORE: Mutex<Option<Core>> = Mutex::new(None);

fn core() -> MutexGuard<'static, Option<Core>> {
    CORE.lock().unwrap_or_else(|poison| poison.into_inner())
}

fn store_path(world: &Path) -> PathBuf {
    world.join(STORE_DIR).join(STORE_FILE)
}

/// Read the PSD's options from `config/compactmachines.conf`, in the game's config
/// folder through the pin's checked file service (API 26). A missing or unreadable
/// file is the jar's defaults; a bad line keeps that key's default
/// ([`DeviceConfig::parse`] reports it, and the port has no logger to print it).
fn load_device_config(host: &mut dyn ServerHost) -> DeviceConfig {
    let Ok(path) = ConfigPath::new(CONFIG_FILE) else {
        return DeviceConfig::DEFAULTS;
    };
    let Ok(bytes) = host.config_files().read(&path) else {
        return DeviceConfig::DEFAULTS;
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return DeviceConfig::DEFAULTS;
    };
    DeviceConfig::parse(&text).0
}

/// Load the room registry from `<world>/compactmachines/rooms.dat`.
fn load_store(world: &Path) -> Store {
    let path = store_path(world);
    let Ok(text) = fs::read_to_string(&path) else {
        return Store::new();
    };
    // The decode's per-line warnings are dropped with the 0.1.0 logger: a malformed line is
    // skipped exactly as before, and the rest of the store still loads (`Store::decode`).
    let (store, _warnings) = Store::decode(&text);
    store
}

/// Write the store when it changed, atomically (`.tmp` then rename).
fn save_store(world: &Path) {
    let text = {
        let guard = core();
        match guard.as_ref() {
            Some(state) if state.dirty => state.store.encode(),
            _ => return,
        }
    };
    let path = store_path(world);
    let Some(dir) = path.parent() else {
        return;
    };
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    let tmp = path.with_extension("dat.tmp");
    if fs::write(&tmp, text).is_err() || fs::rename(&tmp, &path).is_err() {
        return;
    }
    let mut guard = core();
    if let Some(state) = guard.as_mut() {
        state.dirty = false;
    }
}

/// Load the world's registry on the first running tick that needs it.
///
/// The 0.1.0 glue loaded at `WorldPhase::WorldOpenReady`; the SDK's `WorldPhase` carries only the
/// failure and close phases, so the load is lazy (the enderstorage pattern).
fn ensure_world(host: &mut dyn ServerHost) {
    let loaded = {
        let guard = core();
        guard.as_ref().is_some_and(|state| state.world.is_some())
    };
    if loaded {
        return;
    }
    let Some(dir) = host.world_dir() else {
        return;
    };
    let mut guard = core();
    let state = guard.get_or_insert_with(Core::default);
    if state.world.as_deref() == Some(dir.as_path()) {
        return;
    }
    state.store = load_store(&dir);
    state.config = load_device_config(host);
    state.teleports.clear();
    state.entries.clear();
    state.broken.clear();
    state.ready_to_build.clear();
    state.dirty = false;
    state.ticks = 0;
    state.last_save = 0;
    state.world = Some(dir);
}

/// Forget the open world, saving it first when asked.
fn close_world(save: bool) {
    let world = {
        let guard = core();
        guard.as_ref().and_then(|state| state.world.clone())
    };
    if save && let Some(world) = world {
        save_store(&world);
    }
    let mut guard = core();
    if let Some(state) = guard.as_mut() {
        state.world = None;
        state.store = Store::new();
        state.teleports.clear();
        state.entries.clear();
        state.broken.clear();
        state.ready_to_build.clear();
        state.dirty = false;
    }
}

/// The PSD's cooldown group: the item id (the item names no `use_cooldown`
/// component, so `ItemCooldowns` keys its cooldown by the item itself).
fn psd_group() -> &'static str {
    PSD
}

/// Whether the device's item cooldown still runs (the pin's
/// `has_item_cooldown`: `ItemCooldowns.isOnCooldown` for the group).
fn psd_cooling(host: &dyn Host, player: PlayerRef) -> bool {
    device_on_cooldown(player.has_item_cooldown(host, psd_group()))
}

/// Starts the jar's 25-tick cooldown on the device (`ItemCooldowns.addCooldown`),
/// which the game also draws on the item.
fn start_psd_cooldown(host: &mut dyn ServerHost, player: PlayerRef) {
    let _ = player.set_item_cooldown(host, psd_group(), PSD_COOLDOWN_TICKS);
}

/// Where a player stands, floored to the block they occupy.
fn player_pos(player: PlayerRef, host: &dyn Host) -> Option<[i32; 3]> {
    let pos = player.entity().position(host)?;
    Some([
        pos[0].floor() as i32,
        pos[1].floor() as i32,
        pos[2].floor() as i32,
    ])
}

// ---------------------------------------------------------------------------
// Blocks
// ---------------------------------------------------------------------------

/// Whether `block` is one of the two machine blocks.
fn is_machine_block(block: BlockKey) -> bool {
    MACHINE_KEY.get() == Some(&block) || NEW_MACHINE_KEY.get() == Some(&block)
}

/// Whether `block` is the unbound machine block.
fn is_new_machine(block: BlockKey) -> bool {
    NEW_MACHINE_KEY.get() == Some(&block)
}

/// Whether a state is one of the two machine blocks.
fn is_machine_state(state: BlockState) -> bool {
    is_machine_block(state.block())
}

/// The block at `pos`, if the level is loaded there.
fn block_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<BlockKey> {
    level.block(host, pos)
}

/// The air-like blocks a room's site may hold: the three vanilla airs and the jar's
/// own `machine_void_air` (the compact level's filler, an `AirBlock`).
fn air_keys(host: &dyn Host) -> Vec<BlockKey> {
    [
        "minecraft:air",
        "minecraft:cave_air",
        "minecraft:void_air",
        MACHINE_VOID_AIR,
    ]
    .into_iter()
    .filter_map(|id| host.block_key(id))
    .collect()
}

// ---------------------------------------------------------------------------
// The machine's block entity as a read source
// ---------------------------------------------------------------------------

/// A machine block entity's saved fields, decoded by [`binding_from_saved`]: the
/// jar's own fields (`room_code` on a bound machine, `template_id` + `owner` on an
/// unbound one). Unreadable fields are none, never a guess.
fn binding_of_data(data: &Compound) -> Option<Binding> {
    let text = |key: &str| match tag_of(data, key) {
        Some(Tag::String(value)) => Some(value.to_string_lossy()),
        _ => None,
    };
    let owner = text(MACHINE_OWNER_KEY)
        .and_then(|value| value.parse::<u128>().ok())
        .unwrap_or(0);
    binding_from_saved(
        text(MACHINE_ROOM_CODE_KEY).as_deref(),
        text(MACHINE_TEMPLATE_KEY).as_deref(),
        owner,
    )
}

/// A machine block entity's saved colour: the hex string the jar's attachment codec
/// writes (`#RRGGBB`). Absent or unreadable is none - the drop then keeps the jar's white
/// default.
fn color_of_data(data: &Compound) -> Option<String> {
    match tag_of(data, MACHINE_COLOR_KEY)? {
        Tag::String(value) => Some(value.to_string_lossy()),
        _ => None,
    }
}

/// A machine block entity's saved custom name: the same text component the jar writes under
/// `"CustomName"` (`ComponentSerialization.CODEC`).
fn custom_name_of_data(data: &Compound) -> Option<&Tag> {
    tag_of(data, CUSTOM_NAME_KEY)
}

/// The machine block entity's saved binding, read through the pin's block-entity
/// handle: the jar's own fields, decoded by [`binding_of_data`]. A block entity
/// the level cannot find there, or one with no saved data, is none.
fn saved_machine(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Binding> {
    binding_of_data(&host.block_entity(level, pos)?.data(host)?)
}

/// A binding as the machine block entity saves it, with the colour the machine shows
/// beside it (the jar's `machine_color` attachment, saved with the block) and the
/// optional `"CustomName"` text component.
fn machine_data(binding: &Binding, color: &str, custom_name: Option<&Tag>) -> Compound {
    let mut data = Compound::new();
    data.insert(MACHINE_COLOR_KEY.into(), Tag::String(color.into()));
    match binding {
        Binding::Bound { code } => {
            data.insert(
                MACHINE_ROOM_CODE_KEY.into(),
                Tag::String(code.as_str().into()),
            );
        }
        Binding::Pending { template, owner } => {
            let id = format!("compactmachines:{}", template.id());
            let owner = owner.to_string();
            data.insert(MACHINE_TEMPLATE_KEY.into(), Tag::String(id.as_str().into()));
            data.insert(MACHINE_OWNER_KEY.into(), Tag::String(owner.as_str().into()));
        }
    }
    if let Some(name) = custom_name {
        data.insert(CUSTOM_NAME_KEY.into(), name.clone());
    }
    data
}

/// Write the machine block entity's saved binding, colour and custom name. `replace_data`
/// keeps its identity and position and clears whatever is not written (a merge could not
/// remove the other kind's key); `None` clears it, as the jar's unbind turns the
/// block into the unbound one. A name already saved on the block is preserved unless
/// placement gives a new one from the item, so a room click or rebind never drops it.
fn remember_machine(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    binding: Option<&Binding>,
    color: &str,
    custom_name: Option<&Tag>,
) {
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let preserved = entity
        .data(host)
        .and_then(|data| custom_name_of_data(&data).cloned());
    let name = custom_name.or(preserved.as_ref());
    let data = binding.map_or_else(Compound::new, |binding| machine_data(binding, color, name));
    let _ = entity.replace_data(host, data);
}

/// The colour a machine bound to `binding` shows: its room's template colour, or the
/// pending template's; white when a bound room is not in the store (the jar's fallback).
fn machine_colour(binding: &Binding) -> String {
    let room_template = match binding {
        Binding::Bound { code } => core()
            .as_ref()
            .and_then(|state| state.store.room(code))
            .map(|room| room.template),
        Binding::Pending { .. } => None,
    };
    binding_color(binding, room_template)
}

/// The store's binding alone, with no block to read.
fn stored_binding(key: &(String, [i32; 3])) -> Option<Binding> {
    let guard = core();
    guard
        .as_ref()
        .and_then(|state| state.store.binding(key))
        .cloned()
}

/// The binding a machine block acts on: the store's entry, or - when the world
/// file has lost it - the block entity's own saved copy, adopted into the store.
///
/// The ruling: the world file is the authority (the room records, the entry
/// history and the binding all live there), and the block entity is a read
/// source beside it, consulted only when the file names nothing for that
/// machine. So a crash between a bind and the next save cannot make a placed
/// machine forget its room, and a stale block copy can never override the file.
fn machine_binding(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dim: &str,
    pos: [i32; 3],
) -> Option<Binding> {
    let saved = saved_machine(&*host, level, pos);
    let key = (dim.to_owned(), pos);
    let mut guard = core();
    let state = guard.get_or_insert_with(Core::default);
    let had = state.store.binding(&key).is_some();
    let binding = state.store.machine_binding(&key, saved);
    if !had && binding.is_some() {
        // The adoption is persisted state, like every other store change.
        state.dirty = true;
    }
    binding
}

// ---------------------------------------------------------------------------
// The compact dimension
// ---------------------------------------------------------------------------

/// The compact dimension's terrain: the jar's flat level, 48 layers of
/// `machine_void_air` (its dimension JSON: one flat layer of that block at the
/// dimension type's height). A room's shell and interior are written over it by
/// [`build_shell`], so the generator places no other geometry, asks for no vanilla
/// stage and spawns no vanilla mobs.
struct CompactGenerator;

impl ChunkGenerator for CompactGenerator {
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let Some(filler) = VOID_AIR_KEY.get().copied() else {
            return;
        };
        let state = chunk.state(filler);
        let pos = chunk.pos();
        let min_y = chunk.min_y();
        let top = min_y + chunk.height();
        let (min_x, min_z) = (pos.x * 16, pos.z * 16);
        for x in min_x..min_x + 16 {
            for z in min_z..min_z + 16 {
                for y in min_y..top {
                    chunk.set_block([x, y, z], state);
                }
            }
        }
    }
}

/// The compact dimension's settings, read from the jar's own files at the gate:
/// `dimension_type/compact_world.json` (height 48, min_y 0, logical height 48,
/// skylight, no ceiling, no raids, no beds, fixed time) and
/// `dimension/compact_world.json` (the flat 48-layer generator, the machine biome).
/// The room grid lives inside it at y=1 ([`crate::runtime::ROOM_BASE`]).
fn compact_settings() -> DimensionSettings {
    DimensionSettings {
        min_y: 0,
        height: 48,
        logical_height: 48,
        has_skylight: true,
        has_ceiling: false,
        generator: COMPACT_GENERATOR.to_owned(),
        biome: MACHINE_BIOME.to_owned(),
        has_fixed_time: true,
        skybox: "overworld".to_owned(),
        day_cycle: "none".to_owned(),
        can_start_raid: false,
        bed_can_sleep: "never".to_owned(),
        bed_can_set_spawn: "never".to_owned(),
        ..DimensionSettings::default()
    }
}

// ---------------------------------------------------------------------------
// Out-of-bounds handling in the compact level
// ---------------------------------------------------------------------------

/// The game-mode family the escape rule reads (`handlePlayerMaybeEscaped`'s
/// switch): adventure shares survival's rule.
fn oob_mode(mode: GameMode) -> OobMode {
    match mode {
        GameMode::Creative => OobMode::Creative,
        GameMode::Spectator => OobMode::Spectator,
        GameMode::Survival | GameMode::Adventure => OobMode::Survival,
    }
}

/// One boolean game rule's value in `level`, or `default` when the rule was not
/// registered (the red-first package) or the level has no answer.
fn rule_bool(
    host: &dyn Host,
    level: LevelRef,
    key: Option<BoolGameRuleKey>,
    default: bool,
) -> bool {
    key.and_then(|key| level.game_rule_bool(host, key))
        .unwrap_or(default)
}

/// The jar's out-of-bounds handler for one ticking player
/// (`VoidAirBlock.entityInside`, read at 83eaf43a): in the compact level,
/// standing in the void filler, a player the `compactmachines:damage_oob` rule
/// covers who is not creative or spectator gets nausea, slowness and blindness
/// (only while they have no nausea) and is hurt for `health - 1` as
/// `minecraft:out_of_world`, which leaves half a heart; then
/// `PlayerUtil.handlePlayerMaybeEscaped` sends them to their respawn point (or
/// the Overworld spawn) unless their game mode's `allow_*_oob` rule allows them
/// to stay. The damage runs first, as in the jar, and the escape runs whatever
/// the damage rule says.
///
/// The jar runs this from the block's `entityInside`; at this pin that Part has
/// no health, game-mode or game-rule read, so the rule runs from the player's
/// own post-tick with the same per-tick inputs (the feet block is the filler).
pub fn player_tick(host: &mut dyn ServerHost, event: &PlayerTickPostEvent) {
    let player = event.player;
    let Some(level) = player.level(&*host) else {
        return;
    };
    if level.dimension_id() != COMPACT_WORLD {
        return;
    }
    let Some(pos) = player_pos(player, &*host) else {
        return;
    };
    let Some(filler) = VOID_AIR_KEY.get().copied() else {
        return;
    };
    if block_at(&*host, level, pos) != Some(filler) {
        return;
    }
    let game_mode = player.game_mode(&*host);
    let exempt = matches!(game_mode, Some(GameMode::Creative | GameMode::Spectator));
    let damage_rule = rule_bool(
        &*host,
        level,
        DAMAGE_OOB_KEY.get().copied(),
        DAMAGE_OOB_DEFAULT,
    );
    if oob_damages(true, exempt, damage_rule)
        && let Some(living) = host.living(player.entity())
    {
        if let Some(keys) = OOB_EFFECT_KEYS.get()
            && living.effect(&*host, keys[0]).is_none()
        {
            for key in keys {
                let effect = ActiveEffect::new(*key, OOB_EFFECT_TICKS, 0, false, true, true);
                let _ = living.add_effect(host, &effect);
            }
        }
        if let Some(health) = living.health(&*host)
            && let Some(amount) = oob_damage(health)
        {
            let _ = player
                .entity()
                .hurt(host, "minecraft:out_of_world", amount, None, None);
        }
    }
    let Some(mode) = game_mode.map(oob_mode) else {
        return;
    };
    if oob_escapes(mode, escape_rules(&*host, level)) {
        let _ = escape_player(host, player);
    }
}

/// The jar's three `allow_*_oob` rules as the level holds them (`CMGameRules`);
/// a rule the level does not answer keeps the jar's default.
fn escape_rules(host: &dyn Host, level: LevelRef) -> EscapeRules {
    EscapeRules {
        allow_survival: rule_bool(
            host,
            level,
            ALLOW_SURVIVAL_OOB_KEY.get().copied(),
            EscapeRules::DEFAULTS.allow_survival,
        ),
        allow_creative: rule_bool(
            host,
            level,
            ALLOW_CREATIVE_OOB_KEY.get().copied(),
            EscapeRules::DEFAULTS.allow_creative,
        ),
        allow_spectator: rule_bool(
            host,
            level,
            ALLOW_SPECTATOR_OOB_KEY.get().copied(),
            EscapeRules::DEFAULTS.allow_spectator,
        ),
    }
}

/// The jar's join handler (`PlayerEventHandler.onPlayerJoinedServer`): a player
/// who joins in the compact level inside a room gets the room recorded on them
/// (`CURRENT_ROOM_CODE` / `CURRENT_ROOM_DEBUG_INFO` - its code and owner); one
/// who joins outside every room is sent to `PlayerUtil.handlePlayerMaybeEscaped`,
/// which applies the same `allow_*_oob` rules as the filler handler.
///
/// The room lookup is the jar's "is this player in a room" question answered by
/// the port's registry: the feet block inside a room's interior (`Store::room_at`),
/// where the jar asks whether the player's bounding box intersects the inner
/// bounds.
///
/// The jar leaves a previous session's attachment alone when a player joins
/// outside every room; the port removes it, so the readout never names a room
/// the player is not in (recorded deviation).
pub fn player_logged_in(host: &mut dyn ServerHost, event: &mod_api::PlayerLoggedInEvent<'_>) {
    ensure_world(host);
    let Some(player) = host.player(event.player) else {
        return;
    };
    let Some(level) = player.level(&*host) else {
        return;
    };
    if level.dimension_id() != COMPACT_WORLD {
        return;
    }
    let Some(pos) = player_pos(player, &*host) else {
        return;
    };
    let attached = {
        let guard = core();
        guard
            .as_ref()
            .and_then(|state| state.store.room_at(pos, COMPACT_WORLD))
            .map(RoomDebugInfo::from_room)
    };
    attach_room(host, player, attached.as_ref());
    let Some(mode) = player.game_mode(&*host).map(oob_mode) else {
        return;
    };
    if oob_join_escapes(attached.is_some(), mode, escape_rules(&*host, level)) {
        let _ = escape_player(host, player);
    }
}

/// A player changed dimension: an arrival in the compact level is a level join
/// (the jar's `RoomEventHandler.entityJoined` records the room at the player's
/// position on them; the machine entry writes it too, from `finish_entry`), and
/// a move to any other level clears their room history
/// (`RoomEventHandler.entityChangedDimensions` -> `PlayerUtil.resetPlayerHistory`,
/// which also saves). The pin's hook reports the move after it landed, so both
/// run on the arrival rather than on the travel event; the effect - a fresh
/// entry chain outside the compact level - is the same. The jar leaves the
/// current-room attachments alone on a move out, and so does this.
pub fn player_changed_dimension(
    host: &mut dyn ServerHost,
    event: &mod_api::PlayerChangedDimensionEvent<'_>,
) {
    ensure_world(host);
    if event.to == COMPACT_WORLD {
        let Some(player) = host.player(event.player) else {
            return;
        };
        let Some(pos) = player_pos(player, &*host) else {
            return;
        };
        attach_at(host, event.player, pos, COMPACT_WORLD);
        return;
    }
    let mut guard = core();
    if let Some(state) = guard.as_mut() {
        // The history is persisted state: the removal must reach the file even
        // when nothing else changes afterwards.
        if state.store.reset_history(event.player) {
            state.dirty = true;
        }
    }
}

/// The jar's level-join attachment write (`RoomEventHandler.entityJoined`): a
/// player arriving at `pos` in `dim` carries the room there, and an arrival
/// outside every room clears what an earlier level left (the join handler's
/// rule: the readout never names a room the player is not in).
fn attach_at(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], dim: &str) {
    let attached = {
        let guard = core();
        guard
            .as_ref()
            .and_then(|state| state.store.join_attachment(pos, dim))
    };
    if let Some(target) = host.player(player) {
        attach_room(host, target, attached.as_ref());
    }
}

/// A command teleported a player (`/tp`, `/teleport`, inside their level or
/// into another one): in the compact level the jar's
/// `RoomEventHandler.entityJoined` records the room at the arrival on them,
/// so a `/tp` into a room names it with no machine click and no relaunch. The
/// pin reports the move after it landed.
pub fn player_teleported(host: &mut dyn ServerHost, event: &mod_api::PlayerTeleportedEvent<'_>) {
    if event.dimension != COMPACT_WORLD {
        return;
    }
    ensure_world(host);
    let pos = [
        event.to[0].floor() as i32,
        event.to[1].floor() as i32,
        event.to[2].floor() as i32,
    ];
    attach_at(host, event.player, pos, COMPACT_WORLD);
}

/// The jar's `RoomEventHandler.entityJoined`, else branch: in the compact level
/// a non-player entity joining outside every room is kept out
/// (`evt.setCanceled(true)`), while one inside a room joins normally. The
/// player half of the same handler is the attachment write in the player hooks,
/// and a player is never kept out here. `pos` is the entity's position; the
/// room question is the interior box, the same lookup the attachment uses.
pub fn entity_join_level(host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
    if event.dimension != COMPACT_WORLD {
        return Flow::Continue;
    }
    let pos = [
        event.pos[0].floor() as i32,
        event.pos[1].floor() as i32,
        event.pos[2].floor() as i32,
    ];
    let is_player = event.kind == "minecraft:player";
    ensure_world(host);
    let veto = {
        let guard = core();
        guard
            .as_ref()
            .is_some_and(|state| state.store.join_vetoes(pos, COMPACT_WORLD, is_player))
    };
    if veto { Flow::Cancel } else { Flow::Continue }
}

/// The jar's `RoomEventHandler.checkSpawn` (`FinalizeSpawnEvent`): in the
/// compact level a mob about to spawn outside every room has its spawn
/// cancelled (`evt.setSpawnCancelled(true)`), while one inside a room spawns.
/// `spawn_cancelled` stops the spawn (the mob is never added); the hook's
/// `cancel` would only skip finalization and still add an uninitialised mob.
/// The host is the read-only one, so the registry is read as already loaded -
/// the running server's tick loads it before any mob spawns, and an unloaded
/// registry leaves the spawn alone (the join veto still runs later).
pub fn finalize_spawn(_host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
    if event.dimension != COMPACT_WORLD {
        return Flow::Continue;
    }
    let pos = [
        event.pos[0].floor() as i32,
        event.pos[1].floor() as i32,
        event.pos[2].floor() as i32,
    ];
    let veto = {
        let guard = core();
        guard
            .as_ref()
            .is_some_and(|state| state.store.spawn_vetoes(pos, COMPACT_WORLD))
    };
    // Never un-cancel: an earlier listener's cancel stays.
    event.spawn_cancelled |= veto;
    Flow::Continue
}

/// The room attachments a player carries: the code and the debug info, each
/// only when stored (a saved value decodes once).
fn attached_room(
    host: &mut dyn ServerHost,
    player: PlayerRef,
) -> (Option<String>, Option<RoomDebugInfo>) {
    let holder = Holder::Player(player.uuid());
    let store = host.attachments();
    let code = CURRENT_ROOM_CODE.get_existing(store, holder).ok().flatten();
    let debug = CURRENT_ROOM_DEBUG_INFO
        .get_existing(store, holder)
        .ok()
        .flatten();
    // The code's own type is `Option<String>`, so its read is one `Option` deeper.
    (code.flatten(), debug)
}

/// Records (or clears) the jar's two room attachments on a player.
fn attach_room(host: &mut dyn ServerHost, player: PlayerRef, info: Option<&RoomDebugInfo>) {
    let holder = Holder::Player(player.uuid());
    let store = host.attachments();
    match info {
        Some(info) => {
            let _ = CURRENT_ROOM_CODE.set(store, holder, Some(info.code.clone()));
            let _ = CURRENT_ROOM_DEBUG_INFO.set(store, holder, info.clone());
        }
        None => {
            let _ = CURRENT_ROOM_CODE.remove(store, holder);
            let _ = CURRENT_ROOM_DEBUG_INFO.remove(store, holder);
        }
    }
}

/// Send a player found in the filler to their respawn point (its own dimension),
/// or the Overworld spawn when they have none
/// (`PlayerUtil.teleportPlayerToRespawnOrOverworld`); the arrival is the block
/// centre with the feet at the block's y, the port's teleport convention.
/// Answers where the player was sent (the block position and the dimension), or
/// `None` when there is nowhere to send them.
///
/// The jar also falls back to the Overworld when the respawn dimension is not
/// loaded; the pin opens a level nobody has entered, so that case has no need
/// here.
fn escape_player(host: &mut dyn ServerHost, player: PlayerRef) -> Option<([i32; 3], String)> {
    let respawn = player.respawn_config(&*host).flatten().map(|config| {
        let pos = config.position.pos();
        (
            [pos.x, pos.y, pos.z],
            config.position.dimension().to_string(),
        )
    });
    let target = match respawn {
        Some(target) => Some(target),
        None => host
            .level("minecraft:overworld")
            .and_then(|level| level.respawn_data(&*host))
            .map(|data| (data.pos, "minecraft:overworld".to_owned())),
    };
    let (pos, dim) = target?;
    let feet = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    let _ = player.entity().teleport_to_level(host, &dim, feet, None);
    Some((pos, dim))
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

/// Declare what the game answers for this mod's blocks and items: the machine block entity type
/// (both machine blocks), the Part that keeps it ticking like the jar's own, and the three item
/// Parts (the two machine items' placement and the device's use).
pub fn declare(r: &mut dyn Registrar) {
    let machine = r.block_key(MACHINE);
    let new_machine = r.block_key(NEW_MACHINE);
    let wall = r.block_key(SOLID_WALL);
    let _ = MACHINE_KEY.set(machine);
    let _ = NEW_MACHINE_KEY.set(new_machine);
    let _ = SOLID_WALL_KEY.set(wall);
    // The compact dimension one level of every world lives in, and the flat generator it
    // names. Upstream has one compact world for every machine's room, so this is one
    // dimension, not one per machine.
    let _ = VOID_AIR_KEY.set(r.block_key(MACHINE_VOID_AIR));
    r.register_chunk_generator("void", CompactGenerator);
    r.register_dimension("compact_world", compact_settings());

    // The jar's `damage_oob` game rule and the three effects its void filler
    // gives: the pin's rule ids are namespaced, so the jar's
    // `compactmachines.damage_oob` is `compactmachines:damage_oob` in the
    // mod's own `player` category.
    let _ = r.game_rule_category("player");
    if let Ok(key) = r.game_rule_bool("damage_oob", "compactmachines:player", DAMAGE_OOB_DEFAULT) {
        let _ = DAMAGE_OOB_KEY.set(key);
    }
    // The escape half's three rules, the jar's `allow_*_oob` (survival false,
    // creative and spectator true), in the same `player` category.
    let escape = EscapeRules::DEFAULTS;
    if let Ok(key) = r.game_rule_bool(
        "allow_survival_oob",
        "compactmachines:player",
        escape.allow_survival,
    ) {
        let _ = ALLOW_SURVIVAL_OOB_KEY.set(key);
    }
    if let Ok(key) = r.game_rule_bool(
        "allow_creative_oob",
        "compactmachines:player",
        escape.allow_creative,
    ) {
        let _ = ALLOW_CREATIVE_OOB_KEY.set(key);
    }
    if let Ok(key) = r.game_rule_bool(
        "allow_spectator_oob",
        "compactmachines:player",
        escape.allow_spectator,
    ) {
        let _ = ALLOW_SPECTATOR_OOB_KEY.set(key);
    }
    // The jar's `damage_psd_on_exit` (default false) gates the PSD's own
    // after-use action on a successful room exit.
    let rule = r.game_rule_bool("damage_psd_on_exit", "compactmachines:player", false);
    if let Ok(key) = rule {
        let _ = DAMAGE_PSD_ON_EXIT_KEY.set(key);
    }
    let _ = OOB_EFFECT_KEYS.set(OOB_EFFECTS.map(|id| r.effect_key(id)));

    // A room's chunks are held by this package's own ticket while the room is being built (the
    // player is not the one loading them any more). `validates` asks for `validate_tickets`,
    // which drops tickets a previous run left behind: an entry never survives a restart.
    let _ = TICKETS.set(r.register_ticket_controller("rooms", true));

    // `block_entity` + `block_entity_ticks` (API 15) are one declaration now: the type, the
    // blocks that hold it, and the Part attached to it.
    let kind = r
        .block_entity_type(MACHINE_TYPE)
        .blocks(&[MACHINE, NEW_MACHINE])
        .build();
    let _ = r.block_entity_part(&kind, MachinePart);

    // The two machine items take their template/room from the item they were placed from
    // (`place_block`, API 14), and the device is clicked on a machine and used in the air
    // (`use_item_on`/`use_item`, API 13). Bind each key first: `item_part(item_key(id), part)`
    // is a double `&mut`.
    let machine_item = r.item_key(MACHINE);
    let new_machine_item = r.item_key(NEW_MACHINE);
    let psd_item = r.item_key(PSD);
    let _ = PSD_KEY.set(psd_item);
    let _ = MACHINE_ITEM_KEY.set(machine_item);
    let _ = NEW_MACHINE_ITEM_KEY.set(new_machine_item);
    r.item_part(machine_item, Placed);
    r.item_part(new_machine_item, Placed);
    r.item_part(psd_item, ShrinkingDevice);
    r.block_part(machine, MachineClick);
    r.block_part(new_machine, MachineClick);
}

// ---------------------------------------------------------------------------
// The machine block entity (API 15)
// ---------------------------------------------------------------------------

/// The machine's block entity. The room itself is not stored here (the world file is the truth),
/// so the Part's jobs are the jar's `EntityBlock` ones: it exists, it ticks, it sends its colour
/// to the client, and it draws the colour-tinted model layers there.
struct MachinePart;

#[mod_api::horizon_part]
impl BlockPart for MachinePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for MachinePart {
    /// `EntityBlock.getTicker`: the machine ticks. A ticked block entity is out of the world
    /// during its own tick, and this slice's machine has no per-tick work (the deferred teleports
    /// and the shell build run from `server_tick`), so the tick answers `Unchanged` instead of
    /// dirtying its chunk every tick.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, _host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
    }

    /// What clients get of a machine: its colour, the field the model's tint
    /// reads (the jar's `getUpdateTag` carries `machine_color` too). The room
    /// code is not sent - the client neither draws nor acts on it.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut tag = Compound::new();
        if let Some(color) = color_of_data(&event.entity.nbt) {
            tag.insert(MACHINE_COLOR_KEY.into(), Tag::String(color.as_str().into()));
        }
        if let Some(name) = custom_name_of_data(&event.entity.nbt) {
            tag.insert(CUSTOM_NAME_KEY.into(), name.clone());
        }
        Some(tag)
    }

    /// The machine's coloured layers, drawn with the colour its block entity
    /// saved: the pin's block tint source cannot read a block entity (its
    /// `BlockAndTintGetter` region is block states and light), so the upstream
    /// `BlockColor` read at `(level, pos)` happens here instead. The block
    /// model keeps only the border; the tint layer takes the machine's colour
    /// and the overlay the jar's white default, in the model's order.
    fn block_entity_submit(&self, _host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let tint = tint_rgb(&machine_color(color_of_data(&event.entity.nbt).as_deref()));
        let light = event.draw.light();
        // The machine is a solid block, so the light of its own cell is none: the
        // coloured layers are drawn full bright (the enderstorage/dimstorage
        // precedent) and the frame's light is restored after them, leaving the
        // border around them world-lit.
        event.draw.set_light(0xF0F0);
        let faces = std::array::from_fn(|_| Some(CubeFace::new(TINT_SPRITE)));
        let _ = event.draw.cube([0.0; 3], [16.0; 3], faces, tint);
        let faces = std::array::from_fn(|_| Some(CubeFace::new(OVERLAY_SPRITE)));
        let _ = event.draw.cube([0.0; 3], [16.0; 3], faces, 0xFF_FFFF);
        event.draw.set_light(light);
        // The colours come from the block entity, so the kept geometry is
        // redrawn when it changes (its revision moves), not every frame.
        event.draw.keep();
    }

    /// The machine draws from its block entity, so its view distance is past
    /// vanilla's 64 blocks (the block model alone is only the frame).
    fn block_entity_view_distance(
        &self,
        _host: &dyn ClientHost,
        event: &mut BlockEntityViewDistanceEvent<'_>,
    ) {
        event.distance = MACHINE_DRAW_DISTANCE;
    }
}

// ---------------------------------------------------------------------------
// Placing a machine (API 14)
// ---------------------------------------------------------------------------

/// A machine placed from an item takes the item's template (an unbound `new_machine`) or its
/// room code (a bound `machine`).
struct Placed;

#[mod_api::horizon_part]
impl ItemPart for Placed {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        place_machine(host, event);
    }
}

fn place_machine(host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
    if !is_machine_state(event.state) {
        return;
    }
    ensure_world(host);
    let dimension = event.placer.map_or_else(
        || host.dimension().to_owned(),
        |placer| {
            placer
                .dimension(&*host)
                .map_or_else(|| host.dimension().to_owned(), |id| id.to_string())
        },
    );
    let key = (dimension.clone(), event.pos);
    let owner = event.placer.map_or(0, |placer| placer.uuid());
    let binding = if is_new_machine(event.state.block()) {
        Binding::Pending {
            template: stack_template(event.stack),
            owner,
        }
    } else {
        // A bound machine item whose component is missing would place a machine with no room;
        // the 0.1.0 glue left it unbound and the device then gave it a `normal` room.
        let Some(code) = stack_room_code(event.stack) else {
            return;
        };
        Binding::Bound { code }
    };
    {
        let mut guard = core();
        let state = guard.get_or_insert_with(Core::default);
        state.store.bind_machine(key, binding.clone());
        state.dirty = true;
    }
    // The machine's own saved copy follows the file (the file can lose it; the copy is read back).
    // Its colour is the item's (the jar's setPlacedBy), so a machine placed from a coloured
    // stack shows that colour; an item carrying none is the jar's white.
    let color = machine_color(stack_component(event.stack, &MACHINE_COLOR).as_deref());
    let custom_name = event.stack.get(&CUSTOM_NAME);
    if let Some(level) = host.level(&dimension) {
        remember_machine(
            host,
            level,
            event.pos,
            Some(&binding),
            &color,
            custom_name.as_ref(),
        );
    }
}

// ---------------------------------------------------------------------------
// The Personal Shrinking Device (API 13, 21)
// ---------------------------------------------------------------------------

/// The device's item Part: used in the air inside a room, it leaves for the last place the
/// player came from.
struct ShrinkingDevice;

#[mod_api::horizon_part]
impl ItemPart for ShrinkingDevice {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            // The client predicts the use; only the server moves anyone.
            return None;
        };
        leave_room(host, event.player, event.stack, event.hand)
    }
}

/// A PSD used in the air inside a room: leave, back to where the player came from.
/// A sneaking use moves the room's spawn instead (upstream's PSD), so it stays.
fn leave_room(
    host: &mut dyn ServerHost,
    uuid: u128,
    stack: &ItemStack,
    hand: mod_api::Hand,
) -> Option<InteractionResult> {
    ensure_world(host);
    let player = host.player(uuid)?;
    let level = player.level(&*host)?;
    let dimension = level.dimension_id().to_owned();
    let pos = player_pos(player, &*host)?;
    if psd_cooling(&*host, player) {
        return None;
    }
    // `isSecondaryUseActive` is the shift-key flag: the same read vanilla uses
    // to skip a block's own use. The use itself still runs, so this is where a
    // sneaking PSD use is told apart from the ordinary one.
    if player.is_secondary_use_active(&*host).unwrap_or(false) {
        return set_room_spawn(host, player, pos, &dimension);
    }
    let inside = {
        let guard = core();
        guard
            .as_ref()
            .is_some_and(|state| state.store.room_at(pos, &dimension).is_some())
    };
    if !inside {
        return None;
    }
    let left = {
        let mut guard = core();
        let state = guard.as_mut()?;
        let left = state.store.leave(uuid);
        if left.is_some() {
            // The popped entry is persisted state too (see finish_entry).
            state.dirty = true;
        }
        left
    }?;
    // The jar's exit write (`RoomHelper.teleportPlayerOutOfRoom`): it names the
    // room the player returned into (the chain's next entry), or clears the
    // attachment when the chain is empty. The jar keeps the EXITED room's code
    // there, which the port's readout must not (recorded deviation: its join
    // write already never names a room the player is not in).
    let parent = {
        let guard = core();
        guard
            .as_ref()
            .and_then(|state| state.store.current_room(uuid))
            .map(RoomDebugInfo::from_room)
    };
    attach_room(host, player, parent.as_ref());
    {
        let mut guard = core();
        if let Some(state) = guard.as_mut() {
            state.teleports.push(Teleport {
                player: uuid,
                dim: left.dim,
                pos: left.pos,
            });
        }
    }
    start_psd_cooldown(host, player);
    consume_device(host, player, stack, hand);
    Some(InteractionResult::Success)
}

/// The PSD's options as the open world read them (the config file at world open).
fn device_config() -> DeviceConfig {
    let guard = core();
    guard
        .as_ref()
        .map_or(DeviceConfig::DEFAULTS, |state| state.config)
}

/// The device's own after-use action on a successful room exit
/// (`PersonalShrinkingDevice.handleSuccessfulAtomicShift`): with the
/// `damage_psd_on_exit` rule on and a player who has no infinite materials,
/// `after_use = break` consumes the held PSD and `after_use = damage` runs the
/// game's hurt-by-one (a no-op on this PSD: it declares no durability, as the
/// jar's `hurtAndBreak` on it is).
///
/// The held stack is read back first (`LivingRef::hand_item`) and only the
/// exact stack the use carried is touched. The writes are the living-entity
/// ones: `set_hand_item` empties the hand and `hurt_and_break` is vanilla's own
/// wear. `server_player_inventory` (the pin's server inventory read) refuses
/// inside a use hook - `SwappedOut`, "the player's inventory is swapped out",
/// measured in run 50592828922 - and `server_move_inventory_stack` only moves a
/// whole stack to another inventory, so neither can make the write.
fn consume_device(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    stack: &ItemStack,
    hand: mod_api::Hand,
) {
    use crate::runtime::{AfterUseEffect, after_use_effect};

    let key = DAMAGE_PSD_ON_EXIT_KEY.get().copied();
    let level = player.level(&*host);
    let rule = level.is_some_and(|level| rule_bool(&*host, level, key, false));
    let infinite = player.game_mode(&*host) == Some(GameMode::Creative);
    let effect = after_use_effect(rule, infinite, device_config().after_use);
    if effect == AfterUseEffect::Nothing {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    // The hand must still hold the exact stack the use carried. `hand_item`
    // is the living read of the hand slot; `server_player_inventory` refuses
    // inside a use hook ("the player's inventory is swapped out", measured).
    let Some(held) = living.hand_item(&*host, hand) else {
        return;
    };
    if &held != stack {
        return;
    }
    match effect {
        AfterUseEffect::Damage => {
            let _ = living.hurt_and_break(host, equip_slot(hand), 1);
        }
        AfterUseEffect::Consume => {
            let _ = living.set_hand_item(host, hand, None);
        }
        AfterUseEffect::Nothing => {}
    }
}

/// The equipment slot of the hand a use came from.
fn equip_slot(hand: mod_api::Hand) -> mod_api::EquipmentSlot {
    match hand {
        mod_api::Hand::Main => mod_api::EquipmentSlot::MainHand,
        mod_api::Hand::Off => mod_api::EquipmentSlot::OffHand,
    }
}

/// A sneaking PSD use inside a room: make where the player stands the point
/// later entries into this room arrive at. No cooldown is started: nothing
/// moves, so there is no enter/leave double-fire to suppress.
fn set_room_spawn(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    pos: [i32; 3],
    dimension: &str,
) -> Option<InteractionResult> {
    let code = {
        let guard = core();
        guard
            .as_ref()?
            .store
            .room_at(pos, dimension)
            .map(|room| room.code.clone())?
    };
    let set = {
        let mut guard = core();
        let state = guard.as_mut()?;
        let set = state.store.set_spawn(&code, pos);
        if set {
            state.dirty = true;
        }
        set
    };
    if !set {
        return None;
    }
    let _ = player.tell(host, tr("rooms.compactmachines.spawnpoint_set", &[]));
    Some(InteractionResult::Success)
}

/// The machine's block Part: a device click on a machine creates its room (an unbound machine) or
/// enters it.
struct MachineClick;

#[mod_api::horizon_part]
impl BlockPart for MachineClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click)
    }
}

/// One device click on a machine: create its room, or enter it. `Some(Success)` claims the click
/// so the block does nothing else, as the 0.1.0 hook's `*claimed = true` did.
fn machine_click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let stack = click.stack?;
    let item_id = stack.item().id(&*host);
    if let Some(color) = dye_color(&item_id) {
        return dye_machine(host, click, stack, color);
    }
    let psd = PSD_KEY.get()?;
    if stack.item() != *psd {
        return None;
    }
    ensure_world(host);
    let dimension = click.dimension.key().id().to_owned();
    let player = host.player(click.player)?;
    let player_pos = player_pos(player, &*host)?;
    if psd_cooling(&*host, player) {
        // Still shrinking: swallow the click rather than doing anything.
        return Some(InteractionResult::Success);
    }
    let level = host.level(&dimension)?;
    let block = block_at(&*host, level, click.pos)?;
    if !is_machine_block(block) {
        return None;
    }
    let key = (dimension.clone(), click.pos);
    let binding = machine_binding(host, level, &dimension, click.pos);
    let code = match (is_new_machine(block), binding) {
        (_, Some(Binding::Bound { code })) => code,
        // A bound machine block whose store entry says "pending" cannot happen (the block is
        // turned into `machine` in the same call that binds it); refuse rather than guess.
        (false, Some(Binding::Pending { .. })) => return None,
        (true, Some(Binding::Pending { template, owner })) => {
            let code = {
                let mut guard = core();
                let state = guard.get_or_insert_with(Core::default);
                let room = state.store.create_room(
                    template,
                    owner,
                    player_pos,
                    COMPACT_WORLD,
                    &mut state.rng,
                );
                let code = room.code.clone();
                state
                    .store
                    .bind_machine(key.clone(), Binding::Bound { code: code.clone() });
                state.dirty = true;
                code
            };
            // An unbound machine becomes the bound one the jar turns it into.
            if let Some(machine) = MACHINE_KEY.get().copied()
                && let Some(machine_state) = host.block_state_default(machine)
            {
                let _ = level.set_block(host, click.pos, machine_state, shell_flags());
            }
            code
        }
        // A machine with no binding (a machine dropped before the registry knew it, or a legacy
        // item): give it a `normal` room rather than failing the click.
        (_, None) => {
            let mut guard = core();
            let state = guard.get_or_insert_with(Core::default);
            let room = state.store.create_room(
                stack_template(stack),
                0,
                player_pos,
                COMPACT_WORLD,
                &mut state.rng,
            );
            let code = room.code.clone();
            state
                .store
                .bind_machine(key.clone(), Binding::Bound { code: code.clone() });
            state.dirty = true;
            code
        }
    };
    // Keep the block's own copy equal to what the click acted on: it repairs a copy the file
    // disagreed with, and it is what re-opens the room after the file loses the entry. The
    // colour is the room's template colour (the jar's setConnectedRoom).
    let binding = Binding::Bound { code: code.clone() };
    let color = machine_colour(&binding);
    remember_machine(host, level, click.pos, Some(&binding), &color, None);
    // The click is in the block's level; the player's own level is what their return point
    // means (reach keeps them in the same level here, but the player is the authority).
    let origin_dim = player
        .dimension(&*host)
        .map_or_else(|| dimension.clone(), |id| id.to_string());
    begin_entry(host, click.player, &code, player_pos, &origin_dim);
    Some(InteractionResult::Success)
}

/// A dye used on a machine sets its colour (the jar's `tryDyingMachine`): the block
/// entity's `machine_color` becomes the dye's firework hex and, outside creative, one
/// dye leaves the held stack. The binding is untouched - only the colour attachment is
/// written, as the jar's `setData(MACHINE_COLOR, …)` does.
fn dye_machine(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    stack: &ItemStack,
    color: &str,
) -> Option<InteractionResult> {
    let dimension = click.dimension.key().id().to_owned();
    let level = host.level(&dimension)?;
    let entity = host.block_entity(level, click.pos)?;
    let mut data = entity.data(&*host).unwrap_or_default();
    data.insert(MACHINE_COLOR_KEY.into(), Tag::String(color.into()));
    let _ = entity.replace_data(host, data);
    consume_dye(host, click, stack);
    Some(InteractionResult::Consume)
}

/// One dye leaves the held stack, as the jar's `mainItem.shrink(1)` does outside
/// creative. The write is the living-entity one (`set_hand_item`), the same surface the
/// PSD's after-use action uses: the server inventory read refuses inside a use hook.
fn consume_dye(host: &mut dyn ServerHost, click: &BlockClick<'_>, stack: &ItemStack) {
    let Some(player) = host.player(click.player) else {
        return;
    };
    if player.game_mode(&*host) == Some(GameMode::Creative) {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some(held) = living.hand_item(&*host, click.hand) else {
        return;
    };
    if held.item() != stack.item() {
        return;
    }
    let left = held.shrink(1);
    let _ = living.set_hand_item(host, click.hand, left);
}

/// A click on a machine without the device: say what the room is (`right_click_block`, API 21).
/// Not cancelled — the block has no use of its own, so the click is only heard.
pub fn right_click(host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };
    let click = event.click;
    let Some(player) = host.player(click.player) else {
        return Flow::Continue;
    };
    ensure_world(host);
    let dimension = click.dimension.key().id();
    let Some(level) = host.level(dimension) else {
        return Flow::Continue;
    };
    if !block_at(&*host, level, click.pos).is_some_and(is_machine_block) {
        return Flow::Continue;
    }
    if click
        .stack
        .is_some_and(|stack| PSD_KEY.get() == Some(&stack.item()))
    {
        // The device's own click is handled by `use_item_on`.
        return Flow::Continue;
    }
    if click
        .stack
        .is_some_and(|stack| dye_color(&stack.item().id(&*host)).is_some())
    {
        // The dye is the machine's own use, handled by `use_item_on`.
        return Flow::Continue;
    }
    let binding = machine_binding(host, level, dimension, click.pos);
    let line = match binding {
        Some(Binding::Bound { code }) => {
            let template = {
                let guard = core();
                guard
                    .as_ref()
                    .and_then(|state| state.store.room(&code))
                    .map(|room| room.template)
            };
            match template {
                Some(template) => size_line("machine.compactmachines.machine.size", template)
                    .append(Text::literal(format!("  {code}"))),
                None => tr("rooms.errors.compactmachines.room_not_found", &[&code]),
            }
        }
        Some(Binding::Pending { template, .. }) => {
            size_line("compactmachines.rooms.templates.room_dimensions", template)
        }
        None => return Flow::Continue,
    };
    let _ = player.tell(host, line);
    Flow::Continue
}

/// `Internal Size: <w> x <h> x <d>`, as the 0.1.0 glue built it.
fn size_line(key: &str, template: Template) -> Text {
    let dims = template.dims();
    tr(key, &[&format!("{} x {} x {}", dims[0], dims[1], dims[2])])
}

// ---------------------------------------------------------------------------
// Breaking a machine (break_block), and its drop (block_drops)
// ---------------------------------------------------------------------------

/// A player broke a machine: forget the binding and remember it for the drop.
pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
    if event.cancelled || !is_machine_state(event.state) {
        return Flow::Continue;
    }
    ensure_world(host);
    let key = (host.dimension().to_owned(), event.pos);
    let mut guard = core();
    if let Some(state) = guard.as_mut() {
        if let Some(binding) = state.store.binding(&key).cloned() {
            state.broken.insert(key.clone(), binding);
            if state.broken.len() > 64 {
                state.broken.clear();
            }
        }
        state.store.unbind_machine(&key);
        state.dirty = true;
    }
    Flow::Continue
}

/// The machine's drop is its item carrying the room (or the template) it was bound to,
/// as the jar's `copy_components` loot function does from the block entity.
///
/// The world file is asked first - the same ruling as every other read: it is the
/// authority, and [`break_block`] handed the binding over in `broken` before unbinding
/// it. The block entity's saved data is the fallback, which the pin holds through this
/// event even after a player's break removed the block
/// ([`LevelHost::block_entity_data`]). `loot_drops` cannot carry this: it has no block
/// entity, and a level-side break is never asked for it.
///
/// The bound item takes its binding component and colour; the unbound `new_machine`
/// item takes its template and colour, white when the block saved none (the jar's
/// attachment default), so a machine with no data still drops the colour the jar's
/// loot copies. Both drops copy the block entity's `"CustomName"` into vanilla's
/// `minecraft:custom_name` component (`BoundCompactMachineBlock.java:52`,
/// `UnboundCompactMachineEntity.collectImplicitComponents`).
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if !is_machine_state(event.state) {
        return;
    }
    let key = (
        event.dimension.key().to_string(),
        [event.pos.x, event.pos.y, event.pos.z],
    );
    let file = {
        let mut guard = core();
        guard.as_mut().and_then(|state| {
            if let Some(binding) = state.broken.remove(&key) {
                return Some(binding);
            }
            let binding = state.store.binding(&key).cloned()?;
            state.store.unbind_machine(&key);
            state.dirty = true;
            Some(binding)
        })
    };
    // The jar's own source: the saved compound the event carries. The handle is
    // stale once the event ends, so nothing is kept.
    let data = event
        .block_entity
        .and_then(|entity| level.block_entity_data(entity));
    let saved = data.as_ref().and_then(binding_of_data);
    let saved_color = data.as_ref().and_then(color_of_data);
    let saved_name = data.as_ref().and_then(custom_name_of_data);
    let binding = drop_binding(file, saved);
    let machine = MACHINE_ITEM_KEY.get().copied();
    let new_machine = NEW_MACHINE_ITEM_KEY.get().copied();
    for drop in event.drops.iter_mut() {
        let item = drop.stack.item();
        if Some(item) != machine && Some(item) != new_machine {
            continue;
        }
        // The jar copies the block entity's text component onto the drop (its
        // `CUSTOM_NAME` component); an unnamed machine has none to copy.
        if let Some(name) = saved_name {
            let _ = drop.stack.set(&CUSTOM_NAME, name.clone());
        }
        if Some(item) == machine {
            // The bound item: its room code or template, when there is one.
            let Some(binding) = &binding else { continue };
            for &(component, ref value) in &drop_components(binding, saved_color.as_deref()) {
                let _ = write_component(&mut drop.stack, &ValueTag(component), value);
            }
        } else {
            // The unbound item: the template, and the colour even when the block
            // saved nothing (the jar's attachment has a white default).
            let components = unbound_drop_components(binding.as_ref(), saved_color.as_deref());
            for (component, value) in components {
                let _ = write_component(&mut drop.stack, &ValueTag(component), &value);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The world's lifecycle and the server tick
// ---------------------------------------------------------------------------

/// The world closed: flush the registry, then forget it. (An open needs no arm: the registry
/// loads on the first running tick.)
pub fn world_lifecycle(_host: &mut dyn ServerHost, event: &mut WorldLifecycleEvent<'_>) {
    match event.phase {
        WorldPhase::WorldCloseFinal | WorldPhase::WorldCloseFailed => close_world(true),
        WorldPhase::WorldOpenFailed => close_world(false),
        // `WorldPhase` is non-exhaustive: a phase this pin adds later needs no handling here.
        _ => {}
    }
}

/// The server is stopping: flush the registry.
pub fn server_stopping(_host: &mut dyn ServerHost) {
    close_world(true);
}

/// A level loaded the saved chunk tickets of this package's controller. An entry is never
/// persisted, so every ticket found here is from a run that ended before it finished: remove
/// them, so a restart never keeps a room's chunks (or their entities) loaded.
pub fn validate_tickets(_host: &mut dyn ServerHost, event: &mut ValidateTicketsEvent<'_>) {
    let blocks: Vec<[i32; 3]> = event
        .validation
        .block_tickets()
        .into_iter()
        .map(|(pos, _set)| pos)
        .collect();
    for pos in blocks {
        event.validation.remove_block_tickets(pos);
    }
}

/// End of a running tick: ready the rooms whose players are waiting, run the queued teleports
/// (only ever into a built room), and write the store at most once a second.
pub fn server_tick(host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
    let ServerTickPhase::ServerTickEnd { world_running } = event.phase else {
        return;
    };
    if !world_running {
        return;
    }
    ensure_world(host);
    let (entries, save) = {
        let mut guard = core();
        let Some(state) = guard.as_mut() else {
            return;
        };
        state.ticks += 1;
        let save =
            state.dirty && state.ticks.saturating_sub(state.last_save) >= SAVE_INTERVAL_TICKS;
        (std::mem::take(&mut state.entries), save)
    };
    // Ready each waiting room before its player moves: the site is validated and the shell is
    // written while the player is still at their origin, so the destination cannot change under
    // them afterwards.
    let mut waiting = Vec::new();
    for mut entry in entries {
        open_room_level(host, &entry.code);
        match prepare_room(host, &entry.code) {
            Step::Ready => finish_entry(
                host,
                entry.player,
                &entry.code,
                entry.origin,
                &entry.origin_dim,
            ),
            Step::Gone => notify(
                host,
                entry.player,
                tr(
                    "rooms.errors.compactmachines.room_not_found",
                    &[&entry.code],
                ),
            ),
            _ if entry_expired(entry.waited) => {
                release_room(host, &entry.code);
                notify(
                    host,
                    entry.player,
                    Text::literal("The room could not be prepared; nothing was changed"),
                );
            }
            _ => {
                entry.waited += 1;
                waiting.push(entry);
            }
        }
    }
    let teleports = {
        let mut guard = core();
        match guard.as_mut() {
            Some(state) => {
                state.entries = waiting;
                if save {
                    state.last_save = state.ticks;
                }
                std::mem::take(&mut state.teleports)
            }
            None => return,
        }
    };
    for teleport in teleports {
        if !teleport_player(host, &teleport) {
            // The player left between the click and the tick: drop the entry from their history
            // so a later exit is not one room behind.
            let mut guard = core();
            if let Some(state) = guard.as_mut() {
                let popped = state.store.leave(teleport.player);
                state.dirty |= popped.is_some();
            }
        }
    }
    if save {
        let world = {
            let guard = core();
            guard.as_ref().and_then(|state| state.world.clone())
        };
        if let Some(world) = world {
            save_store(&world);
        }
    }
}

/// One line to a player's action bar, silently dropped when they are gone.
fn notify(host: &mut dyn ServerHost, player: u128, line: Text) {
    if let Some(target) = host.player(player) {
        let _ = target.action_bar(host, line);
    }
}

/// Open a room's level when the server has it closed (nothing has visited it yet): a
/// command in it brings it in place once and leaves it parked, which is what lets this
/// package's chunk tickets keep it ticking. Runs from the server tick only - a player
/// hook may not run commands at this pin.
fn open_room_level(host: &mut dyn ServerHost, code: &str) {
    let dim = {
        let guard = core();
        guard
            .as_ref()
            .and_then(|state| state.store.room(code))
            .map(|room| room.dim.clone())
    };
    let Some(dim) = dim else {
        return;
    };
    if host.level(&dim).is_some() {
        return;
    }
    let _ = host
        .commands()
        .run_command(&format!("execute in {dim} run time query gametime"));
}

/// After a level's own tick: the compact level writes the shells of the rooms whose sites
/// were validated while that level was not in place. `level` is the level in place for
/// its own tick, which is exactly what a block write needs.
pub fn level_tick_post(host: &mut dyn ServerHost, level: LevelRef) {
    if level.dimension_id() != COMPACT_WORLD {
        return;
    }
    let pending: Vec<String> = {
        let mut guard = core();
        match guard.as_mut() {
            Some(state) => state.ready_to_build.drain().collect(),
            None => return,
        }
    };
    let mut retry = Vec::new();
    for code in pending {
        let Some((room_box, _, built, template)) = room_state(&code) else {
            continue;
        };
        if built {
            continue;
        }
        if build_shell(host, level, &room_box, template) {
            {
                let mut guard = core();
                if let Some(state) = guard.as_mut() {
                    state.store.set_built(&code, true);
                    state.dirty = true;
                }
            }
            hold_room(host, level, &room_box, false);
        } else {
            retry.push(code);
        }
    }
    if !retry.is_empty() {
        let mut guard = core();
        if let Some(state) = guard.as_mut() {
            state.ready_to_build.extend(retry);
        }
    }
}

/// Move a player to a queued destination: `Entity.teleport` with a portal's own semantics, at
/// the block centre (x + 0.5, feet at y, z + 0.5) the 0.1.0 `/tp` line used.
fn teleport_player(host: &mut dyn ServerHost, teleport: &Teleport) -> bool {
    let Some(player) = host.player(teleport.player) else {
        return false;
    };
    let pos = [
        f64::from(teleport.pos[0]) + 0.5,
        f64::from(teleport.pos[1]),
        f64::from(teleport.pos[2]) + 0.5,
    ];
    player
        .entity()
        .teleport_to_level(host, &teleport.dim, pos, None)
}

/// A room's geometry, the level it stands in, whether its shell exists, and its template.
fn room_state(code: &str) -> Option<(RoomBox, String, bool, Template)> {
    let guard = core();
    let state = guard.as_ref()?;
    let room = state.store.room(code)?;
    Some((
        state.store.room_box(code)?,
        room.dim.clone(),
        room.built,
        room.template,
    ))
}

// ---------------------------------------------------------------------------
// Entry: ready the room, then move the player
// ---------------------------------------------------------------------------

/// Record the entry and queue the teleport. The history holds the player's **own** dimension
/// and position: the room's level is where they arrive, never where they come back to (a bound
/// machine carried to another dimension must not send them to its origin's coordinates in the
/// room's world).
fn record_entry(
    store: &mut Store,
    player: u128,
    code: &str,
    origin: [i32; 3],
    origin_dim: &str,
    config: &DeviceConfig,
) -> Enter {
    store.enter(player, code, origin, origin_dim, config)
}

/// Ask for an entry into `code`. The player is moved only once the room's site is validated and
/// its shell is built; until then the entry waits in the tick's queue.
fn begin_entry(
    host: &mut dyn ServerHost,
    player: u128,
    code: &str,
    origin: [i32; 3],
    origin_dim: &str,
) {
    if let Some(target) = host.player(player) {
        start_psd_cooldown(host, target);
    }
    if prepare_room(host, code) == Step::Ready {
        finish_entry(host, player, code, origin, origin_dim);
        return;
    }
    let mut guard = core();
    let Some(state) = guard.as_mut() else {
        return;
    };
    admit(
        &mut state.entries,
        PendingEntry {
            player,
            code: code.to_owned(),
            origin,
            origin_dim: origin_dim.to_owned(),
            waited: 0,
        },
    );
}

/// One preparation step for a room: hold its shell's chunks, and once they are loaded validate
/// its site (relocating while it is taken) and write the shell.
///
/// The old order teleported first and built from the arrival: a site the build pass then found
/// occupied was abandoned, which left the player at a destination that no longer belonged to a
/// room (and the PSD then refused to take them back). Now the site is decided before the move.
fn prepare_room(host: &mut dyn ServerHost, code: &str) -> Step {
    let Some((room_box, room_dim, built, template)) = room_state(code) else {
        return Step::Gone;
    };
    if built {
        return Step::Ready;
    }
    let Some(level) = host.level(&room_dim) else {
        return Step::Wait;
    };
    // Holding the chunks is what makes the site readable: a chunk nobody visited reads as no
    // block, which would hide the terrain (or a player's build) that makes the site unusable.
    hold_room(host, level, &room_box, true);
    let loaded = room_loaded(&*host, level, &room_box);
    let blocked = loaded && blocked_site(&*host, level, &room_box).is_some();
    match step(built, loaded, blocked) {
        Step::Relocate => {
            // Nothing is written and nobody is moved: the room takes the next free site and the
            // next tick judges that one.
            hold_room(host, level, &room_box, false);
            let moved = {
                let mut guard = core();
                guard
                    .as_mut()
                    .is_some_and(|state| state.store.relocate(code).is_some())
            };
            if moved { Step::Wait } else { Step::Gone }
        }
        Step::Build => {
            // A write to a level that is not in place is refused by the game (a mod's
            // `native_set_block` checks the acting level). The compact level ticks while this
            // room's chunks are held, so its own tick writes the shell
            // ([`level_tick_post`]); a room that shares the player's level writes here.
            if host.dimension() != room_dim.as_str() {
                let mut guard = core();
                if let Some(state) = guard.as_mut() {
                    state.ready_to_build.insert(code.to_owned());
                }
                return Step::Wait;
            }
            if build_shell(host, level, &room_box, template) {
                {
                    let mut guard = core();
                    if let Some(state) = guard.as_mut() {
                        state.store.set_built(code, true);
                        state.dirty = true;
                    }
                }
                hold_room(host, level, &room_box, false);
                Step::Ready
            } else {
                Step::Wait
            }
        }
        ready => ready,
    }
}

/// Finish an entry: record the player's own return point, then queue the teleport into the
/// room's level.
fn finish_entry(
    host: &mut dyn ServerHost,
    player: u128,
    code: &str,
    origin: [i32; 3],
    origin_dim: &str,
) {
    let (entered, room) = {
        let mut guard = core();
        let Some(state) = guard.as_mut() else {
            return;
        };
        let entered = record_entry(
            &mut state.store,
            player,
            code,
            origin,
            origin_dim,
            &state.config,
        );
        // The entry history is persisted state: a push that does not mark the
        // store dirty waits for the next unrelated change (or the world close)
        // to reach the file, and a crash before that loses the chain - with an
        // unbreakable shell and no history the PSD exit does nothing.
        if matches!(entered, Enter::Entered { .. }) {
            state.dirty = true;
        }
        let room = state
            .store
            .room(code)
            .map(|room| (room.dim.clone(), RoomDebugInfo::from_room(room)));
        (entered, room)
    };
    match entered {
        Enter::Entered { spawn } => {
            let Some((room_dim, info)) = room else {
                return;
            };
            {
                let mut guard = core();
                if let Some(state) = guard.as_mut() {
                    state.teleports.push(Teleport {
                        player,
                        dim: room_dim,
                        pos: spawn,
                    });
                }
            }
            if let Some(target) = host.player(player) {
                // The jar writes both attachments on a successful entry
                // (`RoomHelper.teleportPlayerIntoRoom`), not only at join.
                attach_room(host, target, Some(&info));
                let _ = target.action_bar(
                    host,
                    tr("machine.compactmachines.machine.bound_to", &[code]),
                );
                // The 25-tick cooldown, restarted on arrival: the click's own
                // may have run while the room was prepared.
                start_psd_cooldown(host, target);
            }
        }
        Enter::TooDeep | Enter::Loop => {
            if let Some(target) = host.player(player) {
                let _ = target.action_bar(host, tr("compactmachines.errors.too_far_down", &[]));
            }
        }
        Enter::NoSuchRoom => {}
    }
}

/// The chunks a room's shell touches (its interior inflated by one block).
fn room_chunks(room_box: &RoomBox) -> Vec<[i32; 2]> {
    let min_x = room_box.min[0] - 1;
    let max_x = room_box.min[0] + room_box.dims[0] as i32;
    let min_z = room_box.min[2] - 1;
    let max_z = room_box.min[2] + room_box.dims[2] as i32;
    let mut chunks = Vec::new();
    for x in (min_x >> 4)..=(max_x >> 4) {
        for z in (min_z >> 4)..=(max_z >> 4) {
            chunks.push([x, z]);
        }
    }
    chunks
}

/// Hold (or release) this package's own chunk ticket on every chunk of a room's shell, owned by
/// the room's spawn block. A hold does not wait for generation: the room is built once the
/// chunks report loaded, which is what the next preparation step asks.
fn hold_room(host: &mut dyn ServerHost, level: LevelRef, room_box: &RoomBox, forced: bool) {
    let Some(controller) = TICKETS.get().copied() else {
        return;
    };
    let owner = TicketOwner::Block(room_box.spawn());
    for at in room_chunks(room_box) {
        let Some(chunk) = level.chunk_ref(&*host, at) else {
            continue;
        };
        // `false` from the call means "the tickets did not change" (already held or already
        // released), not a refusal.
        let _ = chunk.set_mod_forced(host, controller, owner, forced, false);
    }
}

/// Whether every chunk of a room's shell is loaded, so its blocks can be read and written.
fn room_loaded(host: &dyn Host, level: LevelRef, room_box: &RoomBox) -> bool {
    room_chunks(room_box).into_iter().all(|at| {
        level
            .chunk_ref(host, at)
            .is_some_and(|chunk| chunk.loaded(host))
    })
}

/// Release the tickets of a room's current site (a give-up or a close).
fn release_room(host: &mut dyn ServerHost, code: &str) {
    let Some((room_box, room_dim, _, _)) = room_state(code) else {
        return;
    };
    let Some(level) = host.level(&room_dim) else {
        return;
    };
    hold_room(host, level, &room_box, false);
}

/// Write the room's shell and clear its interior, as upstream's
/// `CompactRoomGenerator.generateRoom` does (the walls, then the inside to air - the
/// compact level is filled with `machine_void_air`, so the interior has to be cleared).
/// A template that declares a floor block gets it on the interior floor layer instead
/// of the shell block (upstream writes `RoomTemplate.optionalFloor` over the room's
/// DOWN wall bounds); the other templates keep `solid_wall` there.
/// A write that does not land waits for the next tick.
fn build_shell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    room_box: &RoomBox,
    template: Template,
) -> bool {
    let Some(wall) = SOLID_WALL_KEY.get().copied() else {
        return false;
    };
    let Some(wall_state) = host.block_state_default(wall) else {
        return false;
    };
    let Some(air) = host.block_key("minecraft:air") else {
        return false;
    };
    let Some(air_state) = host.block_state_default(air) else {
        return false;
    };
    // The template's own floor block. A declared floor the world cannot resolve is a
    // failed build (retried), never a silent fallback to the shell block.
    let floor = match template.floor() {
        Some(id) => {
            let Some(key) = host.block_key(id) else {
                return false;
            };
            let Some(state) = host.block_state_default(key) else {
                return false;
            };
            Some((key, state))
        }
        None => None,
    };
    let mut done = true;
    for pos in room_box.volume_blocks() {
        let (want, state) = if room_box.interior_contains(pos) {
            (air, air_state)
        } else if room_box.is_floor(pos) {
            floor.unwrap_or((wall, wall_state))
        } else {
            (wall, wall_state)
        };
        if block_at(&*host, level, pos) == Some(want) {
            continue;
        }
        if !matches!(level.set_block(host, pos, state, shell_flags()), Ok(true)) {
            done = false;
        }
    }
    done
}

/// The first block of a room's inflated box that is not free for it: anything that is not air
/// (the interior) or air/`solid_wall` (the shell). The 0.1.0 glue logged the block; the logger is
/// gone, so the caller only learns *that* the site was taken.
fn blocked_site(host: &dyn Host, level: LevelRef, room_box: &RoomBox) -> Option<[i32; 3]> {
    let wall = SOLID_WALL_KEY.get().copied();
    let air = air_keys(host);
    room_box.volume_blocks().into_iter().find(|pos| {
        let Some(block) = block_at(host, level, *pos) else {
            // An unloaded position reads as no block: it is not judged here, and the shell
            // write below is what fails and retries the build next tick.
            return false;
        };
        if room_box.interior_contains(*pos) {
            // The interior must be air; a previous room's shell there would enclose the player.
            !air.contains(&block)
        } else {
            // The shell may be air or the shell block an earlier room of this port left.
            !air.contains(&block) && Some(block) != wall
        }
    })
}

// ---------------------------------------------------------------------------
// `/compactmachines` (API 8)
// ---------------------------------------------------------------------------

/// `/compactmachines rooms [summary|find …]|info|give new|give existing|teleport`.
pub fn declare_commands(commands: &mut Vec<Command>) {
    commands.push(Command::new(USAGE_ROOMS));
    commands.push(Command::new(USAGE_ROOMS_SUMMARY));
    commands.push(Command::new(USAGE_ROOMS_FIND_CHUNK));
    commands.push(Command::new(USAGE_ROOMS_FIND_CONNECTED_TO));
    commands.push(Command::new(USAGE_ROOMS_FIND_PLAYER));
    commands.push(Command::new(USAGE_INFO));
    commands.push(Command::op(USAGE_GIVE_NEW, 2));
    commands.push(Command::op(USAGE_GIVE_EXISTING, 2));
    commands.push(Command::op(USAGE_GIVE_NEW_PLAYER, 2));
    commands.push(Command::op(USAGE_GIVE_EXISTING_PLAYER, 2));
    // At the `teleport` node both branches start with an argument, and the
    // dispatcher tries same-position branches in the workflow JSON object's
    // order - serde_json's map, i.e. alphabetical by argument name. The greedy
    // `room:text` would swallow `@s <room>` whenever it is tried first, so the
    // player branch must sort before it: `player` < `room` (the jar's own name
    // for the code argument). Do not rename these two arguments.
    commands.push(Command::op(USAGE_TELEPORT_PLAYER, 2));
    commands.push(Command::op(USAGE_TELEPORT, 2));
    commands.push(Command::new(USAGE_EJECT));
    commands.push(Command::op(USAGE_EJECT_PLAYER, 2));
    commands.push(Command::op(USAGE_REBIND, 2));
    commands.push(Command::op(USAGE_UNBIND, 2));
    commands.push(Command::op(USAGE_UPGRADES_ADD, 2));
    commands.push(Command::op(USAGE_UPGRADES_REMOVE, 2));
    commands.push(Command::op(USAGE_ENABLE_BASIC_TEMPLATES, 2));
}

/// The words the 0.1.0 grammar parsed, rebuilt from the typed invocation so
/// [`crate::runtime::parse`] stays the one grammar (and keeps its tests).
///
/// The invocation keeps the literal path and the arguments in two lists, so an
/// argument typed *between* literals loses its place. The jar's target forms
/// (`give <player> new|existing …`, `teleport <player> …`) are the only ones:
/// their leading `player` argument goes back right after the subcommand word.
fn words_of(literals: &[String], arguments: &[CommandArgument]) -> Vec<String> {
    let mut words = Vec::with_capacity(literals.len() + arguments.len());
    let mut arguments = arguments.iter();
    for (index, literal) in literals.iter().enumerate() {
        words.push(literal.clone());
        let player_next = arguments
            .as_slice()
            .first()
            .is_some_and(|argument| matches!(&argument.value, CommandArgumentValue::Player(_)));
        if index == 1
            && matches!(literal.as_str(), "give" | "teleport")
            && player_next
            && let Some(argument) = arguments.next()
        {
            push_argument(&mut words, argument);
        }
    }
    for argument in arguments {
        push_argument(&mut words, argument);
    }
    words
}

/// One argument as the words the runtime grammar reads it as.
fn push_argument(words: &mut Vec<String>, argument: &CommandArgument) {
    match &argument.value {
        CommandArgumentValue::String(text) => words.push(text.clone()),
        CommandArgumentValue::Integer(value) => words.push(value.to_string()),
        CommandArgumentValue::Number(value) => words.push(value.to_string()),
        CommandArgumentValue::Boolean(value) => words.push(value.to_string()),
        // A block position is three words to the runtime grammar, and a player
        // is their UUID (`eject <player>`'s typed target).
        CommandArgumentValue::BlockPos(pos) => {
            words.push(pos[0].to_string());
            words.push(pos[1].to_string());
            words.push(pos[2].to_string());
        }
        // A column position is two words to the runtime grammar (`rooms find chunk`).
        CommandArgumentValue::ColumnPos(pos) => {
            words.push(pos[0].to_string());
            words.push(pos[1].to_string());
        }
        CommandArgumentValue::Player(player) => words.push(hyphenate_uuid(player.uuid())),
        _ => {}
    }
}

/// Run one of the commands above and take it.
pub fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let invocation = event.command;
    let line = words_of(&invocation.literals, &invocation.arguments);
    if line.first().map(String::as_str) != Some("compactmachines") {
        return Flow::Continue;
    }
    let args: Vec<&str> = line.iter().skip(1).map(String::as_str).collect();
    let parsed = crate::runtime::parse(&args);
    if parsed == RoomCommand::Unknown {
        return Flow::Continue;
    }
    ensure_world(host);
    let player = match event.source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => None,
    };
    match parsed {
        RoomCommand::Help => reply(
            host,
            player,
            tr(
                "commands.rooms.compactmachines.room_reg_count",
                &[&room_count().to_string()],
            ),
        ),
        RoomCommand::Rooms => {
            let (count, codes) = room_list();
            reply(
                host,
                player,
                tr(
                    "commands.rooms.compactmachines.room_reg_count",
                    &[&count.to_string()],
                )
                .append(Text::literal(format!(" {codes}"))),
            );
        }
        RoomCommand::Info => {
            let pos = player
                .and_then(|player| player_pos(player, &*host))
                .unwrap_or_else(|| {
                    [
                        invocation.position[0].floor() as i32,
                        invocation.position[1].floor() as i32,
                        invocation.position[2].floor() as i32,
                    ]
                });
            let dimension = invocation.dimension.id(&*host).unwrap_or_default();
            let room = {
                let guard = core();
                guard
                    .as_ref()
                    .and_then(|state| state.store.room_at(pos, &dimension))
                    .cloned()
            };
            let text = match room {
                Some(room) => machine_room_line(pos, room.template, &room.code),
                None => tr("compactmachines.commands.not_in_room", &[]),
            };
            reply(host, player, text);
            // The jar's room attachments, as the join handler recorded them. This
            // is their own readout: the room line above answers where the feet
            // are (the attachment can lag between a room exit and the next join),
            // while only the attachment can say which room a join recorded and
            // who owns it.
            if let Some(player) = player {
                let (code, debug) = attached_room(host, player);
                if let Some(line) = attachment_line(code.as_deref(), debug.as_ref()) {
                    reply(host, Some(player), Text::literal(line));
                }
            }
            // The PSD's item cooldown as the pin reads it (`ItemCooldowns`):
            // has_item_cooldown and item_cooldown_percent for the device's group.
            if let Some(target) = player {
                let has = target.has_item_cooldown(&*host, psd_group());
                let percent = target.item_cooldown_percent(&*host, psd_group());
                reply(
                    host,
                    Some(target),
                    Text::literal(cooldown_line(has, percent)),
                );
            }
            // The PSD's options as read from `config/compactmachines.conf`, and this
            // player's entry depth: the harness readout of the two limits.
            let (device, depth) = {
                let guard = core();
                match guard.as_ref() {
                    Some(state) => (
                        state.config,
                        player.map_or(0, |p| state.store.depth(p.uuid())),
                    ),
                    None => (DeviceConfig::DEFAULTS, 0),
                }
            };
            reply(
                host,
                player,
                Text::literal(format!(
                    "Device: max_allowed_depth = {}, allow_loops = {}, after_use = {}; entries = {depth}",
                    device.max_allowed_depth,
                    device.allow_loops,
                    device.after_use.id(),
                )),
            );
        }
        RoomCommand::GiveNew { target, template } => {
            let Some(recipient) = command_player(&*host, player, target) else {
                reply(host, player, cannot_give());
                return Flow::Cancel;
            };
            let Some(key) = item_key(host, NEW_MACHINE) else {
                reply(host, player, cannot_give());
                return Flow::Cancel;
            };
            let mut stack = ItemStack::of(key);
            let named = format!("compactmachines:{}", template.id());
            if !write_component(&mut stack, &ROOM_TEMPLATE, &named) {
                reply(host, player, cannot_give());
                return Flow::Cancel;
            }
            let _ = write_component(&mut stack, &MACHINE_COLOR, &template.color_hex());
            give(host, player, recipient, stack);
        }
        RoomCommand::GiveExisting { target, code } => {
            let Some(recipient) = command_player(&*host, player, target) else {
                reply(host, player, cannot_give());
                return Flow::Cancel;
            };
            let template = {
                let guard = core();
                guard
                    .as_ref()
                    .and_then(|state| state.store.room(&code))
                    .map(|room| room.template)
            };
            let Some(template) = template else {
                reply(
                    host,
                    player,
                    tr("rooms.errors.compactmachines.room_not_found", &[&code]),
                );
                return Flow::Cancel;
            };
            let Some(key) = item_key(host, MACHINE) else {
                reply(host, player, cannot_give());
                return Flow::Cancel;
            };
            let mut stack = ItemStack::of(key);
            if !write_component(&mut stack, &ROOM_CODE, &code) {
                reply(host, player, cannot_give());
                return Flow::Cancel;
            }
            // The jar's `Machines.Items.boundToRoom(code, room.defaultMachineColor())`.
            let _ = write_component(&mut stack, &MACHINE_COLOR, &template.color_hex());
            give(host, player, recipient, stack);
        }
        RoomCommand::Teleport { target, code } => {
            let exists = {
                let guard = core();
                guard
                    .as_ref()
                    .is_some_and(|state| state.store.room(&code).is_some())
            };
            if !exists {
                reply(
                    host,
                    player,
                    tr("rooms.errors.compactmachines.room_not_found", &[&code]),
                );
                return Flow::Cancel;
            }
            let Some(recipient) = command_player(&*host, player, target) else {
                // A console cannot be put in a room, and this line named no target.
                reply(
                    host,
                    None,
                    tr("rooms.errors.compactmachines.room_not_found", &[&code]),
                );
                return Flow::Cancel;
            };
            let Some(pos) = player_pos(recipient, &*host) else {
                return Flow::Cancel;
            };
            let dimension = recipient
                .dimension(&*host)
                .map_or_else(String::new, |id| id.to_string());
            begin_entry(host, recipient.uuid(), &code, pos, &dimension);
        }
        // The jar's room commands: eject clears a player's entry chain and sends
        // them to their respawn point (or the Overworld spawn); rebind points a
        // placed machine at another room; unbind turns it back into an unbound one.
        RoomCommand::Eject { target } => {
            let target = match target {
                Some(uuid) => host.player(uuid),
                None => player,
            };
            let Some(target) = target else {
                reply(host, player, Text::literal("That player is not online."));
                return Flow::Cancel;
            };
            {
                let mut guard = core();
                if let Some(state) = guard.as_mut() {
                    // `PlayerUtil.resetPlayerHistory`: the chain is persisted state.
                    if state.store.reset_history(target.uuid()) {
                        state.dirty = true;
                    }
                }
            }
            // The jar clears the entry chain and the last entry-point attachment;
            // this port's readout is the current-room pair, so it is cleared too
            // (the readout never names a room the player is not in).
            attach_room(host, target, None);
            let line = match escape_player(host, target) {
                Some((pos, dim)) => {
                    let [x, y, z] = pos;
                    Text::literal(format!("Ejected to {dim} at {x} {y} {z}"))
                }
                None => Text::literal("No respawn point or world spawn to eject to."),
            };
            reply(host, player, line);
        }
        RoomCommand::Rebind { pos, code } => {
            let dimension = invocation
                .dimension
                .id(&*host)
                .unwrap_or_default()
                .to_owned();
            let key = (dimension.clone(), pos);
            let binding = match host.level(&dimension) {
                Some(level) => machine_binding(host, level, &dimension, pos),
                None => stored_binding(&key),
            };
            if !matches!(binding, Some(Binding::Bound { .. })) {
                reply(host, player, no_bound_machine(pos));
                return Flow::Cancel;
            }
            let template = {
                let guard = core();
                guard
                    .as_ref()
                    .and_then(|state| state.store.room(&code))
                    .map(|room| room.template)
            };
            let Some(template) = template else {
                // The jar only logs this; the command's user gets the same line the
                // other room commands answer for an unknown code.
                reply(
                    host,
                    player,
                    tr("rooms.errors.compactmachines.room_not_found", &[&code]),
                );
                return Flow::Cancel;
            };
            {
                let mut guard = core();
                if let Some(state) = guard.as_mut() {
                    state
                        .store
                        .bind_machine(key.clone(), Binding::Bound { code: code.clone() });
                    state.dirty = true;
                }
            }
            // The block's own copy follows the file, as at a click; its colour is the
            // target room's template colour.
            if let Some(level) = host.level(&key.0) {
                remember_machine(
                    host,
                    level,
                    pos,
                    Some(&Binding::Bound { code: code.clone() }),
                    &template.color_hex(),
                    None,
                );
            }
            let [x, y, z] = pos;
            let line = format!("Machine at {x} {y} {z} is bound to room {code}");
            reply(host, player, Text::literal(line));
        }
        RoomCommand::Unbind { pos } => {
            let dimension = invocation
                .dimension
                .id(&*host)
                .unwrap_or_default()
                .to_owned();
            let key = (dimension.clone(), pos);
            let binding = match host.level(&dimension) {
                Some(level) => machine_binding(host, level, &dimension, pos),
                None => stored_binding(&key),
            };
            let Some(Binding::Bound { code }) = binding else {
                reply(host, player, no_bound_machine(pos));
                return Flow::Cancel;
            };
            // The machine block becomes the unbound one, as the jar sets
            // `Machines.Blocks.UNBOUND_MACHINE` at the position. Its own saved copy is
            // cleared first: the block is replaced next, and a leftover code would
            // re-open the room from the block.
            if let Some(level) = host.level(&dimension) {
                remember_machine(host, level, pos, None, DEFAULT_MACHINE_COLOR, None);
                if let Some(new_machine) = NEW_MACHINE_KEY.get().copied()
                    && let Some(state) = host.block_state_default(new_machine)
                {
                    let _ = level.set_block(host, pos, state, shell_flags());
                }
            }
            {
                let mut guard = core();
                if let Some(state) = guard.as_mut() {
                    state.store.unbind_machine(&key);
                    state.dirty = true;
                }
            }
            let [x, y, z] = pos;
            let line = format!("Machine at {x} {y} {z} is unbound (was {code})");
            reply(host, player, Text::literal(line));
        }
        // The jar's last two command words: no room upgrade type is registered
        // in this port (the jar's two are feature-flag gated and their room-side
        // processing is not ported), and its eight templates are built in, so
        // the basic-templates pack has nothing to enable.
        RoomCommand::UpgradesAdd { id } | RoomCommand::UpgradesRemove { id } => {
            reply(host, player, no_room_upgrades(&id));
        }
        RoomCommand::EnableBasicTemplates => reply(host, player, basic_templates_available()),
        // The jar's rooms subcommands: the registered-room count, and the three
        // chunk/position/player lookups of its chunk graph.
        RoomCommand::RoomsSummary => reply(
            host,
            player,
            tr(
                "commands.rooms.compactmachines.room_reg_count",
                &[&room_count().to_string()],
            ),
        ),
        RoomCommand::FindChunk { x, z } => {
            let chunk = [x >> 4, z >> 4];
            let line = match code_in_chunk(chunk) {
                Some(code) => format!("Room at chunk [{x}, {z}] has ID: {code}"),
                None => format!("Room not found at chunk: [{x}, {z}]"),
            };
            reply(host, player, Text::literal(line));
        }
        RoomCommand::FindConnectedTo { pos } => {
            let dimension = invocation
                .dimension
                .id(&*host)
                .unwrap_or_default()
                .to_owned();
            let level = host.level(&dimension);
            let machine = level.and_then(|level| block_at(&*host, level, pos));
            if !machine.is_some_and(is_machine_block) {
                reply(host, player, no_bound_machine(pos));
                return Flow::Cancel;
            }
            let key = (dimension.clone(), pos);
            let binding = match level {
                Some(level) => machine_binding(host, level, &dimension, pos),
                None => stored_binding(&key),
            };
            match binding {
                Some(Binding::Bound { code }) => {
                    let line = match template_of(&code) {
                        Some(template) => machine_room_line(pos, template, &code),
                        None => tr("rooms.errors.compactmachines.room_not_found", &[&code]),
                    };
                    reply(host, player, line);
                }
                _ => {
                    // The jar's own line for a machine block with no bound room.
                    let line = Text::literal("Does not appear to be a bound machine block.");
                    reply(host, player, line);
                }
            }
        }
        RoomCommand::FindPlayer { player: target } => {
            let Some(target) = host.player(target) else {
                reply(host, player, Text::literal("That player is not online."));
                return Flow::Cancel;
            };
            let name = target.name(&*host).unwrap_or_default();
            let dimension = target
                .dimension(&*host)
                .map_or_else(String::new, |id| id.to_string());
            if dimension != COMPACT_WORLD {
                // The jar's fallback for this failure is the empty string: the
                // port says which player and why.
                let line = format!("Player '{name}' is not in the compact dimension.");
                reply(host, player, Text::literal(line));
                return Flow::Cancel;
            }
            let Some(pos) = player_pos(target, &*host) else {
                return Flow::Cancel;
            };
            let chunk = [pos[0] >> 4, pos[2] >> 4];
            let line = match code_in_chunk(chunk) {
                Some(code) => tr("rooms.compactmachines.player_room_info", &[&name, &code]),
                None => {
                    let line = format!("Room not found at chunk: [{}, {}]", chunk[0], chunk[1]);
                    Text::literal(line)
                }
            };
            reply(host, player, line);
        }
        RoomCommand::Unknown => {}
    }
    Flow::Cancel
}

fn cannot_give() -> Text {
    tr(
        "commands.machines.compactmachines.cannot_give_machine_item",
        &[],
    )
}

/// The refusal `rebind`/`unbind` answer for a position with no bound machine. The jar's
/// `MachineTranslations.NOT_A_MACHINE_BLOCK` is `Component.empty()` (a failure with no
/// message), so the port says which position it refused.
fn no_bound_machine(pos: [i32; 3]) -> Text {
    Text::literal(format!(
        "No bound machine at {} {} {}",
        pos[0], pos[1], pos[2]
    ))
}

/// The refusal `upgrades add`/`remove` answer: this port registers no room upgrade
/// type (the jar's own two are gated behind its `room_upgrades` feature flag and
/// their room-side inventory, menu and processors are not ported), so the held item
/// is never changed.
fn no_room_upgrades(id: &str) -> Text {
    let line = format!("No room upgrades are registered ({id}); nothing changed.");
    Text::literal(line)
}

/// The readout `enable_basic_templates` answers: the jar's command enables its
/// `basic_templates` datapack, and this port's eight templates (and their recipes)
/// are built in, so there is no pack left to enable.
fn basic_templates_available() -> Text {
    let line = "Basic templates are already available: all 8 room templates are built in.";
    Text::literal(line)
}

/// The item key of a namespaced id, if the world has it.
fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    let id = Identifier::parse(id).ok()?;
    host.item_key(&id)
}

fn room_count() -> usize {
    let guard = core();
    guard.as_ref().map_or(0, |state| state.store.rooms_len())
}

/// The jar's `MACHINE_ROOM_INFO` line: the machine position, the room's size and its code.
fn machine_room_line(pos: [i32; 3], template: Template, code: &str) -> Text {
    let dims = template.dims();
    let at = format!("{} {} {}", pos[0], pos[1], pos[2]);
    let size = format!("{}x{}x{}", dims[0], dims[1], dims[2]);
    tr(
        "machine.compactmachines.machine_room_info",
        &[&at, &size, code],
    )
}

/// The room code over a chunk, if any (the jar's chunk graph, see
/// [`Store::room_in_chunk`]).
fn code_in_chunk(chunk: [i32; 2]) -> Option<String> {
    let guard = core();
    let state = guard.as_ref()?;
    let room = state.store.room_in_chunk(chunk)?;
    Some(room.code.clone())
}

/// A room's template, if the store knows the room.
fn template_of(code: &str) -> Option<Template> {
    let guard = core();
    let state = guard.as_ref()?;
    state.store.room(code).map(|room| room.template)
}

fn room_list() -> (usize, String) {
    let guard = core();
    let Some(state) = guard.as_ref() else {
        return (0, String::new());
    };
    let codes: Vec<String> = state.store.rooms().map(|room| room.code.clone()).collect();
    (codes.len(), codes.join(" "))
}

/// The player a command acts on: the typed target of the jar's `give <player>` /
/// `teleport <player>` forms, or the source player when the usage has no target.
/// A target that is not online answers `None`: the dispatcher resolves a selector
/// before the command runs, so this guards a rebuilt line, not a user path.
fn command_player(
    host: &dyn ServerHost,
    source: Option<PlayerRef>,
    target: Option<u128>,
) -> Option<PlayerRef> {
    match target {
        Some(uuid) => host.player(uuid),
        None => source,
    }
}

/// Give a built stack to the command's recipient, or tell the source why not
/// (`/give`'s own path). The refusal goes to the source: the jar's target forms
/// give to a player who may not be the one who ran the command.
fn give(
    host: &mut dyn ServerHost,
    source: Option<PlayerRef>,
    recipient: PlayerRef,
    stack: ItemStack,
) {
    if recipient.give_stack(host, stack).is_err() {
        reply(host, source, cannot_give());
    }
}

/// A command's answer: the player's chat when a player ran it, else command feedback.
fn reply(host: &mut dyn ServerHost, player: Option<PlayerRef>, line: Text) {
    match player {
        Some(player) => {
            let _ = player.tell(host, line);
        }
        None => {
            let _ = host.commands().feedback(line);
        }
    }
}

// ---------------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------------

/// A translatable line with literal arguments, as the 0.1.0 glue's `Text::tr` built it.
fn tr(key: &str, args: &[&str]) -> Text {
    Text::translate(key, args.iter().map(|arg| Text::literal(*arg)).collect())
}

// ---------------------------------------------------------------------------
// Tests of the glue's pure parts
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// The three descriptors name the jar's components, and each reads only a string: a stack
    /// whose component is an int must not be mistaken for a bound machine.
    #[test]
    fn the_component_descriptors_accept_strings_only() {
        for (component, id) in [
            (&ROOM_TEMPLATE, "compactmachines:room_template"),
            (&ROOM_CODE, "compactmachines:room_code"),
            (&MACHINE_COLOR, "compactmachines:machine_color"),
        ] {
            assert_eq!(component.id(), id);
            let text = Tag::String("compactmachines:tiny".into());
            assert_eq!(component.decode(&text), Some(text));
            assert_eq!(component.decode(&Tag::Int(7)), None);
        }
    }

    /// The jar's `"CustomName"` NBT round-trips a machine's text component through its block
    /// entity: a plain literal is an NBT string, a styled name a compound.
    #[test]
    fn a_machines_custom_name_round_trips_through_its_block_entity() {
        let binding = Binding::Pending {
            template: Template::Tiny,
            owner: 7,
        };
        assert_eq!(CUSTOM_NAME.id(), "minecraft:custom_name");
        for name in [
            Tag::String("Bedroom Vault Machine".into()),
            Tag::Compound(Compound::new()),
        ] {
            let data = machine_data(&binding, "#C95B13", Some(&name));
            assert_eq!(custom_name_of_data(&data), Some(&name));
            assert_eq!(CUSTOM_NAME.decode(&name), Some(name));
        }
        assert_eq!(
            custom_name_of_data(&machine_data(&binding, "#C95B13", None)),
            None
        );
    }

    /// Trap 17 of the migration: the usages are user-visible (the README and the e2e
    /// name them), so a rename is a break, not a tidy-up.
    #[test]
    fn the_command_usages_are_user_visible_and_pinned() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        let usages: Vec<(&str, u8)> = commands
            .iter()
            .map(|command| (command.usage.as_str(), command.level))
            .collect();
        assert_eq!(
            usages,
            vec![
                ("compactmachines rooms", 0),
                ("compactmachines rooms summary", 0),
                ("compactmachines rooms find chunk <chunk:column_pos>", 0),
                ("compactmachines rooms find connected_to <pos:block_pos>", 0),
                ("compactmachines rooms find player <player:player>", 0),
                ("compactmachines info", 0),
                ("compactmachines give new <template:text>", 2),
                ("compactmachines give existing <room:text>", 2),
                (
                    "compactmachines give <player:player> new <template:text>",
                    2
                ),
                (
                    "compactmachines give <player:player> existing <room:text>",
                    2
                ),
                ("compactmachines teleport <player:player> <room:text>", 2),
                ("compactmachines teleport <room:text>", 2),
                ("compactmachines eject", 0),
                ("compactmachines eject <player:player>", 2),
                ("compactmachines rebind <pos:block_pos> <code:text>", 2),
                ("compactmachines unbind <pos:block_pos>", 2),
                ("compactmachines upgrades add <upgrade:text>", 2),
                ("compactmachines upgrades remove <upgrade:text>", 2),
                ("compactmachines enable_basic_templates", 2),
            ]
        );
    }

    /// The registry travels beside the world, under the name the 0.1.0 e2e greps
    /// (`saves/<world>/compactmachines/rooms.dat`).
    #[test]
    fn the_store_sits_beside_the_world() {
        let path = store_path(Path::new("/saves/TheWorld"));
        assert_eq!(path, Path::new("/saves/TheWorld/compactmachines/rooms.dat"));
    }

    /// The compact dimension's settings are ones the registrar and the game accept (a
    /// refused dimension refuses the whole mod at startup), and they are the jar's own:
    /// min_y 0, height 48, the machine biome, fixed time - with the room grid inside it
    /// (the shell floor at y=0, the soaryn shell's top at y=46).
    #[test]
    fn the_compact_dimension_settings_are_valid_and_hold_the_room_grid() {
        let settings = compact_settings();
        assert_eq!(settings.generator, COMPACT_GENERATOR);
        assert_eq!(settings.invalid_biome_source(), None);
        assert_eq!(settings.invalid_field(), None);
        assert_eq!(
            (settings.min_y, settings.height, settings.logical_height),
            (0, 48, 48)
        );
        assert_eq!(settings.biome, MACHINE_BIOME);
        assert!(settings.has_fixed_time);
        let floor = crate::runtime::ROOM_BASE[1] - 1;
        let ceiling = crate::runtime::ROOM_BASE[1] + Template::Soaryn.dims()[1] as i32;
        let top = settings.min_y + settings.height;
        assert_eq!(floor, 0, "the shell floor is the level's bottom");
        assert!(
            settings.min_y <= floor,
            "the room floor {floor} is below min_y {}",
            settings.min_y
        );
        assert!(
            ceiling < top,
            "the soaryn ceiling {ceiling} is above the build height {top}"
        );
    }

    /// The typed command invocation rebuilds the words the runtime's grammar parses, with the
    /// literal path first and the arguments in parse order.
    #[test]
    fn the_words_of_an_invocation_keep_the_line_shape() {
        let literals = vec![
            "compactmachines".to_owned(),
            "give".to_owned(),
            "new".to_owned(),
        ];
        let arguments = vec![CommandArgument::new(
            "template".to_owned(),
            CommandArgumentValue::String("compactmachines:tiny".to_owned()),
        )];
        let words = words_of(&literals, &arguments);
        let args: Vec<&str> = words.iter().skip(1).map(String::as_str).collect();
        assert_eq!(
            crate::runtime::parse(&args),
            RoomCommand::GiveNew {
                target: None,
                template: Template::Tiny
            }
        );
    }

    /// A `block_pos` argument rebuilds as its three coordinates (the runtime grammar
    /// reads a position as three words), so a typed rebind reaches the same parse.
    #[test]
    fn a_block_pos_argument_rebuilds_the_position_words() {
        let literals = vec!["compactmachines".to_owned(), "rebind".to_owned()];
        let arguments = vec![
            CommandArgument::new("pos".to_owned(), CommandArgumentValue::BlockPos([1, 2, 3])),
            CommandArgument::new(
                "code".to_owned(),
                CommandArgumentValue::String("AAAA-BBBB-DDDD".to_owned()),
            ),
        ];
        let words = words_of(&literals, &arguments);
        let args: Vec<&str> = words.iter().skip(1).map(String::as_str).collect();
        let target = RoomCommand::Rebind {
            pos: [1, 2, 3],
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        assert_eq!(crate::runtime::parse(&args), target);
    }

    /// The review finding: the entry used to teleport the player first, and a later pass could
    /// move the room away from under them. An unbuilt room is never `Ready`, so no teleport is
    /// ever queued for one; a taken site is relocated, never built over.
    #[test]
    fn an_unbuilt_room_is_never_ready_and_a_taken_site_moves() {
        for loaded in [false, true] {
            for blocked in [false, true] {
                assert_ne!(
                    step(false, loaded, blocked),
                    Step::Ready,
                    "an unbuilt room answered Ready (loaded={loaded}, blocked={blocked})"
                );
            }
        }
        assert_eq!(step(false, true, true), Step::Relocate);
        assert_eq!(step(false, true, false), Step::Build);
        assert_eq!(step(false, false, false), Step::Wait);
        assert_eq!(step(false, false, true), Step::Wait);
        assert_eq!(step(true, false, true), Step::Ready);
        assert_eq!(step(true, true, false), Step::Ready);
    }

    /// A room is only built once every chunk of its shell is loaded, so the site is judged on
    /// real blocks: an unloaded chunk reads as no block and would hide a taken site.
    #[test]
    fn the_shell_is_not_written_before_its_chunks_are_loaded() {
        assert_eq!(step(false, false, false), Step::Wait);
        assert_eq!(step(false, true, false), Step::Build);
    }

    /// The review finding: a machine-triggered entry recorded the room's dimension with the
    /// player's origin coordinates, so an exit after the machine was carried to another
    /// dimension sent the player to those coordinates in the wrong world. The entry records the
    /// player's own dimension, which is the only world their coordinates mean anything in.
    #[test]
    fn an_entry_returns_to_the_players_own_dimension_not_the_rooms() {
        let mut store = Store::new();
        let mut rng = Rng::new(1);
        let code = store
            .create_room(
                Template::Normal,
                7,
                [0, 100, 0],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        // The bound machine was carried through a portal: the room stays in the Overworld,
        // the click (and so the player) is in the Nether.
        let entered = record_entry(
            &mut store,
            42,
            &code,
            [10, 70, -4],
            "minecraft:the_nether",
            &DeviceConfig::default(),
        );
        assert!(matches!(entered, Enter::Entered { .. }));
        let left = store.leave(42).expect("the entry was recorded");
        assert_eq!(left.dim, "minecraft:the_nether");
        assert_eq!(left.pos, [10, 70, -4]);
    }

    /// A player spamming the device, or a machine clicked twice, gets one pending entry, not a
    /// queue: the wait is per player and bounded.
    #[test]
    fn pending_entries_are_one_per_player_and_bounded() {
        fn of(player: u128, code: &str) -> PendingEntry {
            PendingEntry {
                player,
                code: code.to_owned(),
                origin: [0, 100, 0],
                origin_dim: "minecraft:overworld".to_owned(),
                waited: 0,
            }
        }
        let mut pending = Vec::new();
        assert!(admit(&mut pending, of(1, "AAAA-AAAA-AAAA")));
        assert!(admit(&mut pending, of(2, "BBBB-BBBB-BBBB")));
        // The same player's new click replaces their own entry instead of growing the queue.
        assert!(admit(&mut pending, of(1, "AAAA-AAAA-AAAA")));
        assert_eq!(pending.len(), 2);
        for player in 3..(2 + MAX_PENDING_ENTRIES as u128 + 8) {
            admit(&mut pending, of(player, "CCCC-CCCC-CCCC"));
        }
        assert_eq!(pending.len(), MAX_PENDING_ENTRIES);
        assert!(!entry_expired(0));
        assert!(entry_expired(ENTRY_WAIT_TICKS));
    }

    /// The two machine blocks' declarations as packaged: the game loads these exact
    /// files, so the jar's piston push reaction cannot silently drop out of them.
    const MACHINE_BLOCKS: [(&str, &str); 2] = [
        (
            "compactmachines:machine",
            include_str!("../data/compactmachines/horizon/block/machine.json"),
        ),
        (
            "compactmachines:new_machine",
            include_str!("../data/compactmachines/horizon/block/new_machine.json"),
        ),
    ];

    /// Both machine blocks are `PushReaction.IGNORE` in the jar (`Machines.java`:
    /// `MACHINE_BLOCK_PROPS` is shared by the bound and unbound machine), so a piston
    /// must not push them. The declaration spells vanilla's constant
    /// `IGNORE_ENTITY`; whitespace is ignored because the check is the field's
    /// value, not the file's layout.
    #[test]
    fn the_machine_blocks_ignore_pistons_as_the_jar_does() {
        for (id, json) in MACHINE_BLOCKS {
            let compact: String = json.chars().filter(|c| !c.is_whitespace()).collect();
            assert!(
                compact.contains("\"push_reaction\":\"IGNORE_ENTITY\""),
                "{id} does not declare the jar's IGNORE push reaction: {json}"
            );
        }
    }
}
