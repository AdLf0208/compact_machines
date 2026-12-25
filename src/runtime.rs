// Compact Machines slice 1: the pure rules of a machine room.
//
// Everything here is game-free: the jar's templates and sizes, room codes, the
// 1024-block region spiral, a room's shell geometry, and the store of
// rooms/machines/player history with its world file. The glue in `support.rs`
// reads the world and calls these functions; no game type appears in this file.
//
// Sizes, colours and the code alphabet come from the jar:
// `data/.../room_templates/*.json` and `RoomCodeGenerator.java` (FINDINGS.md
// §2). Nothing here is invented.

use std::collections::BTreeMap;

/// The room-code alphabet: the digits and the 21 letters
/// `RoomCodeGenerator.java` keeps (`0123456789ABDFGHJKLMNPQRSTVWXYZ`, i.e. no
/// `C`, `E`, `I`, `O` or `U`). 31 characters, 12 drawn per code (~59 bits).
pub const ALPHABET: &str = "0123456789ABDFGHJKLMNPQRSTVWXYZ";

/// Where the reserved room volume starts: the interior floor's Y and the block
/// centre of region (0, 0). Every room lives in the port's own compact
/// dimension (`compactmachines:compact_world`), whose shape is the jar's:
/// min_y 0, height 48. Upstream places a room's shell bottom at y=0 of that
/// level (`RoomRegistrarData.getNextBoundaries`: `getCenterWithY(region, 0)`
/// then `AABBAligner.floor(…, 0)`), so the interior floor is y=1: the shell
/// floor is y=0 and even the tallest (soaryn) shell reaches y=46, inside 48.
pub const ROOM_BASE: [i32; 3] = [30_000, 1, 30_000];

/// The blocks one room region spans: 64 chunks (`MathUtil.getRegionPositionByIndex`
/// feeds `ChunkPos(region * 64)`).
pub const REGION_BLOCKS: i32 = 64 * 16;

/// The item components a machine carries (`CMDataComponents`, the jar's
/// `compactmachines:` names).
pub const ROOM_TEMPLATE_COMPONENT: &str = "compactmachines:room_template";
pub const ROOM_CODE_COMPONENT: &str = "compactmachines:room_code";
pub const MACHINE_COLOR_COMPONENT: &str = "compactmachines:machine_color";
/// The vanilla item component carrying a machine's custom name (`DataComponents.CUSTOM_NAME`).
pub const CUSTOM_NAME_COMPONENT: &str = "minecraft:custom_name";
/// The block-entity NBT key holding the same text component
/// (`UnboundCompactMachineEntity.java:68,75,89`, `BoundCompactMachineBlock.java:52`).
pub const CUSTOM_NAME_KEY: &str = "CustomName";

/// The machine block entity's saved colour key: the jar's attachment and item
/// component id (`CMDataAttachments.MACHINE_COLOR`, `CMDataComponents.KEY_MACHINE_COLOR`).
pub const MACHINE_COLOR_KEY: &str = "machine_color";

/// The jar's default machine colour (`MachineColors.WHITE`, the attachment's default).
pub const DEFAULT_MACHINE_COLOR: &str = "#FFFFFF";

/// `ShrinkingDeviceConfiguration.ALLOWED_DEPTH_DEFAULT` (the PSD's default).
pub const MAX_ENTRY_DEPTH: usize = 5;

/// The PSD's options, read from `config/compactmachines.conf` (the jar's
/// `ShrinkingDeviceConfiguration`: `max_allowed_depth`, `allow_loops`,
/// `after_use`). The defaults are the jar's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceConfig {
    /// How many rooms deep a player may be (`ALLOWED_DEPTH_DEFAULT` 5, 1..=25).
    pub max_allowed_depth: usize,
    /// Whether a room already in the player's entry chain may be entered again.
    pub allow_loops: bool,
    /// What the device does after a successful room exit.
    pub after_use: AfterUse,
}

/// `ShrinkingDeviceConfiguration.AfterUseAction`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AfterUse {
    /// `do_nothing`.
    #[default]
    DoNothing,
    /// `damage`: hurt the device by one. The port's PSD carries no durability, so
    /// (as `hurtAndBreak` on a non-damageable item upstream) nothing happens.
    Damage,
    /// `break`: consume the device.
    Break,
}

impl AfterUse {
    /// The config file's name for the action (`AfterUseAction.getSerializedName`).
    pub const fn id(self) -> &'static str {
        match self {
            AfterUse::DoNothing => "do_nothing",
            AfterUse::Damage => "damage",
            AfterUse::Break => "break",
        }
    }
}

/// What the PSD does to itself after a successful room exit
/// (`PersonalShrinkingDevice.handleSuccessfulAtomicShift`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterUseEffect {
    /// Nothing happens to the device.
    Nothing,
    /// `AfterUseAction.DAMAGE`: the device is hurt by one. The PSD declares no
    /// durability, so the game's `hurtAndBreak` has nothing to wear.
    Damage,
    /// `AfterUseAction.BREAK`: the device stack is consumed.
    Consume,
}

/// The jar's after-use action for one exit: `damage_psd_on_exit` gates it (the
/// jar's `CMGameRules.DAMAGE_PSD_ITEMS_ON_ROOM_EXIT`, default false), a player
/// with infinite materials (creative) is exempt, and the action itself is the
/// PSD's `after_use` option.
#[must_use]
pub fn after_use_effect(
    rule_on: bool,
    infinite_materials: bool,
    after_use: AfterUse,
) -> AfterUseEffect {
    if !rule_on || infinite_materials {
        return AfterUseEffect::Nothing;
    }
    match after_use {
        AfterUse::DoNothing => AfterUseEffect::Nothing,
        AfterUse::Damage => AfterUseEffect::Damage,
        AfterUse::Break => AfterUseEffect::Consume,
    }
}

impl DeviceConfig {
    /// `ShrinkingDeviceConfiguration.ALLOWED_DEPTH_MIN`.
    pub const DEPTH_MIN: usize = 1;
    /// `ShrinkingDeviceConfiguration.ALLOWED_DEPTH_MAX`.
    pub const DEPTH_MAX: usize = 25;
    /// The jar's defaults: `ALLOWED_DEPTH_DEFAULT`, `allow_loops = true`, `do_nothing`.
    pub const DEFAULTS: DeviceConfig = DeviceConfig {
        max_allowed_depth: MAX_ENTRY_DEPTH,
        allow_loops: true,
        after_use: AfterUse::DoNothing,
    };

    /// Reads the config file: `key = value` lines, `#` comments, the jar's
    /// three keys. Every unreadable line is a warning and keeps the default;
    /// a missing key keeps the default too.
    pub fn parse(text: &str) -> (DeviceConfig, Vec<String>) {
        let mut config = DeviceConfig::DEFAULTS;
        let mut warnings = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                warnings.push(format!(
                    "line {}: expected `key = value`, got {line:?}; ignored",
                    index + 1
                ));
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            match key {
                "max_allowed_depth" => match value.parse::<i64>() {
                    Ok(depth) => {
                        let clamped = depth.clamp(
                            DeviceConfig::DEPTH_MIN as i64,
                            DeviceConfig::DEPTH_MAX as i64,
                        ) as usize;
                        if clamped as i64 != depth {
                            warnings.push(format!(
                                "max_allowed_depth = {depth} is outside {}..={}; using {clamped}",
                                DeviceConfig::DEPTH_MIN,
                                DeviceConfig::DEPTH_MAX
                            ));
                        }
                        config.max_allowed_depth = clamped;
                    }
                    Err(_) => warnings.push(format!(
                        "max_allowed_depth = {value:?} is not a number; keeping {}",
                        config.max_allowed_depth
                    )),
                },
                "allow_loops" => match value {
                    "true" => config.allow_loops = true,
                    "false" => config.allow_loops = false,
                    _ => warnings.push(format!(
                        "allow_loops = {value:?} is not true or false; keeping {}",
                        config.allow_loops
                    )),
                },
                "after_use" => match value {
                    "do_nothing" => config.after_use = AfterUse::DoNothing,
                    "damage" => config.after_use = AfterUse::Damage,
                    "break" => config.after_use = AfterUse::Break,
                    _ => warnings.push(format!(
                        "after_use = {value:?} is not do_nothing, damage or break; keeping {:?}",
                        config.after_use
                    )),
                },
                other => warnings.push(format!(
                    "unknown key {other:?} (the PSD's keys are max_allowed_depth, allow_loops, \
                     after_use); ignored"
                )),
            }
        }
        (config, warnings)
    }
}

impl Default for DeviceConfig {
    fn default() -> Self {
        Self::DEFAULTS
    }
}

// ---------------------------------------------------------------------------
// The PSD's item cooldown
// ---------------------------------------------------------------------------

/// The PSD's cooldown after a shift, in ticks: `RoomHelper` puts a 25-tick
/// cooldown on the device at every room entry and every room exit
/// (`player.getCooldowns().addCooldown(Shrinking.PERSONAL_SHRINKING_DEVICE.get(), 25)`).
pub const PSD_COOLDOWN_TICKS: i32 = 25;

/// Whether a device click is swallowed because the item's own cooldown still
/// runs (the pin's `ItemCooldowns.isOnCooldown` for the PSD's group). An
/// unanswered read (no player state) swallows nothing, as the port's old
/// in-memory check did.
#[must_use]
pub fn device_on_cooldown(has_cooldown: Option<bool>) -> bool {
    has_cooldown.unwrap_or(false)
}

/// The `/compactmachines info` readout of the device's cooldown, from the
/// pin's `has_item_cooldown` and `item_cooldown_percent` reads (1 = just
/// started, 0 = none): `Cooldown: <percent> (<n> of 25 ticks left)`, or
/// `Cooldown: none` when nothing runs.
#[must_use]
pub fn cooldown_line(has_cooldown: Option<bool>, percent: Option<f32>) -> String {
    if !device_on_cooldown(has_cooldown) {
        return "Cooldown: none".to_owned();
    }
    match percent {
        Some(percent) => {
            let percent = percent.clamp(0.0, 1.0);
            let ticks = (percent * PSD_COOLDOWN_TICKS as f32).round() as i32;
            format!("Cooldown: {percent:.2} ({ticks} of {PSD_COOLDOWN_TICKS} ticks left)")
        }
        None => format!("Cooldown: running ({PSD_COOLDOWN_TICKS} ticks)"),
    }
}

// ---------------------------------------------------------------------------
// Out-of-bounds damage (the compact level's void filler)
// ---------------------------------------------------------------------------

/// `CMGameRules.DAMAGE_OOB_PLAYERS`: the jar's `compactmachines.damage_oob`,
/// default true. The pin's rule ids are namespaced, so the port registers it as
/// `compactmachines:damage_oob` (the jar writes the id with a dot).
pub const DAMAGE_OOB_DEFAULT: bool = true;

/// How long the jar's out-of-bounds effects last (`5 * 20` ticks).
pub const OOB_EFFECT_TICKS: i32 = 5 * 20;

/// The effects `tryDamagingAdventurousPlayer` gives, in its order, only when
/// the player has no nausea yet: `MobEffects.CONFUSION` (nausea),
/// `MOVEMENT_SLOWDOWN` and `BLINDNESS`, named as the 26.3 registry has them.
pub const OOB_EFFECTS: [&str; 3] = [
    "minecraft:nausea",
    "minecraft:slowness",
    "minecraft:blindness",
];

/// The damage the jar's out-of-bounds rule deals at `health`
/// (`VoidAirBlock.tryDamagingAdventurousPlayer`): it hurts for `health - 1`, so
/// a player is left on half a heart, and it does not hurt at or below that.
#[must_use]
pub fn oob_damage(health: f32) -> Option<f32> {
    (health > 1.0).then_some(health - 1.0)
}

/// Whether the void filler damages a player this tick: they stand inside it,
/// the `compactmachines:damage_oob` rule is on, and their game mode is not one
/// the jar exempts (creative or spectator).
#[must_use]
pub fn oob_damages(in_void_air: bool, exempt_game_mode: bool, damage_rule: bool) -> bool {
    in_void_air && !exempt_game_mode && damage_rule
}

// ---------------------------------------------------------------------------
// Out-of-bounds escape (the compact level's void filler)
// ---------------------------------------------------------------------------

/// The game-mode family the jar's `PlayerUtil.handlePlayerMaybeEscaped` switch
/// reads: adventure and survival share `allow_survival_oob`; creative and
/// spectator have a rule each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OobMode {
    Survival,
    Creative,
    Spectator,
}

/// The jar's three `allow_*_oob` game rules (`CMGameRules`) with its defaults:
/// survival/adventure **false**, creative **true**, spectator **true**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EscapeRules {
    pub allow_survival: bool,
    pub allow_creative: bool,
    pub allow_spectator: bool,
}

impl EscapeRules {
    /// `CMGameRules.register`'s defaults.
    pub const DEFAULTS: EscapeRules = EscapeRules {
        allow_survival: false,
        allow_creative: true,
        allow_spectator: true,
    };

    /// The rule `handlePlayerMaybeEscaped` reads for `mode`.
    #[must_use]
    pub const fn allows(self, mode: OobMode) -> bool {
        match mode {
            OobMode::Survival => self.allow_survival,
            OobMode::Creative => self.allow_creative,
            OobMode::Spectator => self.allow_spectator,
        }
    }
}

/// Whether a player standing in the filler is teleported out this tick: the
/// jar moves them when their game mode's rule is off (`if (!allowedOutOfBounds)`).
#[must_use]
pub fn oob_escapes(mode: OobMode, rules: EscapeRules) -> bool {
    !rules.allows(mode)
}

/// Whether the jar's join handler moves a player. `PlayerEventHandler.onPlayerJoinedServer`
/// passes a player who joins in the compact level and is outside every room to
/// `PlayerUtil.handlePlayerMaybeEscaped`, the same helper the filler handler runs, so
/// the game mode's rule decides exactly as it does there (`if (!allowedOutOfBounds)`).
/// Inside a room's bounds the jar records the room on the player instead.
#[must_use]
pub fn oob_join_escapes(in_a_room: bool, mode: OobMode, rules: EscapeRules) -> bool {
    !in_a_room && oob_escapes(mode, rules)
}

// ---------------------------------------------------------------------------
// Templates
// ---------------------------------------------------------------------------

/// The room templates the jar's `basic_templates` datapack defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Template {
    Tiny,
    Small,
    Normal,
    Large,
    Giant,
    Colossal,
    Farming,
    Soaryn,
}

impl Template {
    /// Every template, in the jar's order.
    pub const ALL: [Template; 8] = [
        Template::Tiny,
        Template::Small,
        Template::Normal,
        Template::Large,
        Template::Giant,
        Template::Colossal,
        Template::Farming,
        Template::Soaryn,
    ];

