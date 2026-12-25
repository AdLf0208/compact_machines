#!/usr/bin/env bash
# In-game check for Compact Machines slice 1 (0.2.0 SDK package): the machine, its room and the PSD.
#
# The game must be one the launcher built with THIS package installed:
#
#   horizon-launcher native-build ports/compactmachines --instance <instance> --trust-native-code
#   GAME=<that instance's horizon-client> tools/e2e.sh
#
# The 0.1.0 script drove a `tools/horizon.py build` game with the retired `.hnmod` (and its
# embedded content file); that container no longer loads, so the package is installed by the
# launcher and the script only drives the scenario.
#
# The Overworld arena at y=100 (stone floor at y=99). Every mod command is
# typed with `ctl chat "/cmd"` because `ctl command` runs the console path and
# bypasses the typed `run_mod_command` hook.
#
# Default run:
#  - `/compactmachines give new compactmachines:normal` gives a new machine;
#  - placing it and using the PSD on it creates a room and moves the player to
#    the room's spawn: a 9x9x9 `solid_wall` shell with 7x7x7 of air;
#  - `ctl use-item` with the PSD inside teleports the player back to the
#    machine;
#  - a stone put in the first room's site makes the entry relocate the room *before*
#    the move: the player arrives in the built room elsewhere, the block that took the
#    site is intact, and the PSD exit still works (the review finding of 2026-11-18);
#  - a *bound* machine carried to the Nether enters the same compact-dimension room and the
#    exit returns the player to the Nether machine, not to the room's dimension;
#  - a machine crafted by a crafter from the tiny recipe's ingredients
#    (WWW/EPS/WWW, copper centre) is placed and enters a 3x3x3 room, proving the
#    recipe result's template component (the crafting table's grid cannot be
#    clicked at this pin; the crafter is the same 3x3 crafting grid);
#  - the same crafter leg runs once per remaining centre ingredient (iron, gold,
#    diamond, obsidian, netherite, diamond hoe, nether star) and each machine is
#    placed and entered, asserting its room size 5x5x5 through 45x45x45;
#  - a second machine from `compactmachines:tiny` makes a 5x5x5 shell (3x3x3
#    of air), so the jar's scaling numbers really scale;
#  - the registry file survives a relaunch and the room can be re-entered;
#  - five nested room entries are allowed (a machine placed inside each room is
#    clicked and entered, feet y <= 2 each (the room floor is y=1), a sixth machine placed inside the
#    fifth room is clicked and the player does not move (depth limit 5), and
#    five PSD uses leave the chain back to the first machine.
#  - the PSD's sneaking use inside a room moves that room's spawn: at a spot two
#    blocks off the centre, a non-sneaking use is the ordinary leave (the next
#    entry is the centre) while the same use with sneak held stays and sets the
#    spawn, so the next entry lands on that spot.
#  - the PSD's config is read from config/compactmachines.conf: with
#    `max_allowed_depth = 2` written before a relaunch, two nested entries are
#    allowed and a third machine click leaves the player in place (the default 5
#    was proven by the nesting phase), and a sneaking use still sets the spawn.
#  - `allow_loops = false` refuses a machine bound to the room the player is
#    already in: the click leaves the player in place and the entry history
#    stays 1; relaunched with `allow_loops = true`, the same click enters the
#    room again (entries 2) - the differential that proves the click reaches it.
#  - `allow_loops = false` also refuses a loop closed through an EARLIER room
#    (A -> B -> A), not just a re-entry of the current one: from room A a nested
#    machine enters a new room B, a machine bound to A placed inside B is
#    clicked and the player stays (entries stays 2); relaunched with
#    `allow_loops = true`, the same click moves the player into A (entries 3).
#
#  - every room lives in the port's own compact dimension
#    `compactmachines:compact_world` (a registered void level): from an Overworld
#    machine the arrival dimension is asserted, a wall and an interior air block
#    are probed, the store line carries the dimension, the PSD exit returns to the
#    Overworld machine, and after a relaunch `/compactmachines teleport <code>`
#    arrives there again.
#  - a room first opened from a machine in the Nether also lives in the compact
#    dimension, while its exit returns the player to the Nether machine.
#  - the compact level carries the jar's own dimension data: the 48-tall
#    machine_void_air layer (min_y 0, height 48, nothing at y=48), the machine
#    biome (execute if biome at the room, not plains), and the room grid
#    inside it (spawn y=1, shell floor y=0, ceiling y=8); the fixed time is
#    carried as the dimension type's flag (the numeric 18000 has no field at
#    this pin, so the day_time readback is recorded, not asserted).
#  - the farming template's declared floor block (minecraft:grass_block, the
#    only template with a floor in the jar) is under its room's spawn while the
#    normal room's same position is compactmachines:solid_wall (the
#    differential); the spawn stands on the floor.
#  - out-of-bounds damage in the compact level: in survival, a player inside the
#    room keeps their health, while one standing in the void filler outside it
#    takes no damage with `compactmachines:damage_oob` false and is hurt down to
#    half a heart (with nausea, slowness and blindness) with it on.
#  - out-of-bounds escape: a survival player found in the filler with
#    `compactmachines:allow_survival_oob` false is teleported to their respawn
#    point (set with /spawnpoint to a known Overworld spot), while a creative
#    player (allow_creative_oob true) and a survival player with the rule true
#    both stay in the filler (the two differentials).
#  - join-time escape (`PlayerEventHandler.onPlayerJoinedServer`, the jar's
#    other call site of the same handler): a player saved in the compact level
#    outside every room in a water column (not the filler, so the per-tick
#    handler cannot act) is escaped to the respawn point after a relaunch with
#    allow_survival_oob false, while a creative player and a survival player
#    with the rule true stay in the compact level after their own relaunches
#    (the two differentials).
#  - join-time room attachment (the same handler's other half): after a
#    relaunch inside a known room, `/compactmachines info` prints
#    `Attachment: room <code>, owner <uuid>` from the jar's player attachments
#    (the code names the room, the owner is the player's uuid), and a player
#    who joins outside every room carries none.
#  - the attachment's room entry/exit writes (the jar's RoomHelper): entering a
#    room (from a machine click, or nested) names it at once with no relaunch,
#    one exit names the room returned into, and the last exit leaves no
#    attachment line.
#  - the entry history reset on a dimension change out of the compact level
#    (the jar's RoomEventHandler.entityChangedDimensions ->
#    PlayerUtil.resetPlayerHistory): after entering a room (entries = 1 and one
#    hist line in the world file) a teleport inside the compact level keeps the
#    chain, while a teleport to the Overworld leaves entries = 0 and no hist
#    line for the player.
#  - the attachment follows a level join (the jar's RoomEventHandler.entityJoined):
#    a /tp into a room's interior, with no machine click and no relaunch, names
#    that room and its owner on the Attachment line, and a second /tp into
#    another room names the second.
#  - the non-player join veto (the same handler's else branch): a cow summoned
#    outside every room in the compact level is cancelled (count 0), while the
#    same summon inside a known room joins (count 1, the differential).
#  - the pre-spawn veto (the jar's RoomEventHandler.checkSpawn on
#    FinalizeSpawnEvent): a spawner outside every room in the compact level
#    spawns no cow (its spawn is cancelled before the mob exists), while the
#    same spawner inside a room spawns one (the differential).
#  - after_use = break with the damage_psd_on_exit rule on consumes the PSD on
#    a successful room exit, while the rule off (the jar's default) and
#    after_use = do_nothing both keep it (the differentials).
#  - the PSD's 25-tick cooldown is the pin's real item cooldown: right after an
#    exit `/compactmachines info` prints a running cooldown (from
#    has_item_cooldown/item_cooldown_percent), a machine click within it does
#    not move the player, and after it ends the readout is none and the same
#    click enters the room.
#  - the jar's room commands: `/compactmachines rebind <pos> <room>` points a
#    placed machine at another room (the click enters it), `/compactmachines
#    unbind <pos>` turns it back into an unbound machine (the next click makes
#    a fresh room), and `/compactmachines eject [player]` clears the entry
#    chain and sends the player to their respawn point, or the Overworld spawn
#    when they have none.
#  - the jar's `rooms` subcommands: with two rooms A and B, `rooms summary`
#    counts them, `rooms find chunk` names the room over a chunk and refuses an
#    empty one, `rooms find connected_to` names the room a bound machine opens
#    and refuses a non-machine position, and `rooms find player` names the room
#    the player's chunk is in, refused outside the compact dimension.
#  - the jar's player-target forms of `give` and `teleport`:
#    `give @s new <template>` gives the template machine, `give @s existing
#    <room>` a machine carrying that room, and `teleport @s <room>` enters it
#    (asserted by the info room line); an unknown room is refused without a
#    move, and a selector matching nobody online is refused by the dispatcher.
#  - the machine's piston push reaction: a piston aimed at a machine does not
#    move it (the jar's PushReaction.IGNORE, declared as IGNORE_ENTITY) while an
#    identical piston pushes a stone block one block east (the differential).
#  - the machine's block entity as a read source beside the world file: after a
#    machine's line is deleted from rooms.dat (and a relaunch), clicking it still
#    opens its room, because the code comes from the block entity's saved
#    compound - while a machine carrying nothing makes a fresh room and a tiny
#    machine whose pending line was deleted still makes a 3x3x3 room (the two
#    differentials).
#  - the machine's drop reads its block entity (the pin's block_drops, not
#    loot_drops): a machine broken in survival after its rooms.dat line was
#    deleted drops its item carrying the room code, a machine with its line
#    intact drops the same item, and a machine with no block data drops a plain
#    one carrying the jar's white colour default.
#  - the unbound machine's drop carries its template and colour too: a placed
#    tiny new_machine broken in survival drops a new_machine carrying
#    room_template compactmachines:tiny and machine_color #C95B13.
#  - a dye sets a machine's colour (the jar's tryDyingMachine): a red dye used
#    on a normal machine is consumed by exactly one in survival and the broken
#    machine's drop carries the dye's #B3312C instead of the template's
#    #FBF236, which the same machine without the dye keeps (the differential).
#  - the machine model's tint is driven by its colour (the jar's coloured
#    renderer): a red-dyed machine and an undyed one placed side by side draw
#    their tinted layers with those colours, and one offscreen frame's pixels
#    are asserted - the dyed machine's frame red (#B3312C family), the undyed
#    one's yellow (#FBF236 family) - beside the read-open image.
#  - the machine item model's tint is driven by its component (the same
#    renderer's item half, MachineColors.ITEM): a red-dyed machine item
#    (#B3312C) and a normal one (#FBF236) in the hotbar draw their icons with
#    those colours, and the hotbar band of one offscreen frame's pixels is
#    asserted beside the read-open image.
#  - a note block on a machine plays the cow bell (the jar's
#    NoteBlockInstrument.COW_BELL): the tuned note block on a new_machine reads
#    instrument=cow_bell while a stone control keeps basedrum.
#
# CONTROL_GAME=<a game built WITHOUT this package> adds the negative leg: the
# content ids must be unknown there, so the run is not vacuous.
# SELFTEST=1 inverts the note-instrument expectation (it expects the note block
# on new_machine to read the harp, the stone template's default) and must exit
# non-zero; its line carries "(selftest, must fail)", the marker the hosted
# SELFTEST leg looks for.
set -euo pipefail
export LC_ALL=C
# A `set -e` abort used to be silent (run 50476752575 ended with EXIT:1 and no
# FAIL line): name the exact line and command that aborted, so the next log
# says why.
trap 'status=$?; echo "ABORT: line $LINENO: $BASH_COMMAND (exit $status)" >&2' ERR

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/compactmachines
# The script's own folder: the hosted runner runs from its checkout, where
# CLONE's campaign path does not exist.
TOOLS=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
PIN_BIN=$CLONE/ports/_shared/bin/horizon-ee172b7
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
E2E_TMP=${E2E_TMP:-/tmp/opencode}
SHOT_DIR=${SHOT_DIR:-$E2E_TMP/shots}
SOCK=${SOCK:-${E2E_TMP:-/tmp/opencode}/compactmachines-e2e.sock}
# gh-slice's workflow adaptation renames the inverted-leg env to REGFILTER_SELFTEST=1
# (run 49666048621: the leg ran with SELFTEST unset and passed vacuously) — honour both.
SELFTEST=${SELFTEST:-${REGFILTER_SELFTEST:-0}}
KEEP=${KEEP:-0}
WORLD=CompactMachinesE2E
CONTROL_WORLD=CompactMachinesControl
# The level every room lives in (the port's own registered dimension). A tp that puts the
# player back inside a room at the room's own coordinates must target it, not the Overworld.
ROOM_DIM=compactmachines:compact_world
# A room's interior floor, i.e. its spawn's feet, inside the jar's 48-tall compact level
# (min_y 0, height 48): the shell floor is y=0 and the tallest (soaryn) shell reaches y=46.
ROOM_Y=1
ROOM_FLOOR_Y=$((ROOM_Y - 1))

[ -n "$GAME" ] && [ -x "$GAME" ] || {
    echo "missing launcher-built game: set GAME=<horizon-client built with this package>" >&2
    echo "  horizon-launcher native-build $PORT --instance <i> --trust-native-code" >&2
    exit 1
}
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

mkdir -p "$E2E_TMP"
SCRATCH=$(mktemp -d "$E2E_TMP/compactmachines-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
# What a failed leg leaves for the report: the action bar (the mod's own refusal
# lines), the newest rooms of every store with a server-side shell probe, and a
# longer server log.
diag_rooms() {
    local f line code sx sz cx cz
    ctl messages 20 2>/dev/null | jq -c '{actionbar, chat: (.chat[:6])}' >&2 || true
    for f in "$SCRATCH"/saves/*/compactmachines/rooms.dat; do
        [ -f "$f" ] || continue
        echo "-- store $f (newest rooms):" >&2
        grep '^room ' "$f" | tail -4 >&2
        line=$(grep '^room ' "$f" | tail -1)
        [ -n "$line" ] || continue
        code=$(awk '{print $2}' <<<"$line")
        sx=$(awk '{print $6}' <<<"$line")
        sz=$(awk '{print $7}' <<<"$line")
        cx=$((30000 + sx * 1024 + 8))
        cz=$((30000 + sz * 1024 + 8))
        # Every template puts its shell floor one below the interior's lowest layer.
        ctl command "execute in compactmachines:compact_world if block $cx $ROOM_FLOOR_Y $cz compactmachines:solid_wall run say DIAG_SHELL_$code" >&2 || true
        ctl command "execute in compactmachines:compact_world if block $cx $ROOM_Y $cz minecraft:air run say DIAG_AIR_$code" >&2 || true
    done
}
fail() { echo "FAIL: $*" >&2; diag_rooms; ctl logs --lines 300 >&2 || true; exit 1; }

# The player's feet, as "x y z" rounded down, from `ctl state`.
feet() {
    ctl state | jq -r '.player | "\(.position[0] | floor) \(.position[1] | floor) \(.position[2] | floor)"'
}
dimension() { ctl state | jq -r '.dimension // ""'; }
block_name() { ctl block "$1" "$2" "$3" | jq -r '.name // .block // "?"'; }
expect_block() { # expect_block X Y Z NAME
    local got
    got=$(block_name "$1" "$2" "$3")
    [ "$got" = "$4" ] || fail "expected $4 at $1,$2,$3; got $got"
    echo "  block($1,$2,$3) = $4: ok"
}

# Wait until the block at X Y Z is NAME (the shell is placed after arrival).
wait_block() { # wait_block X Y Z NAME
    local i got
    for i in $(seq 1 60); do
        got=$(block_name "$1" "$2" "$3")
        [ "$got" = "$4" ] && return 0
        ctl wait 5 >/dev/null
    done
    echo "last block($1,$2,$3) = $(block_name "$1" "$2" "$3")" >&2
    return 1
}

# wait_message PATTERN: wait until a chat line matches and print that line
# (a command's reply arrives a few ticks after the chat line is sent).
wait_message() {
    local i lines
    for i in $(seq 1 40); do
        lines=$(ctl messages 12 | jq -r '.chat[]?')
        if grep -q -- "$1" <<<"$lines"; then
            grep -m1 -- "$1" <<<"$lines"
            return 0
        fi
        ctl wait 2 >/dev/null || true
    done
    return 1
}

# wait_message_except PATTERN EXCLUDE: the newest line matching PATTERN that does not
# contain EXCLUDE. A stale line from an earlier room must not satisfy a deliberately
# wrong selftest expectation (or a later phase's real one).
wait_message_except() {
    local i line
    for i in $(seq 1 40); do
        line=$(ctl messages 12 | jq -r '.chat[]?' | grep -- "$1" | grep -v -- "$2" | tail -1)
        [ -n "$line" ] && { echo "$line"; return 0; }
        ctl wait 2 >/dev/null || true
    done
    return 1
}

# info_reply: run /compactmachines info after a unique chat marker and print only the
# lines of that reply (everything newer than the marker, up to and including the Device
# line). The marker keeps a stale Attachment line of an earlier reply out of an
# assertion made later. `ctl messages` lists chat newest first, so the buffer is
# reversed to read forward from the marker.
info_reply() {
    local mark="INFO-MARK-$RANDOM$RANDOM" i reply
    ctl command "say $mark" >/dev/null
    say "compactmachines info"
    for i in $(seq 1 40); do
        reply=$(ctl messages 60 | jq -r '.chat | reverse | .[]?' | awk -v m="$mark" 'index($0,m){f=1;next} f')
        if grep -q '^Device: ' <<<"$reply"; then
            printf '%s\n' "$reply" | sed '/^Device: /q'
            return 0
        fi
        ctl wait 2 >/dev/null || true
    done
    return 1
}

# reply_attachment REPLY: the room code an info reply's Attachment line names
# (nothing when the reply carries no attachment).
reply_attachment() {
    sed -n 's/^Attachment: room \([^,]*\), owner .*$/\1/p' <<<"$1" | tail -1
}

# The room code inside a line.
code_of() {
    grep -o '[0-9A-Z]\{4\}-[0-9A-Z]\{4\}-[0-9A-Z]\{4\}' <<<"$1" | tail -1
}

# Every room code an info line has already named. A later size assertion must be
# answered by a NEW room, never by a stale chat line from an earlier one (two
# templates can share a size, e.g. the normal room and a crafted normal).
SEEN_CODES=()
room_line() { # room_line WANT_SIZE: newest info line with " WANT_SIZE size room" for an unseen code
    local want=$1 i line code seen skip
    for i in $(seq 1 40); do
        while IFS= read -r line; do
            code=$(code_of "$line")
            [ -n "$code" ] || continue
            skip=0
            for seen in "${SEEN_CODES[@]:-}"; do
                [ "$code" = "$seen" ] && { skip=1; break; }
            done
            [ "$skip" = 0 ] && { printf '%s\n' "$line"; return 0; }
        done < <(ctl messages 12 | jq -r '.chat[]?' | grep -F -- " $want size room" | tac)
        ctl wait 2 >/dev/null || true
    done
    return 1
}

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch GAME [WORLD]
    local game=$1 world=${2:-$WORLD}
    rm -f "$SOCK"
    cd "$SCRATCH"
    # A launch that dies is silent under `set -e` (measured: run 50101228685 ended
    # right after the control leg with no message): print the game's own log first.
    "$CTL" --socket "$SOCK" launch \
        --game "$game" --world "$world" --seed 20261105 --creative --offscreen --wait \
        --resources "$RES" >/dev/null || {
        ctl logs --lines 120 >&2 || true
        tail -n 120 "$HORIZON_HOME/logs/latest.log" 2>/dev/null >&2 || true
        fail "the game did not launch: $game --world $world"
    }
    ctl wait-ready 120 || fail "the game never became ready: $game --world $world"
    ctl wait 40
}

# A stone floor and a clear volume in the Overworld.
# The floor goes in before the player arrives, so they stand on it (a player
# teleported into air falls to the terrain far below, out of reach).
arena() {
    ctl command "execute in minecraft:overworld run fill -8 99 -8 24 99 24 minecraft:stone"
    ctl command "execute in minecraft:overworld run fill -8 100 -8 24 110 24 minecraft:air"
    ctl command "execute in minecraft:overworld run tp @s 0.5 100 2.5"
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5
        if [ "$(ctl block 0 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the Overworld arena chunk never loaded"
    ctl command "execute in minecraft:overworld run kill @e[type=!player]"
    ctl wait 20
}

# CONTROL_GAME: a launcher-built game without this package. Both ids must be
# unknown there, so the content half of the run is not vacuous.
control_leg() {
    [ -n "$CONTROL_GAME" ] && [ -x "$CONTROL_GAME" ] || return 0
    echo "== control: a game built without this package =="
    launch "$CONTROL_GAME" "$CONTROL_WORLD"
    arena
    ctl command "item replace entity @s hotbar.0 with compactmachines:new_machine 1" >/dev/null || true
    ctl wait 4
    ctl inventory | jq -e --arg id "compactmachines:new_machine" \
        '[.hotbar[], .main[] | select(.item == $id)] | length == 0' >/dev/null \
        || fail "the control game has the machine item, so the package is installed there"
    ctl command "execute in minecraft:overworld run setblock 20 100 0 compactmachines:new_machine" >/dev/null || true
    ctl wait 4
    local name
    name=$(block_name 20 100 0)
    [ "$name" = "minecraft:air" ] || fail "the control game holds $name, so the block id was known"
    echo "  without the package: no machine item, the block stayed $name"
    ctl quit >/dev/null 2>&1 || true
    sleep 2
    rm -rf "$SCRATCH/saves/$CONTROL_WORLD" 2>/dev/null || true
}

# A machine placed at X Y Z from the hotbar, its id checked.
place_machine() { # place_machine X Y Z TEMPLATE
    # The harness's placement keeps the held stack, so clear any earlier
    # machine first: `select` takes the first matching slot and would place the
    # previous room's template again.
    ctl command "clear @s compactmachines:new_machine" >/dev/null || true
    ctl wait 4
    say "compactmachines give new compactmachines:$4"
    ctl wait 6
    ctl inventory | jq -e --arg id "compactmachines:new_machine" \
        '[.hotbar[], .main[] | select(.item == $id)] | length == 1' >/dev/null \
        || fail "expected exactly one new_machine after /compactmachines give new compactmachines:$4: $(ctl inventory | jq -c '{counts, hotbar, main}')"
    ctl select compactmachines:new_machine >/dev/null \
        || fail "the new_machine is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar, main}')"
    ctl wait 4
    # Stand next to the spot, as a player placing a block does.
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(($3 + 2)).5" >/dev/null
    ctl wait 4
    # `ctl place` needs a visible face: aim at the floor under the target.
    ctl look-at-block "$1" "$(($2 - 1))" "$3" up >/dev/null \
        || fail "cannot aim at the floor under $1,$2,$3"
    ctl wait 2
    ctl place "$1" "$2" "$3" >/dev/null || fail "cannot place the machine at $1,$2,$3"
    ctl wait 6
    expect_block "$1" "$2" "$3" "compactmachines:new_machine"
}

# Wait until the player has arrived in a room: the entry readies the room before it moves
# anyone, so the arrival comes a few ticks after the click (chunk generation included).
wait_arrival() {
    local i y
    for i in $(seq 1 120); do
        y=$(feet | cut -d' ' -f2)
        if [ "$y" -le 2 ]; then
            # The device's 25-tick cooldown starts at the click, so a PSD use right after the
            # arrival (which now comes a few ticks after the click: the room is readied first)
            # would be swallowed. Let it expire.
            ctl wait 30 >/dev/null
            return 0
        fi
        ctl wait 5 >/dev/null
    done
    echo "last feet: $(feet)" >&2
    return 1
}

# A fresh tiny new_machine placed at X Y Z from where the player currently stands
# (no teleport: used inside a room, where the player stands on its spawn).
place_here() { # place_here X Y Z
    local tx=$1 ty=$2 tz=$3
    ctl command "clear @s compactmachines:new_machine" >/dev/null || true
    ctl wait 4
    say "compactmachines give new compactmachines:tiny"
    ctl wait 6
    ctl inventory | jq -e --arg id "compactmachines:new_machine" \
        '[.hotbar[], .main[] | select(.item == $id)] | length == 1' >/dev/null \
        || fail "expected exactly one tiny new_machine inside the current room: $(ctl inventory | jq -c '{counts, hotbar, main}')"
    ctl select compactmachines:new_machine >/dev/null \
        || fail "the nested new_machine is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar, main}')"
    ctl wait 4
    ctl look-at-block "$tx" "$((ty - 1))" "$tz" up >/dev/null \
        || fail "cannot aim at the room floor under $tx,$ty,$tz"
    ctl wait 2
    ctl place "$tx" "$ty" "$tz" >/dev/null || fail "cannot place the nested machine at $tx,$ty,$tz"
    ctl wait 6
    expect_block "$tx" "$ty" "$tz" "compactmachines:new_machine"
}

# A machine bound to CODE placed at X Y Z from where the player currently stands.
place_bound_here() { # place_bound_here X Y Z CODE
    local tx=$1 ty=$2 tz=$3 code=$4
    ctl command "clear @s compactmachines:machine" >/dev/null || true
    ctl wait 4
    say "compactmachines give existing $code"
    # The give is a chat command and its reply can lag: poll for the item.
    for _ in $(seq 1 40); do
        ctl select compactmachines:machine >/dev/null 2>&1 && break
        ctl wait 5 >/dev/null
    done
    ctl select compactmachines:machine >/dev/null \
        || fail "no bound machine after /compactmachines give existing $code: $(ctl inventory | jq -c '{counts, hotbar, main}')"
    ctl wait 4
    ctl look-at-block "$tx" "$((ty - 1))" "$tz" up >/dev/null \
        || fail "cannot aim at the room floor under $tx,$ty,$tz"
    ctl wait 2
    ctl place "$tx" "$ty" "$tz" >/dev/null || fail "cannot place the bound machine at $tx,$ty,$tz"
    ctl wait 6
    expect_block "$tx" "$ty" "$tz" compactmachines:machine
}

# Wait until the player has arrived in a *different* room after a click made while
# already inside a room: both spawns are at the room floor y=1, so the moved feet are the signal.
wait_room_shift() { # wait_room_shift OLD_X OLD_Y OLD_Z
    local old="$1 $2 $3" i x y z
    for i in $(seq 1 160); do
        read -r x y z <<<"$(feet)"
        if [ "$x $y $z" != "$old" ] && [ "$y" -le 2 ]; then
            # Let the device's 25-tick cooldown expire, as wait_arrival does.
            ctl wait 30 >/dev/null
            return 0
        fi
        ctl wait 5 >/dev/null
    done
    echo "last feet: $(feet)" >&2
    return 1
}

# Use the PSD on the machine at X Y Z from the given standing spot, then wait
# for the arrival.
enter_room() { # enter_room MACHINE_X MACHINE_Y MACHINE_Z STAND_X STAND_Z
    local cx=$1 cy=$2 cz=$3 sx=$4 sz=$5
    ctl command "execute in minecraft:overworld run tp @s $sx.5 100 $sz.5"
    ctl wait 6
    give_psd
    ctl interact "$cx" "$cy" "$cz" >/dev/null || fail "the PSD click on $cx,$cy,$cz failed"
    wait_arrival || fail "the PSD click on $cx,$cy,$cz moved nobody into a room"
}

# The PSD is a one-item stack, so every give leaves another copy in a slot. Without the
# clear, a run with many room entries fills the hotbar and the next `/compactmachines give
# existing` machine lands in the main inventory, where `select` does not find it
# (measured: run 49854994463, "no bound machine after /compactmachines give existing").
give_psd() {
    ctl command "clear @s compactmachines:personal_shrinking_device" >/dev/null || true
    ctl wait 2
    ctl give compactmachines:personal_shrinking_device 1 >/dev/null \
        || fail "the harness could not give the PSD: $(ctl inventory | jq -c '{counts, hotbar}')"
    ctl wait 2
    ctl select compactmachines:personal_shrinking_device >/dev/null \
        || fail "the PSD is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar, main}')"
}

echo "== launch (Overworld arena, the package's own content) =="
control_leg
launch "$GAME"
arena
[ "$(dimension)" = "minecraft:overworld" ] || fail "the player is not in the Overworld"

echo "== the carried recipes load (26.3's ingredient shape: plain ids, # for tags) =="
# 0.2.0 shipped 1.21.1's `{"item": …}`/`{"tag": …}` ingredient objects, which 26.3's recipe
# decoder rejects ("invalid ingredient"), so no carried recipe could ever load. A recipe the
# game cannot parse is the "can never match at the target version" defect class.
recipe_reply=$(ctl command "recipe give @s compactmachines:new_machine_normal" 2>&1 | tr -d '\n')
echo "  recipe reply: $recipe_reply"
case "$recipe_reply" in
    *"Unknown recipe"*) fail "the carried machine recipe did not load: $recipe_reply" ;;
    *Unlocked*|*unlocked*) ;;
    *) fail "the recipe probe answered nothing recognisable: $recipe_reply" ;;
esac
# 0.2.3: every per-template machine recipe loads (the seven the jar carries
# beside normal; each differs in its centre ingredient and result components).
for tmpl in tiny small large giant colossal farming soaryn; do
    r=$(ctl command "recipe give @s compactmachines:new_machine_$tmpl" 2>&1 | tr -d '\n')
    echo "  recipe new_machine_$tmpl reply: $r"
    case "$r" in
        *"Unknown recipe"*) fail "the carried machine recipe new_machine_$tmpl did not load: $r" ;;
        *Unlocked*|*unlocked*) ;;
        *) fail "the recipe probe for new_machine_$tmpl answered nothing recognisable: $r" ;;
    esac
done
echo "  all 8 per-template machine recipes load: ok"

echo "== the review fix: a taken first site moves the room before the player is moved =="
# A fresh registry's first room sits on region 0, whose interior starts at 30005,1,30005.
# Put a stone inside that future room: the entry must validate the site and relocate the
# room *before* it moves the player (the old order teleported first, then discovered the
# occupied site, left the player at a destination that no longer belonged to a room, and the
# PSD could then refuse the trip back). The room lives in the compact dimension, so the
# stone goes there, and the read is server-side: `ctl block` answers from the client's
# chunks, and the client never receives a chunk 30,000 blocks from the player in another
# level.
FIRST_SITE_X=30008
FIRST_SITE_Z=30008
ctl command "execute in compactmachines:compact_world run forceload add $FIRST_SITE_X $FIRST_SITE_Z" >/dev/null
ctl wait 20
# `/execute if block … run say` is answered by the server, and the say line lands in
# the player's chat.
site_occupied() { # site_occupied MARKER -> true when the site still holds the stone
    local reply
    reply=$(ctl command "execute in compactmachines:compact_world if block 30005 $ROOM_Y 30005 minecraft:stone run say $1" 2>&1 | tr -d '\n')
    grep -q -- "$1" <<<"$reply"
}
# The forceloaded chunk may still be generating: write, then verify, bounded.
for _ in $(seq 1 20); do
    ctl command "execute in compactmachines:compact_world run setblock 30005 $ROOM_Y 30005 minecraft:stone" >/dev/null
    ctl wait 5
    site_occupied SITE_READY >/dev/null && break
done
site_occupied SITE_OCCUPIED_$RANDOM >/dev/null \
    || fail "the stone that takes the first room's site is not there, so the step proves nothing"

echo "== a new machine, a room of the jar's normal size (7x7x7) =="
place_machine 0 100 0 normal
say "compactmachines info"
outside=$(wait_message "not in a room") \
    || fail "/compactmachines info did not say the player is outside a room: $(ctl messages 8 | jq -c '.chat')"
echo "  info: $outside"
enter_room 0 100 0 0 2
read -r x y z <<<"$(feet)"
echo "  arrived at $x $y $z in $(dimension)"
[ "$(dimension)" = "compactmachines:compact_world" ] \
    || fail "the room is not in the compact dimension: $(dimension)"
[ "$y" -ge 0 ] && [ "$y" -le 2 ] || fail "arrived at y=$y, expected the room floor at y=$ROOM_Y"
# The occupied first site was abandoned *before* the move: the player is in another room,
# and the block that took the site is still there.
if [ "$x" = "$FIRST_SITE_X" ] && [ "$z" = "$FIRST_SITE_Z" ]; then
    fail "the room was not relocated before the move: the player arrived on the occupied site $x,$z"
fi
site_occupied SITE_KEPT_$RANDOM \
    && echo "  the occupied site still holds the stone" \
    || echo "  (the site's chunk has unloaded since; the arrival column is the proof)"
echo "  relocated off the occupied site to $x $z"
wait_block $((x + 4)) "$ROOM_Y" "$z" compactmachines:solid_wall || fail "no wall 4 blocks east of the spawn"
wait_block $((x + 3)) "$ROOM_Y" "$z" minecraft:air || fail "the interior 3 east of the spawn is not air"
wait_block "$x" "$ROOM_FLOOR_Y" "$z" compactmachines:solid_wall || fail "no floor under the spawn"
wait_block "$x" "$((ROOM_Y + 7))" "$z" compactmachines:solid_wall || fail "no ceiling 7 above the floor"
say "compactmachines info"
info_line=$(wait_message "7x7x7") \
    || fail "/compactmachines info gave no 7x7x7 room line: $(ctl messages 8 | jq -c '.chat')"
echo "  info: $info_line"
case "$info_line" in
    *"7x7x7"*) ;;
    *) fail "/compactmachines info did not name the 7x7x7 room: '$info_line'" ;;
esac
normal_code=$(code_of "$info_line")
echo "  normal room code: $normal_code"
SEEN_CODES+=("$normal_code")

echo "== the PSD inside the room leaves it, back at the machine =="
ctl use-item >/dev/null || fail "the PSD use in the room failed"
ctl wait 30
read -r x y z <<<"$(feet)"
echo "  left to $x $y $z"
[ "$(dimension)" = "minecraft:overworld" ] || fail "leaving the room left the Overworld"
[ "$y" -ge 99 ] && [ "$y" -le 102 ] || fail "left to y=$y, expected the machine at y=100"
[ "$x" -ge -2 ] && [ "$x" -le 2 ] || fail "left to x=$x, expected the machine at x=0"

echo "== a crafted tiny machine: the crafter runs the tiny recipe, and the item places a 3x3x3 room =="
# The recipe's own ingredients in the jar's shape (WWW/EPS/WWW, copper centre), not
# `/compactmachines give new`: the placed machine must carry the recipe result's
# room_template + machine_color components.
# MEASURED at this pin (runs 49775331450 / 49778849406): the crafting table's menu
# takes a shift-click quick-move into its grid (the wall lands in grid slot 1) but
# drops per-slot pickup clicks (a pickup on a grid slot changes nothing while the
# same click works on inventory slots), so the table's grid cannot be filled by
# clicks here. The crafter is the same 3x3 crafting grid with the same recipe
# matching, and its slots are set by command.
CRAFTX=12 CRAFTY=100 CRAFTZ=6
craft_machine() { # craft_machine TEMPLATE CENTRE: run that template's recipe in the crafter
    local tmpl=$1 centre=$2 i grid before after
    grid=(compactmachines:wall compactmachines:wall compactmachines:wall
          compactmachines:enlarging_module "$centre" compactmachines:shrinking_module
          compactmachines:wall compactmachines:wall compactmachines:wall)
    # Any machine left from an earlier craft would be selected first by `select`.
    ctl command "clear @s compactmachines:new_machine" >/dev/null
    ctl wait 4
    # A fresh crafter per recipe, and no redstone above it: a crafter crafts on the
    # rising edge only, so the block from the previous pulse must go first.
    ctl command "execute in minecraft:overworld run setblock $CRAFTX $((CRAFTY + 1)) $CRAFTZ minecraft:air" >/dev/null
    ctl command "execute in minecraft:overworld run setblock $CRAFTX $CRAFTY $CRAFTZ minecraft:crafter" >/dev/null
    ctl wait 6
    # WWW / EPS / WWW, row-major: container.0-8 is the crafter's grid.
    for i in 0 1 2 3 4 5 6 7 8; do
        ctl command "execute in minecraft:overworld run item replace block $CRAFTX $CRAFTY $CRAFTZ container.$i with ${grid[$i]}" >/dev/null
    done
    ctl wait 6
    before=$(ctl container $CRAFTX $CRAFTY $CRAFTZ | jq '[.slots[] | select(. != null)] | length')
    echo "  crafter grid before the pulse: $before item(s)"
    [ "$before" = 9 ] || fail "the crafter grid took $before of the 9 $tmpl recipe items"
    # A redstone block above is the rising edge the crafter crafts on.
    ctl command "execute in minecraft:overworld run setblock $CRAFTX $((CRAFTY + 1)) $CRAFTZ minecraft:redstone_block" >/dev/null
    ctl wait 30
    ctl command "execute in minecraft:overworld run tp @s 12.5 100 4.5" >/dev/null
    ctl wait 10
    ctl collect 8 >/dev/null || true
    ctl wait 10
    after=$(ctl container $CRAFTX $CRAFTY $CRAFTZ | jq '[.slots[] | select(. != null)] | length')
    echo "  crafter grid after the pulse: $after item(s)"
    [ "$after" = 0 ] || fail "the crafter grid still holds $after item(s) after the $tmpl craft"
    ctl inventory | jq -e --arg id compactmachines:new_machine --arg t "compactmachines:$tmpl" '
        [.hotbar[], .main[] | select(.item == $id)] as $m
        | ($m | length) == 1
          and (($m[0].components // "") | contains($t))' >/dev/null \
        || fail "the crafter's machine is not in the inventory with the $tmpl template: inv=$(ctl inventory | jq -c '{counts, hotbar, main}')"
    echo "  the crafter crafted the machine from the $tmpl recipe"
}

place_crafted() { # place_crafted X Z: the selected crafted machine at X,100,Z (cleared first)
    ctl command "execute in minecraft:overworld run setblock $1 100 $2 air" >/dev/null
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(($2 + 2)).5" >/dev/null
    ctl wait 4
    ctl look-at-block "$1" 99 "$2" up >/dev/null || fail "cannot aim at the floor under $1,100,$2"
    ctl wait 2
    ctl place "$1" 100 "$2" >/dev/null || fail "cannot place the crafted machine at $1,100,$2"
    ctl wait 6
    expect_block "$1" 100 "$2" compactmachines:new_machine
}

craft_machine tiny minecraft:copper_ingot
ctl select compactmachines:new_machine >/dev/null \
    || fail "the crafted machine is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar}')"
place_crafted 12 0
enter_room 12 100 0 12 2
read -r x y z <<<"$(feet)"
echo "  crafted tiny arrived at $x $y $z"
say "compactmachines info"
crafted_line=$(wait_message_except "3x3x3" "$normal_code") \
    || fail "/compactmachines info gave no 3x3x3 room line (other than the normal room) after entering the crafted machine: $(ctl messages 8 | jq -c '.chat')"
echo "  info: $crafted_line"
crafted_code=$(code_of "$crafted_line")
SEEN_CODES+=("$crafted_code")
ctl use-item >/dev/null || fail "the PSD use in the crafted room failed"
ctl wait 30

echo "== one crafted machine per centre tier: each template crafts, places and enters its own room size =="
# The seven templates 0.2.3 carried besides tiny's craft leg; each recipe differs only
# in its centre ingredient and result components, so each runs the same crafter leg and
# the room it creates is asserted by size. (The one SELFTEST=1 inversion is the OOB
# assertion at the end of the run.)
CRAFTED_ROOMS=""
for row in \
    "small|minecraft:iron_ingot|5x5x5|2" \
    "normal|minecraft:gold_ingot|7x7x7|3" \
    "large|minecraft:diamond|9x9x9|4" \
    "giant|minecraft:obsidian|11x11x11|5" \
    "colossal|minecraft:netherite_ingot|13x13x13|6" \
    "farming|minecraft:diamond_hoe|21x11x21|10" \
    "soaryn|minecraft:nether_star|45x45x45|22"; do
    IFS='|' read -r tmpl centre want half <<<"$row"
    echo "== $tmpl: craft, place, enter ($want) =="
    craft_machine "$tmpl" "$centre"
    ctl select compactmachines:new_machine >/dev/null \
        || fail "the crafted $tmpl machine is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar}')"
    place_crafted 12 0
    enter_room 12 100 0 12 2
    read -r x y z <<<"$(feet)"
    echo "  $tmpl arrived at $x $y $z"
    wait_block $((x + half + 1)) "$ROOM_Y" "$z" compactmachines:solid_wall \
        || fail "no $tmpl wall at $((x + half + 1)),$ROOM_Y,$z"
    wait_block $((x + 1)) "$ROOM_Y" "$z" minecraft:air \
        || fail "the $tmpl interior at $((x + 1)),$ROOM_Y,$z is not air"
    say "compactmachines info"
    line=$(room_line "$want") \
        || fail "/compactmachines info gave no $want room line after entering the crafted $tmpl machine: $(ctl messages 8 | jq -c '.chat')"
    echo "  info: $line"
    code=$(code_of "$line")
    SEEN_CODES+=("$code")
    CRAFTED_ROOMS="$CRAFTED_ROOMS $code:$tmpl"
    if [ "$tmpl" = soaryn ]; then
        # One rendered frame of the largest room; the workflow exports SHOT_DIR as the
        # e2e-shots artifact and the agent read-opens it (verdict + sha256 recorded as
        # text, the PNG deleted afterwards).
        mkdir -p "$SHOT_DIR"
        ctl screenshot "$SHOT_DIR/compactmachines-soaryn-room.png" >/dev/null \
            || fail "the soaryn room screenshot failed"
        echo "  screenshot: $SHOT_DIR/compactmachines-soaryn-room.png"
    fi
    ctl use-item >/dev/null || fail "the PSD use in the $tmpl room failed"
    ctl wait 30
done

echo "== a second machine, a room of the jar's tiny size (3x3x3) =="
place_machine 6 100 0 tiny
enter_room 6 100 0 6 2
read -r x y z <<<"$(feet)"
echo "  tiny arrived at $x $y $z"
# A 3x3x3 interior centred on the spawn is air at +1 and wall at +2.
tiny_air=$((x + 1))
tiny_wall=$((x + 2))
wait_block "$tiny_wall" "$ROOM_Y" "$z" compactmachines:solid_wall \
    || fail "no tiny wall at $tiny_wall,$ROOM_Y,$z"
wait_block "$tiny_air" "$ROOM_Y" "$z" minecraft:air \
    || fail "the tiny interior at $tiny_air,$ROOM_Y,$z is not air"
say "compactmachines info"
tiny_line=$(wait_message_except "3x3x3" "$crafted_code") \
    || fail "/compactmachines info gave no 3x3x3 room line: $(ctl messages 8 | jq -c '.chat')"
echo "  info: $tiny_line"
case "$tiny_line" in
    *"3x3x3"*) ;;
    *) fail "/compactmachines info did not name the 3x3x3 room: '$tiny_line'" ;;
esac
tiny_code=$(code_of "$tiny_line")
ctl use-item >/dev/null || fail "the PSD use in the tiny room failed"
ctl wait 30

echo "== the review fix: a bound machine carried to the Nether returns the player there =="
# The room lives in the compact dimension (it was made when the machine was first
# clicked in the Overworld); a *bound* machine
# placed in the Nether must still take the player into that room and bring them back to the
# Nether at the machine — the old entry recorded the room's dimension with the player's
# origin coordinates, so the exit sent them to those coordinates in the wrong world.
ctl command "execute in minecraft:the_nether run forceload add 0 0" >/dev/null
ctl wait 20
ctl command "execute in minecraft:the_nether run fill -2 69 -2 2 69 2 minecraft:netherrack" >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_nether run fill -2 70 -2 2 72 2 minecraft:air" >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_nether run tp @s 0.5 70 2.5" >/dev/null
ctl wait 20
[ "$(dimension)" = "minecraft:the_nether" ] || fail "the player did not reach the Nether: $(dimension)"
ctl command "execute in minecraft:the_nether run kill @e[type=!minecraft:player]" >/dev/null
say "compactmachines give existing $normal_code"
ctl wait 6
ctl select compactmachines:machine >/dev/null \
    || fail "no bound machine after /compactmachines give existing"
ctl wait 4
ctl look-at-block 0 69 0 up >/dev/null || fail "cannot aim at the Nether floor"
ctl place 0 70 0 >/dev/null || fail "cannot place the bound machine in the Nether"
ctl wait 6
expect_block 0 70 0 compactmachines:machine
give_psd
ctl interact 0 70 0 >/dev/null || fail "the PSD click on the Nether machine failed"
wait_arrival || fail "the Nether machine did not move the player into its room"
read -r x y z <<<"$(feet)"
echo "  entered from the Nether into $x $y $z ($(dimension))"
[ "$(dimension)" = "compactmachines:compact_world" ] \
    || fail "the room is not in the compact dimension: $(dimension)"
wait_block $((x + 4)) "$ROOM_Y" "$z" compactmachines:solid_wall || fail "the room was not (re)built"
ctl use-item >/dev/null || fail "the PSD use inside the room failed"
for _ in $(seq 1 60); do
    read -r x y z <<<"$(feet)"
    [ "$y" -gt 2 ] && break
    ctl wait 5 >/dev/null
done
echo "  left to $x $y $z in $(dimension)"
[ "$(dimension)" = "minecraft:the_nether" ] \
    || fail "the exit sent the player to $(dimension), not back to the Nether"
[ "$x" -ge -2 ] && [ "$x" -le 2 ] || fail "the exit sent the player to x=$x, expected the machine"
[ "$z" -ge -2 ] && [ "$z" -le 2 ] || fail "the exit sent the player to z=$z, expected the machine"
ctl command "execute in minecraft:the_nether run forceload remove 0 0" >/dev/null 2>&1 || true
ctl command "execute in minecraft:overworld run tp @s 0.5 100 2.5" >/dev/null
ctl wait 20

echo "== the registry survives a relaunch, and a room can be re-entered =="
ctl wait 40
STORE="$SCRATCH/saves/$WORLD/compactmachines/rooms.dat"
[ -s "$STORE" ] || fail "missing room registry $STORE"
rooms=$(grep -c '^room ' "$STORE" || true)
echo "  store: $rooms rooms, codes $(grep '^room ' "$STORE" | awk '{print $2}' | tr '\n' ' ')"
[ "$rooms" = 10 ] || fail "the store holds $rooms rooms, expected 10"
grep -q "room $normal_code normal 1" "$STORE" || fail "the normal room is not in the store as built"
grep -q "room $tiny_code tiny 1" "$STORE" || fail "the tiny room is not in the store as built"
grep -q "room $crafted_code tiny 1" "$STORE" || fail "the crafted machine's room is not in the store as built"
for pair in $CRAFTED_ROOMS; do
    room_code=${pair%%:*} room_tmpl=${pair##*:}
    grep -q "room $room_code $room_tmpl 1" "$STORE" \
        || fail "the crafted $room_tmpl room $room_code is not in the store as built"
done
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME"
arena
say "compactmachines rooms"
rooms_line=$(wait_message "Number of registered rooms") \
    || fail "after relaunch /compactmachines rooms gave no count: $(ctl messages 8 | jq -c '.chat')"
echo "  after relaunch: $rooms_line"
case "$rooms_line" in
    *": 10"*) ;;
    *) fail "after relaunch the registry does not hold 10 rooms: '$rooms_line'" ;;
esac
say "compactmachines teleport $tiny_code"
ctl wait 40
read -r x y z <<<"$(feet)"
echo "  re-entered the tiny room at $x $y $z"
[ "$y" -ge 0 ] && [ "$y" -le 2 ] || fail "re-entry arrived at y=$y, expected the room floor"
wait_block $((x + 2)) "$ROOM_Y" "$z" compactmachines:solid_wall || fail "the tiny room was not rebuilt"
ctl use-item >/dev/null || fail "the PSD use after the relaunch failed"
ctl wait 30

echo "== the nesting depth limit (5): five nested entries, the sixth click leaves the player in place, the chain exits back =="
# Start from the Overworld with an empty entry history (the relaunch re-entry above was left).
[ "$(dimension)" = "minecraft:overworld" ] || fail "the nesting phase did not start in the Overworld: $(dimension)"
read -r x y z <<<"$(feet)"
[ "$y" -gt 2 ] || fail "the player is still inside a room before the nesting phase (feet $x $y $z)"
NEST_CHAIN=()
place_machine 18 100 0 tiny
enter_room 18 100 0 18 2
read -r x y z <<<"$(feet)"
[ "$y" -le 2 ] || fail "nesting depth 1 arrived at y=$y, expected a room spawn"
echo "  nesting depth 1: entered at $x $y $z"
NEST_CHAIN+=("$x $y $z")
for depth in 2 3 4 5; do
    echo "== nesting depth $depth: place a machine inside the current room and click it =="
    tx=$((x + 1)) ty=$y tz=$z
    place_here "$tx" "$ty" "$tz"
    old_x=$x old_y=$y old_z=$z
    give_psd
    ctl interact "$tx" "$ty" "$tz" >/dev/null || fail "the PSD click on the depth-$depth nested machine failed"
    wait_room_shift "$old_x" "$old_y" "$old_z" \
        || fail "the depth-$depth nested click did not move the player from $old_x $old_y $old_z into a new room"
    read -r x y z <<<"$(feet)"
    [ "$y" -le 2 ] || fail "nesting depth $depth arrived at y=$y, expected a room spawn"
    echo "  nesting depth $depth: entered at $x $y $z"
    NEST_CHAIN+=("$x $y $z")
done
echo "== a sixth machine inside the fifth room: the click is refused and the player does not move =="
tx=$((x + 1)) ty=$y tz=$z
place_here "$tx" "$ty" "$tz"
give_psd
before=$(feet)
ctl interact "$tx" "$ty" "$tz" >/dev/null || fail "the PSD click on the sixth nested machine failed"
ctl wait 40
after=$(feet)
[ "$after" = "$before" ] \
    || fail "the sixth nested machine click moved the player from '$before' to '$after'; the depth limit 5 was not enforced"
echo "  sixth nested click: player stayed at $before (depth limit held)"
echo "== leaving the chain: five PSD uses pop the five entries back to the first machine =="
for step in 5 4 3 2 1; do
    # Aim at the ceiling: a use aimed at a machine is a machine click (enter, refused at the
    # depth limit), not the PSD's air use that leaves. The solid_wall ceiling has no use hook,
    # so the item use still runs (measured: run 49879246509, the first leave was swallowed by
    # the sixth machine under the crosshair and the player stayed).
    ctl look 0 -90 >/dev/null
    ctl use-item >/dev/null || fail "the PSD use leaving nested depth $step failed"
    ctl wait 30
    read -r x y z <<<"$(feet)"
    if [ "$step" -gt 1 ]; then
        want="${NEST_CHAIN[$((step - 2))]}"
        [ "$x $y $z" = "$want" ] \
            || fail "leaving nested depth $step landed at $x $y $z, expected room $((step - 1)) spawn $want"
        echo "  left depth $step to room $((step - 1)) spawn $x $y $z"
    else
        [ "$(dimension)" = "minecraft:overworld" ] \
            || fail "leaving the first room landed in $(dimension), not the Overworld"
        [ "$x" = 18 ] && [ "$y" = 100 ] && [ "$z" = 2 ] \
            || fail "leaving the chain landed at $x $y $z, expected the first machine's click spot 18 100 2"
        expect_block 18 100 0 compactmachines:machine
        echo "  left depth 1 back at the first machine at $x $y $z"
    fi
done

echo "== the PSD's sneaking use moves the room spawn, and the next entry arrives there =="
# The gap row (notes.md): the room had one spawn, its centre, and the PSD's
# sneak-use was not special-cased. Upstream's PSD sets the room spawn when used
# while sneaking. A `normal` room (7x7x7) is wide enough for a spot two blocks
# off the centre to stay inside the interior.
place_machine 22 100 0 normal
enter_room 22 100 0 22 2
read -r cx cy cz <<<"$(feet)"
echo "  arrived at the centre $cx $cy $cz"
SPOT_X=$((cx + 2))
SPOT_Y=$cy
SPOT_Z=$cz
# Differential: a NON-sneaking use at that spot is the ordinary leave, so the
# next entry must still arrive at the centre.
ctl command "execute in $ROOM_DIM run tp @s $SPOT_X.5 $SPOT_Y $SPOT_Z.5" >/dev/null
ctl wait 6
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use at the off-centre spot failed"
ctl wait 30
read -r x y z <<<"$(feet)"
echo "  a non-sneak use left the room to $x $y $z"
[ "$y" -gt 2 ] || fail "a non-sneak PSD use inside the room did not leave it (feet $x $y $z)"
enter_room 22 100 0 22 2
read -r x y z <<<"$(feet)"
[ "$x $y $z" = "$cx $cy $cz" ] \
    || fail "after a non-sneak use the room spawn moved: arrived $x $y $z, expected the centre $cx $cy $cz"
echo "  re-entered at the centre $x $y $z (the non-sneak use did not move it)"
# The same use with sneak held sets the room's spawn instead of leaving.
ctl command "execute in $ROOM_DIM run tp @s $SPOT_X.5 $SPOT_Y $SPOT_Z.5" >/dev/null
ctl wait 6
ctl look 0 -90 >/dev/null
ctl key shift down >/dev/null
ctl wait 5
ctl use-item >/dev/null || fail "the sneaking PSD use failed"
ctl key shift up >/dev/null
ctl wait 10
read -r x y z <<<"$(feet)"
[ "$x $y $z" = "$SPOT_X $SPOT_Y $SPOT_Z" ] \
    || fail "the sneaking PSD use moved the player to $x $y $z; it must stay and set the spawn at $SPOT_X $SPOT_Y $SPOT_Z"
wait_message "spawn" >/dev/null \
    || fail "the sneaking use did not say the spawn was set: $(ctl messages 8 | jq -c '.chat')"
echo "  spawn set at $SPOT_X $SPOT_Y $SPOT_Z while standing there"
# Leave (non-sneak) and come back: the arrival is the spawn that was set.
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving the room after setting its spawn failed"
ctl wait 30
enter_room 22 100 0 22 2
read -r x y z <<<"$(feet)"
[ "$x $y $z" = "$SPOT_X $SPOT_Y $SPOT_Z" ] \
    || fail "the re-entry did not land on the spawn the sneaking use set: $x $y $z != $SPOT_X $SPOT_Y $SPOT_Z"
echo "  re-entered at the set spawn $x $y $z"

echo "== the PSD's config is read from config/: max_allowed_depth = 2 caps the nesting =="
# The jar's ShrinkingDeviceConfiguration defaults (max_allowed_depth 5, allow_loops
# true, after_use do_nothing) were hard-coded as MAX_ENTRY_DEPTH. The pin has a
# config dir (API 26), so the port reads config/compactmachines.conf at world open.
# Written now, then a relaunch: the first launch of this run predates the file.
mkdir -p "$SCRATCH/config"
cat > "$SCRATCH/config/compactmachines.conf" <<'CONF'
# The PSD's options (the jar's ShrinkingDeviceConfiguration).
max_allowed_depth = 2
allow_loops = true
after_use = do_nothing
CONF
echo "  wrote $SCRATCH/config/compactmachines.conf (max_allowed_depth = 2)"
# Read at world open: relaunch so the file applies to this session. A fresh
# world, so the entry history is empty by construction and the depth counted
# below is exactly this phase's (the earlier phases leave history behind).
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesConfig
arena

place_machine 20 100 0 tiny
enter_room 20 100 0 20 2
read -r x y z <<<"$(feet)"
[ "$y" -le 2 ] || fail "config nesting depth 1 arrived at y=$y, expected a room spawn"
echo "  config nesting depth 1: entered at $x $y $z"
# The readout proves the config file was read (a default run would print 5), and
# that exactly one entry is in the history at depth 1.
say "compactmachines info"
device_line=$(wait_message "Device: max_allowed_depth") \
    || fail "/compactmachines info gave no device line: $(ctl messages 8 | jq -c '.chat')"
echo "  info: $device_line"
case "$device_line" in
    *"max_allowed_depth = 2"*) ;;
    *) fail "/compactmachines info did not read max_allowed_depth = 2 from the config: '$device_line'" ;;
esac
case "$device_line" in
    *"entries = 1"*) ;;
    *) fail "expected one entry in the history at depth 1: '$device_line'" ;;
esac
CONFIG_STORE="$SCRATCH/saves/CompactMachinesConfig/compactmachines/rooms.dat"
hist_count() {
    local n
    n=$(grep -c '^hist ' "$CONFIG_STORE" 2>/dev/null || true)
    echo "${n:-0}"
}
echo "  persisted history after one entry: $(hist_count) line(s)"
tx=$((x + 1)) ty=$y tz=$z
place_here "$tx" "$ty" "$tz"
old_x=$x old_y=$y old_z=$z
give_psd
ctl interact "$tx" "$ty" "$tz" >/dev/null || fail "the PSD click on the depth-2 nested machine failed"
wait_room_shift "$old_x" "$old_y" "$old_z" \
    || fail "the depth-2 nested click did not move the player from $old_x $old_y $old_z; max_allowed_depth = 2 must allow the second room"
read -r x y z <<<"$(feet)"
echo "  config nesting depth 2: entered at $x $y $z"
echo "  persisted history after two entries: $(hist_count) line(s)"
# The third click: the config's limit is 2, so the player must not move (the
# default 5 was proven by the nesting phase above).
tx=$((x - 1)) ty=$y tz=$z
place_here "$tx" "$ty" "$tz"
give_psd
before=$(feet)
ctl interact "$tx" "$ty" "$tz" >/dev/null || fail "the PSD click on the third nested machine failed"
# Watch for a move (a refusal may still prepare a room for a while): fail as
# soon as the feet change, and read "no move" only after the full window.
moved=0
for _ in $(seq 1 40); do
    ctl wait 5 >/dev/null
    [ "$(feet)" != "$before" ] && { moved=1; break; }
done
after=$(feet)
[ "$moved" = 0 ] \
    || fail "the third nested machine click moved the player from '$before' to '$after'; max_allowed_depth = 2 from config/compactmachines.conf was not enforced"
echo "  third nested click: player stayed at $before (the config's depth limit 2 held)"

echo "== the config does not disturb the PSD's sneak set-spawn =="
# Stand one block off the tiny room's centre, set the spawn there, then leave
# and re-enter the chain: the second room's arrival is that spot, not its centre.
SET_X=$((x + 1)) SET_Y=$y SET_Z=$z
ctl command "execute in $ROOM_DIM run tp @s $SET_X.5 $SET_Y $SET_Z.5" >/dev/null
ctl wait 6
ctl look 0 -90 >/dev/null
ctl key shift down >/dev/null
ctl wait 5
ctl use-item >/dev/null || fail "the sneaking PSD use with the config loaded failed"
ctl key shift up >/dev/null
ctl wait 10
wait_message "New spawn point set" >/dev/null \
    || fail "the sneaking use did not say the spawn was set: $(ctl messages 8 | jq -c '.chat')"
echo "  spawn set at $SET_X $SET_Y $SET_Z with max_allowed_depth = 2 loaded"
for step in 2 1; do
    ctl look 0 -90 >/dev/null
    ctl use-item >/dev/null || fail "the PSD use leaving config depth $step failed"
    ctl wait 30
done
read -r x y z <<<"$(feet)"
[ "$y" -gt 2 ] || fail "the chain exit left the player inside a room (feet $x $y $z)"
give_psd
ctl interact 20 100 0 >/dev/null || fail "the PSD click re-entering the first machine failed"
wait_arrival || fail "the first machine did not re-enter the chain"
read -r ax ay az <<<"$(feet)"
give_psd
ctl interact $((ax + 1)) $ay $az >/dev/null || fail "the PSD click re-entering the second machine failed"
wait_room_shift "$ax" "$ay" "$az" || fail "the second machine did not move the player into its room"
read -r x y z <<<"$(feet)"
[ "$x $y $z" = "$SET_X $SET_Y $SET_Z" ] \
    || fail "the re-entry arrived at $x $y $z, expected the spawn set with the config loaded $SET_X $SET_Y $SET_Z"
echo "  re-entered the second room at the spawn set with the config loaded: $x $y $z"

echo "== the PSD's config: allow_loops = false refuses a room already in the entry chain =="
# The coverage row was `allow_loops -> tested (unit)`: the store refuses a loop,
# but no in-game leg had shown it. A fresh world, so the entry history is empty
# by construction: enter room A, place a machine bound to A inside it, and click
# that machine - the click must leave the player in place. Then relaunch with
# allow_loops = true: the same click must enter the room again (the differential
# that proves the click reaches the machine, so the refusal was the rule).
cat > "$SCRATCH/config/compactmachines.conf" <<'CONF'
# The PSD's options (the jar's ShrinkingDeviceConfiguration).
max_allowed_depth = 5
allow_loops = false
after_use = do_nothing
CONF
echo "  wrote $SCRATCH/config/compactmachines.conf (allow_loops = false, depth 5)"
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesLoops
arena
LOOP_STORE="$SCRATCH/saves/CompactMachinesLoops/compactmachines/rooms.dat"
loop_hist_count() {
    local n
    n=$(grep -c '^hist ' "$LOOP_STORE" 2>/dev/null || true)
    echo "${n:-0}"
}
# The store is written at most once a second and the server's chat replies can
# lag a command by seconds on the hosted runner: poll, bounded, instead of
# reading once.
wait_hist() { # wait_hist N
    local i
    for i in $(seq 1 60); do
        [ "$(loop_hist_count)" = "$1" ] && return 0
        ctl wait 10 >/dev/null || true
    done
    return 1
}
# The newest Device line matching REGEX, polled up to ~20 s. Same loop shape as
# wait_message (an `if` and a guarded wait), so a non-match never trips `set -e`.
device_line_matching() { # device_line_matching REGEX
    local i line
    for i in $(seq 1 200); do
        line=$(ctl messages 20 | jq -r '.chat[]?' | grep "Device: max_allowed_depth" | tail -1 || true)
        if grep -q -- "$1" <<<"$line"; then
            echo "$line"
            return 0
        fi
        ctl wait 2 >/dev/null || true
    done
    return 1
}
# The server log's own copy of a reply. `ctl messages` is the client chat window
# and can lag or scroll past a line on the hosted runner (measured: the entries
# readout of an allowed loop was in the server log seconds before the window
# showed it), while the log keeps every line. Polls up to ~20 s.
wait_server_log() { # wait_server_log REGEX
    local i
    for i in $(seq 1 60); do
        if ctl logs --lines 300 2>/dev/null | grep -q -- "$1"; then
            ctl logs --lines 300 2>/dev/null | grep -- "$1" | tail -1
            return 0
        fi
        ctl wait 10 >/dev/null || true
    done
    return 1
}

place_machine 24 100 0 normal
enter_room 24 100 0 24 2
read -r x y z <<<"$(feet)"
AX=$x AY=$y AZ=$z
echo "  entered room A at $AX $AY $AZ"
say "compactmachines info"
device_line=$(device_line_matching 'allow_loops = false') \
    || fail "the device line did not read allow_loops = false: $(ctl messages 20 | jq -c '.chat')"
echo "  info: $device_line"
case "$device_line" in
    *"entries = 1"*) ;;
    *) fail "expected one entry after entering room A: '$device_line'" ;;
esac
# The room's code from the store: the code is plumbing and the chat line can
# lag, while the store is what the game itself reads back.
for _ in $(seq 1 60); do
    LOOP_CODE=$(grep '^room ' "$LOOP_STORE" 2>/dev/null | awk '{print $2}' | head -1 || true)
    [ -n "$LOOP_CODE" ] && break
    ctl wait 10 >/dev/null
done
[ -n "$LOOP_CODE" ] || fail "no room code in $LOOP_STORE"
echo "  room A: $LOOP_CODE"
echo "  persisted history after one entry: $(loop_hist_count) line(s)"

BX=$((AX + 1)) BY=$AY BZ=$AZ
place_bound_here "$BX" "$BY" "$BZ" "$LOOP_CODE"
# Stand one block off the spawn so a successful entry is a visible move.
STAND_Z=$((AZ + 1))
ctl command "execute in $ROOM_DIM run tp @s $AX.5 $AY $STAND_Z.5" >/dev/null
ctl wait 6
give_psd
before=$(feet)
ctl interact "$BX" "$BY" "$BZ" >/dev/null || fail "the PSD click on the bound machine failed"
# Watch for a move (a refusal may still prepare a room for a while): fail as
# soon as the feet change, and read "no move" only after the full window.
moved=0
for _ in $(seq 1 40); do
    ctl wait 5 >/dev/null
    [ "$(feet)" != "$before" ] && { moved=1; break; }
done
after=$(feet)
[ "$moved" = 0 ] \
    || fail "the click on a machine bound to the room the player is in moved the player from '$before' to '$after'; allow_loops = false was not enforced"
echo "  loop click: player stayed at $before (allow_loops = false held)"
# The readout and the world file still hold exactly one entry. The device line
# can only be trusted once a *new* reply is the newest one, and the entries text
# is identical to the earlier line, so the world file (written from the same
# store) is the durable assertion; the readout is printed for the record.
ctl wait 20
say "compactmachines info"
wait_hist 1 \
    || fail "the world file holds $(loop_hist_count) history line(s) after the refused loop, expected 1"
device_line=$(ctl messages 20 | jq -r '.chat[]?' | grep "Device: max_allowed_depth" | tail -1 || true)
echo "  info: $device_line"
case "$device_line" in
    *"entries = 1"*) ;;
    *) fail "the refused loop changed the entry history: '$device_line'" ;;
esac

# The differential: the same click, with allow_loops = true, must enter the room again.
cat > "$SCRATCH/config/compactmachines.conf" <<'CONF'
# The PSD's options (the jar's ShrinkingDeviceConfiguration).
max_allowed_depth = 5
allow_loops = true
after_use = do_nothing
CONF
echo "  rewrote the config with allow_loops = true"
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesLoops
read -r x y z <<<"$(feet)"
if [ "$x $y $z" != "$AX $AY $STAND_Z" ]; then
    # The click is what is under test, not whether a relaunch restores the exact
    # feet: say so and stand at the click spot again (the entry history is what
    # the relaunch had to keep, and the next assertion checks it).
    echo "  (the relaunch restored $x $y $z, not the click spot $AX $AY $STAND_Z - placing the player back)"
    ctl command "execute in $ROOM_DIM run tp @s $AX.5 $AY $STAND_Z.5" >/dev/null
    ctl wait 10
fi
say "compactmachines info"
device_line=$(device_line_matching 'allow_loops = true') \
    || fail "the device line did not read allow_loops = true after the relaunch: $(ctl messages 20 | jq -c '.chat')"
echo "  info: $device_line"
case "$device_line" in
    *"entries = 1"*) ;;
    *) fail "expected the one persisted entry after the relaunch: '$device_line'" ;;
esac
give_psd
ctl interact "$BX" "$BY" "$BZ" >/dev/null || fail "the PSD click on the bound machine after the relaunch failed"
wait_room_shift "$AX" "$AY" "$STAND_Z" \
    || fail "with allow_loops = true the same click did not move the player from $AX $AY $STAND_Z into room A"
read -r x y z <<<"$(feet)"
[ "$x $y $z" = "$AX $AY $AZ" ] \
    || fail "the allowed loop arrived at $x $y $z, expected room A's spawn $AX $AY $AZ"
wait_hist 2 \
    || fail "the world file holds $(loop_hist_count) history line(s) after the allowed loop, expected 2"
say "compactmachines info"
# The readout is corroboration here: it is computed from the same history the
# file above already holds (entries = the history's length), and its chat reply
# can lag on the hosted runner.
if device_line=$(wait_server_log 'allow_loops = true, after_use = do_nothing; entries = 2'); then
    echo "  with allow_loops = true the same click entered room A again: $device_line"
else
    echo "  with allow_loops = true the same click entered room A again (the store file holds 2 history lines; the chat readout lagged)"
fi

echo "== allow_loops = false refuses a loop through ANOTHER room (A -> B -> A), not just a re-entry =="
# The coverage row was `allow_loops -> tested`: the phase above proved
# history.iter().any(|it| it.code == code) for the room the player is IN
# (A -> A). A loop closed through an EARLIER room of the chain (A -> B -> A) is
# the same line with a different history shape, and no leg has walked it. A
# fresh world, so the entry history is empty by construction.
cat > "$SCRATCH/config/compactmachines.conf" <<'CONF'
# The PSD's options (the jar's ShrinkingDeviceConfiguration).
max_allowed_depth = 5
allow_loops = false
after_use = do_nothing
CONF
echo "  wrote $SCRATCH/config/compactmachines.conf (allow_loops = false, depth 5)"
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesLoopsAB
arena
LOOP_STORE="$SCRATCH/saves/CompactMachinesLoopsAB/compactmachines/rooms.dat"
place_machine 24 100 0 normal
enter_room 24 100 0 24 2
read -r x y z <<<"$(feet)"
AX=$x AY=$y AZ=$z
echo "  entered room A at $AX $AY $AZ"
# A's code from the store (the chat line can lag); the store is what the game
# itself reads back.
for _ in $(seq 1 60); do
    A_CODE=$(grep '^room ' "$LOOP_STORE" 2>/dev/null | awk '{print $2}' | head -1 || true)
    [ -n "$A_CODE" ] && break
    ctl wait 10 >/dev/null
done
[ -n "$A_CODE" ] || fail "no room code in $LOOP_STORE"
echo "  room A: $A_CODE"
# A machine placed inside A opens a NEW room B: the history is now [A, B].
BX=$((AX + 1)) BY=$AY BZ=$AZ
place_here "$BX" "$BY" "$BZ"
old_x=$AX old_y=$AY old_z=$AZ
give_psd
ctl interact "$BX" "$BY" "$BZ" >/dev/null || fail "the PSD click on the nested machine inside A failed"
wait_room_shift "$old_x" "$old_y" "$old_z" \
    || fail "the nested machine inside A did not move the player from $old_x $old_y $old_z into a new room B"
read -r x y z <<<"$(feet)"
echo "  entered room B at $x $y $z"
# A machine bound to A placed inside B: A is EARLIER in the chain, so
# allow_loops = false must refuse it (the A -> A phase above could not see this).
CX=$((x + 1)) CY=$y CZ=$z
place_bound_here "$CX" "$CY" "$CZ" "$A_CODE"
# Stand one block off the spawn so an allowed entry is a visible move.
STAND_X=$x STAND_Z=$((z + 1))
ctl command "execute in $ROOM_DIM run tp @s $STAND_X.5 $CY $STAND_Z.5" >/dev/null
ctl wait 6
give_psd
before=$(feet)
ctl interact "$CX" "$CY" "$CZ" >/dev/null || fail "the PSD click on the machine bound to A inside B failed"
# Watch for a move: fail as soon as the feet change, read "no move" only after
# the full window.
moved=0
for _ in $(seq 1 40); do
    ctl wait 5 >/dev/null
    [ "$(feet)" != "$before" ] && { moved=1; break; }
done
after=$(feet)
[ "$moved" = 0 ] \
    || fail "the click on a machine bound to room A inside room B moved the player from '$before' to '$after'; allow_loops = false did not refuse the loop through an earlier room"
echo "  loop-through-B click: player stayed at $before (allow_loops = false held)"
ctl wait 20
say "compactmachines info"
wait_hist 2 \
    || fail "the world file holds $(loop_hist_count) history line(s) after the refused A -> B -> A loop, expected 2"
# Poll: the chat reply can lag the command by seconds on the hosted runner, and
# the store above is the durable assertion; this readout is its corroboration.
device_line=$(device_line_matching 'allow_loops = false.*entries = 2') \
    || fail "the device line did not read allow_loops = false with 2 entries: $(ctl messages 20 | jq -c '.chat')"
echo "  info: $device_line"

# The differential: the same click, with allow_loops = true, must move the player into A.
cat > "$SCRATCH/config/compactmachines.conf" <<'CONF'
# The PSD's options (the jar's ShrinkingDeviceConfiguration).
max_allowed_depth = 5
allow_loops = true
after_use = do_nothing
CONF
echo "  rewrote the config with allow_loops = true"
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesLoopsAB
read -r x y z <<<"$(feet)"
if [ "$x $y $z" != "$STAND_X $CY $STAND_Z" ]; then
    # The click is what is under test, not whether a relaunch restores the exact
    # feet: say so and stand at the click spot again (the entry history is what
    # the relaunch had to keep, and the next assertion checks it).
    echo "  (the relaunch restored $x $y $z, not the click spot $STAND_X $CY $STAND_Z - placing the player back)"
    ctl command "execute in $ROOM_DIM run tp @s $STAND_X.5 $CY $STAND_Z.5" >/dev/null
    ctl wait 10
fi
say "compactmachines info"
device_line=$(device_line_matching 'allow_loops = true') \
    || fail "the device line did not read allow_loops = true after the relaunch: $(ctl messages 20 | jq -c '.chat')"
echo "  info: $device_line"
case "$device_line" in
    *"entries = 2"*) ;;
    *) fail "expected the two persisted entries after the relaunch: '$device_line'" ;;
esac
give_psd
ctl interact "$CX" "$CY" "$CZ" >/dev/null || fail "the PSD click on the machine bound to A inside B after the relaunch failed"
wait_room_shift "$STAND_X" "$CY" "$STAND_Z" \
    || fail "with allow_loops = true the same click did not move the player from $STAND_X $CY $STAND_Z into room A"
read -r x y z <<<"$(feet)"
[ "$x $y $z" = "$AX $AY $AZ" ] \
    || fail "the allowed loop arrived at $x $y $z, expected room A's spawn $AX $AY $AZ"
wait_hist 3 \
    || fail "the world file holds $(loop_hist_count) history line(s) after the allowed A -> B -> A loop, expected 3"
echo "  with allow_loops = true the same click entered room A again: $x $y $z (3 entries)"

echo "== a room first opened from a machine in the Nether lives in the compact dimension, and the exit returns to the Nether machine =="
# The store's per-room dimension and the player's own return point are two different
# things now: the room lives in the port's compact dimension, while the entry history
# records the Nether machine's dimension and position. A fresh world, so nothing of
# the phases above can answer this.
cat > "$SCRATCH/config/compactmachines.conf" <<'CONF'
# The PSD's options (the jar's ShrinkingDeviceConfiguration).
max_allowed_depth = 5
allow_loops = true
after_use = do_nothing
CONF
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesNether
ctl command "execute in minecraft:the_nether run forceload add 0 0" >/dev/null
ctl wait 20
ctl command "execute in minecraft:the_nether run fill -2 69 -2 2 69 2 minecraft:netherrack" >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_nether run fill -2 70 -2 2 72 2 minecraft:air" >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_nether run tp @s 0.5 70 2.5" >/dev/null
ctl wait 20
[ "$(dimension)" = "minecraft:the_nether" ] || fail "the player did not reach the Nether: $(dimension)"
ctl command "execute in minecraft:the_nether run kill @e[type=!minecraft:player]" >/dev/null
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl wait 4
say "compactmachines give new compactmachines:normal"
ctl wait 6
ctl select compactmachines:new_machine >/dev/null \
    || fail "the Nether new_machine is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar, main}')"
ctl wait 4
ctl look-at-block 0 69 0 up >/dev/null || fail "cannot aim at the Nether floor"
ctl wait 2
ctl place 0 70 0 >/dev/null || fail "cannot place the machine in the Nether"
ctl wait 6
expect_block 0 70 0 compactmachines:new_machine
give_psd
ctl interact 0 70 0 >/dev/null || fail "the PSD click on the Nether machine failed"
wait_arrival || fail "the Nether machine did not move the player into a room"
read -r x y z <<<"$(feet)"
echo "  arrived at $x $y $z in $(dimension)"
[ "$(dimension)" = "compactmachines:compact_world" ] \
    || fail "the room opened from a Nether machine is not in the compact dimension: $(dimension)"
echo "  the room lives in the compact dimension (not the machine's Nether)"
# The normal template: 7x7x7 interior, so the shell is 4 east of the spawn, the
# interior 3 east is air, the floor is one below and the ceiling 7 above.
wait_block $((x + 4)) "$ROOM_Y" "$z" compactmachines:solid_wall || fail "no wall 4 blocks east of the Nether room's spawn"
wait_block $((x + 3)) "$ROOM_Y" "$z" minecraft:air || fail "the interior 3 east of the Nether room's spawn is not air"
wait_block "$x" "$ROOM_FLOOR_Y" "$z" compactmachines:solid_wall || fail "no floor under the Nether room's spawn"
wait_block "$x" "$((ROOM_Y + 7))" "$z" compactmachines:solid_wall || fail "no ceiling 7 above the Nether room's floor"
say "compactmachines info"
nether_line=$(wait_message "7x7x7") \
    || fail "/compactmachines info gave no 7x7x7 line in the Nether room: $(ctl messages 8 | jq -c '.chat')"
echo "  info: $nether_line"
NETHER_CODE=$(code_of "$nether_line")
echo "  Nether room code: $NETHER_CODE"
# The store is what the game itself reads back on the next launch: the room's
# line must carry the compact dimension as its level (field 8: room CODE TEMPLATE
# BUILT OWNER SITE_X SITE_Z DIM ENTRY_X ENTRY_Y ENTRY_Z).
NETHER_STORE="$SCRATCH/saves/CompactMachinesNether/compactmachines/rooms.dat"
for _ in $(seq 1 60); do
    grep -q "^room $NETHER_CODE " "$NETHER_STORE" 2>/dev/null && break
    ctl wait 10 >/dev/null
done
grep -q "^room $NETHER_CODE normal 1 " "$NETHER_STORE" \
    || fail "the Nether room $NETHER_CODE is not in the store as a built normal room: $(grep '^room ' "$NETHER_STORE" 2>/dev/null | head -3)"
nether_room_dim=$(grep "^room $NETHER_CODE " "$NETHER_STORE" | awk '{print $8}')
[ "$nether_room_dim" = "compactmachines:compact_world" ] \
    || fail "the store records the Nether room in '$nether_room_dim', not compactmachines:compact_world"
echo "  store: room $NETHER_CODE ... $nether_room_dim (the room's dimension is persisted)"
# The exit returns the player to the machine in the Nether, not to the room's
# dimension with the player's old coordinates or the other way round.
ctl use-item >/dev/null || fail "the PSD use inside the Nether room failed"
for _ in $(seq 1 60); do
    read -r x y z <<<"$(feet)"
    [ "$y" -gt 2 ] && break
    ctl wait 5 >/dev/null
done
echo "  left to $x $y $z in $(dimension)"
[ "$(dimension)" = "minecraft:the_nether" ] \
    || fail "the exit from a Nether room sent the player to $(dimension), not back to the Nether"
[ "$x" -ge -2 ] && [ "$x" -le 2 ] || fail "the exit sent the player to x=$x, expected the machine"
[ "$z" -ge -2 ] && [ "$z" -le 2 ] || fail "the exit sent the player to z=$z, expected the machine"
# Relaunch and re-enter by command: the room persisted in the Nether, so the
# command's teleport must arrive there again.
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesNether
ctl command "execute in minecraft:the_nether run tp @s 0.5 70 2.5" >/dev/null
ctl wait 20
say "compactmachines teleport $NETHER_CODE"
ctl wait 40
read -r x y z <<<"$(feet)"
echo "  re-entered by command at $x $y $z in $(dimension)"
[ "$(dimension)" = "compactmachines:compact_world" ] \
    || fail "the persisted Nether-room re-entered by /compactmachines teleport arrived in $(dimension), not the compact dimension"
[ "$y" -le 2 ] || fail "the command re-entry arrived at y=$y, expected the room floor"
wait_block $((x + 4)) "$ROOM_Y" "$z" compactmachines:solid_wall || fail "the Nether room was not (re)built after the relaunch"
give_psd
ctl use-item >/dev/null || fail "the PSD use leaving the Nether room after the relaunch failed"
ctl wait 30
ctl command "execute in minecraft:the_nether run forceload remove 0 0" >/dev/null 2>&1 || true

echo "== the compact dimension: a machine's room lives in compactmachines:compact_world =="
# The gap row (notes.md): "No dimension API" - retired at this pin, which has
# DimensionsRegistrar (add_dimension, add_chunk_generator, DimensionSettings), so the
# port registers its own level and a room lives there instead of in a reserved
# volume of the machine's level. A fresh world, so nothing above can answer this.
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesDimension
arena
place_machine 0 100 0 normal
enter_room 0 100 0 0 2
read -r x y z <<<"$(feet)"
echo "  arrived at $x $y $z in $(dimension)"
[ "$(dimension)" = "compactmachines:compact_world" ] \
    || fail "the room opened from an Overworld machine is not in compactmachines:compact_world: $(dimension)"
echo "  the room lives in the compact dimension"
# The normal template: 7x7x7 interior, so the shell is 4 east of the spawn, the
# interior 3 east is air, the floor is one below and the ceiling 7 above.
wait_block $((x + 4)) "$ROOM_Y" "$z" compactmachines:solid_wall || fail "no wall 4 blocks east of the compact room's spawn"
wait_block $((x + 3)) "$ROOM_Y" "$z" minecraft:air || fail "the interior 3 east of the compact room's spawn is not air"
wait_block "$x" "$ROOM_FLOOR_Y" "$z" compactmachines:solid_wall || fail "no floor under the compact room's spawn"
wait_block "$x" "$((ROOM_Y + 7))" "$z" compactmachines:solid_wall || fail "no ceiling 7 above the compact room's floor"
say "compactmachines info"
compact_line=$(wait_message "7x7x7") \
    || fail "/compactmachines info gave no 7x7x7 line in the compact room: $(ctl messages 8 | jq -c '.chat')"
echo "  info: $compact_line"
COMPACT_CODE=$(code_of "$compact_line")
echo "  compact room code: $COMPACT_CODE"
# The store is what the game reads back on the next launch: the room's line must
# carry the compact dimension (field 8: room CODE TEMPLATE BUILT OWNER SITE_X
# SITE_Z DIM ENTRY_X ENTRY_Y ENTRY_Z).
DIM_STORE="$SCRATCH/saves/CompactMachinesDimension/compactmachines/rooms.dat"
for _ in $(seq 1 60); do
    grep -q "^room $COMPACT_CODE " "$DIM_STORE" 2>/dev/null && break
    ctl wait 10 >/dev/null
done
grep -q "^room $COMPACT_CODE normal 1 " "$DIM_STORE" \
    || fail "the compact room $COMPACT_CODE is not in the store as a built normal room: $(grep '^room ' "$DIM_STORE" 2>/dev/null | head -3)"
compact_dim=$(grep "^room $COMPACT_CODE " "$DIM_STORE" | awk '{print $8}')
[ "$compact_dim" = "compactmachines:compact_world" ] \
    || fail "the store records the compact room in '$compact_dim', not compactmachines:compact_world"
echo "  store: room $COMPACT_CODE ... $compact_dim (the dimension is persisted)"
# The exit returns the player to the machine in the Overworld, not into the
# compact dimension at the machine's coordinates.
ctl use-item >/dev/null || fail "the PSD use inside the compact room failed"
for _ in $(seq 1 60); do
    read -r x y z <<<"$(feet)"
    [ "$y" -gt 2 ] && break
    ctl wait 5 >/dev/null
done
echo "  left to $x $y $z in $(dimension)"
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the exit from the compact room sent the player to $(dimension), not back to the machine's Overworld"
[ "$x" -ge -2 ] && [ "$x" -le 2 ] || fail "the exit sent the player to x=$x, expected the machine"
[ "$z" -ge -2 ] && [ "$z" -le 2 ] || fail "the exit sent the player to z=$z, expected the machine"
# Relaunch and re-enter by command: the room persisted in the compact dimension,
# so the command's teleport must arrive there again.
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
launch "$GAME" CompactMachinesDimension
say "compactmachines teleport $COMPACT_CODE"
ctl wait 40
read -r x y z <<<"$(feet)"
echo "  re-entered by command at $x $y $z in $(dimension)"
[ "$(dimension)" = "compactmachines:compact_world" ] \
    || fail "the persisted compact room re-entered by /compactmachines teleport arrived in $(dimension), not the compact dimension"
[ "$y" -le 2 ] || fail "the command re-entry arrived at y=$y, expected the room floor"
wait_block $((x + 4)) "$ROOM_Y" "$z" compactmachines:solid_wall || fail "the compact room was not (re)built after the relaunch"
give_psd
ctl use-item >/dev/null || fail "the PSD use leaving the compact room after the relaunch failed"
ctl wait 30

echo "== the jar's compact_world data: a 48-tall machine_void_air level, the machine biome, the room grid inside it =="
# The jar's own dimension files (re-derived at the gate): a flat generator of 48
# machine_void_air layers, the machine biome, height 48 / min_y 0. Upstream's room
# code places the shell bottom at y=0 (interior floor y=1) in that level, so the
# port's room grid moved from y=200 to y=1 to live inside it.
# The column 30002,30002 is in region 0's first chunk, clear of the normal room's
# shell (30004..30012).
ctl command "execute in $ROOM_DIM run forceload add 30002 30002" >/dev/null
ctl wait 20
filler_at() { # filler_at Y -> true when the jar's filler block is at (30002, Y, 30002)
    local reply
    reply=$(ctl command "execute in $ROOM_DIM if block 30002 $1 30002 compactmachines:machine_void_air run say FILLER_$1" 2>&1 | tr -d '\n')
    # An error reply echoes the command (which contains the marker): only a real
    # chat line counts, so a parse error is never read as a match.
    grep -q "FILLER_$1" <<<"$reply" && ! grep -q '<--\[HERE\]' <<<"$reply"
}
filler_at 0 && filler_at 47 \
    || fail "the compact level is not the jar's 48-tall machine_void_air layer (machine_void_air missing at y=0 or y=47)"
filler_at 48 \
    && fail "the compact level is taller than the jar's 48 blocks: machine_void_air at y=48"
echo "  machine_void_air fills y=0..47, and y=48 is outside the level"
# The room grid inside the 48-tall level: re-enter the room by command and assert
# the spawn at y=1, the shell floor at y=0, the ceiling at y=8 and the filler above.
say "compactmachines teleport $COMPACT_CODE"
for _ in $(seq 1 40); do
    read -r x y z <<<"$(feet)"
    [ "$y" -le 2 ] && break
    ctl wait 5 >/dev/null
done
echo "  re-entered at $x $y $z in $(dimension)"
[ "$(dimension)" = "$ROOM_DIM" ] || fail "the re-entry is not in the compact dimension: $(dimension)"
[ "$y" = "$ROOM_Y" ] || fail "the room spawn is at y=$y, expected the jar's interior floor y=$ROOM_Y"
wait_block $((x + 4)) "$ROOM_Y" "$z" compactmachines:solid_wall || fail "no wall 4 blocks east of the spawn at y=$ROOM_Y"
wait_block $((x + 3)) "$ROOM_Y" "$z" minecraft:air || fail "the interior 3 east of the spawn is not air at y=$ROOM_Y"
wait_block "$x" "$ROOM_FLOOR_Y" "$z" compactmachines:solid_wall || fail "no shell floor under the spawn at y=$ROOM_FLOOR_Y"
wait_block "$x" $((ROOM_Y + 7)) "$z" compactmachines:solid_wall || fail "no shell ceiling 7 above the floor"
# The machine biome (the jar's worldgen/biome/machine.json) is carried and is the
# compact level's one biome. `/locate biome` cannot prove it: LocateCommand reads
# `EndState::locator` and this level answers "Could not find a biome" even for
# plains (recorded below). `execute if biome` reads the loaded chunk's own biome
# cells instead, so it is the in-game assertion: the room's spawn cell matches
# compactmachines:machine, and the differential is that the same cell does NOT
# match minecraft:plains.
biome_at() { # biome_at X Y Z BIOME -> true when the chunk's biome there is BIOME
    local reply
    reply=$(ctl command "execute in $ROOM_DIM run execute if biome $1 $2 $3 $4 run say BIOME_$4" 2>&1 | tr -d '\n')
    grep -q "BIOME_$4" <<<"$reply" && ! grep -q '<--\[HERE\]' <<<"$reply"
}
biome_at "$x" "$ROOM_Y" "$z" compactmachines:machine \
    || fail "the compact room's biome at $x $ROOM_Y $z is not compactmachines:machine"
echo "  execute if biome $x $ROOM_Y $z compactmachines:machine: matched"
biome_at "$x" "$ROOM_Y" "$z" minecraft:plains \
    && fail "the compact room's biome also matched minecraft:plains (the differential is not specific)"
echo "  execute if biome $x $ROOM_Y $z minecraft:plains: not matched (the differential)"
biome_reply=$(ctl command "execute in $ROOM_DIM run locate biome compactmachines:machine" 2>&1 | tr -d '\n')
echo "  locate biome compactmachines:machine (recorded, not asserted): $biome_reply"
# The fixed time: at 26.3 the dimension type carries has_fixed_time as a flag and
# a `day_cycle` timeline (the pin has no numeric fixed_time field for the jar's
# 18000); the port sets both from the jar's dimension type and the settings unit
# test asserts them. `ctl state`'s day_time is the level clock and was not a
# stable readback in this harness (null at one read, a number at another in the
# same room), so it is printed for the record, never asserted.
echo "  day_time readback in the compact room (recorded, not asserted): $(ctl state | jq -r '.day_time // "absent"')"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving the compact room at the end of the phase failed"
for _ in $(seq 1 60); do
    read -r x y z <<<"$(feet)"
    [ "$y" -gt 2 ] && break
    ctl wait 5 >/dev/null
done

echo "== the jar's per-template floor block: farming's grass_block is carried into its room =="
# The jar's template data (re-derived at the gate):
# data/compactmachines/datapacks/basic_templates/data/compactmachines/compactmachines/
# room_templates/farming.json declares
#   "floor": {"Name": "minecraft:grass_block", "Properties": {"snowy": "false"}}
# and the other seven templates declare none. Upstream writes the declared floor
# over the room's DOWN wall bounds; this port writes it to the interior floor layer
# (the shell layer under the interior footprint), so the spawn stands on it.
place_machine 4 100 0 farming
enter_room 4 100 0 4 2
read -r x y z <<<"$(feet)"
echo "  farming arrived at $x $y $z in $(dimension)"
[ "$y" = "$ROOM_Y" ] \
    || fail "the farming spawn is at y=$y, not standing on the interior floor y=$ROOM_Y"
expect_block "$x" "$ROOM_FLOOR_Y" "$z" minecraft:grass_block
echo "  the farming template's floor block is under the spawn, and the spawn stands on it"
# The differential: `normal` declares no floor, so the same position (its spawn
# column, the interior floor) is the shell block.
read -r ox oy oz <<<"$(feet)"
say "compactmachines teleport $COMPACT_CODE"
wait_room_shift "$ox" "$oy" "$oz" \
    || fail "the differential teleport to the normal room moved nobody"
read -r x y z <<<"$(feet)"
echo "  normal re-entered by command at $x $y $z in $(dimension)"
[ "$(dimension)" = "$ROOM_DIM" ] \
    || fail "the differential re-entry is not in the compact dimension: $(dimension)"
wait_block "$x" "$ROOM_FLOOR_Y" "$z" compactmachines:solid_wall \
    || fail "the normal room's floor at $x,$ROOM_FLOOR_Y,$z is not the shell block"
echo "  the normal template declares no floor: the same position is the shell block"

echo "== out-of-bounds damage in the compact level =="
# The jar's rule (read at 83eaf43a: `VoidAirBlock.entityInside` ->
# `tryDamagingAdventurousPlayer`): a server player inside the compact level's
# machine_void_air, with the damage_oob game rule (default true; the jar writes
# `compactmachines.damage_oob`, the pin's ids are namespaced so the port
# registers `compactmachines:damage_oob`) and not creative/spectator, gets
# nausea + slowness + blindness (5 s each, only when they have no nausea) and
# is hurt for health - 1 as minecraft:out_of_world, leaving half a heart. The
# other half of that handler - the escape teleport gated by
# allow_survival/creative/spectator_oob - is not ported (the teleport veto gap)
# and no rule for it is registered.
health() { ctl state | jq -r '.player.health // "absent"'; }
# health_lt A B: true when B is lower than A (a drop).
health_lt() { awk -v a="$1" -v b="$2" 'BEGIN { exit !(b + 0 < a + 0) }'; }
# Natural regeneration would raise the health during a wait and hide (or fake)
# a change; the jar's rule is about damage, so it is off for this phase.
ctl command "gamerule natural_regeneration false" >/dev/null || true
# The control: the room's interior is air, not the void filler, so a survival
# player standing in it keeps their health across the same wait.
ctl command "gamemode survival @s" >/dev/null
ctl wait 5 >/dev/null
read -r x y z <<<"$(feet)"
h0=$(health)
ctl wait 60 >/dev/null
h1=$(health)
echo "  inside the room ($x $y $z) in survival: health $h0 -> $h1"
! health_lt "$h0" "$h1" || fail "the room's interior damaged the player: health $h0 -> $h1"
# A stone platform in a filler column outside every room: the feet block is
# machine_void_air (the rule's trigger) and the player does not fall. The rule
# goes OFF before the move, so the off leg is not already hurt by the ticks
# between the teleport and the setting. The damage half is proved alone: the
# escape teleport (below) would move the survival player out of the filler, so
# its survival rule is allowed for this phase and turned back off after it.
ctl command "gamerule compactmachines:damage_oob false" >/dev/null
ctl command "gamerule compactmachines:allow_survival_oob true" >/dev/null || true
ox=$((x + 20)); oz=$((z + 20))
OOB_X=$ox; OOB_Z=$oz
ctl command "execute in $ROOM_DIM run forceload add $ox $oz" >/dev/null
ctl command "execute in $ROOM_DIM run fill $((ox - 1)) 19 $((oz - 1)) $((ox + 1)) 19 $((oz + 1)) minecraft:stone" >/dev/null
ctl wait 10 >/dev/null
ctl command "execute in $ROOM_DIM run tp @s $ox.5 20 $oz.5" >/dev/null
ctl wait 10 >/dev/null
read -r x y z <<<"$(feet)"
echo "  out of bounds at $x $y $z in $(dimension), standing in $(block_name "$x" "$y" "$z")"
[ "$(dimension)" = "$ROOM_DIM" ] || fail "the OOB spot is not in the compact dimension: $(dimension)"
[ "$(block_name "$x" "$y" "$z")" = compactmachines:machine_void_air ] \
    || fail "the OOB spot's feet block is $(block_name "$x" "$y" "$z"), not the filler machine_void_air"
# The gamerule is the jar's damage_oob: off means no damage.
h2=$(health)
ctl wait 60 >/dev/null
h3=$(health)
echo "  damage_oob = false for 60 ticks at the OOB spot: health $h2 -> $h3"
! health_lt "$h2" "$h3" || fail "damage_oob = false still damaged the OOB player: health $h2 -> $h3"
# On (the default): the jar's damage down to half a heart, and its effects.
# Heal first so the landing number is the jar's (health - 1 leaves half a heart
# from any health above it).
ctl command "effect give @s minecraft:instant_health 1 10" >/dev/null || true
ctl wait 5 >/dev/null
# Read the "before" health BEFORE switching the rule on: the first damage tick
# lands within a tick of the command, so a read after it races the rule.
h4=$(health)
ctl command "gamerule compactmachines:damage_oob true" >/dev/null
ctl wait 60 >/dev/null
h5=$(health)
effects_json=$(ctl effects)
echo "  damage_oob = true: health $h4 -> $h5; effects: $effects_json"
health_lt "$h4" "$h5" || fail "the OOB player's health did not drop with damage_oob = true: $h4 -> $h5"
# The jar hurts for health - 1, so the player is left on half a heart (not killed).
awk -v h="$h5" 'BEGIN { exit !(h + 0 <= 1.0 && h + 0 > 0.0) }' \
    || fail "the OOB player is not left on half a heart: health $h5"
# `ctl effects` names an effect by its id without the namespace for vanilla
# ones ("nausea"), so match the id field itself, not "minecraft:nausea".
for effect in nausea slowness blindness; do
    jq -e --arg e "$effect" '[.effects.active[].id] | index($e) != null' \
        <<<"$effects_json" >/dev/null \
        || fail "the OOB damage gave no $effect: $effects_json"
done

echo "== out-of-bounds escape teleport (allow_*_oob) =="
# The jar's other half (read at 83eaf43a: `VoidAirBlock.entityInside` ->
# `PlayerUtil.handlePlayerMaybeEscaped`): a player found in the filler is sent
# to their respawn point (or the Overworld spawn) unless their game mode's rule
# allows them to stay - survival/adventure `allow_survival_oob` (default
# false), creative `allow_creative_oob` and spectator `allow_spectator_oob`
# (default true). It is a mod-initiated move, not the teleport veto. The damage
# half is proved above; damage_oob is off here so it cannot confound the reads.
ctl command "gamerule compactmachines:damage_oob false" >/dev/null
ctl command "effect give @s minecraft:instant_health 1 10" >/dev/null || true
ctl wait 5 >/dev/null
# A known respawn point: the escape's destination (the arena floor is y=99).
SPAWN_X=12; SPAWN_Y=100; SPAWN_Z=4
ctl command "execute in minecraft:overworld run spawnpoint @s $SPAWN_X $SPAWN_Y $SPAWN_Z" >/dev/null
ctl command "gamerule compactmachines:allow_survival_oob false" >/dev/null
ctl command "gamerule compactmachines:allow_creative_oob true" >/dev/null
ctl command "gamerule compactmachines:allow_spectator_oob true" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in $ROOM_DIM run tp @s $OOB_X.5 20 $OOB_Z.5" >/dev/null
ctl wait 20 >/dev/null
read -r x y z <<<"$(feet)"
echo "  survival, allow_survival_oob = false: $x $y $z in $(dimension)"
[ "$(dimension)" = minecraft:overworld ] \
    || fail "the survival player in the filler did not escape to the respawn point: $(dimension) at $x $y $z"
[ "$x $y $z" = "$SPAWN_X $SPAWN_Y $SPAWN_Z" ] \
    || fail "the escape landed at $x $y $z, not at the respawn point $SPAWN_X $SPAWN_Y $SPAWN_Z"
echo "  the survival player escaped to the respawn point $SPAWN_X $SPAWN_Y $SPAWN_Z in the Overworld"
# Differential 1: creative players are allowed out of bounds by default.
ctl command "gamemode creative @s" >/dev/null
ctl command "execute in $ROOM_DIM run tp @s $OOB_X.5 20 $OOB_Z.5" >/dev/null
ctl wait 20 >/dev/null
read -r x y z <<<"$(feet)"
echo "  creative, allow_creative_oob = true: $x $y $z in $(dimension)"
[ "$(dimension)" = "$ROOM_DIM" ] \
    || fail "a creative player was escaped out of the filler: $(dimension) at $x $y $z"
[ "$x $y $z" = "$OOB_X 20 $OOB_Z" ] \
    || fail "the creative player moved from the filler: $x $y $z, expected $OOB_X 20 $OOB_Z"
# Differential 2: survival with the rule on stays too (the rule, not the mode, decided above).
ctl command "gamerule compactmachines:allow_survival_oob true" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in $ROOM_DIM run tp @s $OOB_X.5 20 $OOB_Z.5" >/dev/null
ctl wait 20 >/dev/null
read -r x y z <<<"$(feet)"
echo "  survival, allow_survival_oob = true: $x $y $z in $(dimension)"
[ "$(dimension)" = "$ROOM_DIM" ] \
    || fail "the survival player with allow_survival_oob = true was escaped: $(dimension) at $x $y $z"
[ "$x $y $z" = "$OOB_X 20 $OOB_Z" ] \
    || fail "the allowed survival player moved from the filler: $x $y $z, expected $OOB_X 20 $OOB_Z"
ctl command "gamerule compactmachines:allow_survival_oob false" >/dev/null

echo "== join-time escape (the jar's PlayerEventHandler.onPlayerJoinedServer) =="
# The join half of the same handler (read at 83eaf43a): on PlayerLoggedInEvent,
# a player in the compact level who is outside every room is passed to
# `handlePlayerMaybeEscaped` under the same allow_*_oob rules the filler phase
# proved. The spot is a water column outside every room, not the filler: the
# per-tick handler acts only when the feet block is machine_void_air, so water
# (non-filler, keeps the player from falling, no block push-out) isolates the
# join call site - a filler position would already be escaped by the tick
# handler, so a relaunch there could not fail for a missing join hook.
# damage_oob is off, so no damage confounds the reads.
ctl command "gamerule compactmachines:damage_oob false" >/dev/null
ctl command "gamerule compactmachines:allow_survival_oob false" >/dev/null
ctl command "gamerule compactmachines:allow_creative_oob true" >/dev/null
ctl command "execute in minecraft:overworld run spawnpoint @s $SPAWN_X $SPAWN_Y $SPAWN_Z" >/dev/null
JOIN_WORLD=CompactMachinesDimension
JOIN_X=$OOB_X; JOIN_Z=$OOB_Z; JOIN_Y=25
ctl command "execute in $ROOM_DIM run fill $JOIN_X 20 $JOIN_Z $JOIN_X 34 $JOIN_Z minecraft:water" >/dev/null
relaunch() {
    ctl save >/dev/null
    ctl quit >/dev/null 2>&1 || true
    sleep 3
    launch "$GAME" "$JOIN_WORLD"
}
join_spot() { # puts the player into the water column and checks it
    ctl command "execute in $ROOM_DIM run tp @s $JOIN_X.5 $JOIN_Y $JOIN_Z.5" >/dev/null
    ctl wait 5 >/dev/null
    [ "$(dimension)" = "$ROOM_DIM" ] \
        || fail "the join phase could not stand in the compact level: $(dimension) at $(feet)"
    [ "$(block_name "$JOIN_X" "$JOIN_Y" "$JOIN_Z")" = minecraft:water ] \
        || fail "the join spot is $(block_name "$JOIN_X" "$JOIN_Y" "$JOIN_Z"), not water at y=$JOIN_Y (the tick handler would confound the join leg)"
}
ctl command "gamemode survival @s" >/dev/null
join_spot
echo "  placed in the water column at $JOIN_X $JOIN_Y $JOIN_Z (outside every room, not the filler)"
relaunch
read -r x y z <<<"$(feet)"
echo "  after the relaunch, survival with allow_survival_oob = false: $x $y $z in $(dimension)"
[ "$(dimension)" = minecraft:overworld ] \
    || fail "the joining survival player outside every room was not escaped: $(dimension) at $x $y $z"
[ "$x $y $z" = "$SPAWN_X $SPAWN_Y $SPAWN_Z" ] \
    || fail "the join escape landed at $x $y $z, not at the respawn point $SPAWN_X $SPAWN_Y $SPAWN_Z"
echo "  the joining survival player escaped to the respawn point $SPAWN_X $SPAWN_Y $SPAWN_Z"
# Differential 1: creative players are allowed out of bounds, so the join leaves them.
ctl command "gamemode creative @s" >/dev/null
join_spot
relaunch
read -r x y z <<<"$(feet)"
echo "  after the relaunch, creative with allow_creative_oob = true: $x $y $z in $(dimension)"
[ "$(dimension)" = "$ROOM_DIM" ] \
    || fail "a joining creative player was escaped: $(dimension) at $x $y $z"
# Differential 2: survival with its own rule on stays too (the rule decides, not the mode).
ctl command "gamerule compactmachines:allow_survival_oob true" >/dev/null
ctl command "gamemode survival @s" >/dev/null
join_spot
relaunch
read -r x y z <<<"$(feet)"
echo "  after the relaunch, survival with allow_survival_oob = true: $x $y $z in $(dimension)"
[ "$(dimension)" = "$ROOM_DIM" ] \
    || fail "a joining survival player with allow_survival_oob = true was escaped: $(dimension) at $x $y $z"
ctl command "gamerule compactmachines:allow_survival_oob false" >/dev/null

echo "== join-time room attachment (CURRENT_ROOM_CODE / CURRENT_ROOM_DEBUG_INFO) =="
# The jar's join handler also records the room on the player when they join
# inside one (`RoomDebugInformation`: its code and owner), and the room
# commands read it. `/compactmachines info` prints it as its Attachment line,
# which only the attachment can answer - the feet lookup beside it knows the
# room, but nothing prints an owner from it.
ATTACH_CODE=$(grep -m1 '^room ' "$DIM_STORE" | awk '{print $2}')
[ -n "$ATTACH_CODE" ] || fail "no room in $DIM_STORE to attach to"
say "compactmachines teleport $ATTACH_CODE"
ctl wait 40
read -r x y z <<<"$(feet)"
echo "  stood in room $ATTACH_CODE at $x $y $z, then relaunched inside it"
relaunch
say "compactmachines info"
ATTACH_WANT=$ATTACH_CODE
# The SELFTEST inversion moved to the history-reset phase below (the entry/exit
# attachment write's fail-capability was proven in run 50487692700).
attach_line=$(wait_message "Attachment: room ") \
    || fail "no Attachment line after the relaunch inside room $ATTACH_CODE: $(ctl messages 12 | jq -c '.chat')"
attach_room=$(sed -n 's/^Attachment: room \([^,]*\), owner .*$/\1/p' <<<"$attach_line")
[ "$attach_room" = "$ATTACH_WANT" ] \
    || fail "the attachment named room '$attach_room', expected '$ATTACH_WANT' (the player joined inside $ATTACH_CODE)"
# The owner is the room's owner, i.e. this player: the saved player files are named
# by uuid (`players/data`, the pin's `PlayerDataStorage` directory), so the owner
# the attachment names must be one of them.
attach_owner=$(sed -n 's/^Attachment: room [^,]*, owner \(.*\)$/\1/p' <<<"$attach_line")
mapfile -t PD_FILES < <(printf '%s\n' "$SCRATCH"/saves/$JOIN_WORLD/players/data/*.dat)
[ -e "${PD_FILES[0]}" ] || fail "no player file in $JOIN_WORLD/players/data (was the world saved?)"
owner_found=0
for pd_file in "${PD_FILES[@]}"; do
    if [ "$(basename "$pd_file" .dat)" = "$attach_owner" ]; then
        owner_found=1
    fi
done
[ "$owner_found" = 1 ] \
    || fail "the attachment's owner '$attach_owner' names no player file in $JOIN_WORLD"
echo "  the attachment named room $attach_room, owner $attach_owner (the player)"
# Outside every room a join carries no attachment: the same join in the water
# column (allow_survival_oob true, so the escape moves nobody and the position
# read stays the join's own).
ctl command "gamerule compactmachines:allow_survival_oob true" >/dev/null
join_spot
relaunch
say "compactmachines info"
ctl wait 20
if ctl messages 12 | jq -r '.chat[]?' | grep -q '^Attachment: room '; then
    fail "a player who joined outside every room still carries an attachment: $(ctl messages 12 | jq -c '.chat')"
fi
echo "  joined outside every room: no attachment line"
ctl command "gamerule compactmachines:allow_survival_oob false" >/dev/null

echo "== room entry/exit attachment writes (the jar's RoomHelper) =="
# The jar writes the two room attachments at a room entry
# (`RoomHelper.teleportPlayerIntoRoom`: the code and the debug info with the
# room's owner) and the code at an exit (`teleportPlayerOutOfRoom`). Until now
# the port wrote them only at join, so after a PSD entry with no relaunch the
# readout could still name the last joined room. No relaunch happens between
# the moves of this phase: the join handler cannot explain any of the reads.
# The entry chain is per player and persisted in rooms.dat, and the earlier
# phases left entries in the old world's chain; since an exit names the room it
# returned into, a non-empty chain would confound the last exit's "no
# attachment". A fresh world starts with an empty chain (the config phase's
# pattern).
JOIN_WORLD=CompactMachinesAttachment
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the attachment entry/exit phase did not start in the Overworld: $(dimension)"
# A fresh normal machine at 2,100,0: the first click creates room A.
place_machine 2 100 0 normal
enter_room 2 100 0 2 2
reply=$(info_reply) || fail "no /compactmachines info reply inside the new room A"
a_line=$(grep -F ' 7x7x7 size room ' <<<"$reply" | tail -1 || true)
ATT_A=$(code_of "$a_line" || true)
[ -n "$ATT_A" ] || fail "the info reply named no 7x7x7 room A: $reply"
echo "  room A: $ATT_A"
# Leave A: back at the machine in the Overworld.
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room A failed"
ctl wait 30
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "leaving room A landed in $(dimension), not the Overworld"
# The same machine is bound now; click it again from the Overworld (no relaunch).
give_psd
ctl interact 2 100 0 >/dev/null || fail "the PSD click on the bound machine at 2,100,0 failed"
wait_arrival || fail "the second PSD click on the bound machine moved nobody into room A"
reply=$(info_reply) || fail "no /compactmachines info reply after re-entering room A"
got=$(reply_attachment "$reply")
[ "$got" = "$ATT_A" ] \
    || fail "after entering room A the attachment named '$got', expected '$ATT_A' (the jar writes it at entry)"
echo "  entered A from the Overworld (no relaunch): the attachment named $got"
# A nested machine inside A opens room B: the entry write names B.
read -r x y z <<<"$(feet)"
place_here $((x + 1)) "$y" "$z"
give_psd
ctl interact $((x + 1)) "$y" "$z" >/dev/null || fail "the PSD click on the nested machine failed"
wait_room_shift "$x" "$y" "$z" \
    || fail "the nested click did not move the player from $x $y $z into room B"
reply=$(info_reply) || fail "no /compactmachines info reply inside the nested room B"
b_line=$(grep -F ' 3x3x3 size room ' <<<"$reply" | tail -1 || true)
ATT_B=$(code_of "$b_line" || true)
[ -n "$ATT_B" ] || fail "the info reply named no nested 3x3x3 room B: $reply"
got=$(reply_attachment "$reply")
[ "$got" = "$ATT_B" ] \
    || fail "inside the nested room B the attachment named '$got', expected '$ATT_B'"
echo "  entered the nested room B ($ATT_B): the attachment named $got"
# One exit: back into A, which the exit write must name again. (The jar's own
# exit write keeps the EXITED room's code; the port names the room the player
# is in, as its join write already does - a recorded deviation.)
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving the nested room B failed"
ctl wait 30
reply=$(info_reply) || fail "no /compactmachines info reply after leaving the nested room B"
got=$(reply_attachment "$reply")
[ "$got" = "$ATT_A" ] \
    || fail "after leaving the nested room the attachment named '$got', expected '$ATT_A' (the player is back in $ATT_A)"
echo "  left the nested room: the attachment named $got again"
# The last exit: back to the Overworld machine, and no attachment is left.
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room A after the nested exit failed"
ctl wait 30
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the last exit landed in $(dimension), not the Overworld"
reply=$(info_reply) || fail "no /compactmachines info reply after the last exit"
if grep -q '^Attachment: room ' <<<"$reply"; then
    fail "after the last exit the attachment is still set: $(grep '^Attachment: room ' <<<"$reply")"
fi
echo "  left room A: no attachment line"

echo "== the entry history resets when the player leaves the compact level =="
# The jar's RoomEventHandler.entityChangedDimensions: a player travelling to a
# level that is not compact has their room history cleared and saved
# (PlayerUtil.resetPlayerHistory), so a later entry starts a fresh chain. The
# pin's player_changed_dimension hook reports the move once it has landed. A
# fresh world: the chain is per player and persisted.
JOIN_WORLD=CompactMachinesReset
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the history-reset phase did not start in the Overworld: $(dimension)"
place_machine 2 100 0 normal
enter_room 2 100 0 2 2
read -r x y z <<<"$(feet)"
RESET_STORE="$SCRATCH/saves/$JOIN_WORLD/compactmachines/rooms.dat"
reset_hist_count() {
    local n
    n=$(grep -c '^hist ' "$RESET_STORE" 2>/dev/null || true)
    echo "${n:-0}"
}
wait_reset_hist() { # wait_reset_hist N
    local i
    for i in $(seq 1 60); do
        [ "$(reset_hist_count)" = "$1" ] && return 0
        ctl wait 10 >/dev/null || true
    done
    return 1
}
reply=$(info_reply) || fail "no /compactmachines info reply inside the reset phase's room"
grep -q '^Device: .*; entries = 1$' <<<"$reply" \
    || fail "expected one entry after entering the room: $(grep '^Device: ' <<<"$reply")"
echo "  entered room A at $x $y $z (entries = 1)"
wait_reset_hist 1 \
    || fail "the world file holds $(reset_hist_count) history line(s) after entering, expected 1"
# The differential: a teleport that stays in the compact level is not a
# dimension change, so the chain survives.
ctl command "execute in $ROOM_DIM run tp @s $((x + 1)).5 $y $((z + 1)).5" >/dev/null
ctl wait 20
[ "$(dimension)" = "$ROOM_DIM" ] \
    || fail "the in-level teleport left the compact level: $(dimension)"
reply=$(info_reply) || fail "no /compactmachines info reply after the in-level teleport"
grep -q '^Device: .*; entries = 1$' <<<"$reply" \
    || fail "a teleport inside the compact level changed the entry history: $(grep '^Device: ' <<<"$reply")"
[ "$(reset_hist_count)" = 1 ] \
    || fail "the world file holds $(reset_hist_count) history line(s) after the in-level teleport, expected 1"
echo "  a teleport inside the compact level kept the chain (entries = 1)"
# The counterfactual: the same player teleported out of the compact level.
ctl command "execute in minecraft:overworld run tp @s 0.5 100 2.5" >/dev/null
for _ in $(seq 1 60); do
    [ "$(dimension)" = "minecraft:overworld" ] && break
    ctl wait 5 >/dev/null
done
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the player was not teleported out of the compact level: $(dimension) at $(feet)"
reply=$(info_reply) || fail "no /compactmachines info reply after leaving the compact level"
grep -q '^Device: .*; entries = 0$' <<<"$reply" \
    || fail "after leaving the compact level the history readout was '$(grep '^Device: ' <<<"$reply")', expected entries = 0"
wait_reset_hist 0 \
    || fail "the world file still holds $(reset_hist_count) history line(s) for the player after the dimension change"
echo "  left the compact level: entries = 0 and no history lines"

echo "== the attachment follows a level join (/tp), not only a machine click or a relaunch =="
# The jar's RoomEventHandler.entityJoined: a player entity joining the compact
# level has the room at their position recorded on them
# (CURRENT_ROOM_CODE / CURRENT_ROOM_DEBUG_INFO). The port wrote them at login,
# entry and exit only. At the pin player_teleported hears every /tp (inside the
# level or into it) and player_changed_dimension hears an arrival from another
# level, so a /tp into a room names it with no machine click and no relaunch.
# A fresh world: the entry chain is per player and persisted.
JOIN_WORLD=CompactMachinesJoin
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the level-join phase did not start in the Overworld: $(dimension)"
# Two known rooms: A from a machine click, B from a nested machine inside A.
place_machine 2 100 0 normal
enter_room 2 100 0 2 2
reply=$(info_reply) || fail "no /compactmachines info reply inside room A"
a_line=$(grep -F ' 7x7x7 size room ' <<<"$reply" | tail -1 || true)
ATT_A=$(code_of "$a_line" || true)
[ -n "$ATT_A" ] || fail "the info reply named no 7x7x7 room A: $reply"
read -r ax ay az <<<"$(feet)"
echo "  room A: $ATT_A (spawn $ax $ay $az)"
place_here $((ax + 1)) "$ay" "$az"
give_psd
ctl interact $((ax + 1)) "$ay" "$az" >/dev/null || fail "the PSD click on the nested machine failed"
wait_room_shift "$ax" "$ay" "$az" \
    || fail "the nested click did not move the player from $ax $ay $az into room B"
reply=$(info_reply) || fail "no /compactmachines info reply inside the nested room B"
b_line=$(grep -F ' 3x3x3 size room ' <<<"$reply" | tail -1 || true)
ATT_B=$(code_of "$b_line" || true)
[ -n "$ATT_B" ] || fail "the info reply named no nested 3x3x3 room B: $reply"
read -r bx by bz <<<"$(feet)"
echo "  room B: $ATT_B (spawn $bx $by $bz)"
# The first /tp: into room A's interior. No click, no relaunch - the level-join
# write is the only thing that can name A here.
ctl command "execute in $ROOM_DIM run tp @s $ax.5 $ay $az.5" >/dev/null
ctl wait 10
reply=$(info_reply) || fail "no /compactmachines info reply after the /tp into room A"
got=$(reply_attachment "$reply")
[ "$got" = "$ATT_A" ] \
    || fail "after the /tp into room A the attachment named '$got', expected '$ATT_A' (the level-join write)"
echo "  /tp into room A: the attachment named $got"
# The owner is the room's owner, i.e. this player: the join-attachment phase
# above already proved the attachment's owner uuid is the player's (against the
# saved player file), so the same uuid must be named here.
join_owner=$(sed -n 's/^Attachment: room [^,]*, owner \(.*\)$/\1/p' <<<"$reply")
[ -n "$join_owner" ] || fail "the attachment line named no owner: $reply"
[ "$join_owner" = "$attach_owner" ] \
    || fail "the attachment's owner '$join_owner' is not the player's '$attach_owner'"
echo "  the attachment named room $got, owner $join_owner (the player)"
# The second /tp stays in the compact level: no dimension change, so only the
# teleport hook can explain B.
ctl command "execute in $ROOM_DIM run tp @s $bx.5 $by $bz.5" >/dev/null
ctl wait 10
reply=$(info_reply) || fail "no /compactmachines info reply after the /tp into room B"
got=$(reply_attachment "$reply")
[ "$got" = "$ATT_B" ] \
    || fail "after the /tp into room B the attachment named '$got', expected '$ATT_B'"
echo "  /tp into room B: the attachment named $got"

echo "== the non-player join veto: a mob summoned outside every room is cancelled =="
# The jar's RoomEventHandler.entityJoined, else branch (read at 83eaf43a): in
# the compact level a non-player entity joining outside every room is
# cancelled (evt.setCanceled(true)); the pin's entity_join_level is
# cancellable (Flow::Cancel keeps it out), so the same rule runs there. The
# player stands in room B here.
read -r rx ry rz <<<"$(feet)"
# A spot outside every room: 20 blocks from room B's spawn, still inside B's
# own 1024-block region (one room per region), with a stone floor at the room
# floor level (y=0) so a cow that is NOT vetoed (the selftest inversion) stays
# where it was summoned instead of falling into the void.
vx=$((rx + 20)); vz=$((rz + 20)); vy=$ry
ctl command "execute in $ROOM_DIM run forceload add $vx $vz" >/dev/null
ctl command "execute in $ROOM_DIM run setblock $vx $((vy - 1)) $vz minecraft:stone" >/dev/null
ctl wait 10
# `ctl entities` reports the client's entity list; the type filter matches the
# namespaced id exactly ("cow" is namespaced to minecraft:cow).
cow_count() { ctl entities 32 cow | jq '[.entities[] | select(.type == "minecraft:cow")] | length'; }
ctl command "execute in $ROOM_DIM run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 5
# The differential first: the same summon inside room B's interior joins.
ctl command "execute in $ROOM_DIM run summon minecraft:cow $rx.5 $ry $rz.5" >/dev/null \
    || fail "the /summon inside room B failed"
ctl wait 20
inside=$(cow_count)
[ "$inside" = 1 ] \
    || fail "after /summon inside room B the compact level held $inside cow(s), expected 1 (the differential)"
echo "  /summon inside room B: $inside cow (the join was allowed)"
ctl command "execute in $ROOM_DIM run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 5
# The veto: the same summon at the spot outside every room. A kept-out summon
# is a failed command (the entity is taken back out), so its exit is not the
# assertion - the count below is.
ctl command "execute in $ROOM_DIM run summon minecraft:cow $vx.5 $vy $vz.5" >/dev/null || true
ctl wait 20
outside=$(cow_count)
[ "$outside" = 0 ] \
    || fail "after /summon outside every room the compact level held $outside cow(s), expected 0 (the non-player join veto)"
echo "  /summon outside every room: $outside cow(s) (the join was vetoed)"

echo "== the pre-spawn veto: a spawner outside every room spawns no mob =="
# The jar's RoomEventHandler.checkSpawn (FinalizeSpawnEvent): a mob about to
# spawn in the compact level outside every room has its spawn cancelled
# (evt.setSpawnCancelled(true)), while one inside a room spawns. The pin's
# finalize_spawn carries that flag as spawn_cancelled. The join-veto phase
# above drove the join hook; this drives the spawner path
# (SpawnSource::Block), where the mob is finalized before it ever joins.
# The player is in room B here.
read -r rx ry rz <<<"$(feet)"
ctl command "execute in $ROOM_DIM run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 5
# One cow at most, a 1-block range (every try lands beside the block), a short
# cycle, and a player range that covers the player in room B. The custom spawn
# rules keep light and floor out of the leg's way: a spawner refusing for
# light would prove nothing about this slice (the room question is what is
# tested, and the join phase's cow already proved a room entry).
SPAWNER_NBT='{SpawnData:{entity:{id:"minecraft:cow"},custom_spawn_rules:{block_light_limit:[I;0,15],sky_light_limit:[I;0,15]}},SpawnCount:4,MinSpawnDelay:10,MaxSpawnDelay:10,Delay:10,RequiredPlayerRange:48,SpawnRange:1,MaxNearbyEntities:1}'
# spawner_diag X Y Z: the spawner's own saved delay and entity, and the entities
# around the player, printed on the way to a failure.
spawner_diag() {
    ctl command "execute in $ROOM_DIM run data get block $1 $2 $3 Delay" >/dev/null || true
    ctl command "execute in $ROOM_DIM run data get block $1 $2 $3 SpawnData.entity.id" >/dev/null || true
    echo "  spawner diag: $(ctl messages 4 | jq -c '.chat[:3]')" >&2
    echo "  entities near: $(ctl entities 8 | jq -c '[.entities[] | .type] | group_by(.) | map({(.[0]): length}) | add')" >&2
}
# Inside room B (a 3x3x3 interior): the spawner one block off the player. Its
# data is set on the block itself (one command, so no tick can see an empty
# spawner first) and merged again as the brief writes it.
ix=$rx; iy=$ry; iz=$((rz + 1))
ctl command "execute in $ROOM_DIM run setblock $ix $iy $iz minecraft:spawner$SPAWNER_NBT" >/dev/null
ctl command "execute in $ROOM_DIM run data merge block $ix $iy $iz $SPAWNER_NBT" >/dev/null
ctl wait 150
inside=$(cow_count)
if [ "$inside" != 1 ]; then
    spawner_diag "$ix" "$iy" "$iz"
    fail "the spawner inside room B spawned $inside cow(s), expected 1 (the differential)"
fi
echo "  spawner inside room B: $inside cow (the spawn was allowed)"
ctl command "execute in $ROOM_DIM run setblock $ix $iy $iz minecraft:air" >/dev/null
ctl command "execute in $ROOM_DIM run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 5
# Outside every room: the same spawner 20 blocks from room B.
vx=$((rx + 20)); vy=$ry; vz=$((rz + 20))
ctl command "execute in $ROOM_DIM run setblock $vx $vy $vz minecraft:spawner$SPAWNER_NBT" >/dev/null
ctl command "execute in $ROOM_DIM run data merge block $vx $vy $vz $SPAWNER_NBT" >/dev/null
ctl wait 150
outside=$(cow_count)
# The SELFTEST inversion moved to the cooldown phase below; this assertion's
# fail-capability was proven in run 50576902496.
if [ "$outside" != 0 ]; then
    spawner_diag "$vx" "$vy" "$vz"
fi
[ "$outside" = 0 ] \
    || fail "the spawner outside every room spawned $outside cow(s), expected 0 (the pre-spawn veto)"
echo "  spawner outside every room: $outside cow(s) (the spawn was cancelled)"
ctl command "execute in $ROOM_DIM run setblock $vx $vy $vz minecraft:air" >/dev/null
echo "== after_use = break consumes the PSD on a successful exit (gated by damage_psd_on_exit) =="
# The gap row was `damage_psd_on_exit / after_use = damage|break ->
# blocked(no-held-stack-write)`. The jar (`PersonalShrinkingDevice.use`, read at
# 83eaf43a): on a successful room exit, when the damage_psd_on_exit rule is on
# (default FALSE), handleSuccessfulAtomicShift runs - BREAK consumes the stack,
# DAMAGE hurtAndBreak (a no-op: the PSD is stacksTo(1) with no durability),
# DO_NOTHING nothing. A fresh world, so the rule starts at the jar's default.
cat > "$SCRATCH/config/compactmachines.conf" <<'CONF'
# The PSD's options (the jar's ShrinkingDeviceConfiguration).
max_allowed_depth = 5
allow_loops = true
after_use = break
CONF
echo "  wrote $SCRATCH/config/compactmachines.conf (after_use = break)"
JOIN_WORLD=CompactMachinesAfterUse
relaunch
arena
psd_count() { ctl inventory | jq '[.hotbar[], .main[] | select(.item == "compactmachines:personal_shrinking_device")] | length'; }
place_machine 2 100 0 normal
enter_room 2 100 0 2 2
say "compactmachines info"
device_line=$(device_line_matching 'after_use = break') \
    || fail "the device line did not read after_use = break from the config: $(ctl messages 20 | jq -c '.chat')"
echo "  info: $device_line"
# The rule is off (the jar's default): the exit keeps the PSD.
ctl command "gamemode survival @s" >/dev/null
ctl wait 5
[ "$(psd_count)" = 1 ] || fail "expected one PSD before the first exit, held $(psd_count)"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use with after_use = break and the rule off failed"
ctl wait 30
[ "$(dimension)" = "minecraft:overworld" ] || fail "the rule-off PSD use did not leave the room: $(dimension)"
kept=$(psd_count)
[ "$kept" = 1 ] \
    || fail "with damage_psd_on_exit off (the jar's default) the exit consumed the PSD: $kept left"
echo "  exit with damage_psd_on_exit off: the PSD is kept"
# The rule on: the same exit consumes it.
ctl command "gamerule compactmachines:damage_psd_on_exit true" >/dev/null || true
ctl command "gamemode creative @s" >/dev/null
ctl wait 5
enter_room 2 100 0 2 2
ctl command "gamemode survival @s" >/dev/null
ctl wait 5
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use with after_use = break and the rule on failed"
ctl wait 30
[ "$(dimension)" = "minecraft:overworld" ] || fail "the rule-on PSD use did not leave the room: $(dimension)"
left=$(psd_count)
# The SELFTEST inversion moved to the cooldown phase below (this assertion's
# fail-capability was proven in run 50598018567).
want=0
[ "$left" = "$want" ] \
    || fail "after the exit with damage_psd_on_exit on and after_use = break the inventory held $left PSD(s), expected $want (the PSD is consumed)"
echo "  exit with damage_psd_on_exit on: $left PSD(s) (after_use = break consumed it)"
# The after_use differential: the same exit with do_nothing keeps the PSD.
cat > "$SCRATCH/config/compactmachines.conf" <<'CONF'
# The PSD's options (the jar's ShrinkingDeviceConfiguration).
max_allowed_depth = 5
allow_loops = true
after_use = do_nothing
CONF
echo "  rewrote the config with after_use = do_nothing"
JOIN_WORLD=CompactMachinesAfterUse
relaunch
arena
ctl command "gamemode creative @s" >/dev/null
ctl wait 5
place_machine 6 100 0 tiny
enter_room 6 100 0 6 2
ctl command "gamemode survival @s" >/dev/null
ctl wait 5
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use with after_use = do_nothing failed"
ctl wait 30
[ "$(dimension)" = "minecraft:overworld" ] || fail "the do_nothing PSD use did not leave the room: $(dimension)"
kept=$(psd_count)
[ "$kept" = 1 ] \
    || fail "after_use = do_nothing still consumed the PSD: $kept left"
echo "  exit with after_use = do_nothing: the PSD is kept"

echo "== the jar's room commands: rebind, unbind and eject =="
# The jar's remaining room commands (read at 9353542):
#  - `CMEjectSubcommand`: `/compactmachines eject [player]` clears the entry
#    history and sends the player to their respawn point, or the Overworld
#    spawn when they have none (`PlayerUtil.teleportPlayerToRespawnOrOverworld`);
#    the target form needs gamemaster permission.
#  - `CMRebindSubcommand`: `/compactmachines rebind <pos> <room>` points the
#    bound machine at <pos> at another registered room.
#  - `CMUnbindSubcommand`: `/compactmachines unbind <pos>` turns that machine
#    back into the unbound one.
# A fresh world: the entry chain, the machine bindings and the player's
# respawn point are all per world/player.
JOIN_WORLD=CompactMachinesCommands
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the room-commands phase did not start in the Overworld: $(dimension)"

# click_machine X Y Z STAND_X STAND_Z: stand next to the machine and use the PSD on it.
click_machine() {
    ctl command "execute in minecraft:overworld run tp @s $4.5 100 $5.5" >/dev/null
    ctl wait 6
    give_psd
    ctl interact "$1" "$2" "$3" >/dev/null || fail "the PSD click on $1,$2,$3 failed"
}

# Room A: a normal machine at 0,100,0.
place_machine 0 100 0 normal
enter_room 0 100 0 0 2
reply=$(info_reply) || fail "no /compactmachines info reply inside room A"
a_line=$(grep -F ' 7x7x7 size room ' <<<"$reply" | tail -1 || true)
CMD_A=$(code_of "$a_line" || true)
[ -n "$CMD_A" ] || fail "the info reply named no 7x7x7 room A: $reply"
SEEN_CODES+=("$CMD_A")
echo "  room A: $CMD_A (normal, 7x7x7)"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room A failed"
ctl wait 30

# Room B: a tiny machine at 4,100,0 (another size, so the rebind target is told apart).
place_machine 4 100 0 tiny
enter_room 4 100 0 4 2
reply=$(info_reply) || fail "no /compactmachines info reply inside room B"
b_line=$(grep -F ' 3x3x3 size room ' <<<"$reply" | tail -1 || true)
CMD_B=$(code_of "$b_line" || true)
[ -n "$CMD_B" ] || fail "the info reply named no 3x3x3 room B: $reply"
SEEN_CODES+=("$CMD_B")
echo "  room B: $CMD_B (tiny, 3x3x3)"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room B failed"
ctl wait 30

# The differential before the rebind: machine A opens room A.
click_machine 0 100 0 0 2
wait_arrival || fail "the click on machine A moved nobody into a room"
reply=$(info_reply) || fail "no info reply in room A before the rebind"
grep -qF " size room at $CMD_A" <<<"$reply" || fail "machine A opened no room A before the rebind: $reply"
echo "  before the rebind: machine A opened room $CMD_A"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room A (before the rebind) failed"
ctl wait 30

# rebind: machine A now opens room B, proven by the click.
say "compactmachines rebind 0 100 0 $CMD_B"
rebind_line=$(wait_message "is bound to room $CMD_B") \
    || fail "no rebind reply: $(ctl messages 12 | jq -c '.chat')"
echo "  $rebind_line"
click_machine 0 100 0 0 2
wait_arrival || fail "the click on the rebound machine A moved nobody into a room"
reply=$(info_reply) || fail "no info reply in the rebound room"
rebound=$(grep -F " size room at $CMD_B" <<<"$reply" | tail -1 || true)
# The SELFTEST inversion moved to the upgrades phase below (this assertion's
# fail-capability was proven in run 50620031035, whose SELFTEST leg exited 1
# naming the rebind).
[ -n "$rebound" ] \
    || fail "the rebound machine A did not open room $CMD_B: $reply"
grep -qF ' 3x3x3' <<<"$rebound" \
    || fail "the rebound room is not B's 3x3x3: $rebound"
echo "  after the rebind: machine A opened room $CMD_B ($rebound)"
# One rendered frame of the rebound room; the workflow exports SHOT_DIR as the
# e2e-shots artifact and the agent read-opens it (verdict + sha256 recorded as
# text, the PNG deleted afterwards).
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/compactmachines-rebound-room.png" >/dev/null \
    || fail "the rebound room screenshot failed"
echo "  screenshot: $SHOT_DIR/compactmachines-rebound-room.png"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving the rebound room failed"
ctl wait 30

# unbind: the machine becomes unbound, and the next click makes a fresh room.
say "compactmachines unbind 0 100 0"
unbind_line=$(wait_message "is unbound") \
    || fail "no unbind reply: $(ctl messages 12 | jq -c '.chat')"
echo "  $unbind_line"
expect_block 0 100 0 compactmachines:new_machine
click_machine 0 100 0 0 2
wait_arrival || fail "the click on the unbound machine made no fresh room"
reply=$(info_reply) || fail "no info reply in the fresh room"
fresh_line=$(grep -F ' 7x7x7 size room ' <<<"$reply" | tail -1 || true)
CMD_C=$(code_of "$fresh_line" || true)
[ -n "$CMD_C" ] || fail "the unbound machine made no 7x7x7 room: $reply"
{ [ "$CMD_C" != "$CMD_B" ] && [ "$CMD_C" != "$CMD_A" ]; } \
    || fail "the unbind kept the old bound room: $CMD_C"
echo "  after the unbind: a fresh room $CMD_C"

# eject with no respawn point: the Overworld spawn.
ctl command "execute in minecraft:overworld run setworldspawn 0 100 4" >/dev/null
say "compactmachines eject"
ctl wait 20
read -r x y z <<<"$(feet)"
echo "  eject with no respawn point: $x $y $z in $(dimension)"
[ "$(dimension)" = "minecraft:overworld" ] || fail "eject left the player in $(dimension)"
[ "$x $y $z" = "0 100 4" ] \
    || fail "eject landed at $x $y $z, expected the Overworld spawn 0 100 4"
reply=$(info_reply) || fail "no info reply after the eject"
grep -qF 'entries = 0' <<<"$reply" || fail "the entry chain survived the eject: $reply"
echo "  eject cleared the entry chain and landed at the Overworld spawn"

# eject <player> with a respawn point: it wins over the world spawn.
ctl command "execute in minecraft:overworld run spawnpoint @s 2 100 6" >/dev/null
click_machine 0 100 0 0 2
wait_arrival || fail "the machine did not move the player back into the fresh room"
say "compactmachines eject @s"
ctl wait 20
read -r x y z <<<"$(feet)"
echo "  eject @s with a respawn point: $x $y $z in $(dimension)"
[ "$x $y $z" = "2 100 6" ] \
    || fail "eject @s landed at $x $y $z, expected the respawn point 2 100 6"

# The refusals: a rebind to a room that does not exist changes nothing, and an
# unbind of a block that is not a bound machine is refused.
say "compactmachines rebind 0 100 0 ZZZZ-ZZZZ-ZZZZ"
missing=$(wait_message "could not be found") \
    || fail "no room_not_found reply: $(ctl messages 12 | jq -c '.chat')"
echo "  $missing"
say "compactmachines unbind 5 100 5"
refused=$(wait_message "No bound machine") \
    || fail "no refusal for unbinding a non-machine: $(ctl messages 12 | jq -c '.chat')"
echo "  $refused"
click_machine 0 100 0 0 2
wait_arrival || fail "the machine stopped working after the refused rebind"
reply=$(info_reply) || fail "no info reply after the refused rebind"
grep -qF " size room at $CMD_C" <<<"$reply" || fail "the refused rebind changed the machine's room: $reply"
echo "  the refused rebind left the machine bound to room $CMD_C"

echo "== the PSD's 25-tick cooldown is the real item cooldown (the pin's ItemCooldowns) =="
# The jar-numbers table kept the 25-tick cooldown server-side because the pin
# had no helper to put a cooldown on a mod item. The pin now has the item
# cooldown surfaces (PlayerRef::set_item_cooldown / remove_item_cooldown /
# has_item_cooldown / item_cooldown_percent), so the port sets the jar's
# 25-tick cooldown on the device itself: the game skips cooldown items, the
# client draws it, and /compactmachines info prints it.
# A fresh world: the entry chain and the cooldown are per player.
JOIN_WORLD=CompactMachinesCooldown
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the cooldown phase did not start in the Overworld: $(dimension)"
place_machine 2 100 0 normal
enter_room 2 100 0 2 2
# The newest Cooldown line of a fresh /compactmachines info, read from the
# game log: the client chat window can lag seconds on the hosted runner and
# this line is only true for 25 ticks. Each call must find a line NEWER than
# the previous read (the info command prints the line every time), so the
# two reads are compared through globals - a command substitution would run
# the function in a subshell and lose the remembered line (measured: run
# 50604906402 read the first line twice).
LAST_COOL=""
COOL=""
cooldown_readout() {
    local i line
    say "compactmachines info"
    for i in $(seq 1 60); do
        line=$(ctl logs --lines 400 2>/dev/null | grep 'Cooldown: ' | tail -1 || true)
        if [ -n "$line" ] && [ "$line" != "$LAST_COOL" ]; then
            LAST_COOL=$line
            COOL=$line
            return 0
        fi
        ctl wait 2 >/dev/null || true
    done
    return 1
}
# Leave: the exit starts the jar's 25-tick cooldown on the device.
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving the room failed"
for _ in $(seq 1 60); do
    read -r x y z <<<"$(feet)"
    [ "$y" -gt 2 ] && break
    ctl wait 2 >/dev/null
done
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the exit did not return the player to the Overworld machine: $(dimension) at $x $y $z"
cooldown_readout || fail "no Cooldown line in the info reply after the exit"
cool=$COOL
echo "  cooldown right after the exit: $cool"
case "$cool" in
    *"Cooldown: none"*) fail "the PSD's item cooldown is not running after the exit: '$cool'" ;;
esac
ticks=$(sed -n 's/.*Cooldown: [0-9.]* (\([0-9]*\) of [0-9]* ticks left).*/\1/p' <<<"$cool")
[ -n "$ticks" ] && [ "$ticks" -gt 0 ] \
    || fail "the cooldown readout is not above zero: '$cool'"
# A second click within it is swallowed: the player stays at the machine.
# (The click after the cooldown, below, is the differential that proves this
# click reaches the machine at all.)
before=$(feet)
ctl interact 2 100 0 >/dev/null || fail "the machine click inside the cooldown failed"
moved=0
for _ in $(seq 1 20); do
    ctl wait 2 >/dev/null
    [ "$(feet)" != "$before" ] && { moved=1; break; }
done
after=$(feet)
# The SELFTEST inversion moved to the upgrades phase below (this assertion's
# fail-capability was proven in run 50607792345).
[ "$moved" = 0 ] \
    || fail "the machine click inside the cooldown moved the player from '$before' to '$after'"
echo "  a click inside the cooldown: player stayed at $before"
# After it ends: the readout is none and the same click enters.
ctl wait 30
cooldown_readout || fail "no Cooldown line after the wait"
cool=$COOL
echo "  cooldown after 30 ticks: $cool"
case "$cool" in
    *"Cooldown: none"*) ;;
    *) fail "the cooldown still runs after 30 ticks: '$cool'" ;;