    /// The template's path, as the jar names it (`compactmachines:tiny` → `tiny`).
    pub const fn id(self) -> &'static str {
        match self {
            Template::Tiny => "tiny",
            Template::Small => "small",
            Template::Normal => "normal",
            Template::Large => "large",
            Template::Giant => "giant",
            Template::Colossal => "colossal",
            Template::Farming => "farming",
            Template::Soaryn => "soaryn",
        }
    }

    /// The template a component id names, bare or namespaced.
    pub fn from_id(id: &str) -> Option<Template> {
        let short = id.strip_prefix("compactmachines:").unwrap_or(id);
        Template::ALL.into_iter().find(|it| it.id() == short)
    }

    /// The interior size (width, height, depth) from the jar's template file.
    pub const fn dims(self) -> [u32; 3] {
        match self {
            Template::Tiny => [3, 3, 3],
            Template::Small => [5, 5, 5],
            Template::Normal => [7, 7, 7],
            Template::Large => [9, 9, 9],
            Template::Giant => [11, 11, 11],
            Template::Colossal => [13, 13, 13],
            Template::Farming => [21, 11, 21],
            Template::Soaryn => [45, 45, 45],
        }
    }

    /// The template's machine colour (ARGB without alpha), from the same file.
    pub const fn color(self) -> [u8; 3] {
        match self {
            Template::Tiny => [0xC9, 0x5B, 0x13],
            Template::Small => [0xD4, 0xD2, 0xD2],
            Template::Normal => [0xFB, 0xF2, 0x36],
            Template::Large => [0x21, 0x1B, 0x2E],
            Template::Giant => [0x43, 0xD6, 0xCD],
            Template::Colossal => [0x42, 0x3F, 0x42],
            Template::Farming => [0x00, 0xFF, 0x00],
            Template::Soaryn => [0x7B, 0x2F, 0xBE],
        }
    }

    /// The colour as the jar writes it in `machine_color` (`#FBF236`).
    pub fn color_hex(self) -> String {
        let [r, g, b] = self.color();
        format!("#{r:02X}{g:02X}{b:02X}")
    }

    /// The block a template declares for the room's interior floor
    /// (`RoomTemplate.optionalFloor`): the jar declares one only for `farming`
    /// (`minecraft:grass_block` with `snowy = false`, its default state); the
    /// other seven declare none, so their floor stays the shell block.
    pub const fn floor(self) -> Option<&'static str> {
        match self {
            Template::Farming => Some("minecraft:grass_block"),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Codes and the region spiral
// ---------------------------------------------------------------------------

/// A deterministic xorshift64* generator, so room codes can be tested.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// Seeds the generator; a zero seed is moved off zero (xorshift needs it).
    pub const fn new(seed: u64) -> Rng {
        Rng {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    /// The next value.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A draw in `0..bound` (`bound` at most 2^32; the caller keeps it small).
    pub fn below(&mut self, bound: u32) -> u32 {
        (self.next_u64() % u64::from(bound)) as u32
    }
}

/// A fresh room code, `XXXX-XXXX-XXXX` (`RoomCodeGenerator.generateRoomId`).
pub fn generate_code(rng: &mut Rng) -> String {
    let letters: Vec<char> = ALPHABET.chars().collect();
    let mut body = String::with_capacity(12);
    for _ in 0..12 {
        body.push(letters[rng.below(letters.len() as u32) as usize]);
    }
    let body = body.as_str();
    format!("{}-{}-{}", &body[..4], &body[4..8], &body[8..])
}

/// Whether `code` is one of this mod's room codes.
pub fn is_room_code(code: &str) -> bool {
    let bytes = code.as_bytes();
    bytes.len() == 14
        && bytes[4] == b'-'
        && bytes[9] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 9 || ALPHABET.as_bytes().contains(byte))
}

/// The square spiral the jar uses to place rooms
/// (`MathUtil.getRegionPositionByIndex`): index 0 at the centre, then the
/// region below it, then right, right, up, up, left, left...
pub fn region_position(index: u32) -> [i32; 2] {
    let i = i64::from(index);
    let index = i + 1;
    let root = (index as f64).sqrt().ceil() as i64;
    let size = root + ((root % 2 + 1) % 2);
    let mut ring_index = 0;
    let mut perimeter = 1;
    if size > 1 {
        ring_index = i - (size - 2) * (size - 2);
        perimeter = size * size - (size - 2) * (size - 2);
    }
    let quarter = perimeter / 4;
    let ri = (ring_index + size / 2) % perimeter;
    let mut x = 0;
    let mut z = 0;
    if size > 1 {
        x = if ri < quarter {
            ri
        } else if ri < quarter * 2 {
            quarter
        } else if ri <= quarter * 3 {
            quarter * 3 - ri
        } else {
            0
        };
        z = if ri < quarter {
            0
        } else if ri < quarter * 2 {
            ri - quarter
        } else if ri <= quarter * 3 {
            quarter
        } else {
            perimeter - ri
        };
    }
    x -= size / 2;
    z -= size / 2;
    [x as i32, z as i32]
}

/// The block at the centre of a region (the block (8, y, 8) of chunk
/// `region * 64`, `MathUtil.getCenterWithY`).
pub fn site_center(region: [i32; 2]) -> [i32; 3] {
    [
        ROOM_BASE[0] + region[0] * REGION_BLOCKS + 8,
        ROOM_BASE[1],
        ROOM_BASE[2] + region[1] * REGION_BLOCKS + 8,
    ]
}

// ---------------------------------------------------------------------------
// Room geometry
// ---------------------------------------------------------------------------

/// A room's interior box: its lowest corner and interior size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomBox {
    pub min: [i32; 3],
    pub dims: [u32; 3],
}

impl RoomBox {
    /// A box with this lowest interior corner and interior size.
    pub const fn new(min: [i32; 3], dims: [u32; 3]) -> RoomBox {
        RoomBox { min, dims }
    }

    /// The shell's size: the interior inflated by one block on every side.
    pub const fn outer_size(&self) -> [u32; 3] {
        [self.dims[0] + 2, self.dims[1] + 2, self.dims[2] + 2]
    }

    /// Whether a block is inside the air volume (the shell is not).
    pub fn interior_contains(&self, pos: [i32; 3]) -> bool {
        (0..3).all(|axis| {
            pos[axis] >= self.min[axis] && pos[axis] < self.min[axis] + self.dims[axis] as i32
        })
    }

    /// The room's spawn: the interior's centre column, feet on the floor
    /// (`IRoomBoundaries.defaultSpawn`, one block lower — see FINDINGS §4).
    pub fn spawn(&self) -> [i32; 3] {
        [
            self.min[0] + (self.dims[0] as i32) / 2,
            self.min[1],
            self.min[2] + (self.dims[2] as i32) / 2,
        ]
    }

    /// Whether a block is part of the room's floor: the layer directly under the
    /// interior, across the interior's own footprint. A template's declared
    /// floor block is written there instead of the shell block (upstream writes
    /// it over the DOWN wall bounds, `BlockSpaceUtil.getWallBounds(inner, DOWN)`).
    pub fn is_floor(&self, pos: [i32; 3]) -> bool {
        pos[1] == self.min[1] - 1
            && pos[0] >= self.min[0]
            && pos[0] < self.min[0] + self.dims[0] as i32
            && pos[2] >= self.min[2]
            && pos[2] < self.min[2] + self.dims[2] as i32
    }

    /// Every block of the one-block shell: the inflated box minus the interior.
    pub fn shell_blocks(&self) -> Vec<[i32; 3]> {
        let mut blocks = Vec::with_capacity(
            (self.outer_size()[0] * self.outer_size()[1] * self.outer_size()[2]) as usize,
        );
        for x in self.min[0] - 1..self.min[0] + self.dims[0] as i32 + 1 {
            for y in self.min[1] - 1..self.min[1] + self.dims[1] as i32 + 1 {
                for z in self.min[2] - 1..self.min[2] + self.dims[2] as i32 + 1 {
                    let pos = [x, y, z];
                    if !self.interior_contains(pos) {
                        blocks.push(pos);
                    }
                }
            }
        }
        blocks
    }

    /// Every block of the inflated box: the shell **and** the interior. A room
    /// may only take a site where all of it is free, so no player build is
    /// overwritten and the arriving player is never enclosed in a solid volume.
    pub fn volume_blocks(&self) -> Vec<[i32; 3]> {
        let mut blocks = Vec::with_capacity(
            (self.outer_size()[0] * self.outer_size()[1] * self.outer_size()[2]) as usize,
        );
        for x in self.min[0] - 1..self.min[0] + self.dims[0] as i32 + 1 {
            for y in self.min[1] - 1..self.min[1] + self.dims[1] as i32 + 1 {
                for z in self.min[2] - 1..self.min[2] + self.dims[2] as i32 + 1 {
                    blocks.push([x, y, z]);
                }
            }
        }
        blocks
    }
}

/// Whether every block of a room's inflated box is free for it (`air` answers
/// whether the block at a position is air).
///
/// A room is built by writing a `solid_wall` shell into the Overworld's
/// reserved volume, so the site has to be empty first: writing over a player's
/// build destroys it, and a non-empty interior suffocates the player the
/// machine teleports in. The caller walks the store's sites until this says
/// yes.
#[must_use]
pub fn site_is_free(room_box: RoomBox, air: impl Fn([i32; 3]) -> bool) -> bool {
    room_box.volume_blocks().into_iter().all(air)
}

// ---------------------------------------------------------------------------
// The store
// ---------------------------------------------------------------------------

/// A room: identity, template, site, owner and the point its players return to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub code: String,
    pub template: Template,
    /// The region index the room sits on (its site is `site_center`).
    pub site: [i32; 2],
    /// Whether the shell has been placed (it is built once, on first entry).
    pub built: bool,
    pub owner: u128,
    /// The dimension the machine (and so the return point) is in.
    pub dim: String,
    /// Where a player leaving this room is put back.
    pub entry: [i32; 3],
    /// Where a player entering this room is put, once someone moved it with a
    /// sneaking PSD use; `None` is the interior's centre on the floor.
    pub spawn: Option<[i32; 3]>,
}

/// What a machine block at a position is bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding {
    /// A placed `new_machine`: a room is created from this template on first use.
    Pending { template: Template, owner: u128 },
    /// A bound `machine`: the room it opens.
    Bound { code: String },
}

/// The machine block entity's saved keys: the jar's own two
/// (`IBoundCompactMachineBlockEntity.NBT_ROOM_CODE`,
/// `IUnboundCompactMachineBlockEntity.NBT_TEMPLATE_ID`) and the owner the jar
/// keeps beside the code.
pub const MACHINE_ROOM_CODE_KEY: &str = "room_code";
pub const MACHINE_TEMPLATE_KEY: &str = "template_id";
pub const MACHINE_OWNER_KEY: &str = "owner";

/// What a machine block entity's saved fields say the machine is bound to.
///
/// The jar's block entities are the source it keeps beside its room registry: a
/// bound machine saves its `room_code` (and owner), an unbound one its
/// `template_id`. A room code that is not one of this mod's codes is not a
/// binding (never guessed at); with no code, a template this pin knows makes a
/// pending machine, and anything else is none.
pub fn binding_from_saved(
    room_code: Option<&str>,
    template_id: Option<&str>,
    owner: u128,
) -> Option<Binding> {
    if let Some(code) = room_code
        && is_room_code(code)
    {
        return Some(Binding::Bound {
            code: code.to_owned(),
        });
    }
    Some(Binding::Pending {
        template: Template::from_id(template_id?)?,
        owner,
    })
}

/// The binding a broken machine's drop carries: the world file's entry when it has
/// one, else the block entity's saved copy.
///
/// The file stays the authority (a stale block copy never overrides it); the block is
/// the jar's own source (its loot `copy_components` reads the block entity), consulted
/// only when the file names nothing for that machine - a crash between a bind and the
/// next save cannot make the machine's drop forget its room.
pub fn drop_binding(file: Option<Binding>, saved: Option<Binding>) -> Option<Binding> {
    file.or(saved)
}

/// The item component a machine's drop carries for `binding`: the room code of a bound
/// machine, or the template of one that never opened a room.
pub fn drop_component(binding: &Binding) -> (&'static str, String) {
    match binding {
        Binding::Bound { code } => (ROOM_CODE_COMPONENT, code.clone()),
        Binding::Pending { template, .. } => (
            ROOM_TEMPLATE_COMPONENT,
            format!("compactmachines:{}", template.id()),
        ),
    }
}

/// The components a broken machine's drop carries: its binding (the room code or the
/// template) and its colour (the block's saved one, else the jar's white default).
pub fn drop_components(
    binding: &Binding,
    saved_color: Option<&str>,
) -> [(&'static str, String); 2] {
    let (component, value) = drop_component(binding);
    [
        (component, value),
        (MACHINE_COLOR_COMPONENT, machine_color(saved_color)),
    ]
}

/// The components a broken unbound machine's drop carries: its template when the
/// block entity (or the file) still names one, and its colour.
///
/// The jar's `new_machine` loot is `copy_components` of `machine_color` and
/// `room_template` from the block entity. `machine_color` is an attachment with a
/// white default, so it is copied even when nothing was saved; the template is only
/// there when the block entity holds it, and a bound copy beside it never turns the
/// dropped item into a bound one.
pub fn unbound_drop_components(
    binding: Option<&Binding>,
    saved_color: Option<&str>,
) -> Vec<(&'static str, String)> {
    let mut components = Vec::with_capacity(2);
    if let Some(Binding::Pending { template, .. }) = binding {
        components.push((
            ROOM_TEMPLATE_COMPONENT,
            format!("compactmachines:{}", template.id()),
        ));
    }
    components.push((MACHINE_COLOR_COMPONENT, machine_color(saved_color)));
    components
}

/// A machine colour as the jar writes it: its hex codec's `#RRGGBB`.
///
/// The codec parses hex case-insensitively and writes it uppercase, so any case is
/// accepted and answered canonically; a value it cannot read is the jar's white default
/// (the attachment's default), never a guess.
pub fn machine_color(value: Option<&str>) -> String {
    match value.and_then(hex_color) {
        Some(color) => color,
        None => DEFAULT_MACHINE_COLOR.to_owned(),
    }
}

/// A machine colour as the `0xRRGGBB` tint the block model multiplies its
/// tinted faces by: the jar's hex codec read as a number, white for anything it
/// cannot read (the attachment's default, and upstream's `DEFAULT` for a face
/// with no machine colour).
pub fn tint_rgb(color: &str) -> u32 {
    match hex_color(color) {
        Some(color) => u32::from_str_radix(&color[1..], 16).unwrap_or(0xFF_FFFF),
        None => 0xFF_FFFF,
    }
}

/// The ARGB tint of a machine item's model: its `machine_color` component,
/// opaque, as the jar's `MachineColors.ITEM` answers it for tint index 0;
/// white for a stack carrying none or an unreadable value (the jar's
/// `DEFAULT`).
pub fn item_tint_argb(value: Option<&str>) -> u32 {
    // Vanilla's tint sources answer ARGB, so the machine's RGB is made opaque;
    // the model multiplies the colour's RGB.
    0xFF00_0000 | tint_rgb(&machine_color(value))
}

/// `#RRGGBB` in any case, answered uppercase; anything else is none.
fn hex_color(value: &str) -> Option<String> {
    let digits = value.strip_prefix('#')?;
    if digits.len() != 6 || !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{}", digits.to_ascii_uppercase()))
}

/// The colour a machine's block shows for `binding`: the room's template colour when the
/// room is known (the jar's `setConnectedRoom`), its pending template's colour otherwise,
/// and white for a bound room the store does not know (the jar's fallback).
pub fn binding_color(binding: &Binding, room_template: Option<Template>) -> String {
    match binding {
        Binding::Bound { .. } => match room_template {
            Some(template) => template.color_hex(),
            None => DEFAULT_MACHINE_COLOR.to_owned(),
        },
        Binding::Pending { template, .. } => template.color_hex(),
    }
}

/// The machine colour a held item gives a machine, or none when it is not a dye.
///
/// The jar reads `DyeColor.getFireworkColor()`; the pin's own table for it is
/// `horizon_items::firework::DYE_FIREWORK_COLORS` (white to black), so this is
/// its `#RRGGBB` form keyed by the dye item id - the only accepted items are
/// the sixteen `minecraft:<colour>_dye`s.
pub fn dye_color(item: &str) -> Option<&'static str> {
    Some(match item {
        "minecraft:white_dye" => "#F0F0F0",
        "minecraft:orange_dye" => "#EB8844",
        "minecraft:magenta_dye" => "#C354CD",
        "minecraft:light_blue_dye" => "#6689D3",
        "minecraft:yellow_dye" => "#DECF2A",
        "minecraft:lime_dye" => "#41CD34",
        "minecraft:pink_dye" => "#D88198",
        "minecraft:gray_dye" => "#434343",
        "minecraft:light_gray_dye" => "#ABABAB",
        "minecraft:cyan_dye" => "#287697",
        "minecraft:purple_dye" => "#7B2FBE",
        "minecraft:blue_dye" => "#253192",
        "minecraft:brown_dye" => "#51301A",
        "minecraft:green_dye" => "#3B511A",
        "minecraft:red_dye" => "#B3312C",
        "minecraft:black_dye" => "#1E1B1B",
        _ => return None,
    })
}