esac
ctl interact 2 100 0 >/dev/null || fail "the machine click after the cooldown failed"
wait_arrival || fail "the click after the cooldown moved nobody into the room"
echo "  after the cooldown the same click entered the room"

echo "== the jar's remaining command words: upgrades and enable_basic_templates =="
# The jar's last two command words (read at 9353542):
#  - `RoomUpgradesSubcommand`: `/compactmachines upgrades add|remove <id>` is a
#    gamemaster command that applies a `RoomUpgradeComponentType` to the held
#    item's upgrade list. The only two types the jar registers in code
#    (`tree_cutter`, `chunk_loader`) are gated behind the mod's own
#    `room_upgrades` feature flag, and the room-side upgrade inventory, menu and
#    event processors are not ported: this port registers no upgrade type, so
#    every id is refused and the held item keeps its components.
#  - `EnableBasicTemplatesSubcommand`: `/compactmachines enable_basic_templates`
#    is only *registered* when no template exists; it enables the jar's
#    `basic_templates` datapack. This port's eight templates (and the pack's
#    eight machine recipes) are built in, so its reply is the readout: they are
#    already available.
JOIN_WORLD=CompactMachinesUpgrades
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the upgrades phase did not start in the Overworld: $(dimension)"
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl wait 4
say "compactmachines give new compactmachines:normal"
ctl wait 6
ctl select compactmachines:new_machine >/dev/null \
    || fail "no machine item to hold for the upgrades command: $(ctl inventory | jq -c '{counts, hotbar, main}')"
ctl wait 4
held_before=$(ctl inventory | jq -c '.held')
say "compactmachines upgrades add compactmachines:tree_cutter"
upgrade_line=$(wait_message "No room upgrades are registered (compactmachines:tree_cutter)") \
    || fail "no upgrades add refusal: $(ctl messages 12 | jq -c '.chat')"
echo "  $upgrade_line"
held_after=$(ctl inventory | jq -c '.held')
# The SELFTEST inversion moved to the rooms-find phase below (this assertion's
# fail-capability was proven in run 50633556367, whose SELFTEST leg exited 1
# naming the upgrades readout).
[ "$held_before" = "$held_after" ] \
    || fail "upgrades add changed the held machine item: $held_before -> $held_after"
echo "  upgrades add changed no component: $held_after"
# remove answers the same refusal with its own id (the jar's remove arm reads an
# argument it never declares - the port parses the same id as add).
say "compactmachines upgrades remove compactmachines:chunk_loader"
remove_line=$(wait_message "No room upgrades are registered (compactmachines:chunk_loader)") \
    || fail "no upgrades remove refusal: $(ctl messages 12 | jq -c '.chat')"
echo "  $remove_line"
say "compactmachines enable_basic_templates"
templates_line=$(wait_message "already available") \
    || fail "no enable_basic_templates reply: $(ctl messages 12 | jq -c '.chat')"