/// A machine block: its dimension and position.
pub type MachineKey = (String, [i32; 3]);

/// One entry of a player's room history: the room and where they came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    pub code: String,
    pub dim: String,
    pub pos: [i32; 3],
}

/// What entering a room does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enter {
    Entered {
        spawn: [i32; 3],
    },
    /// The player is already `max_allowed_depth` rooms deep.
    TooDeep,
    /// The room is already in the player's entry chain and `allow_loops` is off.
    Loop,
    NoSuchRoom,
}

/// The campaign's machine/room state, persisted beside the world.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Store {
    next_region: u32,
    rooms: BTreeMap<String, Room>,
    machines: BTreeMap<MachineKey, Binding>,
    history: BTreeMap<u128, Vec<History>>,
}

impl Store {
    /// An empty store.
    pub fn new() -> Store {
        Store::default()
    }

    /// The region index the next room takes (diagnostics and tests).
    #[cfg(test)]
    pub fn next_region(&self) -> u32 {
        self.next_region
    }

    /// How many rooms are registered.
    pub fn rooms_len(&self) -> usize {
        self.rooms.len()
    }

    /// The rooms, by code.
    pub fn rooms(&self) -> impl Iterator<Item = &Room> {
        self.rooms.values()
    }

    /// One room.
    pub fn room(&self, code: &str) -> Option<&Room> {
        self.rooms.get(code)
    }

    /// A room's geometry.
    pub fn room_box(&self, code: &str) -> Option<RoomBox> {
        let room = self.rooms.get(code)?;
        let center = site_center(room.site);
        let dims = room.template.dims();
        Some(RoomBox::new(
            [
                center[0] - dims[0] as i32 / 2,
                center[1],
                center[2] - dims[2] as i32 / 2,
            ],
            dims,
        ))
    }

    /// Where a player entering `code` is put: the room's own spawn once someone
    /// moved it, and the interior's centre on the floor otherwise. A stored
    /// spawn outside the room (a room moved after it was set) is ignored
    /// rather than followed into a wall.
    pub fn room_spawn(&self, code: &str) -> Option<[i32; 3]> {
        let room = self.rooms.get(code)?;
        let room_box = self.room_box(code)?;
        Some(match room.spawn {
            Some(spawn) if room_box.interior_contains(spawn) => spawn,
            _ => room_box.spawn(),
        })
    }

    /// Moves where players entering `code` are put. Refused for a room the
    /// store does not know, and for a spot outside its interior: a spawn in
    /// the shell would arrive inside a solid block.
    pub fn set_spawn(&mut self, code: &str, pos: [i32; 3]) -> bool {
        let inside = self
            .room_box(code)
            .is_some_and(|room_box| room_box.interior_contains(pos));
        if !inside {
            return false;
        }
        let Some(room) = self.rooms.get_mut(code) else {
            return false;
        };
        room.spawn = Some(pos);
        true
    }

    /// Creates a room on the next free site and answers it.
    pub fn create_room(
        &mut self,
        template: Template,
        owner: u128,
        entry: [i32; 3],
        dim: &str,
        rng: &mut Rng,
    ) -> &Room {
        loop {
            let site = region_position(self.next_region);
            self.next_region += 1;
            if self.rooms.values().any(|room| room.site == site) {
                continue;
            }
            let mut code = generate_code(rng);
            while self.rooms.contains_key(&code) {
                code = generate_code(rng);
            }
            let room = Room {
                code: code.clone(),
                template,
                site,
                built: false,
                owner,
                dim: dim.to_owned(),
                entry,
                spawn: None,
            };
            self.rooms.insert(code.clone(), room);
            return self.rooms.get(&code).expect("the room was just inserted");
        }
    }

    /// Moves a room to the next site nobody else occupies, returning the new
    /// site. The room's code, template, owner and return point are unchanged,
    /// its own spawn is cleared (it was a spot inside the old site), and the
    /// old site is not reserved any more, so the next room may take it.
    pub fn relocate(&mut self, code: &str) -> Option<[i32; 2]> {
        loop {
            let site = region_position(self.next_region);
            self.next_region += 1;
            if self.rooms.values().any(|room| room.site == site) {
                continue;
            }
            let room = self.rooms.get_mut(code)?;
            room.site = site;
            room.built = false;
            room.spawn = None;
            return Some(site);
        }
    }

    /// Records that a room's shell exists.
    pub fn set_built(&mut self, code: &str, built: bool) {
        if let Some(room) = self.rooms.get_mut(code) {
            room.built = built;
        }
    }

    /// Binds a machine position to a room (or to a pending template).
    pub fn bind_machine(&mut self, key: MachineKey, binding: Binding) {
        self.machines.insert(key, binding);
    }

    /// What a machine position is bound to.
    pub fn binding(&self, key: &MachineKey) -> Option<&Binding> {
        self.machines.get(key)
    }

    /// Forgets a machine position.
    pub fn unbind_machine(&mut self, key: &MachineKey) {
        self.machines.remove(key);
    }

    /// The binding a machine block acts on: the store's own entry when it has
    /// one, and otherwise the block entity's saved copy, which is adopted into
    /// the store.
    ///
    /// The ruling this records: the world file is the authority (it holds the
    /// room records, the entry history and the machine's binding), and the
    /// machine's block entity is a read source beside it - consulted only when
    /// the file names nothing for that machine, so a crash between the bind and
    /// the save cannot make a placed machine forget its room. When both know
    /// the machine, the file wins.
    pub fn machine_binding(&mut self, key: &MachineKey, saved: Option<Binding>) -> Option<Binding> {
        if let Some(binding) = self.machines.get(key) {
            return Some(binding.clone());
        }
        let binding = saved?;
        self.machines.insert(key.clone(), binding.clone());
        Some(binding)
    }

    /// The room a machine position opens: its binding, when that is a room the
    /// store knows. A pending machine (a placed unbound one) opens none yet.
    pub fn room_of_machine(&self, key: &MachineKey) -> Option<&Room> {
        match self.machines.get(key)? {
            Binding::Bound { code } => self.rooms.get(code),
            Binding::Pending { .. } => None,
        }
    }

    /// The room whose shell covers `chunk`, if any (the jar's
    /// `GraphChunkManager.findRoomByChunk`: a room is found by every chunk its
    /// outer bounds touch).
    pub fn room_in_chunk(&self, chunk: [i32; 2]) -> Option<&Room> {
        self.rooms.values().find(|room| {
            self.room_box(&room.code).is_some_and(|room_box| {
                let min_x = room_box.min[0] - 1;
                let max_x = room_box.min[0] + room_box.dims[0] as i32;
                let min_z = room_box.min[2] - 1;
                let max_z = room_box.min[2] + room_box.dims[2] as i32;
                ((min_x >> 4)..=(max_x >> 4)).contains(&chunk[0])
                    && ((min_z >> 4)..=(max_z >> 4)).contains(&chunk[1])
            })
        })
    }

    /// The room whose interior holds `pos` in `dim`.
    pub fn room_at(&self, pos: [i32; 3], dim: &str) -> Option<&Room> {
        self.rooms.values().find(|room| {
            room.dim == dim
                && self
                    .room_box(&room.code)
                    .is_some_and(|room_box| room_box.interior_contains(pos))
        })
    }

    /// What the jar's `RoomEventHandler.entityJoined` records on a player who
    /// arrives at `pos` in `dim`: the room there (its code and owner), or
    /// nothing outside every room.
    pub fn join_attachment(&self, pos: [i32; 3], dim: &str) -> Option<RoomDebugInfo> {
        self.room_at(pos, dim).map(RoomDebugInfo::from_room)
    }

    /// Whether the jar's `RoomEventHandler.entityJoined` keeps this entity out:
    /// its else branch cancels a non-player joining the compact level outside
    /// every room. The player half of the same handler attaches the room
    /// instead and never cancels. The jar asks `positionInsideRoom` - the room
    /// at the entity's chunk whose inner bounds hold its position; [`Store::room_at`]
    /// is that question over the interior box.
    pub fn join_vetoes(&self, pos: [i32; 3], dim: &str, is_player: bool) -> bool {
        !is_player && self.room_at(pos, dim).is_none()
    }

    /// Whether the jar's `RoomEventHandler.checkSpawn` cancels this spawn: a
    /// mob about to spawn in the compact level outside every room has its
    /// spawn cancelled (`evt.setSpawnCancelled(true)`), while one inside a
    /// room's interior spawns. The jar asks `positionInsideRoom` - the room at
    /// the entity's chunk whose inner bounds hold the position; [`Store::room_at`]
    /// is that question over the interior box.
    pub fn spawn_vetoes(&self, pos: [i32; 3], dim: &str) -> bool {
        self.room_at(pos, dim).is_none()
    }

    /// A player's room history, oldest first (diagnostics and tests).
    #[cfg(test)]
    pub fn history(&self, player: u128) -> &[History] {
        self.history.get(&player).map_or(&[], Vec::as_slice)
    }

    /// How many rooms deep `player` is (their entry history's length).
    pub fn depth(&self, player: u128) -> usize {
        self.history.get(&player).map_or(0, Vec::len)
    }

    /// The room a player is in now: the newest entry of their chain (after a
    /// leave, the room they returned into). The jar's room attachments name it
    /// at every entry and exit write.
    pub fn current_room(&self, player: u128) -> Option<&Room> {
        let last = self.history.get(&player)?.last()?;
        self.rooms.get(&last.code)
    }

    /// Queues an entry: refuses a missing room, a forbidden loop and a history
    /// that is too deep (the PSD's config).
    pub fn enter(
        &mut self,
        player: u128,
        code: &str,
        entry: [i32; 3],
        dim: &str,
        config: &DeviceConfig,
    ) -> Enter {
        let Some(spawn) = self.room_spawn(code) else {
            return Enter::NoSuchRoom;
        };
        let history = self.history.get(&player).map_or(&[][..], Vec::as_slice);
        if !config.allow_loops && history.iter().any(|it| it.code == code) {
            return Enter::Loop;
        }
        if history.len() >= config.max_allowed_depth {
            return Enter::TooDeep;
        }
        self.history.entry(player).or_default().push(History {
            code: code.to_owned(),
            dim: dim.to_owned(),
            pos: entry,
        });
        Enter::Entered { spawn }
    }

    /// Pops a player's last entry, answering where they came from.
    pub fn leave(&mut self, player: u128) -> Option<History> {
        let entries = self.history.get_mut(&player)?;
        let last = entries.pop();
        if entries.is_empty() {
            self.history.remove(&player);
        }
        last
    }

    /// Forgets a player's whole entry chain, as the jar's `PlayerUtil.resetPlayerHistory`
    /// does when a player travels to a level that is not compact. Answers whether
    /// anything was forgotten.
    pub fn reset_history(&mut self, player: u128) -> bool {
        self.history.remove(&player).is_some()
    }

    /// The store's world file.
    pub fn encode(&self) -> String {
        let mut text = String::from("# compactmachines v1\n");
        text.push_str(&format!("next {}\n", self.next_region));
        for room in self.rooms.values() {
            text.push_str(&format!(
                "room {} {} {} {} {} {} {} {} {} {}\n",
                room.code,
                room.template.id(),
                u8::from(room.built),
                room.owner,
                room.site[0],
                room.site[1],
                room.dim,
                room.entry[0],
                room.entry[1],
                room.entry[2],
            ));
            if let Some(spawn) = room.spawn {
                text.push_str(&format!(
                    "spawn {} {} {} {}\n",
                    room.code, spawn[0], spawn[1], spawn[2]
                ));
            }
        }
        for (key, binding) in &self.machines {
            match binding {
                Binding::Pending { template, owner } => text.push_str(&format!(
                    "machine {} {} {} {} pending {} {}\n",
                    key.0,
                    key.1[0],
                    key.1[1],
                    key.1[2],
                    template.id(),
                    owner
                )),
                Binding::Bound { code } => text.push_str(&format!(
                    "machine {} {} {} {} bound {}\n",
                    key.0, key.1[0], key.1[1], key.1[2], code
                )),
            }
        }
        for (player, entries) in &self.history {
            for (index, entry) in entries.iter().enumerate() {
                text.push_str(&format!(
                    "hist {player} {index} {} {} {} {} {}\n",
                    entry.code, entry.dim, entry.pos[0], entry.pos[1], entry.pos[2]
                ));
            }
        }
        text
    }