echo "  $templates_line"
# ... and give new still works for any template: the datapack's whole purpose is
# already in the port, with no pack to enable.
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl wait 4
say "compactmachines give new compactmachines:tiny"
given=0
for _ in $(seq 1 40); do
    if ctl inventory | jq -e '[.hotbar[], .main[] | select(.item == "compactmachines:new_machine") | select((.components // "") | contains("compactmachines:tiny"))] | length == 1' >/dev/null 2>&1; then
        given=1
        break
    fi
    ctl wait 4
done
[ "$given" = 1 ] \
    || fail "give new tiny gave no tiny machine after enable_basic_templates: $(ctl inventory | jq -c '{counts, hotbar, main}')"
echo "  give new tiny still works: the template component is on the item"
if [ "$SELFTEST" != 1 ]; then
    # One rendered frame of the readout; the workflow exports SHOT_DIR as the
    # e2e-shots artifact and the agent read-opens it (verdict + sha256 recorded
    # as text, the PNG deleted afterwards).
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/compactmachines-upgrades-readout.png" >/dev/null \
        || fail "the upgrades readout screenshot failed"
    echo "  screenshot: $SHOT_DIR/compactmachines-upgrades-readout.png"
fi

echo "== the jar's rooms subcommands: summary and find =="
# The jar's room subcommands (read at 9353542):
#  - `CMRoomsSubcommand.make()`: `rooms summary` answers the registered room count
#    (its FIXME notes the count is not per dimension).
#  - `CMFindRoomSubcommand.create()`: `rooms find chunk <column>` answers the room
#    whose outer bounds cover that chunk; `find connected_to <pos>` the room a
#    bound machine opens (refused for a non-machine block); `find player
#    <player>` the room the player's chunk is in, refused outside the compact
#    dimension.
# A fresh world with exactly two rooms, A (normal) and B (tiny), so the summary's
# count is known.
JOIN_WORLD=CompactMachinesRoomsFind
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the rooms-find phase did not start in the Overworld: $(dimension)"

# command_reply LINE: run one chat command after a unique marker and print only the
# lines newer than it (one command answers one line, so staleness cannot leak in).
command_reply() {
    local mark="CMD-MARK-$RANDOM$RANDOM" i reply
    ctl command "say $mark" >/dev/null
    say "$1"
    for i in $(seq 1 40); do
        reply=$(ctl messages 60 | jq -r '.chat | reverse | .[]?' | awk -v m="$mark" 'index($0,m){f=1;next} f')
        if [ -n "$reply" ]; then
            printf '%s\n' "$reply"
            return 0
        fi
        ctl wait 2 >/dev/null || true
    done
    return 1
}

# Room A: a normal machine at 0,100,0.
place_machine 0 100 0 normal
enter_room 0 100 0 0 2
reply=$(info_reply) || fail "no info reply inside room A"
a_line=$(grep -F ' 7x7x7 size room ' <<<"$reply" | tail -1 || true)
CMD_A=$(code_of "$a_line" || true)
[ -n "$CMD_A" ] || fail "the info reply named no 7x7x7 room A: $reply"
SEEN_CODES+=("$CMD_A")
read -r ax ay az <<<"$(feet)"
echo "  room A: $CMD_A (normal) at $ax $ay $az"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room A failed"
ctl wait 30

# Room B: a tiny machine at 4,100,0.
place_machine 4 100 0 tiny
enter_room 4 100 0 4 2
reply=$(info_reply) || fail "no info reply inside room B"
b_line=$(grep -F ' 3x3x3 size room ' <<<"$reply" | tail -1 || true)
CMD_B=$(code_of "$b_line" || true)
[ -n "$CMD_B" ] || fail "the info reply named no 3x3x3 room B: $reply"
SEEN_CODES+=("$CMD_B")
read -r bx by bz <<<"$(feet)"
echo "  room B: $CMD_B (tiny) at $bx $by $bz"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room B failed"
ctl wait 30