    /// Reads the world file; what it cannot read is reported, never fatal.
    pub fn decode(text: &str) -> (Store, Vec<String>) {
        let mut store = Store::new();
        let mut warnings = Vec::new();
        let mut histories: BTreeMap<u128, Vec<(usize, History)>> = BTreeMap::new();
        let mut spawns: BTreeMap<String, [i32; 3]> = BTreeMap::new();
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split_whitespace().collect();
            let warn = |what: &str| format!("line {}: {what}: {line}", number + 1);
            match fields.first().copied() {
                Some("next") if fields.len() == 2 => match fields[1].parse::<u32>() {
                    Ok(next) => store.next_region = next,
                    Err(_) => warnings.push(warn("next is not a number")),
                },
                Some("room") if fields.len() == 11 => {
                    let built = match fields[3] {
                        "0" => false,
                        "1" => true,
                        _ => {
                            warnings.push(warn("built is not 0 or 1"));
                            continue;
                        }
                    };
                    let (
                        Some(template),
                        Ok(owner),
                        Ok(site_x),
                        Ok(site_z),
                        Ok(entry_x),
                        Ok(entry_y),
                        Ok(entry_z),
                    ) = (
                        Template::from_id(fields[2]),
                        fields[4].parse::<u128>(),
                        fields[5].parse::<i32>(),
                        fields[6].parse::<i32>(),
                        fields[8].parse::<i32>(),
                        fields[9].parse::<i32>(),
                        fields[10].parse::<i32>(),
                    )
                    else {
                        warnings.push(warn("room is malformed"));
                        continue;
                    };
                    if !is_room_code(fields[1]) {
                        warnings.push(warn("room code is not a room code"));
                        continue;
                    }
                    store.rooms.entry(fields[1].to_owned()).or_insert(Room {
                        code: fields[1].to_owned(),
                        template,
                        site: [site_x, site_z],
                        built,
                        owner,
                        dim: fields[7].to_owned(),
                        entry: [entry_x, entry_y, entry_z],
                        spawn: None,
                    });
                }
                Some("machine") if fields.len() == 7 || fields.len() == 8 => {
                    let (Ok(x), Ok(y), Ok(z)) = (
                        fields[2].parse::<i32>(),
                        fields[3].parse::<i32>(),
                        fields[4].parse::<i32>(),
                    ) else {
                        warnings.push(warn("machine position is malformed"));
                        continue;
                    };
                    let key = (fields[1].to_owned(), [x, y, z]);
                    match (fields[5], fields.len()) {
                        ("pending", 8) => {
                            match (Template::from_id(fields[6]), fields[7].parse::<u128>()) {
                                (Some(template), Ok(owner)) => {
                                    store
                                        .machines
                                        .insert(key, Binding::Pending { template, owner });
                                }
                                _ => {
                                    warnings.push(warn("pending machine is malformed"));
                                    continue;
                                }
                            }
                        }
                        ("bound", 7) => {
                            if is_room_code(fields[6]) {
                                store.machines.insert(
                                    key,
                                    Binding::Bound {
                                        code: fields[6].to_owned(),
                                    },
                                );
                            } else {
                                warnings.push(warn("bound machine names no room code"));
                                continue;
                            }
                        }
                        _ => {
                            warnings.push(warn("machine binding is malformed"));
                            continue;
                        }
                    };
                }
                Some("hist") if fields.len() == 8 => {
                    let (Ok(player), Ok(index), Ok(x), Ok(y), Ok(z)) = (
                        fields[1].parse::<u128>(),
                        fields[2].parse::<usize>(),
                        fields[5].parse::<i32>(),
                        fields[6].parse::<i32>(),
                        fields[7].parse::<i32>(),
                    ) else {
                        warnings.push(warn("history is malformed"));
                        continue;
                    };
                    if !is_room_code(fields[3]) {
                        warnings.push(warn("history names no room code"));
                        continue;
                    }
                    histories.entry(player).or_default().push((
                        index,
                        History {
                            code: fields[3].to_owned(),
                            dim: fields[4].to_owned(),
                            pos: [x, y, z],
                        },
                    ));
                }
                Some("spawn") if fields.len() == 5 => {
                    let (Ok(x), Ok(y), Ok(z)) = (
                        fields[2].parse::<i32>(),
                        fields[3].parse::<i32>(),
                        fields[4].parse::<i32>(),
                    ) else {
                        warnings.push(warn("room spawn is malformed"));
                        continue;
                    };
                    if !is_room_code(fields[1]) {
                        warnings.push(warn("room spawn names no room code"));
                        continue;
                    }
                    spawns.insert(fields[1].to_owned(), [x, y, z]);
                }
                Some("next") | Some("room") | Some("machine") | Some("hist") | Some("spawn") => {
                    warnings.push(warn("wrong number of fields"));
                }
                Some(other) => warnings.push(format!("line {}: unknown {other}", number + 1)),
                None => {}
            }
        }
        for (code, spawn) in spawns {
            match store.rooms.get_mut(&code) {
                Some(room) => room.spawn = Some(spawn),
                None => warnings.push(format!("a spawn names no room: {code}")),
            }
        }
        for (player, mut entries) in histories {
            entries.sort_by_key(|(index, _)| *index);
            store.history.insert(
                player,
                entries.into_iter().map(|(_, entry)| entry).collect(),
            );
        }
        (store, warnings)
    }
}

// ---------------------------------------------------------------------------
// The player's room attachment (the jar's data attachments)
// ---------------------------------------------------------------------------

/// The jar's `RoomDebugInformation` (`CMDataAttachments.CURRENT_ROOM_DEBUG_INFO`):
/// the room a player is in and its owner. `CURRENT_ROOM_CODE` keeps the code alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoomDebugInfo {
    pub code: String,
    pub owner: u128,
}

impl RoomDebugInfo {
    /// What the join handler records for a player standing inside `room`: the
    /// room's code and its owner, exactly as the registry holds them.
    pub fn from_room(room: &Room) -> RoomDebugInfo {
        RoomDebugInfo {
            code: room.code.clone(),
            owner: room.owner,
        }
    }

    /// Whether this names a room: the jar's default is `("", NIL_UUID)`, so an
    /// empty code is "nothing attached".
    pub fn is_set(&self) -> bool {
        !self.code.is_empty()
    }
}

/// The readout of the two attachments together: the code, and the owner only
/// when the debug info names that same room (`None` when no room is attached).
/// A code the debug info disagrees with still prints - with its owner unknown,
/// never another room's owner.
pub fn attachment_line(code: Option<&str>, debug: Option<&RoomDebugInfo>) -> Option<String> {
    let code = code.filter(|code| !code.is_empty())?;
    let owner = match debug {
        Some(debug) if debug.code == code => hyphenate_uuid(debug.owner),
        _ => "unknown".to_owned(),
    };
    Some(format!("Attachment: room {code}, owner {owner}"))
}

// ---------------------------------------------------------------------------
// Commands and teleports
// ---------------------------------------------------------------------------

/// A `/compactmachines` line, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Rooms,
    /// `/compactmachines rooms summary`: the jar's `CMRoomsSubcommand` summary.
    RoomsSummary,
    /// `/compactmachines rooms find chunk <x> <z>`: the room over that chunk.
    FindChunk {
        x: i32,
        z: i32,
    },
    /// `/compactmachines rooms find connected_to <pos>`: the room a bound machine opens.
    FindConnectedTo {
        pos: [i32; 3],
    },
    /// `/compactmachines rooms find player <uuid>`: the room the player's chunk is in.
    FindPlayer {
        player: u128,
    },
    Info,
    /// `/compactmachines give new <template>` and the jar's target form
    /// `give <player> new <template>`: the machine item goes to `target`
    /// (the typed `player` argument) or to whoever ran the command.
    GiveNew {
        target: Option<u128>,
        template: Template,
    },
    /// `/compactmachines give existing <code>` and `give <player> existing <code>`.
    GiveExisting {
        target: Option<u128>,
        code: String,
    },
    /// `/compactmachines teleport <code>` and `teleport <player> <code>`: the
    /// player (the source, or the target) enters the room.
    Teleport {
        target: Option<u128>,
        code: String,
    },
    /// `/compactmachines eject [player]`: forget a player's entry chain and send
    /// them to their respawn point (or the Overworld spawn).
    Eject {
        target: Option<u128>,
    },
    /// `/compactmachines rebind <pos> <room>`: point a placed machine at another room.
    Rebind {
        pos: [i32; 3],
        code: String,
    },
    /// `/compactmachines unbind <pos>`: turn a placed machine back into an unbound one.
    Unbind {
        pos: [i32; 3],
    },
    /// `/compactmachines upgrades add <upgrade>`: the jar's `RoomUpgradesSubcommand`
    /// applies a room-upgrade component to the held item.
    UpgradesAdd {
        id: String,
    },
    /// `/compactmachines upgrades remove <upgrade>`: the same command's remove arm.
    UpgradesRemove {
        id: String,
    },
    /// `/compactmachines enable_basic_templates`: the jar's datapack switch
    /// (`EnableBasicTemplatesSubcommand`).
    EnableBasicTemplates,
    Unknown,
}

/// Parses the arguments after `compactmachines`.
pub fn parse(args: &[&str]) -> Command {
    match args {
        [] => Command::Help,
        ["rooms"] => Command::Rooms,
        // The jar's room subcommands (`CMRoomsSubcommand.make` has `summary`;
        // `CMFindRoomSubcommand.create` has `find chunk|connected_to|player`).
        ["rooms", "summary"] => Command::RoomsSummary,
        ["rooms", "find", "chunk", x, z] => match (x.parse::<i32>(), z.parse::<i32>()) {
            (Ok(x), Ok(z)) => Command::FindChunk { x, z },
            _ => Command::Unknown,
        },
        ["rooms", "find", "connected_to", x, y, z] => match parse_pos(x, y, z) {
            Some(pos) => Command::FindConnectedTo { pos },
            None => Command::Unknown,
        },
        ["rooms", "find", "player", uuid] => match parse_uuid(uuid) {
            Some(player) => Command::FindPlayer { player },
            None => Command::Unknown,
        },
        ["info"] => Command::Info,
        ["give", "new", template] => match Template::from_id(template) {
            Some(template) => Command::GiveNew {
                target: None,
                template,
            },
            None => Command::Unknown,
        },
        // The jar's target forms: the player argument comes between the
        // literals (`give <player> new <template>`), rebuilt by the glue as
        // the player's hyphenated UUID.
        ["give", target, "new", template] => {
            match (parse_uuid(target), Template::from_id(template)) {
                (Some(target), Some(template)) => Command::GiveNew {
                    target: Some(target),
                    template,
                },
                _ => Command::Unknown,
            }
        }
        ["give", "existing", code] | ["teleport", code] if is_room_code(code) => {
            if args[1] == "existing" {
                Command::GiveExisting {
                    target: None,
                    code: (*code).to_owned(),
                }
            } else {
                Command::Teleport {
                    target: None,
                    code: (*code).to_owned(),
                }
            }
        }
        ["give", target, "existing", code] => match (parse_uuid(target), is_room_code(code)) {
            (Some(target), true) => Command::GiveExisting {
                target: Some(target),
                code: (*code).to_owned(),
            },
            _ => Command::Unknown,
        },
        ["teleport", target, code] => match (parse_uuid(target), is_room_code(code)) {
            (Some(target), true) => Command::Teleport {
                target: Some(target),
                code: (*code).to_owned(),
            },
            _ => Command::Unknown,
        },
        // The room commands (`CMEjectSubcommand` / `CMRebindSubcommand` /
        // `CMUnbindSubcommand`): the glue rebuilds a typed line as words - the
        // block position as its three coordinates, a player as their UUID.
        ["eject"] => Command::Eject { target: None },
        ["eject", target] => match parse_uuid(target) {
            Some(uuid) => Command::Eject { target: Some(uuid) },
            None => Command::Unknown,
        },
        ["rebind", x, y, z, code] => match (parse_pos(x, y, z), is_room_code(code)) {
            (Some(pos), true) => Command::Rebind {
                pos,
                code: (*code).to_owned(),
            },
            _ => Command::Unknown,
        },
        ["unbind", x, y, z] => match parse_pos(x, y, z) {
            Some(pos) => Command::Unbind { pos },
            None => Command::Unknown,
        },
        // The last two command words (`RoomUpgradesSubcommand` /
        // `EnableBasicTemplatesSubcommand`): the upgrade id is a resource
        // location, the template switch takes no argument.
        ["upgrades", "add", id] => Command::UpgradesAdd {
            id: (*id).to_owned(),
        },
        ["upgrades", "remove", id] => Command::UpgradesRemove {
            id: (*id).to_owned(),
        },
        ["enable_basic_templates"] => Command::EnableBasicTemplates,
        _ => Command::Unknown,
    }
}

/// The deferred console teleport the pin needs: there is no player-position
/// write API, and `native_run_command` is refused inside a player hook.
pub fn teleport_line(dim: &str, pos: [i32; 3], player: u128) -> String {
    format!(
        "execute in {dim} run tp {} {}.5 {} {}.5",
        hyphenate_uuid(player),
        pos[0],
        pos[1],
        pos[2]
    )
}

/// A player UUID in vanilla's hyphenated form.
pub fn hyphenate_uuid(uuid: u128) -> String {
    let digits = format!("{uuid:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &digits[0..8],
        &digits[8..12],
        &digits[12..16],
        &digits[16..20],
        &digits[20..32]
    )
}

/// The inverse of [`hyphenate_uuid`]: a vanilla-shaped UUID back to its number.
pub fn parse_uuid(uuid: &str) -> Option<u128> {
    let hex: String = uuid.chars().filter(|c| *c != '-').collect();
    let value = u128::from_str_radix(&hex, 16).ok()?;
    (hyphenate_uuid(value) == uuid).then_some(value)
}