# rooms summary: the jar's registered-room count. The world holds exactly A and B.
line=$(command_reply "compactmachines rooms summary") \
    || fail "no rooms summary reply: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
summary_count=$(sed -n 's/.*Number of registered rooms: \([0-9][0-9]*\).*/\1/p' <<<"$line")
[ -n "$summary_count" ] || fail "the summary line carries no count: $line"
# The SELFTEST inversion moved to the player-target phase below (this
# assertion's fail-capability was proven in run 50647863828).
[ "$summary_count" = 2 ] \
    || fail "the summary counted $summary_count rooms, expected the 2 this world made (A and B)"
echo "  summary: 2 rooms (A and B)"

# rooms find chunk: each room's own column names it; an empty chunk is refused.
line=$(command_reply "compactmachines rooms find chunk $ax $az") \
    || fail "no find chunk reply for A's chunk: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "has ID: $CMD_A" <<<"$line" \
    || fail "find chunk at $ax $az did not name room A ($CMD_A): $line"
line=$(command_reply "compactmachines rooms find chunk $bx $bz") \
    || fail "no find chunk reply for B's chunk: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "has ID: $CMD_B" <<<"$line" \
    || fail "find chunk at $bx $bz did not name room B ($CMD_B): $line"
line=$(command_reply "compactmachines rooms find chunk 0 0") \
    || fail "no find chunk reply for the empty chunk: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "Room not found at chunk: [0, 0]" <<<"$line" \
    || fail "find chunk in the empty chunk was not refused: $line"

# rooms find connected_to: machine A names room A; a non-machine block is refused.
line=$(command_reply "compactmachines rooms find connected_to 0 100 0") \
    || fail "no find connected_to reply for machine A: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "bound to a 7x7x7 size room at $CMD_A" <<<"$line" \
    || fail "find connected_to at machine A did not name room A ($CMD_A): $line"
line=$(command_reply "compactmachines rooms find connected_to 5 100 5") \
    || fail "no find connected_to reply for the non-machine: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "No bound machine at 5 100 5" <<<"$line" \
    || fail "find connected_to at a non-machine was not refused: $line"

# rooms find player: inside A it names A; from the Overworld it is refused.
click_machine 0 100 0 0 2
wait_arrival || fail "the click on machine A moved nobody into room A"
line=$(command_reply "compactmachines rooms find player @s") \
    || fail "no find player reply inside room A: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "is inside room $CMD_A" <<<"$line" \
    || fail "find player inside room A did not name it ($CMD_A): $line"