/// Three words as a block position (a typed `block_pos` argument, rebuilt by the
/// glue as its resolved coordinates).
pub fn parse_pos(x: &str, y: &str, z: &str) -> Option<[i32; 3]> {
    Some([x.parse().ok()?, y.parse().ok()?, z.parse().ok()?])
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- templates: the jar's own numbers -------------------------------

    #[test]
    fn templates_match_the_jars_room_templates() {
        let want = [
            (Template::Tiny, "tiny", [3, 3, 3], [0xC9, 0x5B, 0x13]),
            (Template::Small, "small", [5, 5, 5], [0xD4, 0xD2, 0xD2]),
            (Template::Normal, "normal", [7, 7, 7], [0xFB, 0xF2, 0x36]),
            (Template::Large, "large", [9, 9, 9], [0x21, 0x1B, 0x2E]),
            (Template::Giant, "giant", [11, 11, 11], [0x43, 0xD6, 0xCD]),
            (
                Template::Colossal,
                "colossal",
                [13, 13, 13],
                [0x42, 0x3F, 0x42],
            ),
            (
                Template::Farming,
                "farming",
                [21, 11, 21],
                [0x00, 0xFF, 0x00],
            ),
            (Template::Soaryn, "soaryn", [45, 45, 45], [0x7B, 0x2F, 0xBE]),
        ];
        assert_eq!(Template::ALL.len(), want.len());
        let hex = [
            "#C95B13", "#D4D2D2", "#FBF236", "#211B2E", "#43D6CD", "#423F42", "#00FF00", "#7B2FBE",
        ];
        for ((template, id, dims, color), hex) in want.into_iter().zip(hex) {
            assert_eq!(template.id(), id);
            assert_eq!(template.dims(), dims, "{id}");
            assert_eq!(template.color(), color, "{id}");
            assert_eq!(template.color_hex(), hex, "{id}");
        }
    }

    #[test]
    fn template_ids_round_trip() {
        for template in Template::ALL {
            assert_eq!(Template::from_id(template.id()), Some(template));
            assert_eq!(
                Template::from_id(&format!("compactmachines:{}", template.id())),
                Some(template)
            );
        }
        assert_eq!(Template::from_id("empty"), None);
        assert_eq!(Template::from_id(""), None);
        assert_eq!(Template::from_id("compactmachines:"), None);
    }

    #[test]
    fn only_farming_declares_a_floor_block() {
        // The jar's room_templates: farming.json is the only one with a
        // "floor" (minecraft:grass_block, snowy false - its default state).
        assert_eq!(
            Template::Farming.floor(),
            Some("minecraft:grass_block"),
            "farming"
        );
        for template in Template::ALL {
            if template != Template::Farming {
                assert_eq!(template.floor(), None, "{}", template.id());
            }
        }
    }

    // ---- room codes ------------------------------------------------------

    #[test]
    fn code_has_the_upstream_shape() {
        let mut rng = Rng::new(0x5eed);
        for _ in 0..100 {
            let code = generate_code(&mut rng);
            assert_eq!(code.len(), 14, "{code}");
            let bytes = code.as_bytes();
            assert_eq!(bytes[4], b'-', "{code}");
            assert_eq!(bytes[9], b'-', "{code}");
            for (i, byte) in bytes.iter().enumerate() {
                if i == 4 || i == 9 {
                    continue;
                }
                assert!(
                    ALPHABET.contains(*byte as char),
                    "{code}: byte {i} = {}",
                    *byte as char
                );
            }
        }
    }

    #[test]
    fn the_alphabet_has_no_ambiguous_letters() {
        // The jar's own 31 characters: 10 digits and 21 letters, no C, E, I,
        // O or U (they are easy to confuse with digits or each other).
        assert_eq!(ALPHABET.len(), 31);
        for letter in ['C', 'E', 'I', 'O', 'U'] {
            assert!(
                !ALPHABET.contains(letter),
                "{letter} must not be in the alphabet"
            );
        }
    }

    #[test]
    fn a_thousand_codes_are_all_different() {
        let mut rng = Rng::new(1);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..1000 {
            assert!(seen.insert(generate_code(&mut rng)));
        }
    }

    #[test]
    fn the_rng_is_deterministic_for_a_seed() {
        let a: Vec<u64> = {
            let mut rng = Rng::new(7);
            (0..8).map(|_| rng.next_u64()).collect()
        };
        let b: Vec<u64> = {
            let mut rng = Rng::new(7);
            (0..8).map(|_| rng.next_u64()).collect()
        };
        assert_eq!(a, b);
        assert!(a.windows(2).any(|w| w[0] != w[1]));
    }

    // ---- region spiral: upstream's room layout ---------------------------

    #[test]
    fn region_positions_are_the_upstream_spiral() {
        // MathUtil.getRegionPositionByIndex: index 0 at the centre, then the
        // region below it, then right, right, up, up, left, left...
        let want = [
            [0, 0],
            [0, -1],
            [1, -1],
            [1, 0],
            [1, 1],
            [0, 1],
            [-1, 1],
            [-1, 0],
            [-1, -1],
            [0, -2],
        ];
        for (index, expected) in want.into_iter().enumerate() {
            assert_eq!(region_position(index as u32), expected, "index {index}");
        }
    }

    #[test]
    fn region_positions_never_repeat_over_the_first_thousand() {
        let mut seen = std::collections::BTreeSet::new();
        for index in 0..1000u32 {
            assert!(seen.insert(region_position(index)), "index {index}");
        }
    }

    #[test]
    fn sites_are_1024_apart_and_centred_in_their_chunk() {
        let a = site_center([0, 0]);
        assert_eq!(a, [ROOM_BASE[0] + 8, ROOM_BASE[1], ROOM_BASE[2] + 8]);
        let b = site_center([1, 0]);
        assert_eq!(b[0] - a[0], 1024);
        assert_eq!(b[2], a[2]);
        let c = site_center([0, -1]);
        assert_eq!(c[2] - a[2], -1024);
    }

    // ---- room geometry ---------------------------------------------------

    #[test]
    fn the_floor_is_the_layer_under_the_interior_footprint() {
        let room = RoomBox::new([10, 1, 20], [3, 3, 3]);
        let floor: Vec<[i32; 3]> = room
            .shell_blocks()
            .into_iter()
            .filter(|pos| room.is_floor(*pos))
            .collect();
        assert_eq!(floor.len(), 3 * 3, "{floor:?}");
        for x in 10..13 {
            for z in 20..23 {
                assert!(room.is_floor([x, 0, z]), "{x},0,{z}");
            }
        }
        // The interior layer above, the shell's outer ring at the same height,
        // and the block below the shell are not the room's floor.
        assert!(!room.is_floor([10, 1, 20]));
        assert!(!room.is_floor([9, 0, 20]));
        assert!(!room.is_floor([10, 0, 19]));
        assert!(!room.is_floor([10, -1, 20]));
    }

    #[test]
    fn a_7_room_has_386_shell_blocks_and_343_interior_blocks() {
        let room = RoomBox::new([0, 0, 0], [7, 7, 7]);
        assert_eq!(room.shell_blocks().len(), 9 * 9 * 9 - 7 * 7 * 7);
        assert_eq!(room.shell_blocks().len(), 386);
        assert_eq!(room.outer_size(), [9, 9, 9]);
    }

    #[test]
    fn a_3_room_has_5_cubed_minus_27_shell_blocks() {
        let room = RoomBox::new([10, 20, 30], [3, 3, 3]);
        assert_eq!(room.shell_blocks().len(), 125 - 27);
    }

    #[test]
    fn the_shell_is_exactly_one_layer_thick() {
        let room = RoomBox::new([-5, 40, 7], [5, 5, 5]);
        let shell: std::collections::BTreeSet<[i32; 3]> = room.shell_blocks().into_iter().collect();
        assert_eq!(shell.len(), 7 * 7 * 7 - 5 * 5 * 5);
        for block in &shell {
            let outer_min = [room.min[0] - 1, room.min[1] - 1, room.min[2] - 1];
            let outer_max = [
                room.min[0] + room.dims[0] as i32,
                room.min[1] + room.dims[1] as i32,
                room.min[2] + room.dims[2] as i32,
            ];
            let on_boundary =
                (0..3).any(|axis| block[axis] == outer_min[axis] || block[axis] == outer_max[axis]);
            assert!(on_boundary, "{block:?} is inside the wall, not on it");
        }
        for x in room.min[0]..room.min[0] + room.dims[0] as i32 {
            for y in room.min[1]..room.min[1] + room.dims[1] as i32 {
                for z in room.min[2]..room.min[2] + room.dims[2] as i32 {
                    for offset in NEIGHBOURS {
                        let neighbour = [x + offset[0], y + offset[1], z + offset[2]];
                        if !room.interior_contains(neighbour) {
                            assert!(
                                shell.contains(&neighbour),
                                "hole at {neighbour:?} beside {x},{y},{z}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn spawn_is_the_interior_centre_on_the_floor() {
        let room = RoomBox::new([100, 200, 300], [7, 7, 7]);
        assert_eq!(room.spawn(), [103, 200, 303]);
        let odd = RoomBox::new([0, 0, 0], [3, 3, 3]);
        assert_eq!(odd.spawn(), [1, 0, 1]);
        let flat = RoomBox::new([0, 0, 0], [21, 11, 21]);
        assert_eq!(flat.spawn(), [10, 0, 10]);
    }

    #[test]
    fn the_interior_is_air_space_and_the_shell_is_not() {
        let room = RoomBox::new([0, 0, 0], [3, 3, 3]);
        assert!(room.interior_contains([0, 0, 0]));
        assert!(room.interior_contains([2, 2, 2]));
        assert!(!room.interior_contains([-1, 0, 0]));
        assert!(!room.interior_contains([3, 0, 0]));
        assert!(!room.interior_contains([0, 3, 0]));
        assert!(!room.interior_contains([0, -1, 0]));
    }

    // ---- the store -------------------------------------------------------

    fn store_with_room(seed: u64, template: Template) -> (Store, String) {
        let mut store = Store::new();
        let mut rng = Rng::new(seed);
        let code = store
            .create_room(
                template,
                42,
                [100, 64, 100],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        (store, code)
    }

    #[test]
    fn a_new_room_takes_the_next_site_and_the_template_size() {
        let mut store = Store::new();
        let mut rng = Rng::new(11);
        let normal = store
            .create_room(
                Template::Normal,
                42,
                [100, 64, 100],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        let tiny = store
            .create_room(
                Template::Tiny,
                42,
                [100, 64, 100],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        assert_ne!(normal, tiny);
        let a = store.room(&normal).expect("normal room");
        let b = store.room(&tiny).expect("tiny room");
        assert_eq!(store.room_box(&normal).unwrap().dims, [7, 7, 7]);
        assert_eq!(store.room_box(&tiny).unwrap().dims, [3, 3, 3]);
        assert_ne!(a.site, b.site, "two rooms must never share a site");
        assert_eq!(store.next_region(), 2);
    }

    #[test]
    fn a_machine_binds_to_exactly_one_room() {
        let (mut store, code) = store_with_room(12, Template::Normal);
        let key = ("minecraft:overworld".to_owned(), [10, 70, 10]);
        store.bind_machine(key.clone(), Binding::Bound { code: code.clone() });
        assert_eq!(
            store.binding(&key),
            Some(&Binding::Bound { code: code.clone() })
        );
        store.unbind_machine(&key);
        assert_eq!(store.binding(&key), None);
    }

    #[test]
    fn entering_an_unknown_room_is_refused() {
        let mut store = Store::new();
        assert_eq!(
            store.enter(
                7,
                "AAAA-BBBB-DDDD",
                [0, 64, 0],
                "minecraft:overworld",
                &DeviceConfig::default()
            ),
            Enter::NoSuchRoom
        );
        assert!(store.history(7).is_empty());
    }

    #[test]
    fn entering_an_existing_room_lands_on_its_spawn() {
        let (mut store, code) = store_with_room(13, Template::Normal);
        let wanted = store.room_box(&code).unwrap().spawn();
        assert_eq!(
            store.enter(
                7,
                &code,
                [100, 64, 100],
                "minecraft:overworld",
                &DeviceConfig::default()
            ),
            Enter::Entered { spawn: wanted }
        );
        assert_eq!(store.history(7).len(), 1);
    }

    #[test]
    fn five_nested_entries_are_allowed_and_the_sixth_is_not() {
        let (mut store, code) = store_with_room(14, Template::Tiny);
        for _ in 0..MAX_ENTRY_DEPTH {
            assert!(matches!(
                store.enter(
                    7,
                    &code,
                    [0, 64, 0],
                    "minecraft:overworld",
                    &DeviceConfig::default()
                ),
                Enter::Entered { .. }
            ));
        }
        assert_eq!(
            store.enter(
                7,
                &code,
                [0, 64, 0],
                "minecraft:overworld",
                &DeviceConfig::default()
            ),
            Enter::TooDeep
        );
        assert_eq!(store.history(7).len(), MAX_ENTRY_DEPTH);
    }

    #[test]
    fn a_dimension_change_out_of_the_compact_level_forgets_the_entry_chain() {
        let (mut store, code) = store_with_room(19, Template::Tiny);
        for _ in 0..2 {
            assert!(matches!(
                store.enter(
                    7,
                    &code,
                    [0, 64, 0],
                    "minecraft:overworld",
                    &DeviceConfig::default()
                ),
                Enter::Entered { .. }
            ));
        }
        assert!(matches!(
            store.enter(
                8,
                &code,
                [0, 64, 0],
                "minecraft:overworld",
                &DeviceConfig::default()
            ),
            Enter::Entered { .. }
        ));
        assert_eq!(store.depth(7), 2);
        assert!(store.reset_history(7), "the chain to forget");
        assert_eq!(store.depth(7), 0);
        assert!(store.history(7).is_empty());
        assert_eq!(store.depth(8), 1, "another player's chain is not touched");
        assert!(
            !store.reset_history(7),
            "a second reset has nothing to forget"
        );
        let text = store.encode();
        assert!(!text.contains("hist 7 "), "{text}");
        assert!(text.contains("hist 8 0 "), "{text}");
    }

    #[test]
    fn the_configured_depth_limit_is_what_enter_enforces() {
        let (mut store, code) = store_with_room(17, Template::Tiny);
        let config = DeviceConfig {
            max_allowed_depth: 2,
            ..DeviceConfig::default()
        };
        for _ in 0..2 {
            assert!(matches!(
                store.enter(7, &code, [0, 64, 0], "minecraft:overworld", &config),
                Enter::Entered { .. }
            ));
        }
        assert_eq!(
            store.enter(7, &code, [0, 64, 0], "minecraft:overworld", &config),
            Enter::TooDeep
        );
    }

    #[test]
    fn a_loop_is_refused_only_when_the_config_forbids_it() {
        let (mut store, code) = store_with_room(18, Template::Tiny);
        let strict = DeviceConfig {
            allow_loops: false,
            ..DeviceConfig::default()
        };
        assert!(matches!(
            store.enter(7, &code, [0, 64, 0], "minecraft:overworld", &strict),
            Enter::Entered { .. }
        ));
        assert_eq!(
            store.enter(7, &code, [0, 64, 0], "minecraft:overworld", &strict),
            Enter::Loop
        );
        // The jar's default allows the loop while the depth remains.
        assert!(matches!(
            store.enter(
                7,
                &code,
                [0, 64, 0],
                "minecraft:overworld",
                &DeviceConfig::default()
            ),
            Enter::Entered { .. }
        ));
    }

    #[test]
    fn the_device_config_defaults_are_the_jars() {
        // `ShrinkingDeviceConfiguration`: ALLOWED_DEPTH_DEFAULT, allow_loops and
        // AfterUseAction.DO_NOTHING.
        let jar = DeviceConfig {
            max_allowed_depth: 5,
            allow_loops: true,
            after_use: AfterUse::DoNothing,
        };
        assert_eq!(DeviceConfig::default(), jar);
        assert_eq!(DeviceConfig::DEFAULTS, jar);
        assert_eq!(DeviceConfig::DEFAULTS.max_allowed_depth, MAX_ENTRY_DEPTH);
    }

    #[test]
    fn the_device_config_reads_the_jars_three_keys() {
        let (config, warnings) = DeviceConfig::parse(
            "# the PSD\nmax_allowed_depth = 2\nallow_loops = false\nafter_use = damage\n",
        );
        assert_eq!(warnings, Vec::<String>::new());
        assert_eq!(config.max_allowed_depth, 2);
        assert!(!config.allow_loops);
        assert_eq!(config.after_use, AfterUse::Damage);
        assert_eq!(config.after_use.id(), "damage");
        let (config, warnings) = DeviceConfig::parse("after_use = break");
        assert_eq!(warnings, Vec::<String>::new());
        assert_eq!(config.after_use, AfterUse::Break);
    }

    #[test]
    fn the_device_is_consumed_only_by_break_with_the_rule_on() {
        // `PersonalShrinkingDevice.use`: the after-use action runs on a
        // successful room exit only when `damage_psd_on_exit` is on (the
        // jar's default is false), and `hasInfiniteMaterials` (creative) is
        // exempt.
        assert_eq!(
            after_use_effect(false, false, AfterUse::Break),
            AfterUseEffect::Nothing
        );
        assert_eq!(
            after_use_effect(true, true, AfterUse::Break),
            AfterUseEffect::Nothing
        );
        assert_eq!(
            after_use_effect(true, false, AfterUse::Break),
            AfterUseEffect::Consume
        );
        assert_eq!(
            after_use_effect(true, false, AfterUse::DoNothing),
            AfterUseEffect::Nothing
        );
        // `damage` is the jar's hurtAndBreak: the PSD declares no durability,
        // so the game has nothing to wear (the rule still selects the arm).
        assert_eq!(
            after_use_effect(true, false, AfterUse::Damage),
            AfterUseEffect::Damage
        );
    }

    #[test]
    fn a_bad_device_config_line_is_a_warning_and_keeps_the_default() {
        let (config, warnings) = DeviceConfig::parse(
            "max_allowed_depth = nine\nallow_loops = maybe\nafter_use = explode\nwhat = 1\n",
        );
        assert_eq!(config, DeviceConfig::DEFAULTS);
        assert_eq!(warnings.len(), 4, "{warnings:?}");
    }

    #[test]
    fn the_device_depth_is_clamped_to_the_jars_range() {
        let (config, warnings) = DeviceConfig::parse("max_allowed_depth = 99\n");
        assert_eq!(config.max_allowed_depth, DeviceConfig::DEPTH_MAX);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        let (config, warnings) = DeviceConfig::parse("max_allowed_depth = 0\n");
        assert_eq!(config.max_allowed_depth, DeviceConfig::DEPTH_MIN);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
    }

    #[test]
    fn a_click_is_swallowed_only_while_the_item_cooldown_runs() {
        // The pin's item cooldown replaces the port's in-memory 25-tick timer:
        // a click while it runs does nothing, and an unanswered read (no player
        // state) swallows nothing, as the old check did.
        assert!(device_on_cooldown(Some(true)));
        assert!(!device_on_cooldown(Some(false)));
        assert!(!device_on_cooldown(None));
    }

    #[test]
    fn the_cooldown_readout_prints_the_pins_percent_and_none_when_it_ends() {
        assert_eq!(cooldown_line(Some(false), Some(0.0)), "Cooldown: none");
        assert_eq!(cooldown_line(None, None), "Cooldown: none");
        // ItemCooldowns.getCooldownPercent(group, 0): 0.6 of 25 ticks = 15 left.
        assert_eq!(
            cooldown_line(Some(true), Some(0.6)),
            "Cooldown: 0.60 (15 of 25 ticks left)"
        );
        // The percent is clamped to the pin's 0..=1 range.
        assert_eq!(
            cooldown_line(Some(true), Some(2.0)),
            "Cooldown: 1.00 (25 of 25 ticks left)"
        );
        // A running cooldown whose percent read is unavailable still says so.
        assert_eq!(
            cooldown_line(Some(true), None),
            "Cooldown: running (25 ticks)"
        );
    }

    #[test]
    fn oob_damage_leaves_half_a_heart_and_stops_there() {
        // `VoidAirBlock.tryDamagingAdventurousPlayer`: hurt for `health - 1`
        // while `health > 1`, so 20 -> 19 damage (1 left), and nothing at 1.
        assert_eq!(oob_damage(20.0), Some(19.0));
        assert_eq!(oob_damage(2.0), Some(1.0));
        assert_eq!(oob_damage(1.5), Some(0.5));
        assert_eq!(oob_damage(1.0), None);
        assert_eq!(oob_damage(0.5), None);
        assert_eq!(oob_damage(0.0), None);
    }

    #[test]
    fn the_oob_rule_runs_only_in_the_filler_for_damageable_players() {
        // In the void filler, not exempt, rule on: damage.
        assert!(oob_damages(true, false, true));
        // Inside a room's interior the block is air, not the filler.
        assert!(!oob_damages(false, false, true));
        // The jar returns early for creative and spectator players.
        assert!(!oob_damages(true, true, true));
        // `compactmachines.damage_oob` off: no damage.
        assert!(!oob_damages(true, false, false));
    }

    #[test]
    fn the_oob_escape_follows_the_game_modes_own_rule() {
        // `CMGameRules.register`'s defaults: survival (and adventure, its
        // family) escapes, creative and spectator stay.
        assert!(oob_escapes(OobMode::Survival, EscapeRules::DEFAULTS));
        assert!(!oob_escapes(OobMode::Creative, EscapeRules::DEFAULTS));
        assert!(!oob_escapes(OobMode::Spectator, EscapeRules::DEFAULTS));
        // Each rule turned around alone flips only its own family.
        let survival_allowed = EscapeRules {
            allow_survival: true,
            ..EscapeRules::DEFAULTS
        };
        assert!(!oob_escapes(OobMode::Survival, survival_allowed));
        assert!(!oob_escapes(OobMode::Creative, survival_allowed));
        let creative_refused = EscapeRules {
            allow_creative: false,
            ..EscapeRules::DEFAULTS
        };
        assert!(oob_escapes(OobMode::Creative, creative_refused));
        assert!(oob_escapes(OobMode::Survival, creative_refused));
        let spectator_refused = EscapeRules {
            allow_spectator: false,
            ..EscapeRules::DEFAULTS
        };
        assert!(oob_escapes(OobMode::Spectator, spectator_refused));
        assert!(!oob_escapes(OobMode::Creative, spectator_refused));
    }

    #[test]
    fn the_join_escape_runs_only_outside_a_room_and_only_when_the_mode_is_not_allowed() {
        // `PlayerEventHandler.onPlayerJoinedServer`: a player joining outside
        // every room goes to `handlePlayerMaybeEscaped`, which escapes the
        // survival family under the default rules.
        assert!(oob_join_escapes(
            false,
            OobMode::Survival,
            EscapeRules::DEFAULTS
        ));
        // Inside a room's bounds the jar records the room, never escapes.
        assert!(!oob_join_escapes(
            true,
            OobMode::Survival,
            EscapeRules::DEFAULTS
        ));
        // Creative and spectator are allowed out of bounds by default.
        assert!(!oob_join_escapes(
            false,
            OobMode::Creative,
            EscapeRules::DEFAULTS
        ));
        assert!(!oob_join_escapes(
            false,
            OobMode::Spectator,
            EscapeRules::DEFAULTS
        ));
        // The rule, not the mode: survival allowed stays; creative refused escapes.
        let survival_allowed = EscapeRules {
            allow_survival: true,
            ..EscapeRules::DEFAULTS
        };
        assert!(!oob_join_escapes(
            false,
            OobMode::Survival,
            survival_allowed
        ));
        let creative_refused = EscapeRules {
            allow_creative: false,
            ..EscapeRules::DEFAULTS
        };
        assert!(oob_join_escapes(false, OobMode::Creative, creative_refused));
        // And a player inside a room is never moved, whatever the rule says.
        assert!(!oob_join_escapes(true, OobMode::Survival, creative_refused));
    }

    #[test]
    fn leaving_pops_the_last_entry_and_answers_where_to_go() {
        let (mut store, code) = store_with_room(15, Template::Normal);
        store.enter(
            7,
            &code,
            [0, 64, 0],
            "minecraft:overworld",
            &DeviceConfig::default(),
        );
        let left = store.leave(7).expect("a history entry");
        assert_eq!(left.code, code);
        assert_eq!(left.pos, [0, 64, 0]);
        assert_eq!(left.dim, "minecraft:overworld");
        assert_eq!(store.leave(7), None);
    }

    #[test]
    fn the_attachment_names_the_room_the_entry_chain_is_in() {
        let (mut store, first) = store_with_room(40, Template::Normal);
        let mut rng = Rng::new(41);
        let second = store
            .create_room(
                Template::Tiny,
                42,
                [100, 64, 100],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        assert_ne!(first, second, "two rooms have two codes");
        let config = DeviceConfig::default();
        assert_eq!(
            store.current_room(7),
            None,
            "nothing entered, nothing named"
        );
        assert!(matches!(
            store.enter(7, &first, [0, 64, 0], "minecraft:overworld", &config),
            Enter::Entered { .. }
        ));
        assert_eq!(
            store.current_room(7).map(|room| room.code.as_str()),
            Some(first.as_str()),
            "an entry names the room entered"
        );
        assert!(matches!(
            store.enter(7, &second, [0, 64, 0], "minecraft:overworld", &config),
            Enter::Entered { .. }
        ));
        assert_eq!(
            store.current_room(7).map(|room| room.code.as_str()),
            Some(second.as_str()),
            "a nested entry names the nested room"
        );
        assert!(store.leave(7).is_some());
        assert_eq!(
            store.current_room(7).map(|room| room.code.as_str()),
            Some(first.as_str()),
            "an exit names the room it returned into"
        );
        assert!(store.leave(7).is_some());
        assert_eq!(store.current_room(7), None, "the last exit names nothing");
    }

    #[test]
    fn a_player_standing_in_a_room_is_found_by_its_interior_only() {
        let (store, code) = store_with_room(16, Template::Normal);
        let spawn = store.room_box(&code).unwrap().spawn();
        assert_eq!(
            store
                .room_at(spawn, "minecraft:overworld")
                .map(|room| room.code.clone()),
            Some(code.clone())
        );
        assert_eq!(
            store
                .room_at([spawn[0] + 40, spawn[1], spawn[2]], "minecraft:overworld")
                .map(|room| room.code.clone()),
            None
        );
        assert_eq!(
            store
                .room_at(spawn, "minecraft:the_nether")
                .map(|room| room.code.clone()),
            None
        );
    }

    #[test]
    fn a_chunk_names_the_room_whose_shell_covers_it() {
        let (mut store, normal) = store_with_room(50, Template::Normal);
        let mut rng = Rng::new(51);
        let tiny = store
            .create_room(
                Template::Tiny,
                42,
                [0, 64, 0],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        for code in [&normal, &tiny] {
            let centre = site_center(store.room(code).expect("the room").site);
            let chunk = [centre[0] >> 4, centre[2] >> 4];
            assert_eq!(
                store.room_in_chunk(chunk).map(|room| room.code.as_str()),
                Some(code.as_str()),
                "the chunk over {code}'s centre names it"
            );
        }
        assert_eq!(
            store.room_in_chunk([0, 0]),
            None,
            "an empty chunk names nothing"
        );
        // The shell counts too: a soaryn room's outer bounds span several chunks,
        // so a chunk beside its centre is still its own.
        let soaryn = store
            .create_room(
                Template::Soaryn,
                42,
                [0, 64, 0],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        let centre = site_center(store.room(&soaryn).expect("the room").site);
        let centre_chunk = [centre[0] >> 4, centre[2] >> 4];
        let beside = [centre_chunk[0] - 1, centre_chunk[1]];
        assert_eq!(
            store.room_in_chunk(beside).map(|room| room.code.as_str()),
            Some(soaryn.as_str()),
            "a soaryn shell is wider than one chunk"
        );
    }

    #[test]
    fn a_machine_names_the_room_it_is_bound_to() {
        let (mut store, code) = store_with_room(60, Template::Normal);
        let key = ("minecraft:overworld".to_owned(), [1, 2, 3]);
        assert_eq!(store.room_of_machine(&key), None, "nothing is bound there");
        store.bind_machine(
            key.clone(),
            Binding::Pending {
                template: Template::Tiny,
                owner: 42,
            },
        );
        assert_eq!(
            store.room_of_machine(&key),
            None,
            "a pending machine opens no room yet"
        );
        store.bind_machine(key.clone(), Binding::Bound { code: code.clone() });
        assert_eq!(
            store.room_of_machine(&key).map(|room| room.code.as_str()),
            Some(code.as_str())
        );
        let lost = ("minecraft:overworld".to_owned(), [9, 9, 9]);
        store.bind_machine(
            lost.clone(),
            Binding::Bound {
                code: "ZZZZ-ZZZZ-ZZZZ".to_owned(),
            },
        );
        assert_eq!(
            store.room_of_machine(&lost),
            None,
            "a binding to a room the store lost names nothing"
        );
    }

    #[test]
    fn a_machines_saved_code_is_read_only_when_the_world_file_lost_it() {
        let (mut store, code) = store_with_room(61, Template::Normal);
        let key = ("minecraft:overworld".to_owned(), [1, 2, 3]);
        // The file names nothing for this machine: the block entity's copy is adopted.
        let saved = Binding::Bound { code: code.clone() };
        assert_eq!(
            store.machine_binding(&key, Some(saved.clone())),
            Some(saved)
        );
        assert_eq!(
            store.binding(&key),
            Some(&Binding::Bound { code: code.clone() })
        );
        // Once the file knows the machine it wins: another saved code does not move it.
        let other = Binding::Bound {
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        assert_eq!(
            store.machine_binding(&key, Some(other)),
            Some(Binding::Bound { code })
        );
        // A machine with neither source is none.
        let empty = ("minecraft:overworld".to_owned(), [9, 9, 9]);
        assert_eq!(store.machine_binding(&empty, None), None);
    }

    #[test]
    fn a_machines_saved_data_means_what_the_jar_saved() {
        // A bound machine saves its room code; an unbound one its template id.
        assert_eq!(
            binding_from_saved(Some("AAAA-BBBB-DDDD"), None, 7),
            Some(Binding::Bound {
                code: "AAAA-BBBB-DDDD".to_owned()
            })
        );
        assert_eq!(
            binding_from_saved(None, Some("compactmachines:tiny"), 7),
            Some(Binding::Pending {
                template: Template::Tiny,
                owner: 7
            })
        );
        // A code that is not a room code is not a binding; the template beside it still is.
        assert_eq!(
            binding_from_saved(Some("not a code"), Some("tiny"), 7),
            Some(Binding::Pending {
                template: Template::Tiny,
                owner: 7
            })
        );
        // Nothing readable is none, never a guess.
        assert_eq!(binding_from_saved(None, None, 7), None);
        assert_eq!(
            binding_from_saved(None, Some("compactmachines:sideways"), 7),
            None
        );
    }

    #[test]
    fn a_drops_binding_is_the_world_files_when_it_names_one() {
        let file = Binding::Bound {
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        let saved = Binding::Bound {
            code: "ZZZZ-YYYY-XXXX".to_owned(),
        };
        assert_eq!(
            drop_binding(Some(file.clone()), Some(saved)),
            Some(file),
            "a stale block copy never overrides the file"
        );
    }

    #[test]
    fn a_drops_binding_is_the_blocks_saved_copy_when_the_file_lost_it() {
        let saved = Binding::Bound {
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        assert_eq!(drop_binding(None, Some(saved.clone())), Some(saved));
    }

    #[test]
    fn a_drop_with_no_binding_anywhere_is_plain() {
        assert_eq!(drop_binding(None, None), None);
    }

    #[test]
    fn a_bound_machines_drop_carries_its_room_code() {
        let binding = Binding::Bound {
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        assert_eq!(
            drop_component(&binding),
            (ROOM_CODE_COMPONENT, "AAAA-BBBB-DDDD".to_owned())
        );
    }

    #[test]
    fn an_unbound_machines_drop_carries_its_template() {
        let binding = Binding::Pending {
            template: Template::Tiny,
            owner: 7,
        };
        assert_eq!(
            drop_component(&binding),
            (ROOM_TEMPLATE_COMPONENT, "compactmachines:tiny".to_owned())
        );
    }

    #[test]
    fn a_machines_drop_carries_its_binding_and_its_colour() {
        // The jar's two loot tables copy the binding's component and `machine_color`.
        let bound = Binding::Bound {
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        assert_eq!(
            drop_components(&bound, Some("#FBF236")),
            [
                (ROOM_CODE_COMPONENT, "AAAA-BBBB-DDDD".to_owned()),
                (MACHINE_COLOR_COMPONENT, "#FBF236".to_owned()),
            ]
        );
        let pending = Binding::Pending {
            template: Template::Tiny,
            owner: 7,
        };
        assert_eq!(
            drop_components(&pending, None),
            [
                (ROOM_TEMPLATE_COMPONENT, "compactmachines:tiny".to_owned()),
                (MACHINE_COLOR_COMPONENT, "#FFFFFF".to_owned()),
            ],
            "no saved colour is the jar's white default"
        );
    }

    #[test]
    fn an_unbound_machines_drop_carries_its_template_and_colour() {
        // The jar's new_machine loot copies `room_template` and `machine_color`.
        let pending = Binding::Pending {
            template: Template::Tiny,
            owner: 7,
        };
        assert_eq!(
            unbound_drop_components(Some(&pending), Some("#C95B13")),
            vec![
                (ROOM_TEMPLATE_COMPONENT, "compactmachines:tiny".to_owned()),
                (MACHINE_COLOR_COMPONENT, "#C95B13".to_owned()),
            ]
        );
    }

    #[test]
    fn a_drop_with_no_saved_data_is_the_jars_white_default() {
        // `machine_color` is an attachment with a default, so the loot copies white
        // even when the block entity saved nothing; the template is simply absent.
        assert_eq!(
            unbound_drop_components(None, None),
            vec![(MACHINE_COLOR_COMPONENT, "#FFFFFF".to_owned())]
        );
        assert_eq!(
            unbound_drop_components(None, Some("#c95b13")),
            vec![(MACHINE_COLOR_COMPONENT, "#C95B13".to_owned())],
            "the hex codec parses any case and writes uppercase"
        );
    }

    #[test]
    fn an_unbound_drop_never_carries_a_room_code() {
        // The unbound block entity has a template, never a room code: a bound copy
        // beside it must not turn the dropped new_machine into a bound item.
        let bound = Binding::Bound {
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        assert_eq!(
            unbound_drop_components(Some(&bound), None),
            vec![(MACHINE_COLOR_COMPONENT, "#FFFFFF".to_owned())]
        );
    }

    #[test]
    fn a_machines_colour_is_read_as_the_jar_writes_it() {
        assert_eq!(machine_color(Some("#C95B13")), "#C95B13");
        assert_eq!(
            machine_color(Some("#c95b13")),
            "#C95B13",
            "the hex codec parses any case and writes uppercase"
        );
        assert_eq!(machine_color(None), "#FFFFFF", "the attachment's default");
        assert_eq!(
            machine_color(Some("red")),
            "#FFFFFF",
            "an unreadable colour is the default, never a guess"
        );
        assert_eq!(
            machine_color(Some("#C95B1")),
            "#FFFFFF",
            "six digits exactly"
        );
    }

    #[test]
    fn a_machines_tint_is_its_colour_as_rgb() {
        // The model's tint layers take the machine's colour as 0xRRGGBB.
        assert_eq!(tint_rgb("#B3312C"), 0xB3_312C, "the red dye's colour");
        assert_eq!(tint_rgb("#FBF236"), 0xFB_F236, "the normal template's");
        assert_eq!(tint_rgb("#c95b13"), 0xC9_5B13, "any case reads the same");
        assert_eq!(tint_rgb("#FFFFFF"), 0xFF_FFFF);
        assert_eq!(
            tint_rgb("red"),
            0xFF_FFFF,
            "unreadable is white, never a guess"
        );
        assert_eq!(tint_rgb("#C95B1"), 0xFF_FFFF, "six digits exactly");
    }

    #[test]
    fn a_machine_items_tint_is_its_component_as_opaque_argb() {
        // The jar's `MachineColors.ITEM`: the stack's `machine_color`, white when absent.
        assert_eq!(
            item_tint_argb(Some("#B3312C")),
            0xFFB3_312C,
            "the red dye's colour"
        );
        assert_eq!(
            item_tint_argb(Some("#FBF236")),
            0xFFFB_F236,
            "the normal template's"
        );
        assert_eq!(
            item_tint_argb(Some("#c95b13")),
            0xFFC9_5B13,
            "any case reads the same"
        );
        assert_eq!(
            item_tint_argb(None),
            0xFFFF_FFFF,
            "no component is the jar's white default"
        );
        assert_eq!(
            item_tint_argb(Some("red")),
            0xFFFF_FFFF,
            "unreadable is white, never a guess"
        );
    }

    #[test]
    fn a_dye_item_is_its_firework_colour() {
        // The jar: `MachineColor.fromDyeColor` reads `DyeColor.getFireworkColor()`.
        assert_eq!(dye_color("minecraft:red_dye"), Some("#B3312C"));
        assert_eq!(dye_color("minecraft:white_dye"), Some("#F0F0F0"));
        assert_eq!(dye_color("minecraft:light_blue_dye"), Some("#6689D3"));
        assert_eq!(dye_color("minecraft:purple_dye"), Some("#7B2FBE"));
    }

    #[test]
    fn nothing_but_a_dye_item_dyes_a_machine() {
        assert_eq!(dye_color("compactmachines:machine"), None);
        assert_eq!(dye_color("minecraft:redstone"), None);
        assert_eq!(dye_color("minecraft:red_dye_extra"), None);
        assert_eq!(dye_color(""), None);
    }

    #[test]
    fn a_machines_binding_names_the_colour_of_its_template() {
        let bound = Binding::Bound {
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        assert_eq!(binding_color(&bound, Some(Template::Soaryn)), "#7B2FBE");
        assert_eq!(
            binding_color(&bound, None),
            "#FFFFFF",
            "the jar's white for a bound room the store does not know"
        );
        let pending = Binding::Pending {
            template: Template::Tiny,
            owner: 7,
        };
        assert_eq!(binding_color(&pending, None), "#C95B13");
    }

    #[test]
    fn a_spawn_set_inside_the_room_is_where_the_next_entry_lands() {
        let (mut store, code) = store_with_room(30, Template::Normal);
        let centre = store.room_box(&code).unwrap().spawn();
        assert_eq!(
            store.enter(
                7,
                &code,
                [0, 64, 0],
                "minecraft:overworld",
                &DeviceConfig::default()
            ),
            Enter::Entered { spawn: centre }
        );
        let spot = [centre[0] + 2, centre[1], centre[2] - 1];
        assert!(store.set_spawn(&code, spot), "a spot inside the room");
        assert_eq!(
            store.enter(
                7,
                &code,
                [0, 64, 0],
                "minecraft:overworld",
                &DeviceConfig::default()
            ),
            Enter::Entered { spawn: spot }
        );
        assert_eq!(store.room_spawn(&code), Some(spot));
    }

    #[test]
    fn a_spawn_outside_the_room_is_refused() {
        let (mut store, code) = store_with_room(31, Template::Normal);
        let room_box = store.room_box(&code).unwrap();
        let in_wall = [room_box.min[0] - 1, room_box.min[1], room_box.min[2]];
        assert!(!room_box.interior_contains(in_wall));
        assert!(!store.set_spawn(&code, in_wall), "the wall is not interior");
        assert!(
            !store.set_spawn(
                &code,
                [room_box.min[0], room_box.min[1] + 500, room_box.min[2]]
            ),
            "above the room is not interior"
        );
        assert!(
            !store.set_spawn("AAAA-BBBB-DDDD", [0, 0, 0]),
            "an unknown room takes no spawn"
        );
        assert_eq!(store.room(&code).unwrap().spawn, None);
    }

    #[test]
    fn the_room_spawn_survives_the_world_file() {
        let (mut store, code) = store_with_room(32, Template::Normal);
        let centre = store.room_box(&code).unwrap().spawn();
        let spot = [centre[0], centre[1] + 2, centre[2] - 2];
        assert!(store.set_spawn(&code, spot));
        let text = store.encode();
        let (back, warnings) = Store::decode(&text);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(back.room(&code).unwrap().spawn, Some(spot));
        assert_eq!(back.encode(), text);
    }

    #[test]
    fn an_old_file_without_a_spawn_lands_at_the_centre() {
        // The 0.2.3 shape: 11-field room lines and no spawn line.
        let text = "room AAAA-BBBB-DDDD normal 1 7 0 0 minecraft:overworld 100 64 100\n";
        let (mut store, warnings) = Store::decode(text);
        assert!(warnings.is_empty(), "{warnings:?}");
        let centre = store.room_box("AAAA-BBBB-DDDD").unwrap().spawn();
        assert_eq!(
            store.enter(
                7,
                "AAAA-BBBB-DDDD",
                [0, 64, 0],
                "minecraft:overworld",
                &DeviceConfig::default()
            ),
            Enter::Entered { spawn: centre }
        );
    }

    #[test]
    fn a_spawn_naming_no_room_is_reported() {
        let text = "spawn AAAA-BBBB-DDDD 1 2 3\nspawn AAAA-BBBB-DDDD 1 2\n";
        let (_store, warnings) = Store::decode(text);
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(
            warnings.iter().any(|w| w.contains("no room")),
            "{warnings:?}"
        );
        assert!(
            warnings.iter().any(|w| w.contains("wrong number")),
            "{warnings:?}"
        );
    }

    #[test]
    fn relocating_a_room_clears_its_own_spawn() {
        let (mut store, code) = store_with_room(33, Template::Normal);
        let centre = store.room_box(&code).unwrap().spawn();
        assert!(store.set_spawn(&code, [centre[0] + 2, centre[1], centre[2]]));
        store.relocate(&code).expect("a new site");
        assert_eq!(store.room(&code).unwrap().spawn, None);
    }

    #[test]
    fn a_kept_room_keeps_its_site_when_a_later_one_is_created() {
        let (mut store, first) = store_with_room(17, Template::Normal);
        let site = store.room(&first).unwrap().site;
        let mut rng = Rng::new(99);
        for _ in 0..10 {
            store.create_room(
                Template::Tiny,
                1,
                [0, 64, 0],
                "minecraft:overworld",
                &mut rng,
            );
        }
        assert_eq!(store.room(&first).unwrap().site, site);
    }

    // ---- the world file --------------------------------------------------

    #[test]
    fn the_store_round_trips_through_its_file() {
        let mut store = Store::new();
        let mut rng = Rng::new(21);
        let normal = store
            .create_room(
                Template::Normal,
                42,
                [100, 64, 100],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        let tiny = store
            .create_room(
                Template::Tiny,
                43,
                [200, 64, 200],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        store.bind_machine(
            ("minecraft:overworld".to_owned(), [100, 64, 100]),
            Binding::Bound {
                code: normal.clone(),
            },
        );
        store.bind_machine(
            ("minecraft:overworld".to_owned(), [200, 64, 200]),
            Binding::Pending {
                template: Template::Farming,
                owner: 43,
            },
        );
        store.enter(
            7,
            &normal,
            [100, 64, 100],
            "minecraft:overworld",
            &DeviceConfig::default(),
        );
        store.enter(
            8,
            &tiny,
            [200, 64, 200],
            "minecraft:the_nether",
            &DeviceConfig::default(),
        );
        store.set_built(&tiny, true);

        let text = store.encode();
        let (back, warnings) = Store::decode(&text);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(back.encode(), text);
        assert_eq!(back.next_region(), store.next_region());
        assert_eq!(back.room(&normal), store.room(&normal));
        assert_eq!(back.room(&tiny), store.room(&tiny));
        assert_eq!(
            back.binding(&("minecraft:overworld".to_owned(), [100, 64, 100])),
            store.binding(&("minecraft:overworld".to_owned(), [100, 64, 100]))
        );
        assert_eq!(back.history(7), store.history(7));
        assert_eq!(back.history(8), store.history(8));
    }

    #[test]
    fn a_broken_line_is_reported_and_the_rest_still_loads() {
        let text = "\
# compactmachines v1
next 3
room QQQQ-WWWW-FFFF normal 0 42 30000 30000 minecraft:overworld 100 64 100
room nope
machine minecraft:overworld 1 2 3 bound QQQQ-WWWW-FFFF
machine minecraft:overworld 1 2 3 sideways X
hist 7 0 QQQQ-WWWW-FFFF minecraft:overworld 100 64 100
nonsense line
";
        let (store, warnings) = Store::decode(text);
        assert_eq!(store.rooms_len(), 1);
        assert!(store.room("QQQQ-WWWW-FFFF").is_some());
        assert_eq!(store.next_region(), 3);
        assert_eq!(store.history(7).len(), 1);
        assert_eq!(warnings.len(), 3, "{warnings:?}");
    }

    #[test]
    fn an_empty_file_is_an_empty_store() {
        let (store, warnings) = Store::decode("");
        assert_eq!(store.rooms_len(), 0);
        assert!(warnings.is_empty());
        assert_eq!(store.next_region(), 0);
    }

    #[test]
    fn a_room_line_needs_the_template_the_jar_has() {
        let text = "room AAAA-BBBB-DDDD sideways 0 1 30000 30000 minecraft:overworld 0 64 0\n";
        let (store, warnings) = Store::decode(text);
        assert_eq!(store.rooms_len(), 0);
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn a_file_that_forgot_its_next_still_skips_a_used_site() {
        // `next` behind a room's site: the room keeps its site and the next
        // room lands elsewhere (`create_room` skips an occupied region).
        let text = "room AAAA-BBBB-DDDD tiny 0 1 29992 29992 minecraft:overworld 0 64 0\n";
        let (mut store, warnings) = Store::decode(text);
        assert!(warnings.is_empty(), "{warnings:?}");
        let kept = store.room("AAAA-BBBB-DDDD").unwrap().site;
        let mut rng = Rng::new(5);
        let code = store
            .create_room(
                Template::Tiny,
                1,
                [0, 64, 0],
                "minecraft:overworld",
                &mut rng,
            )
            .code
            .clone();
        assert_ne!(store.room(&code).unwrap().site, kept);
    }

    // ---- commands and teleports ------------------------------------------

    #[test]
    fn the_command_lines_parse() {
        assert_eq!(parse(&[]), Command::Help);
        assert_eq!(parse(&["rooms"]), Command::Rooms);
        assert_eq!(parse(&["info"]), Command::Info);
        assert_eq!(
            parse(&["give", "new", "compactmachines:tiny"]),
            Command::GiveNew {
                target: None,
                template: Template::Tiny
            }
        );
        assert_eq!(
            parse(&["give", "existing", "AAAA-BBBB-DDDD"]),
            Command::GiveExisting {
                target: None,
                code: "AAAA-BBBB-DDDD".to_owned()
            }
        );
        assert_eq!(
            parse(&["teleport", "AAAA-BBBB-DDDD"]),
            Command::Teleport {
                target: None,
                code: "AAAA-BBBB-DDDD".to_owned()
            }
        );
        assert_eq!(parse(&["give", "new", "nonsense"]), Command::Unknown);
        assert_eq!(parse(&["give"]), Command::Unknown);
        assert_eq!(parse(&["teleport"]), Command::Unknown);
        assert_eq!(parse(&["wat"]), Command::Unknown);
        assert_eq!(parse(&["teleport", "aaaa-bbbb-cccc"]), Command::Unknown);
    }

    /// The jar's target forms (`CMGiveMachineSubcommand`'s `giveSpecificPlayer`
    /// branch, `CMTeleportSubcommand`'s second branch): a `player` argument
    /// between the literals, rebuilt by the glue as its hyphenated UUID.
    #[test]
    fn the_player_target_forms_parse() {
        let uuid = hyphenate_uuid(7);
        assert_eq!(
            parse(&["give", &uuid, "new", "compactmachines:tiny"]),
            Command::GiveNew {
                target: Some(7),
                template: Template::Tiny
            }
        );
        assert_eq!(
            parse(&["give", &uuid, "existing", "AAAA-BBBB-DDDD"]),
            Command::GiveExisting {
                target: Some(7),
                code: "AAAA-BBBB-DDDD".to_owned()
            }
        );
        assert_eq!(
            parse(&["teleport", &uuid, "AAAA-BBBB-DDDD"]),
            Command::Teleport {
                target: Some(7),
                code: "AAAA-BBBB-DDDD".to_owned()
            }
        );
        // The source forms keep the target-less parse, and a bad target is refused.
        assert_eq!(
            parse(&["give", "new", "compactmachines:tiny"]),
            Command::GiveNew {
                target: None,
                template: Template::Tiny
            }
        );
        assert_eq!(
            parse(&["give", "not-a-uuid", "new", "compactmachines:tiny"]),
            Command::Unknown
        );
        assert_eq!(parse(&["teleport", &uuid, "not-a-room"]), Command::Unknown);
    }

    #[test]
    fn the_rooms_subcommands_parse() {
        assert_eq!(parse(&["rooms", "summary"]), Command::RoomsSummary);
        assert_eq!(
            parse(&["rooms", "find", "chunk", "30008", "30008"]),
            Command::FindChunk { x: 30008, z: 30008 }
        );
        assert_eq!(
            parse(&["rooms", "find", "connected_to", "1", "2", "3"]),
            Command::FindConnectedTo { pos: [1, 2, 3] }
        );
        let uuid = hyphenate_uuid(7);
        assert_eq!(
            parse(&["rooms", "find", "player", &uuid]),
            Command::FindPlayer { player: 7 }
        );
        assert_eq!(
            parse(&["rooms", "find", "chunk", "x", "1"]),
            Command::Unknown,
            "a chunk is two block coordinates"
        );
        assert_eq!(
            parse(&["rooms", "find", "connected_to", "1", "2"]),
            Command::Unknown,
            "a position is three coordinates"
        );
        assert_eq!(
            parse(&["rooms", "find", "player", "not-a-uuid"]),
            Command::Unknown,
            "a player is a UUID"
        );
        assert_eq!(parse(&["rooms", "find"]), Command::Unknown);
        assert_eq!(parse(&["rooms", "find", "wat"]), Command::Unknown);
    }

    #[test]
    fn a_teleport_line_is_the_deferred_console_command() {
        assert_eq!(
            teleport_line("minecraft:overworld", [103, 200, 303], 1),
            "execute in minecraft:overworld run tp \
             00000000-0000-0000-0000-000000000001 103.5 200 303.5"
        );
    }

    #[test]
    fn the_room_command_lines_parse() {
        assert_eq!(parse(&["eject"]), Command::Eject { target: None });
        let uuid = hyphenate_uuid(7);
        assert_eq!(parse(&["eject", &uuid]), Command::Eject { target: Some(7) });
        assert_eq!(parse(&["eject", "not-a-uuid"]), Command::Unknown);
        let rebind = parse(&["rebind", "1", "2", "3", "AAAA-BBBB-DDDD"]);
        let target = Command::Rebind {
            pos: [1, 2, 3],
            code: "AAAA-BBBB-DDDD".to_owned(),
        };
        assert_eq!(rebind, target);
        assert_eq!(
            parse(&["rebind", "1", "2", "3", "nonsense"]),
            Command::Unknown,
            "a rebind names a room code"
        );
        assert_eq!(
            parse(&["rebind", "1", "2", "x", "AAAA-BBBB-DDDD"]),
            Command::Unknown,
            "a rebind names a block position"
        );
        assert_eq!(
            parse(&["unbind", "1", "2", "3"]),
            Command::Unbind { pos: [1, 2, 3] }
        );
        assert_eq!(parse(&["unbind", "1", "2"]), Command::Unknown);
        assert_eq!(parse(&["eject", "1", "extra"]), Command::Unknown);
    }

    #[test]
    fn the_remaining_command_words_parse() {
        assert_eq!(
            parse(&["upgrades", "add", "compactmachines:tree_cutter"]),
            Command::UpgradesAdd {
                id: "compactmachines:tree_cutter".to_owned()
            }
        );
        assert_eq!(
            parse(&["upgrades", "remove", "compactmachines:chunk_loader"]),
            Command::UpgradesRemove {
                id: "compactmachines:chunk_loader".to_owned()
            }
        );
        assert_eq!(parse(&["upgrades"]), Command::Unknown);
        assert_eq!(parse(&["upgrades", "add"]), Command::Unknown);
        assert_eq!(parse(&["upgrades", "wat", "x"]), Command::Unknown);
        assert_eq!(
            parse(&["enable_basic_templates"]),
            Command::EnableBasicTemplates
        );
        assert_eq!(parse(&["enable-basic-templates"]), Command::Unknown);
    }

    #[test]
    fn uuid_hyphenation_is_vanillas() {
        assert_eq!(hyphenate_uuid(1), "00000000-0000-0000-0000-000000000001");
        assert_eq!(
            hyphenate_uuid(0x1234_5678_9abc_def0_1122_3344_5566_7788),
            "12345678-9abc-def0-1122-334455667788"
        );
        for uuid in [
            0,
            1,
            7,
            u128::MAX,
            0x1234_5678_9abc_def0_1122_3344_5566_7788,
        ] {
            assert_eq!(parse_uuid(&hyphenate_uuid(uuid)), Some(uuid), "{uuid}");
        }
        assert_eq!(parse_uuid("1234"), None);
        assert_eq!(parse_uuid("00000000-0000-0000-0000-00000000000G"), None);
        assert_eq!(parse_uuid("0000000-00000-0000-0000-000000000000"), None);
    }

    #[test]
    fn the_join_attachment_names_the_feet_room() {
        let room = Room {
            code: "ABCD-EFGH-JKLM".to_owned(),
            template: Template::Normal,
            site: [0, 0],
            built: true,
            owner: 0x1234_5678_9abc_def0_1122_3344_5566_7788,
            dim: "compactmachines:compact_world".to_owned(),
            entry: [0, 100, 0],
            spawn: None,
        };
        let info = RoomDebugInfo::from_room(&room);
        assert_eq!(info.code, "ABCD-EFGH-JKLM");
        assert_eq!(info.owner, 0x1234_5678_9abc_def0_1122_3344_5566_7788);
        assert!(info.is_set());
        assert!(
            !RoomDebugInfo::default().is_set(),
            "the jar's default is unset"
        );
    }

    #[test]
    fn a_level_join_attaches_the_room_at_the_arrival_and_nothing_outside_it() {
        let (store, code) = store_with_room(20, Template::Normal);
        let spawn = store.room_box(&code).expect("the room box").spawn();
        assert_eq!(
            store.join_attachment(spawn, "minecraft:overworld"),
            Some(RoomDebugInfo {
                code: code.clone(),
                owner: 42,
            }),
            "a join inside the room names it with its owner"
        );
        assert_eq!(
            store.join_attachment([spawn[0] + 4, spawn[1], spawn[2]], "minecraft:overworld"),
            None,
            "the shell is not the interior"
        );
        assert_eq!(
            store.join_attachment(spawn, "compactmachines:compact_world"),
            None,
            "another dimension is not the room's"
        );
    }

    #[test]
    fn only_a_non_player_outside_every_room_is_kept_out() {
        let (store, code) = store_with_room(20, Template::Normal);
        let spawn = store.room_box(&code).expect("the room box").spawn();
        let outside = [spawn[0] + 5, spawn[1], spawn[2]];
        assert!(
            !store.join_vetoes(spawn, "minecraft:overworld", false),
            "a mob inside the room joins"
        );
        assert!(
            store.join_vetoes(outside, "minecraft:overworld", false),
            "the shell is outside the interior"
        );
        assert!(
            store.join_vetoes(spawn, "compactmachines:compact_world", false),
            "another dimension holds no room at that position"
        );
        assert!(
            !store.join_vetoes(outside, "minecraft:overworld", true),
            "a player is attached to the room rather than kept out"
        );
    }

    #[test]
    fn a_mob_spawning_outside_every_room_is_cancelled() {
        let (store, code) = store_with_room(20, Template::Normal);
        let spawn = store.room_box(&code).expect("the room box").spawn();
        let outside = [spawn[0] + 5, spawn[1], spawn[2]];
        assert!(
            !store.spawn_vetoes(spawn, "minecraft:overworld"),
            "a mob spawning inside the room is not cancelled"
        );
        assert!(
            store.spawn_vetoes(outside, "minecraft:overworld"),
            "the shell is outside the interior"
        );
        assert!(
            store.spawn_vetoes(spawn, "compactmachines:compact_world"),
            "another dimension holds no room at that position"
        );
    }

    #[test]
    fn the_attachment_line_prints_an_owner_only_for_the_room_it_names() {
        let info = RoomDebugInfo {
            code: "ABCD-EFGH-JKLM".to_owned(),
            owner: 1,
        };
        assert_eq!(attachment_line(None, Some(&info)), None);
        assert_eq!(attachment_line(Some(""), Some(&info)), None);
        assert_eq!(
            attachment_line(Some("ABCD-EFGH-JKLM"), Some(&info)).as_deref(),
            Some("Attachment: room ABCD-EFGH-JKLM, owner 00000000-0000-0000-0000-000000000001")
        );
        assert_eq!(
            attachment_line(Some("ABCD-EFGH-JKLM"), None).as_deref(),
            Some("Attachment: room ABCD-EFGH-JKLM, owner unknown")
        );
        let other = RoomDebugInfo {
            code: "ZZZZ-YYYY-XXXX".to_owned(),
            owner: 2,
        };
        assert_eq!(
            attachment_line(Some("ABCD-EFGH-JKLM"), Some(&other)).as_deref(),
            Some("Attachment: room ABCD-EFGH-JKLM, owner unknown"),
            "another room's owner is never printed"
        );
    }

    #[test]
    fn a_room_code_is_recognised() {
        assert!(is_room_code("AAAA-BBBB-DDDD"));
        assert!(is_room_code("0123-4567-89AB"));
        assert!(!is_room_code("aaaa-bbbb-cccc"), "lower case is not a code");
        assert!(!is_room_code("AAAA-BBBB-CCC"));
        assert!(!is_room_code("AAAA-BBBB-DDDD "));
        assert!(!is_room_code("AAAA-BBBB-DDDE"), "E is not in the alphabet");
    }

    #[test]
    fn the_components_a_machine_can_carry_are_the_jars() {
        assert_eq!(ROOM_TEMPLATE_COMPONENT, "compactmachines:room_template");
        assert_eq!(ROOM_CODE_COMPONENT, "compactmachines:room_code");
        assert_eq!(MACHINE_COLOR_COMPONENT, "compactmachines:machine_color");
    }

    #[test]
    fn a_machine_forwards_its_custom_name_from_item_to_block_entity_to_drop() {
        // The jar reads `DataComponents.CUSTOM_NAME` off the placed stack, saves the same text
        // component under the BE's "CustomName" NBT key, and copies it back onto the drop.
        assert_eq!(CUSTOM_NAME_COMPONENT, "minecraft:custom_name");
        assert_eq!(CUSTOM_NAME_KEY, "CustomName");
        assert_ne!(CUSTOM_NAME_COMPONENT, CUSTOM_NAME_KEY);
    }

    const NEIGHBOURS: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
}

#[cfg(test)]
mod site_tests {
    use super::{Rng, RoomBox, Store, Template, site_center, site_is_free};

    fn air(_pos: [i32; 3]) -> bool {
        true
    }

    #[test]
    fn a_site_is_free_only_when_its_whole_box_is_air() {
        let room = RoomBox::new([10, 70, 10], [3, 3, 3]);
        assert!(site_is_free(room, air));
        // One player-placed block in the shell: the room must not overwrite it.
        let shell_pos = room.shell_blocks()[0];
        assert!(!site_is_free(room, |pos| pos != shell_pos));
        // One block in the interior: the arriving player would be enclosed.
        let interior_pos = [11, 71, 11];
        assert!(room.interior_contains(interior_pos));
        assert!(!site_is_free(room, |pos| pos != interior_pos));
    }

    #[test]
    fn an_occupied_site_is_moved_aside_and_only_the_room_moves() {
        let mut store = Store::new();
        let mut rng = Rng::new(11);
        let code = {
            let room = store.create_room(
                Template::Normal,
                7,
                [0, 64, 0],
                "minecraft:overworld",
                &mut rng,
            );
            room.code.clone()
        };
        let first = store.room(&code).expect("the room exists").site;
        let moved = store.relocate(&code).expect("a new site");
        assert_ne!(moved, first, "the room leaves the occupied site");
        assert_eq!(store.room(&code).expect("still there").site, moved);
        assert_eq!(
            store.room(&code).expect("still there").template,
            Template::Normal
        );
        assert!(
            !store.room(&code).expect("still there").built,
            "the shell is built again"
        );
        assert_eq!(
            site_center(moved),
            site_center(store.room(&code).unwrap().site)
        );
        assert_eq!(store.rooms_len(), 1, "no second room is made");
    }

    #[test]
    fn a_machine_declares_the_cow_bell_note_instrument() {
        // The jar's `Machines.java`: both machine blocks set
        // `.instrument(NoteBlockInstrument.COW_BELL)` alongside
        // `PushReaction.IGNORE`, so a note block standing on a machine plays
        // the cow bell. At the ee172b7 pin this is a content declaration
        // (`BlockProperties.instrument`), not a hook.
        let machine = include_str!("../data/compactmachines/horizon/block/machine.json");
        let new_machine = include_str!("../data/compactmachines/horizon/block/new_machine.json");
        assert!(
            machine.contains(r#""instrument": "COW_BELL""#),
            "machine.json must declare COW_BELL: {machine}"
        );
        assert!(
            new_machine.contains(r#""instrument": "COW_BELL""#),
            "new_machine.json must declare COW_BELL: {new_machine}"
        );
    }
}