# One rendered frame of the readout; the workflow exports SHOT_DIR as the
# e2e-shots artifact and the agent read-opens it (verdict + sha256 recorded as
# text, the PNG deleted afterwards).
if [ "$SELFTEST" != 1 ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/compactmachines-rooms-find.png" >/dev/null \
        || fail "the rooms find screenshot failed"
    echo "  screenshot: $SHOT_DIR/compactmachines-rooms-find.png"
fi
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room A (after find player) failed"
ctl wait 30
line=$(command_reply "compactmachines rooms find player @s") \
    || fail "no find player reply from the Overworld: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "not in the compact dimension" <<<"$line" \
    || fail "find player outside the compact dimension was not refused: $line"

echo "== the jar's player-target forms of give and teleport =="
# The jar's give/teleport take an optional player argument:
#  - CMGiveMachineSubcommand: `give new <template>` / `give existing <room>` and
#    the giveSpecificPlayer branch `give <player> new <template>` /
#    `give <player> existing <room>` (EntityArgument.getPlayer).
#  - CMTeleportSubcommand: `teleport <room>` and `teleport <player> <room>`.
# The pin's typed `player` argument resolves a selector to one online player
# (CommandArgumentValue::Player), and the glue rebuilds the words the runtime
# grammar parses with the player's UUID between the literals. The single-player
# harness cannot make the target differ from the source; the proof that the
# argument is real and resolved is the dispatcher refusing an empty selector
# at the end of this phase.
# Room A (CMD_A) exists from the phase above and the player is in the Overworld.

# give @s new <template>: the target form of give new.
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl wait 4
say "compactmachines give @s new compactmachines:tiny"
given=0
for _ in $(seq 1 40); do
    if ctl inventory | jq -e '[.hotbar[], .main[] | select(.item == "compactmachines:new_machine") | select((.components // "") | contains("compactmachines:tiny"))] | length == 1' >/dev/null 2>&1; then
        given=1
        break
    fi
    ctl wait 4
done
[ "$given" = 1 ] \
    || fail "give @s new tiny gave no tiny machine: $(ctl inventory | jq -c '{counts, hotbar, main}')"
echo "  give @s new compactmachines:tiny: one new_machine whose room_template is tiny"

# give @s existing <room A>: the target form of give existing.
ctl command "clear @s compactmachines:machine" >/dev/null || true
ctl wait 4
say "compactmachines give @s existing $CMD_A"
given=0
for _ in $(seq 1 40); do
    if ctl inventory | jq -e --arg code "$CMD_A" '[.hotbar[], .main[] | select(.item == "compactmachines:machine") | select((.components // "") | contains($code))] | length == 1' >/dev/null 2>&1; then
        given=1
        break
    fi
    ctl wait 4
done
[ "$given" = 1 ] \
    || fail "give @s existing $CMD_A gave no bound machine: $(ctl inventory | jq -c '{counts, hotbar, main}')"
echo "  give @s existing $CMD_A: one machine carrying A's room_code"

# teleport @s <room A>: the target form of teleport enters the room.
say "compactmachines teleport @s $CMD_A"
wait_arrival || fail "teleport @s $CMD_A moved nobody into a room"
read -r tx ty tz <<<"$(feet)"
reply=$(info_reply) || fail "no info reply after teleport @s"
grep -qF " size room at $CMD_A" <<<"$reply" \
    || fail "teleport @s $CMD_A did not arrive in room A: $reply"
echo "  teleport @s $CMD_A: arrived at $tx $ty $tz, the info room line names A"
# The SELFTEST inversion moved to the piston phase below (this assertion's
# fail-capability was proven in run 50672583578, whose SELFTEST leg exited 1).

# An unknown room is refused and moves nobody.
before=$(feet)
line=$(command_reply "compactmachines teleport @s ZZZZ-ZZZZ-ZZZZ") \
    || fail "no refusal for an unknown room: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "could not be found" <<<"$line" \
    || fail "the unknown room was not refused: $line"
after=$(feet)
[ "$before" = "$after" ] \
    || fail "the refused teleport moved the player: $before -> $after"

# A player argument matching nobody online is refused by the dispatcher, before
# the mod command runs: the typed argument is real, not a word the glue ignores.
# `@p` is a single-player selector, so an impossible tag filter empties it (a
# multi-player selector like @a is refused earlier as "more than one").
line=$(command_reply "compactmachines give @p[tag=zzz_no_such_tag] new compactmachines:tiny") \
    || fail "no dispatcher refusal for an empty player selector: $(ctl messages 12 | jq -c '.chat')"
echo "  $line"
grep -qF "No player was found" <<<"$line" \
    || fail "the empty player selector was not refused by the dispatcher: $line"

if [ "$SELFTEST" != 1 ]; then
    # One rendered frame of the room the target teleport entered; the workflow
    # exports SHOT_DIR as the e2e-shots artifact and the agent read-opens it.
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/compactmachines-target-forms.png" >/dev/null \
        || fail "the target-forms screenshot failed"
    echo "  screenshot: $SHOT_DIR/compactmachines-target-forms.png"
fi

echo "== the machine's piston push reaction (IGNORE_ENTITY) =="
# Machines.java gives both machine blocks `.pushReaction(PushReaction.IGNORE)` (and
# `.instrument(COW_BELL)`, which the content schema still cannot declare), carried as
# data/compactmachines/horizon/block/{machine,new_machine}.json's
# "push_reaction": "IGNORE_ENTITY". A piston aimed at a machine must not move it while
# an identical piston pushes a stone block (the differential: the rig is powered).
arena
ctl command "execute in minecraft:overworld run setblock 10 100 10 minecraft:piston[facing=east]" >/dev/null
ctl command "execute in minecraft:overworld run setblock 11 100 10 compactmachines:new_machine" >/dev/null
ctl command "execute in minecraft:overworld run setblock 10 100 12 minecraft:piston[facing=east]" >/dev/null
ctl command "execute in minecraft:overworld run setblock 11 100 12 minecraft:stone" >/dev/null
ctl wait 4
expect_block 11 100 10 compactmachines:new_machine
expect_block 11 100 12 minecraft:stone
# Power both pistons from behind with a redstone block.
ctl command "execute in minecraft:overworld run setblock 9 100 10 minecraft:redstone_block" >/dev/null
ctl command "execute in minecraft:overworld run setblock 9 100 12 minecraft:redstone_block" >/dev/null
ctl wait 10
# The differential: the identical piston pushed its stone one block east.
expect_block 12 100 12 minecraft:stone
stone_left=$(block_name 11 100 12)
[ "$stone_left" != "minecraft:stone" ] \
    || fail "the piston did not push the stone; the rig is not powered"
echo "  the piston pushed the stone: 11,100,12 is now $stone_left"
machine_now=$(block_name 11 100 10)
# The SELFTEST inversion moved to the block-entity phase below (this assertion's
# fail-capability was proven in run 50684269573, whose SELFTEST leg exited 1
# naming the push reaction).
[ "$machine_now" = "compactmachines:new_machine" ] \
    || fail "the piston moved the machine: 11,100,10 is now $machine_now"
echo "  the machine at 11,100,10 stayed: $machine_now (the piston did not push it)"

echo "== the machine's block entity is a read source beside the world file =="
# The pin's block-entity surface (the old API 18 `native_with_mod_block_entity`):
# a hook reaches a block entity at a position (`host.block_entity(level, pos)`)
# and reads or writes its saved compound (`BlockEntityRef::data`, `merge_data`,
# `replace_data`). The jar's machine block entities hold the room code
# (`room_code`, a bound machine) or the template id (`template_id`, an unbound
# one), plus the owner; this port kept that state only in
# <world>/compactmachines/rooms.dat. The ruling this phase proves: the world
# file stays the authority (it holds the room records, the entry history and the
# binding) and the machine's block entity is a read source beside it, consulted
# when the file names nothing for that machine - so a crash between a bind and
# the next save cannot make a placed machine forget its room.
JOIN_WORLD=CompactMachinesBlockEntity
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the block-entity phase did not start in the Overworld: $(dimension)"

# Room A from a normal machine at 0,100,0.
place_machine 0 100 0 normal
enter_room 0 100 0 0 2
reply=$(info_reply) || fail "no info reply inside the block-entity phase's room A"
a_line=$(grep -F ' 7x7x7 size room ' <<<"$reply" | tail -1 || true)
BE_A=$(code_of "$a_line" || true)
[ -n "$BE_A" ] || fail "the info reply named no 7x7x7 room A: $reply"
SEEN_CODES+=("$BE_A")
echo "  room A: $BE_A"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room A failed"
ctl wait 30

BE_STORE="$SCRATCH/saves/$JOIN_WORLD/compactmachines/rooms.dat"
grep -q "^machine minecraft:overworld 0 100 0 bound $BE_A$" "$BE_STORE" \
    || fail "the store has no bound machine line for A: $(grep '^machine ' "$BE_STORE" 2>/dev/null | tail -3)"
# The block entity carries the same code (vanilla's own command reads it).
data_reply=$(ctl command "data get block 0 100 0" 2>&1 | tr -d '\n')
echo "  data get block 0 100 0: $data_reply"
grep -qF "$BE_A" <<<"$data_reply" \
    || fail "the machine's block entity does not carry room A's code: $data_reply"

# Lose the world file's machine line, as a crash between the bind and the save
# would: the room's own record stays, only the machine's binding goes.
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
sed -i "/^machine minecraft:overworld 0 100 0 bound $BE_A$/d" "$BE_STORE"
grep -q "^machine minecraft:overworld 0 100 0 " "$BE_STORE" \
    && fail "the machine line was not deleted from $BE_STORE"
echo "  deleted the machine line of A from the world file"
launch "$GAME" "$JOIN_WORLD"
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the relaunch after the deletion did not return the player to the Overworld: $(dimension)"

click_machine 0 100 0 0 2
wait_arrival || fail "the machine whose world-file line was deleted moved nobody into a room"
reply=$(info_reply) || fail "no info reply in the room the recovered machine opened"
recovered=$(grep -F " size room at $BE_A" <<<"$reply" | tail -1 || true)
echo "  after the store line was deleted: ${recovered:-<no room A line>}"
# The SELFTEST inversion moved to the drop phase below (this assertion's
# fail-capability was proven in run 50713682870, whose SELFTEST leg exited 1
# naming room A).
[ -n "$recovered" ] \
    || fail "the machine did not open room $BE_A after its world-file line was deleted (the block entity was not read): $reply"
# The store learned the binding back from the block.
grep -q "^machine minecraft:overworld 0 100 0 bound $BE_A$" "$BE_STORE" \
    || fail "the store did not adopt the machine's own saved code"
echo "  the store adopted the block entity's binding again"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving the recovered room A failed"
ctl wait 30

# Differential 1 (the brief's): a machine carrying nothing makes a fresh room.
place_machine 4 100 0 tiny
click_machine 4 100 0 4 2
wait_arrival || fail "the fresh tiny machine moved nobody into a room"
reply=$(info_reply) || fail "no info reply in the fresh room"
fresh_line=$(grep -F ' 3x3x3 size room ' <<<"$reply" | tail -1 || true)
BE_FRESH=$(code_of "$fresh_line" || true)
[ -n "$BE_FRESH" ] || fail "the fresh tiny machine made no 3x3x3 room: $reply"
[ "$BE_FRESH" != "$BE_A" ] || fail "the fresh machine opened room A instead of a new room"
echo "  a machine with no stored code made a fresh room $BE_FRESH"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving the fresh room failed"
ctl wait 30

# Differential 2: the saved TEMPLATE is a source too. A tiny new_machine is placed,
# its pending line deleted, and the click still makes a 3x3x3 room (the block's
# template_id) instead of the normal fallback a bare click would give.
place_machine 8 100 0 tiny
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
sed -i "/^machine minecraft:overworld 8 100 0 pending tiny /d" "$BE_STORE"
grep -q "^machine minecraft:overworld 8 100 0 " "$BE_STORE" \
    && fail "the pending machine line was not deleted from $BE_STORE"
echo "  deleted the pending line of the tiny machine at 8,100,0"
launch "$GAME" "$JOIN_WORLD"
click_machine 8 100 0 8 2
wait_arrival || fail "the machine whose pending line was deleted moved nobody"
reply=$(info_reply) || fail "no info reply in the room the template-recovered machine opened"
templ_line=$(grep -F ' 3x3x3 size room ' <<<"$reply" | tail -1 || true)
[ -n "$templ_line" ] \
    || fail "the machine made no 3x3x3 room after its pending line was deleted (the template was not read): $reply"
echo "  after the pending line was deleted: the block's template made $templ_line"

echo "== the machine's drop reads its block entity =="
# The jar's machine loot is `copy_components` with `source: block_entity` (the
# room code or the template id, off the block entity). The port used to read
# only its registry file, so a machine broken after its line was lost dropped a
# plain item. The pin's block_drops (v2) carries the block entity and holds its
# saved data through the event after the block is gone
# (level.block_entity_data), which loot_drops cannot do: it has no block
# entity, and it is never asked for a level-side break.
JOIN_WORLD=CompactMachinesMachineDrop
relaunch
arena
[ "$(dimension)" = "minecraft:overworld" ] \
    || fail "the drop phase did not start in the Overworld: $(dimension)"
DROP_STORE="$SCRATCH/saves/$JOIN_WORLD/compactmachines/rooms.dat"

# A bound machine at 0,100,0: room A is created, entered and left.
place_machine 0 100 0 normal
enter_room 0 100 0 0 2
reply=$(info_reply) || fail "no info reply inside the drop phase's room A"
drop_line=$(grep -F ' 7x7x7 size room ' <<<"$reply" | tail -1 || true)
DROP_A=$(code_of "$drop_line" || true)
[ -n "$DROP_A" ] || fail "the info reply named no 7x7x7 room A: $reply"
SEEN_CODES+=("$DROP_A")
echo "  room A: $DROP_A"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room A failed"
ctl wait 30

# A creative break never drops (the engine's drop branch is `if !creative`) and
# the machine requires a correct tool: survival with a pickaxe. The pickaxe is
# written into hotbar slot 1 (`/give` may fill the main inventory first), and
# selected by slot, so every later break just re-selects slot 1.
ctl command "clear @s compactmachines:machine" >/dev/null || true
ctl command "item replace entity @s hotbar.0 with minecraft:diamond_pickaxe 1" >/dev/null \
    || fail "the harness could not put the pickaxe in the hotbar"
ctl select 1 >/dev/null || fail "hotbar slot 1 did not select"

# Lose the world file's machine line, as a crash between the bind and the save
# would: the room's own record stays, only the machine's binding goes.
ctl save >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 3
sed -i "/^machine minecraft:overworld 0 100 0 bound $DROP_A$/d" "$DROP_STORE"
grep -q "^machine minecraft:overworld 0 100 0 " "$DROP_STORE" \
    && fail "the machine line was not deleted from $DROP_STORE"
echo "  deleted the machine line of A from the world file"
launch "$GAME" "$JOIN_WORLD"
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 0.5 100 2.5" >/dev/null
ctl select 1 >/dev/null || fail "the pickaxe's hotbar slot did not select after the relaunch"
ctl wait 4

# Break it: the block entity still knows A, the file does not.
break_reply=$(ctl break 0 100 0 --timeout 60) \
    || fail "breaking the machine at 0,100,0 failed: $break_reply"
echo "  break 0 100 0: $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
carried=0
if ctl inventory | jq -e --arg code "$DROP_A" --arg color "#FBF236" '
    [.hotbar[], .main[] | select(.item == "compactmachines:machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains($code))
      and (($m[0].components // "") | contains("\"compactmachines:machine_color\":\"\($color)\""))' >/dev/null; then
    carried=1
fi
# The SELFTEST inversion moved to the unbound machine's drop below (this
# assertion's fail-capability was proven in run 50781765763, whose SELFTEST leg
# exited 1 on it).
[ "$carried" = 1 ] \
    || fail "the broken machine dropped no item carrying $DROP_A and its normal-template colour #FBF236 (the block entity was not read): $(ctl inventory | jq -c '{hotbar, main}')"
echo "  the drop carries room A's code and colour: $DROP_A #FBF236"

# Differential 1: a machine whose line is intact drops the same item.
ctl command "gamemode creative @s" >/dev/null
place_machine 4 100 0 tiny
click_machine 4 100 0 4 2
wait_arrival || fail "the differential machine moved nobody into a room"
reply=$(info_reply) || fail "no info reply in the differential room"
diff_line=$(grep -F ' 3x3x3 size room ' <<<"$reply" | tail -1 || true)
DROP_B=$(code_of "$diff_line" || true)
[ -n "$DROP_B" ] || fail "the differential machine made no 3x3x3 room: $reply"
SEEN_CODES+=("$DROP_B")
echo "  differential room B: $DROP_B"
ctl look 0 -90 >/dev/null
ctl use-item >/dev/null || fail "the PSD use leaving room B failed"
ctl wait 30
ctl command "clear @s compactmachines:machine" >/dev/null || true
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 4.5 100 2.5" >/dev/null
ctl select 1 >/dev/null || fail "the pickaxe's hotbar slot did not select before the differential break"
ctl wait 4
break_reply=$(ctl break 4 100 0 --timeout 60) \
    || fail "breaking the differential machine at 4,100,0 failed: $break_reply"
echo "  break 4 100 0: $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
ctl inventory | jq -e --arg code "$DROP_B" --arg color "#C95B13" '
    [.hotbar[], .main[] | select(.item == "compactmachines:machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains($code))
      and (($m[0].components // "") | contains("\"compactmachines:machine_color\":\"\($color)\""))' >/dev/null \
    || fail "the machine with its line intact dropped no item carrying $DROP_B and its tiny-template colour #C95B13: $(ctl inventory | jq -c '{hotbar, main}')"
echo "  the machine with its line intact dropped an item carrying B's code and colour: $DROP_B #C95B13"

# Differential 2: a machine block with no saved binding and no file line drops
# the plain item with the jar's white colour default (the colour attachment always
# has a value; the template does not).
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl command "execute in minecraft:overworld run setblock 8 100 0 compactmachines:new_machine" >/dev/null
ctl wait 4
expect_block 8 100 0 compactmachines:new_machine
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 8.5 100 2.5" >/dev/null
ctl select 1 >/dev/null || fail "the pickaxe's hotbar slot did not select before the plain break"
ctl wait 4
break_reply=$(ctl break 8 100 0 --timeout 60) \
    || fail "breaking the plain machine at 8,100,0 failed: $break_reply"
echo "  break 8 100 0: $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
ctl inventory | jq -e '
    [.hotbar[], .main[] | select(.item == "compactmachines:new_machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains("\"compactmachines:machine_color\":\"#FFFFFF\""))
      and (($m[0].components // "") | (contains("room_template") | not))
      and (($m[0].components // "") | (contains("room_code") | not))' >/dev/null \
    || fail "a machine with no saved data did not drop a white plain new_machine: $(ctl inventory | jq -c '{hotbar, main}')"
echo "  a machine with no block data dropped a plain new_machine carrying #FFFFFF"

echo "== the unbound machine's drop carries its template and colour =="
# The jar's new_machine loot is `copy_components` of `room_template` and
# `machine_color` from the block entity: a placed tiny machine saves both, so
# breaking it unbound must drop a new_machine carrying both.
ctl command "gamemode creative @s" >/dev/null
place_machine 4 100 0 tiny
# The harness's placement keeps the held stack in creative: clear it so the only
# new_machine in the inventory is the broken block's drop.
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl command "item replace entity @s hotbar.0 with minecraft:diamond_pickaxe 1" >/dev/null \
    || fail "the harness could not put the pickaxe in the hotbar"
ctl select 1 >/dev/null || fail "hotbar slot 1 did not select before the unbound break"
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 4.5 100 2.5" >/dev/null
ctl wait 4
break_reply=$(ctl break 4 100 0 --timeout 60) \
    || fail "breaking the unbound machine at 4,100,0 failed: $break_reply"
echo "  break 4 100 0 (unbound): $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
# The colour is asserted in both modes; SELFTEST inverts only the template.
ctl inventory | jq -e '
    [.hotbar[], .main[] | select(.item == "compactmachines:new_machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains("\"compactmachines:machine_color\":\"#C95B13\""))' >/dev/null \
    || fail "the unbound machine's drop carried no tiny-template colour #C95B13: $(ctl inventory | jq -c '{hotbar, main}')"
template_carried=0
if ctl inventory | jq -e '
    [.hotbar[], .main[] | select(.item == "compactmachines:new_machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains("\"compactmachines:room_template\":\"compactmachines:tiny\""))' >/dev/null; then
    template_carried=1
fi
[ "$template_carried" = 1 ] \
    || fail "the unbound machine's drop carried no template (the block entity was not read): $(ctl inventory | jq -c '{hotbar, main}')"
echo "  the unbound machine's drop carries its template and colour: compactmachines:tiny #C95B13"
# This assertion's fail-capability was proven in run 50808658297; SELFTEST now inverts
# the dye phase below.

echo "== a dye sets a machine's colour =="
# The jar's `tryDyingMachine` (both machine blocks' useOn): a DyeItem writes the dye's
# firework colour into the block entity's `machine_color` and, outside creative, shrinks
# the held stack by one. The break's drop is the colour readout.
ctl command "gamemode creative @s" >/dev/null
place_machine 4 100 0 normal
# The harness's placement keeps the held stack in creative: clear it so the only
# new_machine in the inventory is the broken block's drop.
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s minecraft:red_dye" >/dev/null || true
ctl give minecraft:red_dye 2 >/dev/null || fail "the harness could not give the red dye: $(ctl inventory | jq -c '{counts, hotbar, main}')"
ctl wait 2
ctl select minecraft:red_dye >/dev/null || fail "the red dye is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar, main}')"
ctl command "execute in minecraft:overworld run tp @s 4.5 100 2.5" >/dev/null
ctl wait 4
ctl interact 4 100 0 >/dev/null || fail "the red dye click on the machine at 4,100,0 failed"
ctl wait 6
ctl inventory | jq -e '[.hotbar[], .main[] | select(.item == "minecraft:red_dye") | .count] | add == 1' >/dev/null \
    || fail "the dye was not consumed by exactly one (survival): $(ctl inventory | jq -c '{hotbar, main}')"
echo "  the red dye on the normal machine consumed exactly one dye"
ctl command "item replace entity @s hotbar.0 with minecraft:diamond_pickaxe 1" >/dev/null \
    || fail "the harness could not put the pickaxe in the hotbar"
ctl select 1 >/dev/null || fail "hotbar slot 1 did not select before the dyed break"
ctl wait 4
break_reply=$(ctl break 4 100 0 --timeout 60) \
    || fail "breaking the dyed machine at 4,100,0 failed: $break_reply"
echo "  break 4 100 0 (dyed): $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
dyed_color=0
if ctl inventory | jq -e '
    [.hotbar[], .main[] | select(.item == "compactmachines:new_machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains("\"compactmachines:machine_color\":\"#B3312C\""))' >/dev/null; then
    dyed_color=1
fi
# The SELFTEST inversion moved to the tint phase below (this assertion's
# fail-capability was proven in run 50976065125, whose SELFTEST leg exited 1
# naming the dye's #B3312C).
[ "$dyed_color" = 1 ] \
    || fail "the dyed machine's drop carried no dye colour #B3312C: $(ctl inventory | jq -c '{hotbar, main}')"
echo "  the dyed machine's drop carries the dye's colour: #B3312C"
# The differential: the same machine without the dye keeps the template's colour.
ctl command "gamemode creative @s" >/dev/null
place_machine 4 100 0 normal
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 4.5 100 2.5" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:diamond_pickaxe 1" >/dev/null
ctl select 1 >/dev/null || fail "hotbar slot 1 did not select before the undyed break"
ctl wait 4
break_reply=$(ctl break 4 100 0 --timeout 60) \
    || fail "breaking the undyed machine at 4,100,0 failed: $break_reply"
echo "  break 4 100 0 (undyed): $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
ctl inventory | jq -e '
    [.hotbar[], .main[] | select(.item == "compactmachines:new_machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains("\"compactmachines:machine_color\":\"#FBF236\""))' >/dev/null \
    || fail "the undyed normal machine's drop did not keep the template colour #FBF236: $(ctl inventory | jq -c '{hotbar, main}')"
echo "  the differential without the dye kept the template colour #FBF236"

echo "== the machine model is tinted by its colour =="
# The jar's machine model has three elements (border, tint, overlay) and two
# tint indices; its BlockColor reads the block entity's machine_color at
# (level, pos), and its ItemColor reads the stack's component. The pin's block
# tint source cannot read a block entity (BlockAndTintGetter is a region of
# block states and light only), so the tinted layers are drawn from the block
# entity's own submit hook instead, with the colour the block entity saved;
# the block model keeps only the border. The frame is the parsed readout.
JOIN_WORLD=CompactMachinesTint
relaunch
arena
place_machine 0 100 0 normal
place_machine 2 100 0 normal
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s minecraft:red_dye" >/dev/null || true
ctl give minecraft:red_dye 2 >/dev/null || fail "the harness could not give the red dye: $(ctl inventory | jq -c '{counts, hotbar, main}')"
ctl wait 2
ctl select minecraft:red_dye >/dev/null || fail "the red dye is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar, main}')"
ctl command "execute in minecraft:overworld run tp @s 0.5 100 2.5" >/dev/null
ctl wait 4
ctl interact 0 100 0 >/dev/null || fail "the red dye click on the machine at 0,100,0 failed"
ctl wait 10
# Nothing in the hand or the HUD may be red or yellow: the frame's colours are
# the two machines' (the dyed one and the one keeping its template colour).
ctl command "clear @s" >/dev/null || true
ctl command "execute in minecraft:overworld run tp @s 1.5 100 4.5" >/dev/null
ctl look 180 10 >/dev/null
ctl wait 20
# F1 hides the HUD, chat and hand, so the frame holds only the world.
ctl key f1 tap >/dev/null || fail "the harness could not press F1 to hide the HUD"
ctl wait 5
mkdir -p "$SHOT_DIR"
TINT_SHOT="$SHOT_DIR/compactmachines-machine-tint.png"
ctl screenshot "$TINT_SHOT" >/dev/null || fail "the machine tint screenshot failed"
echo "  screenshot: $TINT_SHOT"
# The SELFTEST inversion moved to the item-tint phase below (this assertion's
# fail-capability was proven in run 50998794109, whose SELFTEST leg exited 1
# naming the dyed machine's red frame).
tint_out=$(python3 "$TOOLS/check_tint_frame.py" "$TINT_SHOT" red) \
    || fail "the machines' frames were not tinted: $tint_out"
echo "  $tint_out"

echo "== the machine item model is tinted by its colour =="
# The remaining half of the jar's coloured renderer: `MachineColors.ITEM`
# colours the item model's tint index 0 with the stack's `machine_color`
# component (the block half above reads the block entity). Two items are made
# by placing a normal machine and breaking it in survival - one after a red
# dye (#B3312C), one untouched (#FBF236) - then both are shown in the hotbar
# and one offscreen frame is captured with the HUD visible.
JOIN_WORLD=CompactMachinesItemTint
relaunch
arena
ctl command "gamemode creative @s" >/dev/null
place_machine 0 100 0 normal
place_machine 2 100 0 normal
# The harness's placement keeps the held stack in creative: clear it so the
# broken blocks' drops are the only machine items in the inventory.
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s minecraft:red_dye" >/dev/null || true
ctl give minecraft:red_dye 1 >/dev/null || fail "the harness could not give the red dye: $(ctl inventory | jq -c '{counts, hotbar, main}')"
ctl wait 2
ctl select minecraft:red_dye >/dev/null || fail "the red dye is not in the hotbar: $(ctl inventory | jq -c '{counts, hotbar, main}')"
ctl command "execute in minecraft:overworld run tp @s 0.5 100 2.5" >/dev/null
ctl wait 4
ctl interact 0 100 0 >/dev/null || fail "the red dye click on the machine at 0,100,0 failed"
ctl wait 6
# The pickaxe sits in the last hotbar slot, so the two drops land in hotbar.0
# (the red one) and hotbar.1 (the yellow one).
ctl command "item replace entity @s hotbar.8 with minecraft:diamond_pickaxe 1" >/dev/null \
    || fail "the harness could not put the pickaxe in the hotbar"
ctl select 9 >/dev/null || fail "hotbar slot 9 did not select before the dyed break"
ctl wait 4
break_reply=$(ctl break 0 100 0 --timeout 60) \
    || fail "breaking the dyed machine at 0,100,0 failed: $break_reply"
echo "  break 0 100 0 (dyed): $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
ctl command "execute in minecraft:overworld run tp @s 2.5 100 2.5" >/dev/null
ctl wait 4
break_reply=$(ctl break 2 100 0 --timeout 60) \
    || fail "breaking the undyed machine at 2,100,0 failed: $break_reply"
echo "  break 2 100 0 (undyed): $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
ctl command "clear @s minecraft:diamond_pickaxe" >/dev/null || true
ctl wait 4
# The frame's colours are tied to the components the tint source reads.
ctl inventory | jq -e '
    (.hotbar[0].item == "compactmachines:new_machine")
    and ((.hotbar[0].components // "") | contains("\"compactmachines:machine_color\":\"#B3312C\""))' >/dev/null \
    || fail "hotbar.0 is not the red-dyed machine item: $(ctl inventory | jq -c '{hotbar, main}')"
ctl inventory | jq -e '
    (.hotbar[1].item == "compactmachines:new_machine")
    and ((.hotbar[1].components // "") | contains("\"compactmachines:machine_color\":\"#FBF236\""))' >/dev/null \
    || fail "hotbar.1 is not the undyed machine item: $(ctl inventory | jq -c '{hotbar, main}')"
echo "  hotbar.0 carries #B3312C and hotbar.1 #FBF236"
# An empty hand and a still frame: nothing but the two hotbar icons carries a
# colour into the band the checker reads.
ctl command "gamemode creative @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 1.5 100 6.5" >/dev/null
ctl look 180 20 >/dev/null
ctl select 9 >/dev/null || fail "the emptied pickaxe slot did not select"
ctl wait 40
mkdir -p "$SHOT_DIR"
ITEM_SHOT="$SHOT_DIR/compactmachines-item-tint.png"
ctl screenshot "$ITEM_SHOT" >/dev/null || fail "the machine item tint screenshot failed"
echo "  screenshot: $ITEM_SHOT"
# This assertion's fail-capability was proven in run 51012467127 (whose
# SELFTEST leg inverted it and exited 1); the SELFTEST inversion now lives in
# the note-block instrument phase below.
tint_out=$(python3 "$TOOLS/check_tint_frame.py" "$ITEM_SHOT" item-red) \
    || fail "the machine items' hotbar icons were not tinted: $tint_out"
echo "  $tint_out"

echo "== a note block on a machine plays the cow bell =="
# The jar's `Machines.java` sets `.instrument(NoteBlockInstrument.COW_BELL)` on
# both machine blocks. At ee172b7 the pin's content schema carries
# `BlockProperties.instrument`, so the declaration lives in the two block JSONs
# and the note block above a machine displays `instrument=cow_bell` while the
# stone control keeps vanilla's `basedrum`.
JOIN_WORLD=CompactMachinesNoteInstrument
relaunch
arena
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null || true
note_tune() { # <base block> <x> -> echoes the tuned note block's state
    local base=$1 x=$2 reply
    ctl command "execute in minecraft:overworld run setblock $x 100 0 $base" >/dev/null
    ctl command "execute in minecraft:overworld run setblock $x 101 0 minecraft:note_block" >/dev/null
    ctl wait 10
    ctl command "execute in minecraft:overworld run tp @s $((x - 3)).5 101 0.5" >/dev/null
    ctl wait 3
    ctl look-at-block "$x" 101 0 west >/dev/null || true
    reply=$(ctl interact "$x" 101 0 west 2>&1 || true)
    echo "  interact $x 101 0 west: $reply" >&2
    ctl wait 4
    printf '%s' "$reply" | jq -r '.block.state // .block.block // "?"' 2>/dev/null || echo "?"
}
note_machine=$(note_tune compactmachines:new_machine 0)
echo "  note block on new_machine: '$note_machine'"
note_stone=$(note_tune minecraft:stone 12)
echo "  note block on stone (control): '$note_stone'"
case "$note_stone" in *"minecraft:note_block[instrument=basedrum,note=1,powered=false]"*) ;; \
    *) fail "the stone control note block did not tune/play (state='$note_stone'): the harness note-play path is broken, so the machine result would prove nothing" ;; esac
case "$note_machine" in *"minecraft:note_block[instrument=cow_bell,note=1,powered=false]"*) ;; \
    *) fail "the note block on new_machine reads '$note_machine', expected minecraft:note_block[instrument=cow_bell,note=1,powered=false]" ;; esac
NOTE_VERDICT="a note block on new_machine tunes and plays with the cow_bell instrument ('$note_machine') while the stone control stays basedrum ('$note_stone')"
echo "  note block: $NOTE_VERDICT"

echo "== minecraft:custom_name travels from the item through the block entity to the drop =="
# The jar's UnboundCompactMachineEntity.applyImplicitComponents / loadAdditional /
# collectImplicitComponents and BoundCompactMachineBlock.getCloneItemStack carry
# DataComponents.CUSTOM_NAME (saved as "CustomName" in the block entity's NBT)
# from a named machine item onto its placed block entity and back onto the drop.
# Give an unbound new_machine carrying a distinct custom name, place it, read the
# block entity, break it in survival, and assert the drop has that name while a
# plain machine's drop has none (the differential).
JOIN_WORLD=CompactMachinesCustomName
relaunch
arena
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null || true
CNAME="Bedroom Vault Machine"
ctl command "item replace entity @s hotbar.0 with compactmachines:new_machine[minecraft:custom_name=\"$CNAME\",compactmachines:room_template=\"compactmachines:normal\"] 1" >/dev/null \
    || fail "the harness could not give a named new_machine"
ctl wait 4
ctl inventory | jq -e --arg name "$CNAME" '
    [.hotbar[], .main[] | select(.item == "compactmachines:new_machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains("minecraft:custom_name"))
      and (($m[0].components // "") | contains($name))' >/dev/null \
    || fail "the given new_machine carried no custom_name $CNAME: $(ctl inventory | jq -c '{hotbar, main}')"
echo "  given new_machine carries minecraft:custom_name=$CNAME"
ctl select 1 >/dev/null || fail "the named new_machine did not select"
ctl command "execute in minecraft:overworld run tp @s 0.5 100 2.5" >/dev/null
ctl wait 4
ctl look-at-block 0 99 0 up >/dev/null || fail "cannot aim at the floor under 0,100,0"
ctl wait 2
ctl place 0 100 0 >/dev/null || fail "cannot place the named machine at 0,100,0"
ctl wait 6
expect_block 0 100 0 compactmachines:new_machine
name_be=$(ctl command "execute in minecraft:overworld run data get block 0 100 0 CustomName" 2>&1 | tr -d '\n')
echo "  data get block 0 100 0 CustomName: $name_be"
case "$name_be" in *"$CNAME"*) ;; \
    *) fail "the placed machine's block entity did not save CustomName=$CNAME: $name_be" ;; esac
echo "  the placed machine's block entity saved CustomName=$CNAME"
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl command "item replace entity @s hotbar.8 with minecraft:diamond_pickaxe 1" >/dev/null \
    || fail "the harness could not put the pickaxe in the hotbar"
ctl command "gamemode survival @s" >/dev/null
ctl select 9 >/dev/null || fail "hotbar slot 9 did not select before the named break"
ctl wait 4
break_reply=$(ctl break 0 100 0 --timeout 60) \
    || fail "breaking the named machine at 0,100,0 failed: $break_reply"
echo "  break 0 100 0 (named): $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
named_carried=0
if ctl inventory | jq -e --arg name "$CNAME" '
    [.hotbar[], .main[] | select(.item == "compactmachines:new_machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains("minecraft:custom_name"))
      and (($m[0].components // "") | contains($name))' >/dev/null; then
    named_carried=1
fi
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest, must fail) expecting the named machine's drop to carry no custom_name, which the block entity copies onto it"
    [ "$named_carried" = 0 ] \
        || fail "SELFTEST: the named machine's drop carried minecraft:custom_name=$CNAME, so the inverted claim held and the named-drop assertion is vacuous"
    fail "SELFTEST: expected no custom_name on the named machine's drop (selftest: must fail), got '$CNAME'"
fi
[ "$named_carried" = 1 ] \
    || fail "the named machine's drop carried no minecraft:custom_name=$CNAME (the block entity did not forward it): $(ctl inventory | jq -c '{hotbar, main}')"
echo "  the broken named machine dropped a new_machine carrying $CNAME"

# Differential: a plain machine placed from an unnamed item drops no custom_name.
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
place_machine 4 100 0 normal
ctl command "clear @s compactmachines:new_machine" >/dev/null || true
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s 4.5 100 2.5" >/dev/null
ctl select 9 >/dev/null || fail "hotbar slot 9 did not select before the plain break"
ctl wait 4
break_reply=$(ctl break 4 100 0 --timeout 60) \
    || fail "breaking the plain machine at 4,100,0 failed: $break_reply"
echo "  break 4 100 0 (plain): $break_reply"
ctl wait 10
ctl collect 8 >/dev/null || true
ctl wait 10
ctl inventory | jq -e '
    [.hotbar[], .main[] | select(.item == "compactmachines:new_machine")] as $m
    | ($m | length) == 1
      and (($m[0].components // "") | contains("minecraft:custom_name") | not)' >/dev/null \
    || fail "the plain machine's drop carried a custom_name: $(ctl inventory | jq -c '{hotbar, main}')"
echo "  the plain machine's drop carried no minecraft:custom_name (the differential)"

echo "PASS: a taken first site was relocated before the player moved (the occupied block intact, the arrival inside the new room), a new machine made a 7x7x7 room in a 9x9x9 shell, the PSD entered and left it, the crafter made a machine from the tiny recipe that made a 3x3x3 room, one crafted machine per remaining centre ingredient was placed and entered (rooms 5x5x5, 7x7x7, 9x9x9, 11x11x11, 13x13x13, 21x11x21 and 45x45x45), a bound machine carried to the Nether entered the normal room and returned the player to the Nether machine, a tiny machine made a second 3x3x3 room in a 5x5x5 shell, all ten rooms and their bindings survived a relaunch, five nested room entries were allowed while a sixth machine click left the player in place at the depth limit, and five exits returned the player to the first machine, and the PSD's sneaking use moved a room's spawn (a non-sneaking use at the same spot left the next arrival at the centre), and with config/compactmachines.conf's max_allowed_depth = 2 loaded two nested rooms were allowed while a third machine click left the player in place and a sneaking use still set the second room's spawn, and with allow_loops = false a machine bound to the room the player was in left them in place (entries stayed 1) while the same click after a relaunch with allow_loops = true entered the room again (entries 2), and with allow_loops = false a machine bound to room A placed inside a nested room B left the player in place (entries stayed 2) while the same click after a relaunch with allow_loops = true entered room A again (entries 3), and a room first opened from a Nether machine lived in the compact dimension while its exit returned to the Nether machine (the arrival, the persisted store line, the exit and a /compactmachines teleport re-entry after a relaunch), and a room opened from an Overworld machine lived in the registered compact dimension compactmachines:compact_world (the arrival dimension, the shell probes, the persisted store line, the exit back to the Overworld machine and a /compactmachines teleport re-entry after a relaunch), and the compact level carried the jar's own data: the 48-tall machine_void_air layer (machine_void_air at y=0 and y=47, nothing at y=48), the machine biome as the room's own biome (execute if biome matched compactmachines:machine at the spawn and not minecraft:plains; /locate biome is recorded, not assertable), and the room grid inside it (spawn y=1, shell floor y=0, ceiling y=8), with the fixed time carried as the dimension type's flag (the numeric 18000 has no field at this pin; the day_time readback is recorded, not asserted), and the farming template's declared floor was carried into its room (minecraft:grass_block under the spawn, the spawn standing on it) while the normal room's floor at the same position stayed compactmachines:solid_wall (the differential), and in the compact level's void filler a survival player outside the room was hurt down to half a heart (with nausea, slowness and blindness) only while the damage_oob gamerule was on (with it off, no damage across the same wait) while a player inside the room kept their health across that wait (the differential), and a survival player found in the compact level's filler with allow_survival_oob = false was teleported to their respawn point in the Overworld while a creative player (allow_creative_oob = true) and a survival player with allow_survival_oob = true both stayed in the filler (the two differentials), and a player saved outside every room in a water column (not the filler) was escaped to the respawn point on join with allow_survival_oob = false while a creative player and a survival player with the rule true stayed in the compact level after their relaunches (the two differentials), and after a relaunch inside a known room /compactmachines info named that room's code and owner from the jar's player attachment (the room's own code, the owner read as the player's uuid), while a player who joined outside every room carried none, and with no relaunch the attachment followed a machine entry from the Overworld, a nested entry and both exits (each info reply named the room the player was in, and the last exit left no attachment line), and a dimension change out of the compact level reset the entry history (after entering a room the readout and the world file held one entry, a teleport inside the compact level kept the chain, and a teleport to the Overworld left entries = 0 and no history line), and after a /tp into a known room's interior with no machine click and no relaunch the attachment named that room and its owner while a second /tp into another room named the second, and a cow summoned outside every room in the compact level was kept out at the join (no cow within 32 blocks) while the same summon inside a known room joined (one cow, the differential), and a spawner outside every room spawned no cow (the pre-spawn veto cancelled it before the mob existed) while the same spawner inside room B spawned one (the differential), and with after_use = break a successful exit kept the PSD while damage_psd_on_exit was off and consumed it with the rule on, while after_use = do_nothing kept it after a relaunch (the differentials), and the jar's room commands were carried: a rebound machine opened the other room, an unbound machine made a fresh room, and eject cleared the entry chain and landed the player at the Overworld spawn with no respawn point and at the respawn point with one, and the jar's last two command words were read out: upgrades refused every id and left the held machine item's components alone, enable_basic_templates answered that all eight templates are already available, and give new tiny still gave its template item, and the jar's rooms subcommands were read out with two rooms A and B: the summary counted both, find chunk named each room from its own column and refused an empty chunk, find connected_to named room A from machine A and refused a non-machine position, and find player named room A from inside it and was refused from the Overworld, and the jar's player-target forms of give and teleport were read out: give @s new tiny gave a tiny machine item, give @s existing gave a machine carrying room A's code, teleport @s moved the player into room A (the info room line named A), an unknown room was refused without a move, and a selector matching nobody online was refused by the dispatcher, and a powered piston did not push a machine (it stayed at its position) while an identical piston pushed a stone block one block east (the differential), and a machine whose world-file line was deleted still opened its room (the block entity was read and the store adopted it) while a machine carrying nothing made a fresh room and a tiny machine whose pending line was deleted still made its 3x3x3 room (the template was read), and a machine broken in survival after its world-file line was deleted dropped its item carrying the room code and the machine colour from the block entity (the normal template's #FBF236; the differential machine with its line intact dropped the same item carrying the tiny template's #C95B13, and a machine with no block data dropped a plain one, and an unbound machine broken in survival dropped its new_machine carrying its tiny template and #C95B13 colour while a machine with no saved data dropped the white default, and a red dye used on a normal machine was consumed by exactly one and its broken drop carried the dye's #B3312C while the same machine without the dye kept the template's #FBF236, and a red-dyed machine and an undyed one side by side drew their model tinted (one offscreen frame's pixels: the dyed machine's frame red, the undyed one's yellow), and the machine items in the hotbar drew their icons tinted from their machine_color components (one offscreen frame's hotbar band: the red-dyed item's icon red, the normal one's yellow), and a note block on a new_machine tuned and played with the cow_bell instrument while a stone control stayed basedrum, and a named new_machine carried minecraft:custom_name into its placed block entity's CustomName and back onto its broken drop while a plain machine's drop carried none"
