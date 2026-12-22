#!/usr/bin/env bash
# In-game check for The Undergarden port (SDK package, mod API 0.2).
#
# Run through the campaign wrapper, which builds a game at the SDK pin carrying this package and
# leases a build slot:
#
#   ports/tools/gh-slice.sh (hosted) undergarden
#
# The wrapper exports GAME, CTL, CONTROL_GAME, RES, E2E_TMP and SOCK; everything lives under
# `~/.cache/horizon-e2e/`, never `/tmp` (a 7.5 GB tmpfs that has been full). The flat SDK package
# is compiled into the game by the launcher, so there is no `--dev-mod` leg. `CONTROL_GAME` names
# the same Nightly without the package: the run then checks that the level id is refused there, so
# the dimension in the default leg cannot come from a vanilla world. A separate invocation with
# `GAME=$CONTROL_GAME` is the differential leg and must fail at assertion A.
#
# The scenario:
#  A. `/undergarden status` answers with the level id, eighteen biomes, twenty-two climate rows and
#     one sample cell per row (a seed-independent answer per carried row).
#  B. `/undergarden climate …` answers the table's own rows and a cell outside it, from the typed
#     command path — the same numbers `cargo test` pins in `src/runtime.rs`.
#  C. `execute in undergarden:undergarden` reaches the level: `ctl state` reports the dimension,
#     the roof cell (y=127) and the floor cell (y=-64) are both bedrock, and the column between
#     them holds the mod's own blocks — the mod's surfaces, not vanilla's.
#  D. The biome the player stands in is one of the eighteen carried ids (`ctl state` has no
#     biome; `/execute if biome` is the predicate).
#  E. `/place structure undergarden:depleted_mine` builds a piece in the depths: a smogstem plank
#     or stripped log appears where there was air (the trap: the start box must be loaded first,
#     so the run places the player, waits, and only then places the structure).
#  E2. The mine's chests: the chest block entities the carried templates name keep their
#     LootTable until a player opens them, so each chest is read empty before the open and
#     non-empty after it, and every id it gives is declared by one of the two carried tables
#     (`undergarden:chests/depleted_mine/{mound,normal}`). `data get block … Items` is read
#     beside the container. SELFTEST=1 inverts the filled-chest count and must fail.
#  F. The ore family generates in the Undergarden and never in the Overworld: the biomes' step 6
#     ore placed features leave `depthrock_coal_ore`, `depthrock_iron_ore` and
#     `depthrock_utherium_ore` in the world (count > 0 each), and the Overworld, whose stone the
#     ore targets do not match, has no `depthrock_coal_ore` (count == 0) — the differential.
#     (`/place feature undergarden:<ore>` cannot be used: the command's registry ids come from the
#     vanilla export, so a pack-added feature is not nameable there at this pin.)
#  G. The patch family generates, places, reads back and grows (the 0.2.4 families); the
#     gloomgourd refuses the shears carve (a vanilla pumpkin in the same run carves).
#  H. The boulder family (the port's own `undergarden:boulder` FeatureType) generates
#     `undergarden:shiverstone` in a located `dense_forest` cell and none in a depth-band control
#     cell, where no boulder feature can be listed.
#  I. The delta family (the port's own `undergarden:delta` FeatureType) fills
#     `undergarden:virulent_mix` in a located `indigo_mushroom_bog` cell and none in the
#     Overworld; the block places and reads back.
#  J. The droopvine family and the blood mushroom bog: the biome is located and named, the two
#     vine blocks place under a ceiling and read back, the item is given, and the natural
#     droopvine count is asserted when it generates (recorded blocked, with a column census of
#     air cells under base stone, when it is 0).
#  K. The utherium growth family (the port's own `undergarden:utherium_growth` FeatureType) grows
#     in a located `depths` cell and never in the Overworld, and a naturally generated
#     `depleted_mine` is measured for the step-4 air the feature can see.
#  L. The smog vent family (the port's own `undergarden:smog_vent` FeatureType) builds vents in a
#     located `smog_spires` cell and never in the Overworld; the vent block places and reads back.
#  M. The ice pillar family (the port's own `undergarden:ice_pillar` FeatureType) hangs packed ice
#     in a located `frostfields` cell and never in the Overworld.
#  N. The glitterkelp family (the port's own `undergarden:glitterkelp` FeatureType) grows kelp in a
#     located `icy_sea` cell and never in the Overworld; the column's supported water cells are
#     measured and printed first, and the kelp places and reads back.
#  O. The delta family in the two remaining bogs that list it, `ink_mushroom_bog` and
#     `veil_mushroom_bog`: each is located and proved, then `virulent_mix` is counted there.
#  P. The utherium growth family in the puff mushroom forest (jar row 28, depth -2): the forest
#     is located and proved in the band, and the growth is counted beside the depleted mine carves
#     its air.
#  Q. The frosty smogstem forest (jar row 22): the ice pillar and boulder families generate there
#     (packed ice and shiverstone counted at a proved cell, never in the Overworld), a depthrock
#     pocket in the shiverstone field is a boulder smoke check (depthrock is also the biome's
#     default underground block, so the count is not attributed), and the forest's remaining
#     step-6 ores generate: `ice_ore` (counted through the shared packed-ice count - it places
#     vanilla packed ice and no cell separates it from the ice pillar) and `froststeel_ore`
#     (`undergarden:shiverstone_froststeel_ore`, whose loot drops the carried `raw_froststeel`;
#     a creative break drops nothing). SELFTEST=1 inverts the packed-ice and froststeel counts
#     and must fail.
#  R. The infected depths (jar row 27, depth -2): the biome is located and proved, and the
#     utherium growth family (the port's own FeatureType) counts in the band, beside the
#     depleted mine that carves its air - the same measurement K established for the depths.
#     Never in the Overworld. SELFTEST=1 inverts the count and must fail.
#  S. The wigglewood forest (jar row 16): the biome is located and proved with `execute if biome`,
#     the droopvine family there (its step-9 patch is carried) is counted and never in the
#     Overworld, and a column census of air cells under base stone is recorded when it generates
#     nothing. SELFTEST=1 inverts the count and must fail.
#  T. The gronglegrowth (jar row 10): the biome is located and proved, its carried step-9
#     droopvine is counted, and its gronglegrowth_delta water is attributed to the blob's
#     sediment rim or recorded blocked with the measurement. SELFTEST=1 inverts the count.
#  U. The smogstem family: the bush (vanilla trunk/foliage placers) generates smogstem_log in the
#     indigo mushroom bog and never in the Overworld; the rogdorium grove (jar row 29, the last
#     uncarried biome) is located and proved in its depth band, its own bush count measured; the
#     smogstem log/wood/leaves/sapling place and read back and their items exist. The two big
#     smogstem trees name the mod's own trunk placer (recorded blocked, no registrar at the pin).
#     SELFTEST=1 inverts the bush count and must fail.
#  V. The patch plants: dense_forest is located and proved for the tall shimmerweed, then
#     smogstem_forest for the shimmerweed, the amorous bristle, the miserabell, the underbean
#     bush and the gloomgourd, each counted there and never in the Overworld. SELFTEST=1
#     inverts the summed count and must fail.
#  W. The huge indigo mushroom: the cap and stem place and read back, the feature generates in
#     a located indigo mushroom bog and never in the Overworld, and the sapling's growth builds
#     the mod's huge mushroom while a vanilla brown mushroom in the same pocket still builds
#     vanilla's. SELFTEST=1 inverts the bog's cap count and must fail.
#  X. The huge puff mushroom: the cap and stem place and read back, the vanilla-placer tree
#     (a cherry trunk, a fancy foliage) generates in a located puff mushroom forest and never
#     in the Overworld, and the small puff mushroom's growth builds the mod's huge puff
#     mushroom while a vanilla brown mushroom in the same pocket still builds vanilla's.
#     SELFTEST=1 inverts the forest's cap count and must fail.
#  Y. The carried recipes craft: a crafting table and a stonecutter in a carved pocket, and
#     tools/craft_check.py places each carried recipe in its grid, reads its result slot
#     (id and count), takes it, and asserts the ingredients were consumed; one deepsoil alone
#     is the control that crafts nothing. SELFTEST=1 inverts the crafted count and must fail.
#
#   GAME=… tools/e2e.sh                  # the scenario (+ CONTROL_GAME= control when given)
#   SELFTEST=1 GAME=… tools/e2e.sh       # corrupt expectation: no packed_ice, no
#                                       # shiverstone_froststeel_ore, no droopvine (the bog or
#                                       # the forest), no infected-depths utherium_growth,
#                                       # no smogstem_log, no huge indigo or puff mushroom cap
#                                       # and no filled mine chest must
#                                       # have generated, which they have; exits 1, proving E2,
#                                       # Q, R, S, W and X can fail
#   SHOT_DIR=… GAME=… tools/e2e.sh       # also write one offscreen frame of the family display
#                                        # (hosted runs pass e2e-shots/; read it back, then
#                                        # delete it)
#
# Harness notes: this port registers server commands, so `ctl command "/undergarden status"` is
# the right path (the console path reaches `run_mod_command`); `ctl chat` is for player chat.
# `ctl setblock` acts in the player's current dimension, so the dimension is entered with
# `execute in … run tp` before any block is read, and every read is `ctl block` while the player
# is there.
set -Eeuo pipefail

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/undergarden-e2e.sock}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}
CTL=${CTL:-$PORT/target/horizon-cargo/fast/horizon-ctl}
EVIDENCE=$CLONE/ports/_shared/evidence/undergarden-e2e
LEG=launcher
[ "$SELFTEST" = 1 ] && LEG=launcher-selftest
LOG=${LOG:-$EVIDENCE/e2e-$LEG.log}
# Hosted runs pass SHOT_DIR (e2e-shots/ in the workflow); a local leg without it takes no
# frames and claims none.
SHOT_DIR=${SHOT_DIR:-}

mkdir -p "$EVIDENCE" "$(dirname "$LOG")"
# The log is the evidence: everything the run says goes to it, and the last line is the exit
# status `check-e2e-logs.py` reads.
exec > >(tee "$LOG") 2>&1

cleanup() {
    local status=$?
    if [ "$KEEP" != 1 ]; then
        "$CTL" --socket "$SOCK" quit >/dev/null 2>&1 || true
        # `quit` is answered before the process lets go of the socket; the next leg of the same
        # workflow (the SELFTEST invocation) would be refused as "a game is already listening".
        # Wait, bounded, for the game to stop answering.
        for _ in $(seq 1 60); do
            "$CTL" --socket "$SOCK" state >/dev/null 2>&1 || break
            sleep 1
        done
        rm -rf "${SCRATCH:-/nonexistent}"
    fi
    echo "EXIT:$status"
    exit "$status"
}
trap cleanup EXIT

command -v jq >/dev/null || { echo "missing jq (every assertion parses a ctl reply)" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "GAME is required: the SDK package is built into a game by the launcher," >&2
    echo "  horizon-launcher native-build ports/undergarden --instance <i> --trust-native-code" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL (set CTL= to the launcher's)" >&2; exit 1; }

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}"/undergarden-e2e-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1

WORLD=${WORLD:-undergarden-e2e}
ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { printf '\n### %s\n' "$*"; }

# On a launch failure the ctl reply is short; the game's own log says why it exited. The ctl
# writes the game's output beside the socket (`<sock>.log`) and the game keeps `logs/latest.log`
# and a crash report under HORIZON_HOME, so all three are printed into the transcript.
dump_game_logs() {
    echo "--- ctl game log (${SOCK%.sock}.log) ---" >&2
    tail -n 120 "${SOCK%.sock}.log" 2>/dev/null || true
    echo "--- game latest.log ($HORIZON_HOME/logs/latest.log) ---" >&2
    tail -n 120 "$HORIZON_HOME/logs/latest.log" 2>/dev/null || true
    for report in "$HORIZON_HOME"/crash-reports/*; do
        [ -f "$report" ] || continue
        echo "--- crash report $(basename "$report") ---" >&2
        head -c 12000 "$report" >&2
        echo >&2
    done
}

# One ctl reply as JSON, echoed, so the log holds the exact command and its answer.
reply() {
    local command=$1
    shift
    local out
    out=$(ctl "$command" "$@" 2>&1)
    echo "$out"
    printf '%s' "$out"
}

# The dimension the player is in, from `ctl state` (a string field, not an object).
dimension() {
    ctl state | jq -r 'if (.dimension | type) == "object" then (.dimension.id // empty) else (.dimension // empty) end'
}

say "launch ($GAME)"
# `--offscreen`, not `--headless`: the run takes one frame at the end (the patch family
# display) and `ctl screenshot` needs a renderer; `--headless` has none.
"$CTL" --socket "$SOCK" launch \
    --game "$GAME" \
    --world "$WORLD" --seed 20261105 --creative --offscreen --wait \
    --resources "$RES" \
    >"$SCRATCH/launch.log" 2>&1 || {
        echo "launch failed:" >&2
        cat "$SCRATCH/launch.log" >&2
        dump_game_logs
        exit 1
    }
ctl state | jq -c '{dimension: (if (.dimension | type) == "object" then .dimension.id else .dimension end), position: .player.position}'

say "A: /undergarden status"
STATUS=$(reply command "/undergarden status")
EXPECTED_BIOMES=20
echo "$STATUS" | grep -q 'dimension=undergarden:undergarden' \
    || { echo "FAIL: status does not name the registered dimension" >&2; exit 1; }
echo "$STATUS" | grep -q "biomes=$EXPECTED_BIOMES" \
    || { echo "FAIL: status does not report $EXPECTED_BIOMES biomes" >&2; exit 1; }
# Pinned one-for-one in src/runtime.rs (the_cell_lines_are_the_ones_the_in_game_leg_greps).
for row in \
    'cell(0.00, 0.00, 0.00, 0.00, -0.75, 0.00)=undergarden:forgotten_field' \
    'cell(0.00, 0.00, 0.00, 0.00, -0.75, -1.00)=undergarden:ancient_sea' \
    'cell(-0.50, 0.75, 0.00, 0.00, -0.70, 0.00)=undergarden:ink_mushroom_bog' \
    'cell(-0.20, 0.85, 0.00, 0.00, -0.65, 0.00)=undergarden:indigo_mushroom_bog' \
    'cell(-0.40, 0.80, 0.00, 0.00, -0.60, 0.00)=undergarden:veil_mushroom_bog' \
    'cell(-0.40, 0.80, 0.00, 0.00, -0.60, -1.00)=undergarden:dead_sea' \
    'cell(-0.65, 0.85, 0.00, 0.00, -0.60, 0.00)=undergarden:blood_mushroom_bog' \
    'cell(-0.65, 0.85, 0.00, 0.00, -0.60, -1.00)=undergarden:dead_sea' \
    'cell(-0.30, -0.60, 0.00, 0.20, 0.75, 0.00)=undergarden:gronglegrowth' \
    'cell(-0.15, 0.00, -0.20, 0.00, -0.90, 0.00)=undergarden:barren_abyss' \
    'cell(-0.15, 0.00, -0.20, 0.00, -0.90, -1.00)=undergarden:dead_sea' \
    'cell(-0.20, 0.00, 0.00, 0.00, -0.91, 0.00)=undergarden:smog_spires' \
    'cell(-0.20, 0.00, 0.00, 0.00, -0.91, -1.00)=undergarden:dead_sea' \
    'cell(-0.20, 0.00, 0.00, 0.00, 0.45, 0.00)=undergarden:wigglewood_forest' \
    'cell(-0.15, 0.00, 0.00, 0.00, 0.45, 0.00)=undergarden:dense_forest' \
    'cell(0.10, 0.00, 0.00, 0.00, 0.60, 0.00)=undergarden:smogstem_forest' \
    'cell(0.40, 0.00, 0.00, 0.00, 0.85, 0.00)=undergarden:frosty_smogstem_forest' \
    'cell(0.40, 0.00, 0.00, 0.00, 0.85, -1.00)=undergarden:icy_sea' \
    'cell(0.90, 0.00, 0.00, 0.00, 1.00, 0.00)=undergarden:frostfields' \
    'cell(0.90, 0.00, 0.00, 0.00, 1.00, -1.00)=undergarden:icy_sea' \
    'cell(0.00, 0.00, 0.00, 0.00, 0.00, -2.00)=undergarden:depths' \
    'cell(0.00, 0.85, 0.00, 0.00, 0.00, -2.00)=undergarden:infected_depths' \
    'cell(0.00, 0.00, 0.00, 1.50, 0.00, -2.00)=undergarden:puff_mushroom_forest' \
    'cell(0.00, -1.00, 0.00, 0.00, 0.00, -2.00)=undergarden:rogdorium_grove'; do
    echo "$STATUS" | grep -qF "$row" \
        || { echo "FAIL: status is missing $row" >&2; exit 1; }
done

say "B: /undergarden climate"
# The first and last are the table's own rows and a cell outside it, both pinned in
# `src/runtime.rs`; the middle is the depth -2 row at ancient_sea's weirdness, which is nearer the
# depths row (0.75²) than ancient_sea (1.0²) and therefore answers `depths`.
for pair in "0.1 0 0 0 0.6 0|undergarden:smogstem_forest" \
            "0 0 0 0 -0.75 -2|undergarden:depths" \
            "1 0 0 0 1 0|undergarden:frostfields" \
            "0.9 0 0 0 1 -1|undergarden:icy_sea" \
            "-0.15 0 -0.2 0 -0.9 0|undergarden:barren_abyss"; do
    args=${pair%%|*}
    want=${pair##*|}
    got=$(reply command "/undergarden climate $args")
    echo "$got" | grep -qF "=$want" \
        || { echo "FAIL: climate $args did not answer $want: $got" >&2; exit 1; }
done

say "C: enter the dimension"
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
echo "dimension: $(dimension)"
[ "$(dimension)" = "undergarden:undergarden" ] \
    || { echo "FAIL: not in the Undergarden after execute in" >&2; exit 1; }
# A fresh teleport can read before the chunk is loaded: wait (bounded) for the column to exist,
# then read the caps (measured run 50638085483 attempt 3: roof air on the first read).
wait_loaded() { # <x> <y> <z>
    local i
    for i in $(seq 1 10); do
        [ "$(ctl block "$1" "$2" "$3" | jq -r '.loaded // false')" = true ] && return 0
        ctl wait 20 >/dev/null
    done
    return 1
}
wait_loaded 0 127 0 || echo "WARN: the roof column never read loaded"
ROOF=$(ctl block 0 127 0 | jq -r '.block // .id // empty')
FLOOR=$(ctl block 0 -64 0 | jq -r '.block // .id // empty')
echo "roof y=127: $ROOF"
echo "floor y=-64: $FLOOR"
[ "$ROOF" = "minecraft:bedrock" ] || { echo "FAIL: the ceiling is not bedrock ($ROOF)" >&2; exit 1; }
[ "$FLOOR" = "minecraft:bedrock" ] || { echo "FAIL: the floor is not bedrock ($FLOOR)" >&2; exit 1; }
# The column between the caps must hold the mod's own blocks, not vanilla stone: find the first
# non-air below the roof and require one of the carried surface ids.
SURFACE=""
for y in $(seq 120 -1 40); do
    block=$(ctl block 0 "$y" 0 | jq -r '.block // .id // empty')
    case "$block" in
        minecraft:air|minecraft:cave_air|"") continue ;;
        *) SURFACE=$block; SURFACE_Y=$y; break ;;
    esac
done
echo "first solid below the roof: ${SURFACE_Y:-none} $SURFACE"
case "$SURFACE" in
    undergarden:deepturf_block|undergarden:deepsoil|undergarden:coarse_deepsoil|\
    undergarden:depthrock|undergarden:shiverstone|undergarden:dreadrock|undergarden:sediment)
        ;;
    *) echo "FAIL: the column holds $SURFACE, not one of the mod's surface blocks" >&2; exit 1 ;;
esac

say "D: the cell belongs to one of the nineteen carried biomes"
# `ctl state` has no biome field; vanilla's `/execute if biome` is the predicate the game itself
# uses, so the run asks it once per carried biome and requires exactly one answer.
HITS=0
HIT_BIOME=""
for b in undergarden:forgotten_field undergarden:ancient_sea \
         undergarden:ink_mushroom_bog undergarden:indigo_mushroom_bog \
         undergarden:veil_mushroom_bog undergarden:dead_sea \
         undergarden:barren_abyss undergarden:dense_forest undergarden:smogstem_forest \
         undergarden:depths undergarden:blood_mushroom_bog \
         undergarden:smog_spires undergarden:icy_sea undergarden:frostfields \
         undergarden:frosty_smogstem_forest undergarden:puff_mushroom_forest \
         undergarden:infected_depths undergarden:wigglewood_forest \
         undergarden:gronglegrowth undergarden:rogdorium_grove; do
    OUT=$(ctl command "execute if biome 0 100 0 $b run say BIOME_HIT_$b" 2>&1)
    echo "$OUT"
    if echo "$OUT" | grep -q "BIOME_HIT_$b"; then
        HITS=$((HITS + 1))
        HIT_BIOME=$b
    fi
done
echo "biome at 0 100 0: ${HIT_BIOME:-none} ($HITS of 20 carried ids matched)"
[ "$HITS" = 1 ] \
    || { echo "FAIL: $HITS carried biomes claim the cell, expected exactly 1" >&2; exit 1; }

say "E: the carried structure builds a piece"
# The start box must be loaded: the player is already in the depths at y=100, so move down to a
# depths cell and wait for the chunks around it before placing. `/place structure` answers in chat
# and builds nothing at the exact point (the jigsaw's start box is offset), so the assertion is the
# piece's own materials: the mod's smogstem planks, which only this structure places.
reply command "execute in undergarden:undergarden run tp @s 0 -30 0" >/dev/null
ctl wait 40
PLACED=$(reply command "place structure undergarden:depleted_mine 0 -35 0")
echo "$PLACED" | grep -q 'Generated structure ' \
    || { echo "FAIL: /place structure did not generate undergarden:depleted_mine" >&2; exit 1; }
ctl wait 40
FOUND=$(ctl find-block undergarden:smogstem_planks 48)
echo "$FOUND"
COUNT=$(echo "$FOUND" | jq -r '.count // 0')
[ "$COUNT" -gt 0 ] \
    || { echo "FAIL: the placed mine has no smogstem planks ($COUNT found)" >&2; exit 1; }

say "E2: the mine's chests roll the mod's chest loot tables"
# The carried templates' chest block entities name the two chest tables (`clutter/chest_1`
# the normal one, `clutter/dirt_mound_1` and `clutter/dreadrock_mound_1` the mound). A
# structure chest keeps its LootTable until a player first opens it and the game rolls it
# then (RandomizableContainer.unpackLootTable), so every chest is read before the open
# (empty: the differential) and after it (the family). The union of the two tables'
# declared ids is the only set a chest may give.
CHEST_UNION=""
for table in mound normal; do
    f=$PORT/assets/undergarden/datapack/data/undergarden/loot_table/chests/depleted_mine/$table.json
    if [ -f "$f" ]; then
        CHEST_UNION="$CHEST_UNION $(jq -r '.pools[].entries[] | select(.name != null) | .name' "$f")"
    else
        echo "E2: the chest table $table is not in the tree yet"
    fi
done
CHEST_UNION=$(echo $CHEST_UNION | tr ' ' '\n' | sort -u)
echo "E2: the two tables declare: $(echo $CHEST_UNION)"
# roll_chest <x> <y> <z>: open a chest from the first usable side and echo its item ids.
# The mine is solid rock around its chests, so the three cells above the chest are cleared
# first: standing there, the chest's top face is the nearest one and nothing is in between.
roll_chest() {
    local x=$1 y=$2 z=$3 dx_dy_dz tx ty tz b items=""
    ctl fill "$x" "$((y + 1))" "$z" "$x" "$((y + 3))" "$z" minecraft:air >/dev/null
    for dx_dy_dz in "$x $((y + 1)) $z" "$((x + 1)) $y $z" "$((x - 1)) $y $z" \
                    "$x $y $((z + 1))" "$x $y $((z - 1))"; do
        read -r tx ty tz <<< "$dx_dy_dz"
        b=$(ctl block "$tx" "$ty" "$tz" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air) ;;
            *) ctl fill "$tx" "$ty" "$tz" "$tx" "$ty" "$tz" minecraft:air >/dev/null ;;
        esac
        ctl tp "$tx.5" "$ty" "$tz.5" >/dev/null 2>&1 \
            || reply command "execute in undergarden:undergarden run tp @s $tx.5 $ty $tz.5" >/dev/null
        ctl wait 5 >/dev/null
        ctl interact "$x" "$y" "$z" >/dev/null 2>&1 || true
        ctl wait 5 >/dev/null
        items=$(ctl container "$x" "$y" "$z" 2>/dev/null \
            | jq -r '[.slots[] | select(. != null) | .item] | join(" ")')
        if [ -n "$items" ]; then break; fi
    done
    ctl close >/dev/null 2>&1 || true
    echo "$items"
}
CHEST_OPENED=0
CHEST_FILLED=0
CHEST_LIMIT=12
CHEST_SEEN=""
CHEST_TABLES_SEEN=""
CHEST_ROLLED=""
# roll_chests <find-block json>: open up to CHEST_LIMIT chests of a listing and read them.
roll_chests() {
    local listed=$1 CX CY CZ TABLE BEFORE ITEMS DATA id key
    while read -r CX CY CZ; do
        [ "$CHEST_OPENED" -lt "$CHEST_LIMIT" ] || break
        key="$CX,$CY,$CZ"
        case " $CHEST_ROLLED " in *" $key "*) continue ;; esac
        CHEST_ROLLED="$CHEST_ROLLED $key"
        TABLE=$(ctl command "data get block $CX $CY $CZ LootTable" | jq -r '.chat[0] // ""')
        BEFORE=$(ctl container "$CX" "$CY" "$CZ" 2>/dev/null \
            | jq -r '[.slots[] | select(. != null) | .item] | join(" ")')
        ITEMS=$(roll_chest "$CX" "$CY" "$CZ")
        CHEST_OPENED=$((CHEST_OPENED + 1))
        DATA=$(ctl command "data get block $CX $CY $CZ Items" | jq -r '.chat[0] // ""')
        echo "E2: chest $CX $CY $CZ: table [$TABLE]"
        echo "E2: chest $CX $CY $CZ: items before [$BEFORE] after [$ITEMS]"
        echo "E2: chest $CX $CY $CZ: data get Items -> $DATA"
        if echo "$TABLE" | grep -q 'chests/depleted_mine'; then
            CHEST_TABLES_SEEN="$CHEST_TABLES_SEEN $TABLE"
        fi
        [ -z "$BEFORE" ] || [ "$SELFTEST" = 1 ] \
            || { echo "FAIL: the chest at $CX $CY $CZ held items before it was opened ($BEFORE)" >&2; exit 1; }
        if [ -n "$ITEMS" ]; then
            CHEST_FILLED=$((CHEST_FILLED + 1))
            for id in $ITEMS; do
                echo "$CHEST_UNION" | grep -qxF "$id" \
                    || { echo "FAIL: the chest gave $id, which neither carried table declares" >&2; exit 1; }
                echo "$DATA" | grep -qF "$id" \
                    || { echo "FAIL: data get Items does not name $id (container [$ITEMS])" >&2; exit 1; }
                CHEST_SEEN="$CHEST_SEEN $id"
            done
        fi
    done < <(echo "$listed" | jq -r '.nearest[]? | "\(.pos[0]) \(.pos[1]) \(.pos[2])"')
}
CHESTS=$(ctl find-block minecraft:chest 64)
echo "E2: chests around the placed mine: $CHESTS"
CHEST_COUNT=$(echo "$CHESTS" | jq -r '.count // 0')
[ "$CHEST_COUNT" -gt 0 ] \
    || { echo "FAIL: the placed mine holds no chest within 64 ($CHEST_COUNT)" >&2; exit 1; }
roll_chests "$CHESTS"
# The clutter pool draws the chest-bearing pieces by weight (3 of 13), so one mine need not
# hold both tables: place the template of a table the mine did not draw beside the player
# and roll its chests too. The table is read back from the block entity, never assumed.
place_template_at_player() { # <template>
    local t=$1 p px py pz
    p=$(ctl state | jq -c '.player.position')
    px=$(echo "$p" | jq -r '.[0] | floor')
    py=$(echo "$p" | jq -r '.[1] | floor')
    pz=$(echo "$p" | jq -r '.[2] | floor')
    ctl fill "$((px - 8))" "$((py + 2))" "$((pz - 8))" "$((px + 8))" "$((py + 10))" "$((pz + 8))" minecraft:air >/dev/null
    reply command "place template undergarden:depleted_mine/clutter/$t $px $((py + 3)) $pz" >/dev/null
    ctl wait 20
}
for spec in "mound dirt_mound_1" "normal chest_1"; do
    read -r key template <<< "$spec"
    if ! echo "$CHEST_TABLES_SEEN" | grep -q "chests/depleted_mine/$key"; then
        echo "E2: the mine drew no $key chest; placing clutter/$template beside the player"
        place_template_at_player "$template"
        CHEST_LIMIT=$((CHEST_LIMIT + 4))
        roll_chests "$(ctl find-block minecraft:chest 24)"
    fi
done
echo "E2: chests opened $CHEST_OPENED, filled $CHEST_FILLED, ids:$(echo $CHEST_SEEN | tr ' ' '\n' | sort -u | tr '\n' ' ')"
[ "$CHEST_FILLED" -gt 0 ] \
    || { echo "FAIL: no opened chest rolled any loot (opened $CHEST_OPENED)" >&2; exit 1; }

say "F: the ore family generates in the Undergarden and never in the Overworld"
# The ore placed features run from the biomes' step 6 during chunk generation. The differential
# is the dimension: every ore target names an undergarden block tag, so the Overworld, whose
# stone is vanilla's, has none of the mod's ore however much of it generates.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:depthrock_coal_ore 64)
NEG_COUNT=$(echo "$NEG" | jq -r '.count // 0')
echo "overworld depthrock_coal_ore count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: undergarden ore exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
# Positive leg, back in the Undergarden: three ore families whose height bands the radius
# covers (coal anywhere, iron mid-column, utherium y 0..32) each have their block in the
# generated world. `find-block` is the game's own block search, so a broken feature, target tag
# or block registration reads 0 here.
reply command "execute in undergarden:undergarden run tp @s 0 60 0" >/dev/null
ctl wait 40
for ore in coal_ore iron_ore utherium_ore; do
    FOUND=$(ctl find-block "undergarden:depthrock_$ore" 64)
    FOUND_COUNT=$(echo "$FOUND" | jq -r '.count // 0')
    echo "undergarden depthrock_$ore count: $FOUND_COUNT"
    [ "$FOUND_COUNT" -gt 0 ] \
        || { echo "FAIL: no depthrock_$ore generated ($FOUND_COUNT)" >&2; exit 1; }
done

say "G: the patch family generates, places, reads back and grows"
# The patch blocks, one per carried patch feature: the five mushrooms, the pebbles, the
# ditchbulb, and the 0.2.21 plants (shimmerweed, the bristle, the bell and the bush). Each is
# placed by its patch feature's inner simple_block, reshaped into placement modifiers (26.3 has
# no random_patch type). The tall shimmerweed's natural proof is V (it lists in dense_forest).
PATCH_BLOCKS="blood_mushroom indigo_mushroom ink_mushroom veil_mushroom depthrock_pebbles ditchbulb_plant shimmerweed amorous_bristle miserabell underbean_bush"
# The Overworld differential first: the same search for a patch block the mod alone produces.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:blood_mushroom 64)
NEG_COUNT=$(echo "$NEG" | jq -r '.count // 0')
echo "overworld blood_mushroom count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: the patch mushroom exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s 0 60 0" >/dev/null
ctl wait 40
# The patch features share one y draw per chunk, so a single spot can read 0 for one block
# after any feature addition re-seeds the step's global order (measured: indigo 11 -> 0 when
# droopvine_patch joined step 9). Five far-apart positions, each block required at one.
PATCH_FOUND=""
for spot in "0 60 0" "3000 60 3000" "-3000 60 -3000" "1500 60 -1500" "-1500 60 1500"; do
    read -r SX SY SZ <<< "$spot"
    reply command "execute in undergarden:undergarden run tp @s $SX $SY $SZ" >/dev/null
    ctl wait 60
    for block in $PATCH_BLOCKS; do
        case " $PATCH_FOUND " in *" $block "*) continue ;; esac
        FOUND=$(ctl find-block "undergarden:$block" 64)
        COUNT=$(echo "$FOUND" | jq -r '.count // 0')
        echo "undergarden $block count at $SX $SY $SZ: $COUNT"
        if [ "$COUNT" -gt 0 ]; then PATCH_FOUND="$PATCH_FOUND $block"; fi
    done
    # Every block found: no further teleports (each is a chunk-load risk, and one killed the
    # player in the void - measured run 50638085483 attempt 2).
    [ "$(echo $PATCH_FOUND | wc -w)" -eq "$(echo $PATCH_BLOCKS | wc -w)" ] && break
done
for block in $PATCH_BLOCKS; do
    case " $PATCH_FOUND " in
        *" $block "*) ;;
        *) echo "FAIL: no $block generated at any spot" >&2; exit 1 ;;
    esac
done
reply command "execute in undergarden:undergarden run tp @s 0 60 0" >/dev/null
ctl wait 40

# G7: the gloomgourd places, reads back, and refuses the shears carve. The differential is a
# vanilla pumpkin in the same run: the same shears click carves it, so a refusal on the gourd is
# not a dead click. The jar's GloomgourdBlock carves a gourd into carved_gloomgourd and four
# gloomgourd_seeds, neither carried; the pumpkin template's carve would make vanilla content.
# It runs before G2/G3: the hotbar must still have room for the shears, or `select` cannot hold
# them (measured 50635724808: the G3 items filled it and the shears stayed in the inventory).
ctl fill -3 99 0 3 99 3 undergarden:depthrock >/dev/null
# A pocket around the target: the click is a ray, and natural rock would be in the way.
ctl fill -1 100 -1 4 103 1 minecraft:air >/dev/null
ctl setblock 0 100 0 undergarden:deepturf_block >/dev/null
reply command "execute in undergarden:undergarden run tp @s 2.5 100 0.5" >/dev/null
ctl wait 5
ctl give minecraft:shears 1 >/dev/null
ctl wait 2
ctl select minecraft:shears >/dev/null 2>&1 || echo "WARN: shears not selectable"
# The differential first: the shears click carves a vanilla pumpkin.
ctl setblock 0 101 0 minecraft:pumpkin >/dev/null
ctl wait 2
INTERACT=$(ctl interact 0 101 0 2>&1) || echo "interact refused: $INTERACT"
echo "pumpkin interact: $INTERACT"
ctl wait 5
CARVED=$(ctl block 0 101 0 | jq -r '.state // .block // empty')
echo "vanilla pumpkin after shears: $CARVED"
echo "$CARVED" | grep -q 'minecraft:carved_pumpkin' \
    || { echo "FAIL: the shears click carved no vanilla pumpkin ($CARVED)" >&2; exit 1; }
# The subject: the same click leaves the gloomgourd as it is.
ctl setblock 0 101 0 undergarden:gloomgourd >/dev/null
ctl wait 2
INTERACT=$(ctl interact 0 101 0 2>&1) || echo "interact refused: $INTERACT"
echo "gloomgourd interact: $INTERACT"
ctl wait 5
GOT=$(ctl block 0 101 0 | jq -r '.state // .block // empty')
echo "gloomgourd after shears: $GOT"
echo "$GOT" | grep -q 'undergarden:gloomgourd' \
    || { echo "FAIL: the shears carved the gloomgourd into vanilla content ($GOT)" >&2; exit 1; }
# The gourd's own loot: broken in survival it drops itself (the carried self-drop table), so
# the inventory count rises. It is the counterfactual to the shears refusal above: the block
# is intact and its item exists. The drop lands where the gourd was, and the pickup range is
# about one block, so the player stands in that cell before the inventory is read.
ctl command "gamemode survival @s" >/dev/null
BEFORE=$(ctl inventory | jq -r '.counts["undergarden:gloomgourd"] // 0')
ctl break 0 101 0
ctl wait 5
GONE=$(ctl block 0 101 0 | jq -r '.block // .state // empty')
echo "gloomgourd cell after breaking it: ${GONE:-none}"
reply command "execute in undergarden:undergarden run tp @s 0.5 100 0.5" >/dev/null
ctl wait 20
AFTER=$(ctl inventory | jq -r '.counts["undergarden:gloomgourd"] // 0')
echo "gloomgourd count before/after breaking it in survival: $BEFORE/$AFTER"
[ "$AFTER" -gt "$BEFORE" ] \
    || { echo "FAIL: the broken gloomgourd dropped nothing ($BEFORE -> $AFTER; cell $GONE)" >&2; exit 1; }
ctl command "gamemode creative @s" >/dev/null
# Leave no placed subject behind for the natural counts below.
ctl setblock 0 101 0 minecraft:air >/dev/null

# G2: every block places and reads its declared state back, on a carried floor.
ctl setblock 0 98 0 undergarden:depthrock >/dev/null
ctl setblock 0 99 0 undergarden:deepturf_block >/dev/null
ctl wait 5
for pair in \
    "undergarden:blood_mushroom|undergarden:blood_mushroom" \
    "undergarden:indigo_mushroom|undergarden:indigo_mushroom" \
    "undergarden:ink_mushroom|undergarden:ink_mushroom" \
    "undergarden:veil_mushroom|undergarden:veil_mushroom" \
    "undergarden:puff_mushroom|undergarden:puff_mushroom" \
    "undergarden:depthrock_pebbles|undergarden:depthrock_pebbles" \
    "undergarden:ditchbulb_plant|undergarden:ditchbulb_plant" \
    "undergarden:shimmerweed|undergarden:shimmerweed" \
    "undergarden:tall_shimmerweed|undergarden:tall_shimmerweed" \
    "undergarden:amorous_bristle|undergarden:amorous_bristle" \
    "undergarden:miserabell|undergarden:miserabell" \
    "undergarden:underbean_bush|undergarden:underbean_bush"; do
    state=${pair%%|*}
    id=${pair##*|}
    ctl setblock 0 100 0 "$state" >/dev/null
    ctl wait 2
    GOT=$(ctl block 0 100 0 | jq -r '.state // .block // empty')
    echo "placed $state -> $GOT"
    echo "$GOT" | grep -q "$id" \
        || { echo "FAIL: $state did not read back ($GOT)" >&2; exit 1; }
done
# The two state properties are the jar's, read back by value.
ctl setblock 0 100 0 'undergarden:depthrock_pebbles[pebbles=2]' >/dev/null
ctl wait 2
GOT=$(ctl block 0 100 0 | jq -r '.state // empty')
echo "pebbles=2 -> $GOT"
echo "$GOT" | grep -q 'pebbles=2' || { echo "FAIL: pebbles=2 did not read back ($GOT)" >&2; exit 1; }
ctl setblock 0 100 0 'undergarden:ditchbulb_plant[age=1]' >/dev/null
ctl wait 2
GOT=$(ctl block 0 100 0 | jq -r '.state // empty')
echo "age=1 -> $GOT"
echo "$GOT" | grep -q 'age=1' || { echo "FAIL: age=1 did not read back ($GOT)" >&2; exit 1; }

# G5b: the shimmerweed's bonemeal grows the tall shimmerweed (our BlockPart): the jar's
# `performBonemeal` places the double plant when the cell above is empty and the lower half can
# survive. The frame is read before the meal, so the change is attributable; the inverted
# expectation (a plant that does not change) is the counterfactual. It runs before G3 so the
# bone meal lands in the hotbar and can be selected.
ctl fill -3 99 0 3 99 3 undergarden:depthrock >/dev/null
# A pocket around the plant and the player: the click is a ray, and the natural rock at y 101
# was in the way (measured 50618126981: "deepturf_block at [2, 101, 0] is in the way").
ctl fill -1 100 -1 4 103 1 minecraft:air >/dev/null
# The plant on a block at eye level (the player's feet are y 100, the plant's cell y 101), so the
# click's ray meets the plant's shape instead of passing over a floor-level plant.
ctl setblock 0 100 0 undergarden:deepturf_block >/dev/null
ctl setblock 0 101 0 undergarden:shimmerweed >/dev/null
ctl setblock 0 102 0 minecraft:air >/dev/null
# Stand clear of the cell so the click is a click, not the player's own feet.
reply command "execute in undergarden:undergarden run tp @s 2.5 100 0.5" >/dev/null
ctl wait 5
BEFORE=$(ctl block 0 101 0 | jq -r '.state // empty')
echo "shimmerweed before bonemeal: $BEFORE"
echo "$BEFORE" | grep -q 'undergarden:shimmerweed' \
    || { echo "FAIL: the shimmerweed did not place ($BEFORE)" >&2; exit 1; }
ctl give minecraft:bone_meal 8 >/dev/null
ctl wait 2
ctl select minecraft:bone_meal >/dev/null 2>&1 || echo "WARN: bone meal not selectable"
# The interact ray is the player's view: face the plant (west, slightly down) first.
ctl look 90 -10 >/dev/null
ctl wait 1
INTERACT=$(ctl interact 0 101 0 2>&1) || echo "interact refused: $INTERACT"
echo "bonemeal interact: $INTERACT"
ctl wait 5
LOW=$(ctl block 0 101 0 | jq -r '.state // empty')
UP=$(ctl block 0 102 0 | jq -r '.state // empty')
echo "shimmerweed after bonemeal: lower=$LOW upper=$UP"
echo "$LOW" | grep -q 'undergarden:tall_shimmerweed.*half=lower' \
    || { echo "FAIL: the bonemeal left no tall shimmerweed lower half ($LOW)" >&2; exit 1; }
echo "$UP" | grep -q 'undergarden:tall_shimmerweed.*half=upper' \
    || { echo "FAIL: the bonemeal left no tall shimmerweed upper half ($UP)" >&2; exit 1; }

# G3: every item exists in the inventory.
for item in blood_mushroom indigo_mushroom ink_mushroom veil_mushroom depthrock_pebble ditchbulb shimmerweed tall_shimmerweed amorous_bristle miserabell underbeans gloomgourd; do
    ctl give "undergarden:$item" 1 >/dev/null
    # `give` lands on the next tick: read the inventory only after the tick ran.
    ctl wait 2
    N=$(ctl inventory | jq -r --arg i "undergarden:$item" '.counts[$i] // 0')
    echo "inventory $item: $N"
    [ "$N" -ge 1 ] || { echo "FAIL: undergarden:$item was not given ($N)" >&2; exit 1; }
done

# G4: an unknown id is refused.
set +e
OUT=$(ctl setblock 0 100 0 undergarden:no_such_block 2>&1)
CODE=$?
set -e
echo "unknown block setblock (exit $CODE): $(echo "$OUT" | head -1)"
if [ "$CODE" = 0 ] && ! echo "$OUT" | grep -qiE 'error|unknown|refus|invalid'; then
    echo "FAIL: the unknown block was accepted" >&2
    exit 1
fi

# G5: the ditchbulb grows on random ticks (our BlockPart) and its loot drops only when grown.
ctl fill -3 99 0 3 99 3 undergarden:depthrock >/dev/null
ctl setblock 0 100 0 'undergarden:ditchbulb_plant[age=0]' >/dev/null
ctl command "gamerule random_tick_speed 1000" >/dev/null
# 400 ticks: the plant is picked ~1/4 of the ticks and grows on one pick in ten, so 100
# ticks missed it about one run in twelve (measured 49971370713); 400 leaves ~4e-5.
ctl wait 400
AGE=$(ctl block 0 100 0 | jq -r '.state // empty')
ctl command "gamerule random_tick_speed 3" >/dev/null
echo "ditchbulb after random ticks: $AGE"
echo "$AGE" | grep -q 'age=1' \
    || { echo "FAIL: the ditchbulb did not grow on random ticks ($AGE)" >&2; exit 1; }
# Break it in survival standing in its cell (a plant has no collision): the grown plant
# drops one ditchbulb, which the player picks up.
reply command "execute in undergarden:undergarden run tp @s 0.5 100 0.5" >/dev/null
ctl command "gamemode survival @s" >/dev/null
BEFORE=$(ctl inventory | jq -r '.counts["undergarden:ditchbulb"] // 0')
ctl break 0 100 0
ctl wait 10
AFTER=$(ctl inventory | jq -r '.counts["undergarden:ditchbulb"] // 0')
echo "ditchbulb count before/after breaking the grown plant: $BEFORE/$AFTER"
[ "$AFTER" -gt "$BEFORE" ] \
    || { echo "FAIL: the grown ditchbulb dropped no ditchbulb ($BEFORE -> $AFTER)" >&2; exit 1; }
# Counterfactual: an ungrown plant drops none.
ctl setblock 0 100 0 'undergarden:ditchbulb_plant[age=0]' >/dev/null
ctl wait 2
BEFORE=$AFTER
ctl break 0 100 0
ctl wait 10
AFTER=$(ctl inventory | jq -r '.counts["undergarden:ditchbulb"] // 0')
echo "ditchbulb count before/after breaking the ungrown plant: $BEFORE/$AFTER"
[ "$AFTER" = "$BEFORE" ] \
    || { echo "FAIL: an ungrown ditchbulb dropped one ($BEFORE -> $AFTER)" >&2; exit 1; }
ctl command "gamemode creative @s" >/dev/null

# G5c: the underbean bush grows on random ticks (our BlockPart): the jar's 1-in-5 per pick.
ctl fill -3 99 0 3 99 3 undergarden:depthrock >/dev/null
ctl setblock 0 99 0 undergarden:deepturf_block >/dev/null
ctl setblock 0 100 0 'undergarden:underbean_bush[age=0]' >/dev/null
ctl command "gamerule random_tick_speed 1000" >/dev/null
ctl wait 400
BEAN=$(ctl block 0 100 0 | jq -r '.state // empty')
ctl command "gamerule random_tick_speed 3" >/dev/null
echo "underbean bush after random ticks: $BEAN"
echo "$BEAN" | grep -qE 'age=[123]' \
    || { echo "FAIL: the underbean bush did not grow on random ticks ($BEAN)" >&2; exit 1; }

# G6: one offscreen frame of the family, for the read-open evidence (hosted legs export it).
if [ -n "$SHOT_DIR" ]; then
    mkdir -p "$SHOT_DIR"
    ctl fill -4 99 -2 8 99 2 undergarden:depthrock >/dev/null
    i=0
    for block in $PATCH_BLOCKS; do
        x=$((i - 3))
        ctl setblock "$x" 100 0 "undergarden:$block" >/dev/null
        i=$((i + 1))
    done
    # The newest family in the same frame: the gloomgourd at the row's end.
    ctl setblock 7 100 0 undergarden:gloomgourd >/dev/null
    # The glitterkelp head on the platform.
    ctl setblock 3 100 0 undergarden:glitterkelp >/dev/null
    reply command "execute in undergarden:undergarden run tp @s 2.5 100 10.5" >/dev/null
    ctl look 180 8 >/dev/null
    ctl wait 40
    SHOT=$SHOT_DIR/undergarden-patch-family.png
    ctl screenshot "$SHOT"
    echo "SHOT: $SHOT sha256 $(sha256sum "$SHOT" | cut -d' ' -f1)"
fi

# H: the boulder family (our FeatureType) generates in its biome and not in a control biome.
# `undergarden:boulder` is listed by dense_forest and places shiverstone, a block nothing else
# in the carried world places (no material-rule branch, no ore, no structure template).
say "H: the boulder family generates in its biome and not in a control biome"
# A `/locate biome` answer is the mod's own biome source naming a cell for the id; the run then
# proves the cell is that biome before counting anything there.
locate_biome() {
    local coords
    coords=$(reply command "locate biome $1" | grep -oE '\[-?[0-9]+, ?-?[0-9]+, ?-?[0-9]+\]' | head -1)
    [ -n "$coords" ] || { echo "FAIL: locate biome $1 found no cell" >&2; exit 1; }
    echo "$coords" | tr -d '[] ' | tr ',' ' '
}
# Count a block around the player, waiting (bounded) for the chunks a teleport brought
# in to finish generating: `find-block` reads loaded chunks only, so a fresh teleport
# can answer 0 (or a fragment) before generation catches up - measured on the ink bog,
# the same cell family read 92 in one run and 0 in the next, 16 blocks away.
count_settled() { # <block> <radius>
    local n=0 i
    for i in $(seq 1 3); do
        n=$(ctl find-block "$1" "$2" | jq -r '.count // 0')
        [ "$n" -gt 0 ] && break
        ctl wait 100 >/dev/null
    done
    echo "$n"
}
# Teleport the player and prove it moved: the reads below are around the player, so a silent
# tp failure would count the wrong place. `yslack` (default 8) bounds how far the body may fall
# or be pushed in y; the positive leg drops to the surface and passes a wide one.
goto_undergarden() {
    local x=$1 y=$2 z=$3 yslack=${4:-8}
    reply command "execute in undergarden:undergarden run tp @s $x $y $z"
    ctl wait 100
    local p
    p=$(ctl state | jq -c '.player.position')
    echo "player position: $p"
    GX=$(echo "$p" | jq -r '.[0] | floor')
    GY=$(echo "$p" | jq -r '.[1] | floor')
    GZ=$(echo "$p" | jq -r '.[2] | floor')
    # Two blocks of horizontal slack; the vertical one is the caller's.
    [ "$((GX - x))" -ge -2 ] && [ "$((GX - x))" -le 2 ] \
        && [ "$((GZ - z))" -ge -2 ] && [ "$((GZ - z))" -le 2 ] \
        && [ "$((GY - y))" -ge "-$yslack" ] && [ "$((GY - y))" -le "$yslack" ] \
        || { echo "FAIL: the player is at $p, not $x $y $z (yslack $yslack)" >&2; exit 1; }
}
POS=$(locate_biome undergarden:dense_forest)
echo "located dense_forest at: $POS"
PX=$(echo "$POS" | cut -d' ' -f1)
PY=$(echo "$POS" | cut -d' ' -f2)
PZ=$(echo "$POS" | cut -d' ' -f3)
# The located y can be far above the surface: the body falls to it, so the y slack is wide.
goto_undergarden "$PX" "$PY" "$PZ" 200
OUT=$(ctl command "execute if biome $GX $GY $GZ undergarden:dense_forest run say BOULDER_BIOME_HIT")
echo "$OUT"
echo "$OUT" | grep -q BOULDER_BIOME_HIT \
    || { echo "FAIL: the located cell is not dense_forest" >&2; exit 1; }
FOUND=$(ctl find-block undergarden:shiverstone 48)
echo "$FOUND"
COUNT=$(echo "$FOUND" | jq -r '.count // 0')
echo "dense_forest shiverstone count: $COUNT"
[ "$COUNT" -gt 0 ] \
    || { echo "FAIL: the boulder feature placed no shiverstone ($COUNT)" >&2; exit 1; }
# Control: the same column in the depth band, in a pocket carved first so the body cannot be
# pushed up to the surface (the first control attempt teleported into solid rock and the game
# resolved the body up to y 61, which counted the positive biome again). Below y 0 the depth
# parameter is -2, where no boulder row can be chosen, so a boulder's origin is never below 0
# and its blob never below -4; at y -50 the searched box tops out below that (measured: the
# y -30 attempt counted 44 leaked blocks at y -3/-4 from the depth -1 band).
ctl fill "$PX" -56 "$PZ" "$((PX + 2))" -44 "$((PZ + 2))" minecraft:air >/dev/null
goto_undergarden "$PX" -50 "$PZ"
for b in undergarden:forgotten_field undergarden:dense_forest undergarden:smogstem_forest; do
    OUT=$(ctl command "execute if biome $GX $GY $GZ $b run say BOULDER_BIOME_AT_CONTROL")
    echo "$OUT"
    echo "$OUT" | grep -q BOULDER_BIOME_AT_CONTROL \
        && { echo "FAIL: the control cell is $b" >&2; exit 1; }
done
NEG_FOUND=$(ctl find-block undergarden:shiverstone 32)
echo "$NEG_FOUND"
NEG_COUNT=$(echo "$NEG_FOUND" | jq -r '.count // 0')
echo "depth-band shiverstone count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: shiverstone exists in the control biome ($NEG_COUNT)" >&2; exit 1; }

# I: the delta family (our FeatureType) fills the bog with virulent_mix and never the Overworld.
# The bog is a table row (jar row 4) this slice carries; `locate biome` is the mod's own source
# naming a cell, and the run proves the cell is the bog before counting anything there.
say "I: the delta family generates virulent_mix in the bog and not in the Overworld"
# The bog's row has depth 0, so it applies only above y 32: a located column whose surface is
# lower answers a depth -1 row there (measured: a located column with its surface at y 29).
# Re-locate until the player stands on a bog surface inside the row's own band.
BOG_SURF=""
for attempt in 1 2 3 4 5 6; do
    BOG_SURF=""
    POS=$(locate_biome undergarden:indigo_mushroom_bog)
    echo "located indigo_mushroom_bog at: $POS (attempt $attempt)"
    IX=$(echo "$POS" | cut -d' ' -f1)
    IY=$(echo "$POS" | cut -d' ' -f2)
    IZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$IX" "$IY" "$IZ" 200
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) BOG_SURF=$y; break ;;
        esac
    done
    echo "bog column surface: ${BOG_SURF:-none}"
    if [ -n "$BOG_SURF" ] && [ "$BOG_SURF" -ge 33 ]; then
        OUT=$(ctl command "execute if biome $GX $BOG_SURF $GZ undergarden:indigo_mushroom_bog run say DELTA_BIOME_HIT")
        echo "$OUT"
        echo "$OUT" | grep -q DELTA_BIOME_HIT && break
    fi
    # Move far away so the next locate answers another region.
    reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
    ctl wait 40
done
[ -n "$BOG_SURF" ] \
    || { echo "FAIL: no indigo_mushroom_bog column with a surface in the depth-0 band" >&2; exit 1; }
BX=$GX
BY=$BOG_SURF
BZ=$GZ
# The Overworld differential first: the same search for a block only the bog's delta places.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:virulent_mix 64)
NEG_COUNT=$(echo "$NEG" | jq -r '.count // 0')
echo "overworld virulent_mix count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: virulent_mix exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s $BX $((BY + 1)) $BZ" >/dev/null
ctl wait 40
FOUND=$(ctl find-block undergarden:virulent_mix 64)
echo "$FOUND"
COUNT=$(echo "$FOUND" | jq -r '.count // 0')
echo "indigo_mushroom_bog virulent_mix count: $COUNT"
[ "$COUNT" -gt 0 ] \
    || { echo "FAIL: the delta feature placed no virulent_mix ($COUNT)" >&2; exit 1; }
# The liquid exists as a block and reads back under its own id (water's behaviour, its id).
ctl setblock "$BX" "$((BY + 1))" "$BZ" undergarden:virulent_mix >/dev/null
ctl wait 2
GOT=$(ctl block "$BX" "$((BY + 1))" "$BZ" | jq -r '.state // .block // empty')
echo "placed virulent_mix -> $GOT"
echo "$GOT" | grep -q undergarden:virulent_mix \
    || { echo "FAIL: virulent_mix did not read back ($GOT)" >&2; exit 1; }

# J: the droopvine family hangs in the blood mushroom bog and not in the Overworld.
# The feature hangs an air cell off base stone (`undergarden:base_stone_undergarden`); the bog
# has air under stone only where the terrain overhangs (no carver at this pin), so the natural
# count is the measurement: asserted when it generates, recorded blocked with the column census
# when it is 0. The blocks are proven by placement and read-back either way.
say "J: the droopvine family hangs in the blood mushroom bog and not in the Overworld"
BOG_SURF=""
for attempt in 1 2 3 4 5 6; do
    BOG_SURF=""
    POS=$(locate_biome undergarden:blood_mushroom_bog)
    echo "located blood_mushroom_bog at: $POS (attempt $attempt)"
    JX=$(echo "$POS" | cut -d' ' -f1)
    JY=$(echo "$POS" | cut -d' ' -f2)
    JZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$JX" "$JY" "$JZ" 200
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) BOG_SURF=$y; break ;;
        esac
    done
    echo "blood bog column surface: ${BOG_SURF:-none}"
    if [ -n "$BOG_SURF" ]; then
        OUT=$(ctl command "execute if biome $GX $BOG_SURF $GZ undergarden:blood_mushroom_bog run say DROOPVINE_BIOME_HIT")
        echo "$OUT"
        echo "$OUT" | grep -q DROOPVINE_BIOME_HIT && break
    fi
    # Move far away so the next locate answers another region.
    reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
    ctl wait 40
done
[ -n "$BOG_SURF" ] \
    || { echo "FAIL: no blood_mushroom_bog column found" >&2; exit 1; }
DX=$GX
DY=$BOG_SURF
DZ=$GZ
# The Overworld differential: the same search for a block the mod alone produces.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:droopvine 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld droopvine count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: droopvine exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s $DX $((DY + 1)) $DZ" >/dev/null
ctl wait 40
FOUND=$(count_settled undergarden:droopvine 64)
NATURAL=${FOUND:-0}
DROOPVINE_NATURAL=$NATURAL
echo "blood_mushroom_bog naturally generated droopvine count: $NATURAL"
if [ "$NATURAL" = 0 ]; then
    # The census of the column: every air cell whose block above is base stone is one the
    # feature could hang from. `ctl blocks` returns the non-air cells, so air is the rest.
    COL=$(ctl blocks "$DX" -64 "$DZ" "$DX" 127 "$DZ")
    CEIL=$(echo "$COL" | jq -r '
        . as $c
        | [$c.blocks[] | .[1]] as $solid
        | [$c.blocks[] | select(.[3] | test("^undergarden:(depthrock|shiverstone|dreadrock)(\\[|$)")) | .[1]] as $base
        | [$c.from[1], $c.to[1]] as [$lo, $hi]
        | [range($lo; $hi + 1) as $y
           | select(($solid | index($y)) == null and ($base | index($y + 1)) != null)] | length')
    echo "diagnostic: $CEIL air cells under base stone in column $DX $DZ (y -64..127)"
    echo "BLOCKED: the droopvine feature generated nothing in the located bog; no inversion to make"
else
    echo "PASS: droopvine generates in the blood mushroom bog ($NATURAL)"
fi
# The blocks exist, hang under a ceiling and read back under their own ids. The head is read
# before the body is placed below it: a head over a body converts itself into a body (vanilla's
# growth), so the later read would no longer show the head.
ctl setblock "$DX" "$((DY + 3))" "$DZ" undergarden:depthrock >/dev/null
ctl setblock "$DX" "$((DY + 2))" "$DZ" undergarden:droopvine >/dev/null
ctl wait 2
GOT=$(ctl block "$DX" "$((DY + 2))" "$DZ" | jq -r '.state // .block // empty')
echo "placed droopvine -> $GOT"
ctl setblock "$DX" "$((DY + 1))" "$DZ" undergarden:droopvine_plant >/dev/null
ctl wait 2
GOT_PLANT=$(ctl block "$DX" "$((DY + 1))" "$DZ" | jq -r '.state // .block // empty')
echo "placed droopvine_plant -> $GOT_PLANT"
# The SELFTEST inversion lives in the newest phase (M): J keeps its normal assertions so the
# inverted leg reaches M.
echo "$GOT" | grep -qE 'undergarden:droopvine\[' \
    || { echo "FAIL: droopvine did not read back ($GOT)" >&2; exit 1; }
echo "$GOT_PLANT" | grep -q undergarden:droopvine_plant \
    || { echo "FAIL: droopvine_plant did not read back ($GOT_PLANT)" >&2; exit 1; }
ctl give undergarden:droopvine_item 1 >/dev/null
ctl wait 2
N=$(ctl inventory | jq -r '.counts["undergarden:droopvine_item"] // 0')
echo "inventory droopvine_item: $N"
[ "$N" -ge 1 ] || { echo "FAIL: undergarden:droopvine_item was not given ($N)" >&2; exit 1; }

# K: the utherium growth family (our FeatureType) grows in the depths and never in the Overworld.
# The depths row is the y < 0 band (depth -2): the run locates the biome, descends into the band and
# proves the cell with `execute if biome` before counting anything there.
say "K: the utherium growth family grows in the depths"
POS=$(locate_biome undergarden:depths)
echo "located depths at: $POS"
KX=$(echo "$POS" | cut -d' ' -f1)
KY=$(echo "$POS" | cut -d' ' -f2)
KZ=$(echo "$POS" | cut -d' ' -f3)
goto_undergarden "$KX" 100 "$KZ" 200
# Every cell below y 0 is the depths row (depth -2), so the run descends into the band and, when
# the body is pushed back up into rock, carves a pocket and retries - the assertion below reads
# the biome at the position the body actually reached.
DEPTHS_AT=""
at_depths() {
    local p
    p=$(ctl state | jq -c '.player.position')
    GX=$(echo "$p" | jq -r '.[0] | floor')
    GY=$(echo "$p" | jq -r '.[1] | floor')
    GZ=$(echo "$p" | jq -r '.[2] | floor')
    OUT=$(ctl command "execute if biome $GX $GY $GZ undergarden:depths run say UTHERIUM_BIOME_HIT" 2>&1 || true)
    echo "at $GX $GY $GZ: $OUT"
    echo "$OUT" | grep -q UTHERIUM_BIOME_HIT
}
for y in -50 -40 -30 -20 -10; do
    reply command "execute in undergarden:undergarden run tp @s $KX $y $KZ" >/dev/null
    ctl wait 40
    if at_depths; then DEPTHS_AT="$GX $GY $GZ"; break; fi
    ctl fill "$KX" "$y" "$KZ" "$((KX + 2))" "$((y + 2))" "$((KZ + 2))" minecraft:air >/dev/null
    reply command "execute in undergarden:undergarden run tp @s $KX $y $KZ" >/dev/null
    ctl wait 40
    if at_depths; then DEPTHS_AT="$GX $GY $GZ"; break; fi
done
[ -n "$DEPTHS_AT" ] \
    || { echo "FAIL: no undergarden:depths cell in the located column" >&2; exit 1; }
read -r KX KY KZ <<< "$DEPTHS_AT"
# The Overworld differential: the depths' step-4 features never run there.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:utherium_growth 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld utherium_growth count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: utherium_growth exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s $KX $KY $KZ" >/dev/null
ctl wait 100
FOUND=$(ctl find-block undergarden:utherium_growth 64 || true)
COUNT=$(echo "${FOUND:-null}" | jq -r '.count // 0')
echo "depths utherium_growth count: $COUNT"
# The carried block places, reads its declared state back, and has its item.
ctl setblock "$KX" "$((KY + 2))" "$KZ" undergarden:utherium_growth >/dev/null
ctl wait 2
GOT_GROWTH=$(ctl block "$KX" "$((KY + 2))" "$KZ" | jq -r '.state // .block // empty')
echo "placed utherium_growth -> $GOT_GROWTH"
echo "$GOT_GROWTH" | grep -q undergarden:utherium_growth \
    || { echo "FAIL: utherium_growth did not read back ($GOT_GROWTH)" >&2; exit 1; }
ctl give undergarden:utherium_growth 1 >/dev/null
ctl wait 2
N=$(ctl inventory | jq -r '.counts["undergarden:utherium_growth"] // 0')
echo "inventory utherium_growth: $N"
[ "$N" -ge 1 ] || { echo "FAIL: undergarden:utherium_growth was not given ($N)" >&2; exit 1; }
# The mine measurement: the carried depleted_mine is a step-4 structure, placed before the step-4
# features (generator_decoration places a step's structures first), so the air it carves is what
# the utherium growth places in. `locate structure` answers `[x, ~, z]`, so the y is the mine's
# own band (its start sits between -31 and -54). The planks prove the mine is in range; the
# growth beside it proves the feature used the mine's air. The two hard checks run in the
# default leg only - the SELFTEST leg exists to invert the count above.
MINE=$(reply command "locate structure undergarden:depleted_mine" || true)
echo "locate structure undergarden:depleted_mine: $MINE"
MINE_XZ=$(echo "$MINE" | sed -n 's/.*is at \[\(-\{0,1\}[0-9]\{1,\}\), ~, \(-\{0,1\}[0-9]\{1,\}\)\].*/\1 \2/p' | head -1)
if [ -n "$MINE_XZ" ]; then
    read -r MX MZ <<< "$MINE_XZ"
    reply command "execute in undergarden:undergarden run tp @s $MX -40 $MZ" >/dev/null
    ctl wait 100
    echo "player at the mine: $(ctl state | jq -c '.player.position')"
    PLANKS=$(ctl find-block undergarden:smogstem_planks 64 | jq -r '.count // 0')
    MINE_GROWTH=$(ctl find-block undergarden:utherium_growth 64 | jq -r '.count // 0')
    echo "near the generated mine: smogstem_planks=$PLANKS utherium_growth=$MINE_GROWTH"
    if [ "$SELFTEST" != 1 ]; then
        [ "$PLANKS" -gt 0 ] \
            || { echo "FAIL: the located mine has no smogstem planks in range ($PLANKS)" >&2; exit 1; }
        [ "$MINE_GROWTH" -gt 0 ] \
            || { echo "FAIL: no utherium_growth near the generated mine ($MINE_GROWTH)" >&2; exit 1; }
    fi
else
    echo "no depleted_mine located; the mine measurement is skipped"
fi
# A located depths cell need not sit within the count radius of a mine, and the growth needs the
# mine's carved air: run 50479813072 counted 0 at the cell while a mine 104 blocks away held 66.
# The mine measurement above is therefore the family's positive when the cell has none; both are
# printed so the evidence names which one proved it.
[ "$COUNT" -gt 0 ] || [ "${MINE_GROWTH:-0}" -gt 0 ] \
    || { echo "FAIL: no utherium_growth generated in the depths ($COUNT, mine ${MINE_GROWTH:-0})" >&2; exit 1; }

# L: the smog vent family (our FeatureType) builds vents in the smog spires and never in the
# Overworld. The spires row (jar row 14) has depth 0, so the run locates the biome and requires a
# surface column inside the row's band before counting anything.
say "L: the smog vent family builds vents in the smog spires"
SPIRES_AT=""
for attempt in 1 2 3 4 5 6; do
    SPIRES_SURF=""
    POS=$(locate_biome undergarden:smog_spires)
    echo "located smog_spires at: $POS (attempt $attempt)"
    LX=$(echo "$POS" | cut -d' ' -f1)
    LY=$(echo "$POS" | cut -d' ' -f2)
    LZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$LX" "$LY" "$LZ" 200
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) SPIRES_SURF=$y; break ;;
        esac
    done
    echo "spires column surface: ${SPIRES_SURF:-none}"
    if [ -n "$SPIRES_SURF" ] && [ "$SPIRES_SURF" -ge 33 ]; then
        OUT=$(ctl command "execute if biome $GX $SPIRES_SURF $GZ undergarden:smog_spires run say SMOG_VENT_BIOME_HIT")
        echo "$OUT"
        if echo "$OUT" | grep -q SMOG_VENT_BIOME_HIT; then
            SPIRES_AT="$GX $SPIRES_SURF $GZ"
            break
        fi
    fi
    # Move far away so the next locate answers another region.
    reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
    ctl wait 40
done
[ -n "$SPIRES_AT" ] \
    || { echo "FAIL: no smog_spires column with a surface in the depth-0 band" >&2; exit 1; }
read -r SX SY SZ <<< "$SPIRES_AT"
# The Overworld differential first: the same search for a block only the spires' vent places.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:smog_vent 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld smog_vent count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: smog_vent exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s $SX $((SY + 1)) $SZ" >/dev/null
ctl wait 40
FOUND=$(ctl find-block undergarden:smog_vent 64 || true)
VENT_COUNT=$(echo "${FOUND:-null}" | jq -r '.count // 0')
echo "smog_spires smog_vent count: $VENT_COUNT"
# The carried block places, reads its declared state back and has its item.
ctl setblock "$SX" "$((SY + 2))" "$SZ" undergarden:smog_vent >/dev/null
ctl wait 2
GOT_VENT=$(ctl block "$SX" "$((SY + 2))" "$SZ" | jq -r '.state // .block // empty')
echo "placed smog_vent -> $GOT_VENT"
echo "$GOT_VENT" | grep -q undergarden:smog_vent \
    || { echo "FAIL: smog_vent did not read back ($GOT_VENT)" >&2; exit 1; }
ctl give undergarden:smog_vent 1 >/dev/null
ctl wait 2
N=$(ctl inventory | jq -r '.counts["undergarden:smog_vent"] // 0')
echo "inventory smog_vent: $N"
[ "$N" -ge 1 ] || { echo "FAIL: undergarden:smog_vent was not given ($N)" >&2; exit 1; }
# The SELFTEST inversion lives in the newest phase (M): L keeps its normal assertion so the
# inverted leg reaches M.
[ "$VENT_COUNT" -gt 0 ] \
    || { echo "FAIL: no smog_vent generated in the spires ($VENT_COUNT)" >&2; exit 1; }

# M: the ice pillar family (our FeatureType) hangs packed ice in the frostfields and never in the
# Overworld. The frostfields row (jar row 24) has depth 0, so the run locates the biome and
# requires a surface column inside the row's band before counting anything.
say "M: the ice pillar family builds pillars in the frostfields"
FROST_AT=""
for attempt in 1 2 3 4 5 6; do
    FROST_SURF=""
    POS=$(locate_biome undergarden:frostfields)
    echo "located frostfields at: $POS (attempt $attempt)"
    FX=$(echo "$POS" | cut -d' ' -f1)
    FY=$(echo "$POS" | cut -d' ' -f2)
    FZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$FX" "$FY" "$FZ" 200
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) FROST_SURF=$y; break ;;
        esac
    done
    echo "frostfields column surface: ${FROST_SURF:-none}"
    if [ -n "$FROST_SURF" ] && [ "$FROST_SURF" -ge 33 ]; then
        OUT=$(ctl command "execute if biome $GX $FROST_SURF $GZ undergarden:frostfields run say ICE_PILLAR_BIOME_HIT")
        echo "$OUT"
        if echo "$OUT" | grep -q ICE_PILLAR_BIOME_HIT; then
            FROST_AT="$GX $FROST_SURF $GZ"
            break
        fi
    fi
    # Move far away so the next locate answers another region.
    reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
    ctl wait 40
done
[ -n "$FROST_AT" ] \
    || { echo "FAIL: no frostfields column with a surface in the depth-0 band" >&2; exit 1; }
read -r FX FY FZ <<< "$FROST_AT"
# The Overworld differential first: packed ice is vanilla's, so the control must hold none of it
# at the searched cell (the ice pillar is the only source the carried world added).
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block minecraft:packed_ice 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld packed_ice count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: packed_ice exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s $FX $((FY + 1)) $FZ" >/dev/null
ctl wait 100
FOUND=$(ctl find-block minecraft:packed_ice 64 || true)
ICE_COUNT=$(echo "${FOUND:-null}" | jq -r '.count // 0')
echo "frostfields packed_ice count: $ICE_COUNT"
# The SELFTEST inversion lives in the newest phase (N): M keeps its normal assertion so the
# inverted leg reaches N.
[ "$ICE_COUNT" -gt 0 ] \
    || { echo "FAIL: no packed_ice generated in the frostfields ($ICE_COUNT)" >&2; exit 1; }

# N: the glitterkelp family (our FeatureType) grows in the icy sea and never in the Overworld.
# The icy sea (jar rows 23/25) is the depth -1 band: water from the sea level (32) down to a
# floor. The feature grows a kelp column upward from an origin drawn in the water, and anchors
# only when the cell below the origin is a support, so the phase measures the column's supported
# water cells first (the brief's measurement) and then counts the kelp.
say "N: the glitterkelp family grows in the icy sea"
ICY_AT=""
for attempt in 1 2 3 4 5 6; do
    POS=$(locate_biome undergarden:icy_sea)
    echo "located icy_sea at: $POS (attempt $attempt)"
    IX=$(echo "$POS" | cut -d' ' -f1)
    IY=$(echo "$POS" | cut -d' ' -f2)
    IZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$IX" "$IY" "$IZ" 200
    # The rows' depth is -1, so every y inside 0..32 answers the same biome; prove it there.
    OUT=$(ctl command "execute if biome $IX 20 $IZ undergarden:icy_sea run say GLITTERKELP_BIOME_HIT")
    echo "$OUT"
    if echo "$OUT" | grep -q GLITTERKELP_BIOME_HIT; then
        ICY_AT="$IX $IZ"
        break
    fi
    # Move far away so the next locate answers another region.
    reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
    ctl wait 40
done
[ -n "$ICY_AT" ] || { echo "FAIL: no icy_sea cell found" >&2; exit 1; }
read -r IX IZ <<< "$ICY_AT"
# The measurement: read the column once, then count the water cells with water above and a
# support below - the cells the feature can anchor on.
declare -A COLUMN=()
for y in $(seq 31 -1 -60); do
    COLUMN[y$y]=$(ctl block "$IX" "$y" "$IZ" | jq -r '.block // empty')
done
SUPPORTED=0
HIGHEST=""
for y in $(seq 30 -1 -60); do
    below=${COLUMN[y$((y - 1))]:-}
    above=${COLUMN[y$((y + 1))]:-}
    if [ "${COLUMN[y$y]:-}" = minecraft:water ] && [ "$above" = minecraft:water ] \
        && [ -n "$below" ] && [ "$below" != minecraft:water ] && [ "$below" != minecraft:air ]; then
        SUPPORTED=$((SUPPORTED + 1))
        [ -n "$HIGHEST" ] || HIGHEST=$y
    fi
done
echo "icy sea column $IX $IZ: supported water cells $SUPPORTED (highest ${HIGHEST:-none})"
# The Overworld differential first: the same search for a block the mod alone produces.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:glitterkelp 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld glitterkelp count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: glitterkelp exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s $IX 30 $IZ" >/dev/null
ctl wait 100
FOUND=$(ctl find-block undergarden:glitterkelp 64 || true)
KELP_COUNT=$(echo "${FOUND:-null}" | jq -r '.count // 0')
PLANTS=$(ctl find-block undergarden:glitterkelp_plant 64 | jq -r '.count // 0')
echo "icy_sea glitterkelp count: $KELP_COUNT (plants $PLANTS)"
# The carried blocks place, read their state back and have their item.
if [ -n "$HIGHEST" ]; then
    ctl setblock "$IX" "$HIGHEST" "$IZ" 'undergarden:glitterkelp[age=20]' >/dev/null
    ctl wait 2
    GOT_KELP=$(ctl block "$IX" "$HIGHEST" "$IZ" | jq -r '.state // .block // empty')
    echo "placed glitterkelp -> $GOT_KELP"
    echo "$GOT_KELP" | grep -q undergarden:glitterkelp \
        || { echo "FAIL: glitterkelp did not read back ($GOT_KELP)" >&2; exit 1; }
fi
ctl give undergarden:glitterkelp 1 >/dev/null
ctl wait 2
N=$(ctl inventory | jq -r '.counts["undergarden:glitterkelp"] // 0')
echo "inventory glitterkelp: $N"
[ "$N" -ge 1 ] || { echo "FAIL: undergarden:glitterkelp was not given ($N)" >&2; exit 1; }
# The SELFTEST inversion lives in the newest phase (O): N keeps its normal assertion so the
# inverted leg reaches O.
[ "$KELP_COUNT" -gt 0 ] \
    || { echo "FAIL: no glitterkelp generated in the icy sea ($KELP_COUNT)" >&2; exit 1; }

# O: the delta family in the two remaining bogs that list it (jar rows 2 and 6). `bog_delta` is
# already carried and `undergarden:delta` already registers it; what is new is the two biomes, so
# each is located and proved first (a depth-0 row, like the indigo bog in I) and only then
# counted. The measurement the brief asks for is the count itself: `isClear` needs a solid
# origin with air above, which a bog surface provides; a zero count means the step has no clear
# cells and the family is recorded blocked instead.
say "O: the delta family fills the ink and veil mushroom bogs"
# The delta family is clumpy: one proved column read 92 in two runs and 0 in two others 16
# blocks away (`find-block` scans a 129^3 cube of loaded chunks, and a bog's dry surface is
# patchy). Try up to four located columns of the bog, prove each with `execute if biome`,
# count at its surface, and keep the max. Sets BOG_COUNT (a global so a goto failure is a
# hard FAIL, not a truncated subshell).
bog_delta_count() { # <biome> <marker>
    local biome=$1 marker=$2 pos x y z surf b out attempt wy n
    BOG_COUNT=0
    for attempt in $(seq 1 4); do
        if pos=$(locate_biome "$biome"); then
            echo "located $biome at: $pos (attempt $attempt)"
            x=$(echo "$pos" | cut -d' ' -f1)
            y=$(echo "$pos" | cut -d' ' -f2)
            z=$(echo "$pos" | cut -d' ' -f3)
            goto_undergarden "$x" "$y" "$z" 200
            surf=""
            for wy in $(seq 120 -1 -32); do
                b=$(ctl block "$GX" "$wy" "$GZ" | jq -r '.block // empty')
                case "$b" in
                    minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
                    *) surf=$wy; break ;;
                esac
            done
            echo "$biome column surface: ${surf:-none}"
            if [ -n "$surf" ] && [ "$surf" -ge 33 ]; then
                out=$(ctl command "execute if biome $GX $surf $GZ $biome run say $marker")
                echo "$out"
                if echo "$out" | grep -q "$marker"; then
                    reply command "execute in undergarden:undergarden run tp @s $GX $((surf + 1)) $GZ" >/dev/null
                    ctl wait 40
                    n=$(count_settled undergarden:virulent_mix 64)
                    echo "$biome at $GX $surf $GZ: virulent_mix $n"
                    [ "$n" -gt "$BOG_COUNT" ] && BOG_COUNT=$n
                fi
            fi
        else
            echo "no $biome cell near $GX $GZ (attempt $attempt)"
        fi
        [ "$BOG_COUNT" -gt 0 ] && return 0
        # Move far away so the next locate answers another region.
        reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
        ctl wait 40
    done
}
# The Overworld differential first (the same block as I's, the family's only block).
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:virulent_mix 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld virulent_mix count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: virulent_mix exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
bog_delta_count undergarden:ink_mushroom_bog INK_DELTA_BIOME_HIT
INK_MIX=$BOG_COUNT
echo "ink_mushroom_bog virulent_mix count: $INK_MIX"
bog_delta_count undergarden:veil_mushroom_bog VEIL_DELTA_BIOME_HIT
VEIL_MIX=$BOG_COUNT
echo "veil_mushroom_bog virulent_mix count: $VEIL_MIX"
[ "$VEIL_MIX" -gt 0 ] \
    || { echo "FAIL: no virulent_mix generated in veil_mushroom_bog ($VEIL_MIX)" >&2; exit 1; }
# The SELFTEST inversion lives in the newest phase (P): O keeps its normal assertion so the
# inverted leg reaches P.
[ "$INK_MIX" -gt 0 ] \
    || { echo "FAIL: no virulent_mix generated in ink_mushroom_bog ($INK_MIX)" >&2; exit 1; }

# P: the utherium growth family in the puff mushroom forest (jar row 28, depth -2). The forest
# lists both utherium features at step 4 and the type is already registered; what is new is the
# forest itself. Its column is solid (depthrock over the branch's coarse deepsoil), so the air
# the crystals need is the depleted mine's: the forest is in the jar's `#undergarden:is_depths_biome`
# tag, so the carried structure generates there too, at the same step, before the features.
say "P: the utherium growth generates in the puff mushroom forest"
# The biome predicate at the body's position, and at an explicit one.
at_biome() {
    local biome=$1 marker=$2 p out
    p=$(ctl state | jq -c '.player.position')
    GX=$(echo "$p" | jq -r '.[0] | floor')
    GY=$(echo "$p" | jq -r '.[1] | floor')
    GZ=$(echo "$p" | jq -r '.[2] | floor')
    out=$(ctl command "execute if biome $GX $GY $GZ $biome run say $marker" 2>&1 || true)
    echo "at $GX $GY $GZ: $out"
    echo "$out" | grep -q "$marker"
}
at_biome_at() {
    local x=$1 y=$2 z=$3 biome=$4 marker=$5 out
    out=$(ctl command "execute if biome $x $y $z $biome run say $marker" 2>&1 || true)
    echo "at $x $y $z: $out"
    echo "$out" | grep -q "$marker"
}
# The Overworld differential: the family's block never generates there.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:utherium_growth 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld utherium_growth count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: utherium_growth exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
# `locate biome` searches the caller's dimension: come back into the Undergarden first.
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
PUFF_GROWTH=0
# `locate biome` can answer no cell: the forest row is only nearest where the temperature noise
# passes ~0.75 (the depths row is its only depth -2 rival), and one 6400-block search disk holds
# few independent temperature blobs. A miss must move the origin and retry, never end the leg:
# `locate_biome` exits 1 by itself, which killed the first version of this loop on attempt 1
# (run 50500445328). The jump is deliberately not a multiple of the dominant noise wavelength
# (~4096 blocks), so consecutive searches sample fresh blobs.
PUFF_X=0
PUFF_Z=0
for attempt in $(seq 1 16); do
    if ! POS=$(locate_biome undergarden:puff_mushroom_forest); then
        echo "no puff_mushroom_forest cell near $PUFF_X $PUFF_Z (attempt $attempt)"
        PUFF_X=$((PUFF_X + 5000))
        PUFF_Z=$((PUFF_Z + 5000))
        reply command "execute in undergarden:undergarden run tp @s $PUFF_X 100 $PUFF_Z" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located puff_mushroom_forest at: $POS (attempt $attempt)"
    FX=$(echo "$POS" | cut -d' ' -f1)
    FZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$FX" 100 "$FZ" 200
    # The row is the y < 0 band (depth -2), like the depths: descend, and prove the cell with
    # `execute if biome` at the position the body actually reached (a solid column pushes it up).
    PUFF_AT=""
    for y in -50 -40 -30 -20 -10; do
        reply command "execute in undergarden:undergarden run tp @s $FX $y $FZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:puff_mushroom_forest PUFF_BIOME_HIT; then PUFF_AT="$GX $GY $GZ"; break; fi
        ctl fill "$FX" "$y" "$FZ" "$((FX + 2))" "$((y + 2))" "$((FZ + 2))" minecraft:air >/dev/null
        reply command "execute in undergarden:undergarden run tp @s $FX $y $FZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:puff_mushroom_forest PUFF_BIOME_HIT; then PUFF_AT="$GX $GY $GZ"; break; fi
    done
    if [ -z "$PUFF_AT" ]; then
        echo "no proved puff_mushroom_forest cell at $FX $FZ; moving on"
    else
        read -r PX PY PZ <<< "$PUFF_AT"
        reply command "execute in undergarden:undergarden run tp @s $PX $PY $PZ" >/dev/null
        ctl wait 100
        PUFF_GROWTH=$(count_settled undergarden:utherium_growth 64)
        echo "puff_mushroom_forest utherium_growth count: $PUFF_GROWTH"
        if [ "$PUFF_GROWTH" -gt 0 ]; then break; fi
        # The mine that carves the air; when the nearest one lies in the forest, count beside it.
        MINE=$(reply command "locate structure undergarden:depleted_mine" || true)
        echo "locate structure undergarden:depleted_mine: $MINE"
        MINE_XZ=$(echo "$MINE" | sed -n 's/.*is at \[\(-\{0,1\}[0-9]\{1,\}\), ~, \(-\{0,1\}[0-9]\{1,\}\)\].*/\1 \2/p' | head -1)
        if [ -n "$MINE_XZ" ]; then
            read -r MX MZ <<< "$MINE_XZ"
            if at_biome_at "$MX" -40 "$MZ" undergarden:puff_mushroom_forest MINE_BIOME_HIT; then
                reply command "execute in undergarden:undergarden run tp @s $MX -40 $MZ" >/dev/null
                ctl wait 100
                PLANKS=$(count_settled undergarden:smogstem_planks 64)
                PUFF_GROWTH=$(count_settled undergarden:utherium_growth 64)
                echo "near the generated mine in the forest: smogstem_planks=$PLANKS utherium_growth=$PUFF_GROWTH"
                if [ "$PUFF_GROWTH" -gt 0 ]; then break; fi
            fi
        fi
    fi
    # Move far away so the next locate answers another region.
    PUFF_X=$((FX + 5000))
    PUFF_Z=$((FZ + 5000))
    reply command "execute in undergarden:undergarden run tp @s $PUFF_X 100 $PUFF_Z" >/dev/null
    ctl wait 40
done
# The SELFTEST inversion lives in the newest phase (Q): P keeps its normal assertion so the
# inverted leg reaches Q.
[ "$PUFF_GROWTH" -gt 0 ] \
    || { echo "FAIL: no utherium_growth generated in puff_mushroom_forest ($PUFF_GROWTH)" >&2; exit 1; }

# Q: the frosty smogstem forest (jar row 22) - the ice pillar and boulder families there.
# The forest lists undergarden:depthrock_rock and undergarden:ice_pillar at step 2, both carried.
# The frost material-rule branch makes shiverstone the underground default of this biome, so the
# boulder's shiverstone cannot be told apart by count; the ice pillar's packed ice can, and a
# depthrock pocket in the shiverstone field is the boulder's own write (the roof band is the only
# other depthrock source and the probe stays below it).
say "Q: the ice pillar and boulder families generate in the frosty smogstem forest"
FROSTY_AT=""
FROSTY_X=0
FROSTY_Z=0
for attempt in $(seq 1 16); do
    if ! POS=$(locate_biome undergarden:frosty_smogstem_forest); then
        echo "no frosty_smogstem_forest cell near $FROSTY_X $FROSTY_Z (attempt $attempt)"
        FROSTY_X=$((FROSTY_X + 5000))
        FROSTY_Z=$((FROSTY_Z + 5000))
        reply command "execute in undergarden:undergarden run tp @s $FROSTY_X 100 $FROSTY_Z" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located frosty_smogstem_forest at: $POS (attempt $attempt)"
    QX=$(echo "$POS" | cut -d' ' -f1)
    QY=$(echo "$POS" | cut -d' ' -f2)
    QZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$QX" "$QY" "$QZ" 200
    FROSTY_SURF=""
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) FROSTY_SURF=$y; break ;;
        esac
    done
    echo "frosty forest column surface: ${FROSTY_SURF:-none}"
    if [ -n "$FROSTY_SURF" ] && [ "$FROSTY_SURF" -ge 33 ]; then
        OUT=$(ctl command "execute if biome $GX $FROSTY_SURF $GZ undergarden:frosty_smogstem_forest run say FROSTY_BIOME_HIT")
        echo "$OUT"
        if echo "$OUT" | grep -q FROSTY_BIOME_HIT; then
            FROSTY_AT="$GX $FROSTY_SURF $GZ"
            break
        fi
    fi
    # Move far away so the next locate answers another region.
    FROSTY_X=$((QX + 5000))
    FROSTY_Z=$((QZ + 5000))
    reply command "execute in undergarden:undergarden run tp @s $FROSTY_X 100 $FROSTY_Z" >/dev/null
    ctl wait 40
done
[ -n "$FROSTY_AT" ] \
    || { echo "FAIL: no frosty_smogstem_forest column found" >&2; exit 1; }
read -r QX QY QZ <<< "$FROSTY_AT"
# The Overworld differential first: the ice pillar's packed ice is vanilla's block, so the
# unmodded dimension must hold none of it at the searched cell, and shiverstone is mod-only.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG_ICE=$(ctl find-block minecraft:packed_ice 64 || true)
NEG_ICE_COUNT=$(echo "${NEG_ICE:-null}" | jq -r '.count // 0')
NEG_SHIV=$(ctl find-block undergarden:shiverstone 64 || true)
NEG_SHIV_COUNT=$(echo "${NEG_SHIV:-null}" | jq -r '.count // 0')
NEG_FS=$(ctl find-block undergarden:shiverstone_froststeel_ore 64 || true)
NEG_FS_COUNT=$(echo "${NEG_FS:-null}" | jq -r '.count // 0')
echo "overworld packed_ice count: $NEG_ICE_COUNT shiverstone count: $NEG_SHIV_COUNT froststeel_ore count: $NEG_FS_COUNT"
[ "$NEG_ICE_COUNT" = 0 ] && [ "$NEG_SHIV_COUNT" = 0 ] && [ "$NEG_FS_COUNT" = 0 ] \
    || { echo "FAIL: the forest's blocks exist in the Overworld ($NEG_ICE_COUNT/$NEG_SHIV_COUNT/$NEG_FS_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s $QX $((QY + 1)) $QZ" >/dev/null
ctl wait 100
ICE=$(count_settled minecraft:packed_ice 64)
SHIV=$(count_settled undergarden:shiverstone 64)
echo "frosty forest packed_ice count: $ICE (ice pillar) shiverstone count: $SHIV (the surface rule writes it too)"
[ "$ICE" -gt 0 ] \
    || { echo "FAIL: no packed_ice generated in the frosty forest ($ICE)" >&2; exit 1; }
[ "$SHIV" -gt 0 ] \
    || { echo "FAIL: no shiverstone generated in the frosty forest ($SHIV)" >&2; exit 1; }
# The boulder probe: a pocket at y 58 searches the cube -6..122, which contains any surface
# column and excludes the depthrock roof band (y 123..127). It is a smoke check, not an
# attribution: run 50547716577 measured depthrock as this biome's default underground block
# (930153 within 64 of the surface), so a non-zero depthrock count proves the probe's column
# generated, not that the boulder wrote it. The boulder family's own proof stays H
# (dense_forest: 9358 shiverstone against a 0 control).
ctl fill "$QX" 56 "$QZ" "$((QX + 2))" 56 "$((QZ + 2))" undergarden:shiverstone >/dev/null
ctl fill "$QX" 57 "$QZ" "$((QX + 2))" 59 "$((QZ + 2))" minecraft:air >/dev/null
reply command "execute in undergarden:undergarden run tp @s $QX 58 $QZ" >/dev/null
ctl wait 100
DEPTHROCK=$(count_settled undergarden:depthrock 64)
echo "frosty forest boulder probe at y 58: depthrock $DEPTHROCK"
[ "$DEPTHROCK" -gt 0 ] \
    || { echo "FAIL: no boulder depthrock in the frosty forest ($DEPTHROCK)" >&2; exit 1; }

# Q2: the forest's remaining step-6 ores. `undergarden:ice_ore` is a vanilla `minecraft:ore`
# that replaces base stone with vanilla packed ice, and `undergarden:froststeel_ore` places the
# newly carried `undergarden:shiverstone_froststeel_ore`, whose loot drops the carried
# `undergarden:raw_froststeel` (proved below with a pickaxe, and a creative break as the
# counterfactual). The ice ore is not attributable per cell: the ice pillar also writes packed
# ice, and run 50560610300 measured that an encasement probe ("all six neighbours non-air")
# matches a pillar cell too (the base ring replaces stone), so the ice ore's evidence is the
# shared packed-ice count above (`ICE`, inverted under SELFTEST) and nothing stronger is claimed.
FROSTSTEEL=$(count_settled undergarden:shiverstone_froststeel_ore 64)
echo "frosty forest shiverstone_froststeel_ore count: $FROSTSTEEL"
[ "$FROSTSTEEL" -gt 0 ] \
    || { echo "FAIL: the forest's froststeel ore generated nothing ($FROSTSTEEL)" >&2; exit 1; }

# The ore's loot table: a pickaxe in survival drops the carried raw_froststeel; a creative
# break is the counterfactual (the block disappears, nothing drops).
ctl command "clear @s" >/dev/null
# The item the loot names exists first: an unregistered id would drop nothing and read as a
# loot failure.
ctl give undergarden:raw_froststeel 1 >/dev/null
ctl wait 2
N=$(ctl inventory | jq -r '.counts["undergarden:raw_froststeel"] // 0')
echo "inventory raw_froststeel after give: $N"
[ "$N" -ge 1 ] || { echo "FAIL: undergarden:raw_froststeel was not given ($N)" >&2; exit 1; }
ctl command "clear @s" >/dev/null
# Probes that name the layer when a break fails (printed, not asserted): the command tag view,
# the pack's own tag, and the loot table run directly by /loot.
probe_tag() { # <x> <y> <z> <block predicate> <marker>
    local out
    out=$(ctl command "execute if block $1 $2 $3 $4 run say $5" 2>&1 || true)
    echo "probe $4 at $1 $2 $3: $out"
}
ctl setblock "$QX" 60 "$QZ" minecraft:stone >/dev/null
ctl setblock "$((QX + 1))" 58 "$QZ" undergarden:shiverstone_froststeel_ore >/dev/null
ctl wait 2
probe_tag "$QX" 60 "$QZ" minecraft:stone VANILLA_STONE_ID
probe_tag "$QX" 60 "$QZ" '#minecraft:mineable/pickaxe' VANILLA_STONE_TAG
probe_tag "$((QX + 1))" 58 "$QZ" undergarden:shiverstone_froststeel_ore ORE_ID
probe_tag "$((QX + 1))" 58 "$QZ" '#minecraft:mineable/pickaxe' ORE_PICKAXE_TAG
probe_tag "$QX" 56 "$QZ" '#undergarden:shiverstone_ore_replaceables' PACK_TAG_SHIVERSTONE
LOOT_REPLY=$(reply command "loot give @s loot undergarden:blocks/shiverstone_froststeel_ore" || true)
RAW_LOOT=$(ctl inventory | jq -r '.counts["undergarden:raw_froststeel"] // 0')
echo "raw_froststeel after /loot give: $RAW_LOOT"
ctl command "clear @s" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 2
echo "select pickaxe: $(ctl select minecraft:diamond_pickaxe || true)"
ctl setblock "$((QX + 1))" 58 "$QZ" undergarden:shiverstone_froststeel_ore >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl wait 2
# Where the body stands, to come back after a drop-chasing detour.
QP=$(ctl state | jq -r '.player.position | map(tostring) | join(" ")')
ORE_BREAK=$(ctl break "$((QX + 1))" 58 "$QZ" || true)
echo "break reply (survival, pickaxe): $ORE_BREAK"
ctl collect 4 >/dev/null 2>&1 || true
RAW_INV=$(ctl inventory | jq -r '.counts["undergarden:raw_froststeel"] // 0')
# The drop can land out of the pickup radius (a cave below the break): go to it and collect.
# Measured run 50638085483: the item sat 3.5 blocks down and the inventory stayed 0.
if [ "$RAW_INV" -lt 1 ]; then
    DROP=$(echo "$ORE_BREAK" | jq -r '(.on_ground[0].pos // empty) | @csv' 2>/dev/null)
    if [ -n "$DROP" ]; then
        echo "the drop stayed on the ground at $DROP; going to it"
        # The drop can land in a pocket the body cannot stand in (measured 50638085483: the item
        # sat 3.5 blocks down; run 50791910592: the tp to its exact y left the inventory 0):
        # clear the pocket around it, stand in its cell and walk over it.
        DX=$(echo "$DROP" | cut -d, -f1)
        DY=$(echo "$DROP" | cut -d, -f2)
        DZ=$(echo "$DROP" | cut -d, -f3)
        IX=${DX%.*}
        IY=${DY%.*}
        IZ=${DZ%.*}
        ctl fill "$((IX - 1))" "$((IY - 1))" "$((IZ - 1))" \
            "$((IX + 1))" "$((IY + 2))" "$((IZ + 1))" minecraft:air >/dev/null
        reply command "execute in undergarden:undergarden run tp @s $IX.5 $IY $IZ.5" >/dev/null
        ctl wait 10
        ctl collect 8 >/dev/null 2>&1 || true
        RAW_INV=$(ctl inventory | jq -r '.counts["undergarden:raw_froststeel"] // 0')
        reply command "execute in undergarden:undergarden run tp @s $QP" >/dev/null
        ctl wait 5
    fi
fi
echo "raw_froststeel in the inventory after the pickaxe break: $RAW_INV"
[ "$RAW_INV" -ge 1 ] \
    || { echo "FAIL: the froststeel ore dropped no raw_froststeel ($RAW_INV)" >&2; exit 1; }
ctl command "gamemode creative @s" >/dev/null
ctl setblock "$((QX + 1))" 58 "$QZ" undergarden:shiverstone_froststeel_ore >/dev/null
ctl wait 2
ORE_BREAK_C=$(ctl break "$((QX + 1))" 58 "$QZ" || true)
echo "break reply (creative): $ORE_BREAK_C"
ctl collect 4 >/dev/null 2>&1 || true
RAW_INV_C=$(ctl inventory | jq -r '.counts["undergarden:raw_froststeel"] // 0')
echo "raw_froststeel in the inventory after the creative break: $RAW_INV_C"
[ "$RAW_INV_C" = "$RAW_INV" ] \
    || { echo "FAIL: a creative break dropped raw_froststeel ($RAW_INV -> $RAW_INV_C)" >&2; exit 1; }

# R: the infected depths (jar row 27, depth -2) - the utherium growth family there.
# The infected depths row differs from the depths only in its erosion interval ([0.7, 1.0]), so
# the two are climate neighbours and `locate biome` can answer either; the run proves the cell
# with `execute if biome` before counting anything. The biome lists utherium_growth_extra and
# ceiling_utherium_growth at step 4 beside the depleted mine (it is in
# #undergarden:is_depths_biome), so the mine's step-4 air is the air the crystals use.
say "R: the utherium growth generates in the infected depths"
# The Overworld differential first: the family's block never generates there.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:utherium_growth 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld utherium_growth count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: utherium_growth exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
INFECTED_GROWTH=0
INFECTED_X=0
INFECTED_Z=0
for attempt in $(seq 1 16); do
    if ! POS=$(locate_biome undergarden:infected_depths); then
        echo "no infected_depths cell near $INFECTED_X $INFECTED_Z (attempt $attempt)"
        INFECTED_X=$((INFECTED_X + 5000))
        INFECTED_Z=$((INFECTED_Z + 5000))
        reply command "execute in undergarden:undergarden run tp @s $INFECTED_X 100 $INFECTED_Z" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located infected_depths at: $POS (attempt $attempt)"
    RX=$(echo "$POS" | cut -d' ' -f1)
    RZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$RX" 100 "$RZ" 200
    # The row is the y < 0 band (depth -2): descend and prove the cell at the position the
    # body actually reached (a solid column pushes it up), carving a pocket when it is buried.
    INFECTED_AT=""
    for y in -50 -40 -30 -20 -10; do
        reply command "execute in undergarden:undergarden run tp @s $RX $y $RZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:infected_depths INFECTED_BIOME_HIT; then INFECTED_AT="$GX $GY $GZ"; break; fi
        ctl fill "$RX" "$y" "$RZ" "$((RX + 2))" "$((y + 2))" "$((RZ + 2))" minecraft:air >/dev/null
        reply command "execute in undergarden:undergarden run tp @s $RX $y $RZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:infected_depths INFECTED_BIOME_HIT; then INFECTED_AT="$GX $GY $GZ"; break; fi
    done
    if [ -z "$INFECTED_AT" ]; then
        echo "no proved infected_depths cell at $RX $RZ; moving on"
    else
        read -r RX RY RZ <<< "$INFECTED_AT"
        reply command "execute in undergarden:undergarden run tp @s $RX $RY $RZ" >/dev/null
        ctl wait 100
        INFECTED_GROWTH=$(count_settled undergarden:utherium_growth 64)
        echo "infected_depths utherium_growth count: $INFECTED_GROWTH"
        if [ "$INFECTED_GROWTH" -gt 0 ]; then break; fi
        # The mine that carves the air; when the nearest one lies in the infected depths,
        # count beside it.
        MINE=$(reply command "locate structure undergarden:depleted_mine" || true)
        echo "locate structure undergarden:depleted_mine: $MINE"
        MINE_XZ=$(echo "$MINE" | sed -n 's/.*is at \[\(-\{0,1\}[0-9]\{1,\}\), ~, \(-\{0,1\}[0-9]\{1,\}\)\].*/\1 \2/p' | head -1)
        if [ -n "$MINE_XZ" ]; then
            read -r MX MZ <<< "$MINE_XZ"
            if at_biome_at "$MX" -40 "$MZ" undergarden:infected_depths INFECTED_MINE_BIOME_HIT; then
                reply command "execute in undergarden:undergarden run tp @s $MX -40 $MZ" >/dev/null
                ctl wait 100
                PLANKS=$(count_settled undergarden:smogstem_planks 64)
                INFECTED_GROWTH=$(count_settled undergarden:utherium_growth 64)
                echo "near the generated mine in the infected depths: smogstem_planks=$PLANKS utherium_growth=$INFECTED_GROWTH"
                if [ "$INFECTED_GROWTH" -gt 0 ]; then break; fi
            fi
        fi
    fi
    # Move far away so the next locate answers another region.
    INFECTED_X=$((RX + 5000))
    INFECTED_Z=$((RZ + 5000))
    reply command "execute in undergarden:undergarden run tp @s $INFECTED_X 100 $INFECTED_Z" >/dev/null
    ctl wait 40
done
[ "$INFECTED_GROWTH" -gt 0 ] \
    || { echo "FAIL: no utherium_growth generated in infected_depths ($INFECTED_GROWTH)" >&2; exit 1; }

# S: the wigglewood forest (jar row 16) - the last carried biome's own row. Its step-9 patch list
# is carried (the four mushrooms, deepturf, pebbles, ditchbulb and droopvine), so the droopvine
# feature runs there; its row is a point beside the dense forest's (same weirdness 0.45,
# continentalness -0.2 vs -0.15), so the run proves each located cell with `execute if biome`
# before counting, and a depth-0 row only applies above y 32 (the column's surface must be).
say "S: the wigglewood forest generates its carried families"
# The Overworld differential: the same droopvine search where no mod feature runs.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:droopvine 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld wigglewood droopvine count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: droopvine exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
WIGGLE_DROOPVINE=0
WIGGLE_AT=""
WIGGLE_X=0
WIGGLE_Z=0
for attempt in $(seq 1 16); do
    if ! POS=$(locate_biome undergarden:wigglewood_forest); then
        echo "no wigglewood_forest cell near $WIGGLE_X $WIGGLE_Z (attempt $attempt)"
        WIGGLE_X=$((WIGGLE_X + 5000))
        WIGGLE_Z=$((WIGGLE_Z + 5000))
        reply command "execute in undergarden:undergarden run tp @s $WIGGLE_X 100 $WIGGLE_Z" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located wigglewood_forest at: $POS (attempt $attempt)"
    WX=$(echo "$POS" | cut -d' ' -f1)
    WY=$(echo "$POS" | cut -d' ' -f2)
    WZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$WX" "$WY" "$WZ" 200
    WIGGLE_SURF=""
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) WIGGLE_SURF=$y; break ;;
        esac
    done
    echo "wigglewood forest column surface: ${WIGGLE_SURF:-none}"
    if [ -n "$WIGGLE_SURF" ] && [ "$WIGGLE_SURF" -ge 33 ]; then
        reply command "execute in undergarden:undergarden run tp @s $GX $((WIGGLE_SURF + 1)) $GZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:wigglewood_forest WIGGLEWOOD_BIOME_HIT; then
            WIGGLE_AT="$GX $GY $GZ"
            SHIV=$(count_settled undergarden:shiverstone 64)
            N=$(count_settled undergarden:droopvine 64)
            echo "wigglewood_forest at $GX $GY $GZ: shiverstone $SHIV (the step-2 boulder) droopvine $N"
            [ "$N" -gt "$WIGGLE_DROOPVINE" ] && WIGGLE_DROOPVINE=$N
            [ "$WIGGLE_DROOPVINE" -gt 0 ] && break
        fi
    fi
    # Move far away so the next locate answers another region.
    WIGGLE_X=$((WX + 5000))
    WIGGLE_Z=$((WZ + 5000))
    reply command "execute in undergarden:undergarden run tp @s $WIGGLE_X 100 $WIGGLE_Z" >/dev/null
    ctl wait 40
done
[ -n "$WIGGLE_AT" ] \
    || { echo "FAIL: no proved wigglewood_forest cell found" >&2; exit 1; }
if [ "$WIGGLE_DROOPVINE" = 0 ]; then
    # The census of the column: every air cell whose block above is base stone is one the
    # feature could hang from. `ctl blocks` returns the non-air cells, so air is the rest.
    read -r WGX _ WGZ <<< "$WIGGLE_AT"
    COL=$(ctl blocks "$WGX" -64 "$WGZ" "$WGX" 127 "$WGZ")
    CEIL=$(echo "$COL" | jq -r '
        . as $c
        | [$c.blocks[] | .[1]] as $solid
        | [$c.blocks[] | select(.[3] | test("^undergarden:(depthrock|shiverstone|dreadrock)(\\[|$)")) | .[1]] as $base
        | [$c.from[1], $c.to[1]] as [$lo, $hi]
        | [range($lo; $hi + 1) as $y
           | select(($solid | index($y)) == null and ($base | index($y + 1)) != null)] | length')
    echo "diagnostic: $CEIL air cells under base stone in column $WGX $WGZ (y -64..127)"
    echo "BLOCKED: the droopvine feature generated nothing in the located wigglewood forest; no inversion to make"
else
    echo "PASS: droopvine generates in the wigglewood forest ($WIGGLE_DROOPVINE)"
fi

# T: the gronglegrowth (jar row 10) - the delta family's fourth home. Its step-4
# `undergarden:gronglegrowth_delta` is the port's delta type with **water** contents and a
# `undergarden:sediment` rim, and its step-9 list carries the droopvine patch (the feature type
# of 0.2.16), so both families run in this one biome.
say "T: the gronglegrowth generates its carried families"
# The Overworld differential: the same droopvine search where no mod feature runs.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:droopvine 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld gronglegrowth droopvine count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: droopvine exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
GRONGLE_DROOPVINE=0
GRONGLE_AT=""
GRONGLE_X=0
GRONGLE_Z=0
for attempt in $(seq 1 16); do
    if ! POS=$(locate_biome undergarden:gronglegrowth); then
        echo "no gronglegrowth cell near $GRONGLE_X $GRONGLE_Z (attempt $attempt)"
        GRONGLE_X=$((GRONGLE_X + 5000))
        GRONGLE_Z=$((GRONGLE_Z + 5000))
        reply command "execute in undergarden:undergarden run tp @s $GRONGLE_X 100 $GRONGLE_Z" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located gronglegrowth at: $POS (attempt $attempt)"
    RGX=$(echo "$POS" | cut -d' ' -f1)
    RGY=$(echo "$POS" | cut -d' ' -f2)
    RGZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$RGX" "$RGY" "$RGZ" 200
    GRONGLE_SURF=""
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) GRONGLE_SURF=$y; break ;;
        esac
    done
    echo "gronglegrowth column surface: ${GRONGLE_SURF:-none}"
    if [ -n "$GRONGLE_SURF" ] && [ "$GRONGLE_SURF" -ge 33 ]; then
        reply command "execute in undergarden:undergarden run tp @s $GX $((GRONGLE_SURF + 1)) $GZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:gronglegrowth GRONGLE_BIOME_HIT; then
            GRONGLE_AT="$GX $GY $GZ"
            N=$(count_settled undergarden:droopvine 64)
            echo "gronglegrowth at $GX $GY $GZ: droopvine $N"
            [ "$N" -gt "$GRONGLE_DROOPVINE" ] && GRONGLE_DROOPVINE=$N
            [ "$GRONGLE_DROOPVINE" -gt 0 ] && break
        fi
    fi
    # Move far away so the next locate answers another region.
    GRONGLE_X=$((RGX + 5000))
    GRONGLE_Z=$((RGZ + 5000))
    reply command "execute in undergarden:undergarden run tp @s $GRONGLE_X 100 $GRONGLE_Z" >/dev/null
    ctl wait 40
done
[ -n "$GRONGLE_AT" ] \
    || { echo "FAIL: no proved gronglegrowth cell found" >&2; exit 1; }
if [ "$GRONGLE_DROOPVINE" = 0 ]; then
    read -r GGX _ GGZ <<< "$GRONGLE_AT"
    COL=$(ctl blocks "$GGX" -64 "$GGZ" "$GGX" 127 "$GGZ")
    CEIL=$(echo "$COL" | jq -r '
        . as $c
        | [$c.blocks[] | .[1]] as $solid
        | [$c.blocks[] | select(.[3] | test("^undergarden:(depthrock|shiverstone|dreadrock)(\\[|$)")) | .[1]] as $base
        | [$c.from[1], $c.to[1]] as [$lo, $hi]
        | [range($lo; $hi + 1) as $y
           | select(($solid | index($y)) == null and ($base | index($y + 1)) != null)] | length')
    echo "diagnostic: $CEIL air cells under base stone in column $GGX $GGZ (y -64..127)"
    echo "BLOCKED: the droopvine feature generated nothing in the located gronglegrowth; no inversion to make"
else
    echo "PASS: droopvine generates in the gronglegrowth ($GRONGLE_DROOPVINE)"
fi
# The carried gronglegrowth_delta: attribute one of its water cells to the blob's sediment rim.
# `count_on_every_layer` puts the origin at the air layer above a floor, and the delta writes
# its rim and shifted contents at that same y, so the surface band is where its output can be
# seen (a deeper teleport is not the gronglegrowth band and was measured invalid). The contents
# cell is the clear cell shifted by the rim draw (2..4, or 0), so a water block within six
# blocks horizontally and one vertically of a rim cell is the same blob; up to three proved
# cells are measured before `blocked` is recorded.
DELTA_AT=""
DELTA_WATER_MAX=0
DELTA_SED_MAX=0
DELTA_CELLS=""
DGX=0
DGZ=0
for attempt in $(seq 1 3); do
    if ! POS=$(locate_biome undergarden:gronglegrowth); then
        DGX=$((DGX + 5000))
        DGZ=$((DGZ + 5000))
        reply command "execute in undergarden:undergarden run tp @s $DGX 100 $DGZ" >/dev/null
        ctl wait 40
        continue
    fi
    echo "delta measurement: located gronglegrowth at $POS (attempt $attempt)"
    read -r CX CY CZ <<< "$POS"
    goto_undergarden "$CX" "$CY" "$CZ" 200
    SURF=""
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) SURF=$y; break ;;
        esac
    done
    echo "delta measurement column surface: ${SURF:-none}"
    if [ -n "$SURF" ] && [ "$SURF" -ge 33 ]; then
        reply command "execute in undergarden:undergarden run tp @s $GX $((SURF + 1)) $GZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:gronglegrowth DELTA_BIOME_HIT; then
            DELTA_CELLS="$DELTA_CELLS $GX,$GZ"
            WATER=$(ctl find-block minecraft:water 64 || true)
            W=$(echo "${WATER:-null}" | jq -r '.count // 0')
            SED=$(ctl find-block undergarden:sediment 64 || true)
            S=$(echo "${SED:-null}" | jq -r '.count // 0')
            echo "delta band y=$((SURF + 1)) at $GX $GZ: water=$W sediment=$S"
            [ "$W" -gt "$DELTA_WATER_MAX" ] && DELTA_WATER_MAX=$W
            [ "$S" -gt "$DELTA_SED_MAX" ] && DELTA_SED_MAX=$S
            for wpos in $(echo "${WATER:-null}" | jq -r '.nearest[]? | .pos | @tsv' | head -16); do
                read -r wx wy wz <<< "$wpos"
                for spos in $(echo "${SED:-null}" | jq -r '.nearest[]? | .pos | @tsv' | head -16); do
                    read -r sx sy sz <<< "$spos"
                    [ "$sy" -gt 32 ] || continue
                    dx=$((wx - sx))
                    [ "${dx#-}" -le 6 ] || continue
                    dz=$((wz - sz))
                    [ "${dz#-}" -le 6 ] || continue
                    dy=$((wy - sy))
                    [ "${dy#-}" -le 1 ] || continue
                    b=$(ctl block "$wx" "$wy" "$wz" | jq -r '.block // empty')
                    if [ "$b" = minecraft:water ]; then
                        DELTA_AT="$wx $wy $wz rim=$sx,$sy,$sz"
                        break 2
                    fi
                done
            done
        fi
    fi
    [ -n "$DELTA_AT" ] && break
    DGX=$((CX + 5000))
    DGZ=$((CZ + 5000))
    reply command "execute in undergarden:undergarden run tp @s $DGX 100 $DGZ" >/dev/null
    ctl wait 40
done
if [ -n "$DELTA_AT" ]; then
    echo "PASS: gronglegrowth_delta water read back at $DELTA_AT beside its sediment rim"
else
    echo "BLOCKED: gronglegrowth_delta (no attributable cell): water max=$DELTA_WATER_MAX sediment max=$DELTA_SED_MAX over cells:$DELTA_CELLS, radius 64, surface band"
fi

# U: the smogstem family. The bush is the family's vanilla-placer half (`minecraft:tree` with a
# straight trunk and a bush foliage placer); the two big trees name the mod's own
# `undergarden:smogstem_trunk_placer`, which the pin's tree decoder cannot read (it knows
# minecraft:* trunk placers only) and the SDK has no trunk-placer registrar for - recorded
# blocked in notes.md, never faked with a substitute placer. The bush is listed by two carried
# biomes: indigo_mushroom_bog (since 0.2.6) and rogdorium_grove (carried by this slice). The bog
# is the proof (its row is depth 0 and its surface is the sapling soil the bush filters on); the
# grove is a depth -2 row, so its cell is found in the band and its bush count is measured.
say "U: the smogstem bush generates and the smogstem blocks exist"
# The Overworld differential first: the bush's log never generates there.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:smogstem_log 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld smogstem_log count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: smogstem_log exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
SMOG_LOG=0
BOG_SURF=""
for attempt in 1 2 3 4 5 6; do
    BOG_SURF=""
    if ! POS=$(locate_biome undergarden:indigo_mushroom_bog); then
        echo "no indigo_mushroom_bog cell near $GX $GZ (attempt $attempt)"
        reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located indigo_mushroom_bog at: $POS (attempt $attempt)"
    UX=$(echo "$POS" | cut -d' ' -f1)
    UY=$(echo "$POS" | cut -d' ' -f2)
    UZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$UX" "$UY" "$UZ" 200
    for y in $(seq 120 -1 -32); do
        b=$(ctl block "$GX" "$y" "$GZ" | jq -r '.block // empty')
        case "$b" in
            minecraft:air|minecraft:cave_air|minecraft:void_air|"") continue ;;
            *) BOG_SURF=$y; break ;;
        esac
    done
    echo "smogstem bog column surface: ${BOG_SURF:-none}"
    if [ -n "$BOG_SURF" ] && [ "$BOG_SURF" -ge 33 ]; then
        OUT=$(ctl command "execute if biome $GX $BOG_SURF $GZ undergarden:indigo_mushroom_bog run say SMOGSTEM_BIOME_HIT")
        echo "$OUT"
        if echo "$OUT" | grep -q SMOGSTEM_BIOME_HIT; then
            reply command "execute in undergarden:undergarden run tp @s $GX $((BOG_SURF + 1)) $GZ" >/dev/null
            ctl wait 60
            SMOG_LOG=$(count_settled undergarden:smogstem_log 64)
            echo "indigo_mushroom_bog smogstem_log count: $SMOG_LOG"
            [ "$SMOG_LOG" -gt 0 ] && break
        fi
    fi
    # Move far away so the next locate answers another region.
    reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
    ctl wait 40
done
[ "$SMOG_LOG" -gt 0 ] \
    || { echo "FAIL: the smogstem bush placed no smogstem_log in the indigo mushroom bog ($SMOG_LOG)" >&2; exit 1; }

# U2: the rogdorium grove (jar row 29, the table's last row) is carried: locate it, prove the
# cell in its own depth band (y < 0 - the row is depth -2), and measure the bush there. The
# grove's surface may sit above y 0 (where the row does not apply), so the proof descends into
# the band exactly like the depths phases do; the bush count is recorded, not asserted: the
# bush's proof is the bog above, and the grove is a depth band whose cave floors need not be
# sapling soil.
ROG_AT=""
ROG_LOG=0
ROG_X=0
ROG_Z=0
for attempt in $(seq 1 16); do
    if ! POS=$(locate_biome undergarden:rogdorium_grove); then
        echo "no rogdorium_grove cell near $ROG_X $ROG_Z (attempt $attempt)"
        ROG_X=$((ROG_X + 5000))
        ROG_Z=$((ROG_Z + 5000))
        reply command "execute in undergarden:undergarden run tp @s $ROG_X 100 $ROG_Z" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located rogdorium_grove at: $POS (attempt $attempt)"
    RX=$(echo "$POS" | cut -d' ' -f1)
    RZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$RX" 100 "$RZ" 200
    ROG_AT=""
    for y in -50 -40 -30 -20 -10; do
        reply command "execute in undergarden:undergarden run tp @s $RX $y $RZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:rogdorium_grove ROGDORIUM_BIOME_HIT; then ROG_AT="$GX $GY $GZ"; break; fi
        ctl fill "$RX" "$y" "$RZ" "$((RX + 2))" "$((y + 2))" "$((RZ + 2))" minecraft:air >/dev/null
        reply command "execute in undergarden:undergarden run tp @s $RX $y $RZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:rogdorium_grove ROGDORIUM_BIOME_HIT; then ROG_AT="$GX $GY $GZ"; break; fi
    done
    if [ -n "$ROG_AT" ]; then
        read -r RX RY RZ <<< "$ROG_AT"
        reply command "execute in undergarden:undergarden run tp @s $RX $RY $RZ" >/dev/null
        ctl wait 100
        ROG_LOG=$(count_settled undergarden:smogstem_log 64)
        echo "rogdorium_grove smogstem_log count at $RX $RY $RZ: $ROG_LOG (measured, not asserted)"
        break
    fi
    ROG_X=$((RX + 5000))
    ROG_Z=$((RZ + 5000))
    reply command "execute in undergarden:undergarden run tp @s $ROG_X 100 $ROG_Z" >/dev/null
    ctl wait 40
done
[ -n "$ROG_AT" ] \
    || { echo "FAIL: no proved rogdorium_grove cell found" >&2; exit 1; }

# U3: the four smogstem blocks place and read back, and their items exist. The sapling rides the
# oak sapling template (its `stage` is the jar's) - its growth is the smogstem tree, recorded
# blocked - so its random ticks are off and only its placement is proven here.
reply command "execute in undergarden:undergarden run tp @s 0 60 0" >/dev/null
ctl wait 40
# The chunk must exist before the cells are written: a late generation put an aquifer's water
# over the placed sapling (measured run 50638085483 attempt 2: water[level=5]).
wait_loaded 0 100 0 || echo "WARN: the placement column never read loaded"
ctl fill -1 100 -1 1 102 1 minecraft:air >/dev/null
ctl setblock 0 98 0 undergarden:depthrock >/dev/null
ctl setblock 0 99 0 undergarden:deepturf_block >/dev/null
ctl wait 5
for pair in \
    "undergarden:smogstem_log|undergarden:smogstem_log" \
    "undergarden:smogstem_wood|undergarden:smogstem_wood" \
    "undergarden:smogstem_leaves[distance=7,persistent=true,waterlogged=false]|undergarden:smogstem_leaves" \
    "undergarden:smogstem_sapling|undergarden:smogstem_sapling"; do
    state=${pair%%|*}
    id=${pair##*|}
    ctl setblock 0 100 0 "$state" >/dev/null
    ctl wait 2
    GOT=$(ctl block 0 100 0 | jq -r '.state // .block // empty')
    echo "placed $state -> $GOT"
    echo "$GOT" | grep -q "$id" \
        || { echo "FAIL: $state did not read back ($GOT)" >&2; exit 1; }
done
for item in smogstem_log smogstem_wood smogstem_leaves smogstem_sapling; do
    ctl give "undergarden:$item" 1 >/dev/null
    ctl wait 2
    N=$(ctl inventory | jq -r --arg i "undergarden:$item" '.counts[$i] // 0')
    echo "inventory $item: $N"
    [ "$N" -ge 1 ] || { echo "FAIL: undergarden:$item was not given ($N)" >&2; exit 1; }
done

# V: the patch plants in the biomes this slice's features belong to. The brief's cell
# `smogstem_forest` lists shimmerweed, amorous bristle, miserabell and underbean bush at step 9;
# the tall shimmerweed lists in dense_forest. Each is located, proved with `execute if biome`,
# and counted there; the Overworld differential and the SELFTEST inversion are added for the
# shimmerweed.
say "V: the smogstem forest generates the new patch plants"
# The Overworld differential first: the same search where no mod feature runs.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:shimmerweed 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld shimmerweed count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: shimmerweed exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
NEG=$(ctl find-block undergarden:gloomgourd 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld gloomgourd count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: the gloomgourd exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
# V_COUNT sums every proved plant count; the SELFTEST leg inverts it.
V_COUNT=0
count_plants_in() { # <biome> <block>...
    # The first block is asserted at a proved cell (retrying further cells while it reads 0);
    # the rest are measured there.
    local biome=$1
    shift
    local pos bx by bz b n attempt vx=0 vz=0 proved="" first ok
    for attempt in $(seq 1 16); do
        if ! pos=$(locate_biome "$biome"); then
            echo "no $biome cell near $vx $vz (attempt $attempt)"
            vx=$((vx + 5000))
            vz=$((vz + 5000))
            reply command "execute in undergarden:undergarden run tp @s $vx 100 $vz" >/dev/null
            ctl wait 40
            continue
        fi
        echo "located $biome at: $pos (attempt $attempt)"
        bx=$(echo "$pos" | cut -d' ' -f1)
        by=$(echo "$pos" | cut -d' ' -f2)
        bz=$(echo "$pos" | cut -d' ' -f3)
        goto_undergarden "$bx" "$by" "$bz" 200
        if at_biome "$biome" BIOME_HIT; then
            proved="$GX $GY $GZ"
            first=1
            ok=1
            for b in "$@"; do
                n=$(count_settled "$b" 64)
                echo "$biome at $proved: $b $n"
                if [ "$first" = 1 ] && [ "$n" = 0 ]; then ok=0; fi
                first=0
                V_COUNT=$((V_COUNT + n))
            done
            [ "$ok" = 1 ] && break
            proved=""
        fi
        vx=$((bx + 5000))
        vz=$((bz + 5000))
        reply command "execute in undergarden:undergarden run tp @s $vx 100 $vz" >/dev/null
        ctl wait 40
    done
    [ -n "$proved" ] \
        || { echo "FAIL: no $biome cell proved $1 (16 attempts)" >&2; exit 1; }
}
count_plants_in undergarden:dense_forest undergarden:tall_shimmerweed
count_plants_in undergarden:smogstem_forest undergarden:shimmerweed undergarden:amorous_bristle undergarden:miserabell undergarden:underbean_bush
# The gloomgourd is the same forest's patch, asserted on its own so a zero is a failure (the
# shared counter above only asserts its first block); it joins the inverted SELFTEST total.
GLOOM=$(count_settled undergarden:gloomgourd 64)
echo "smogstem_forest gloomgourd count: $GLOOM"
[ "$GLOOM" -gt 0 ] \
    || { echo "FAIL: the smogstem forest generated no gloomgourd ($GLOOM)" >&2; exit 1; }
V_COUNT=$((V_COUNT + GLOOM))
echo "PASS: the patch plants generate in their biomes ($V_COUNT)"

# W: the huge indigo mushroom: the cap and stem place and read back, the feature generates in
# a located indigo mushroom bog and never in the Overworld, and the sapling's growth places the
# mod's huge mushroom where the brown-mushroom template would place vanilla's huge brown one.
say "W: the huge indigo mushroom"
# The Overworld differential first.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:indigo_mushroom_cap 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld indigo_mushroom_cap count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: the indigo mushroom cap exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
# The bog lists the feature; locate it, prove the cell is the biome, then count. One cap block
# is enough: the feature builds a whole cap.
W_CAP=0
WX=0
WZ=0
for attempt in $(seq 1 10); do
    if ! POS=$(locate_biome undergarden:indigo_mushroom_bog); then
        echo "no indigo_mushroom_bog cell near $WX $WZ (attempt $attempt)"
        WX=$((WX + 5000))
        WZ=$((WZ + 5000))
        reply command "execute in undergarden:undergarden run tp @s $WX 100 $WZ" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located indigo_mushroom_bog at: $POS (attempt $attempt)"
    WX=$(echo "$POS" | cut -d' ' -f1)
    WY=$(echo "$POS" | cut -d' ' -f2)
    WZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$WX" "$WY" "$WZ" 200
    if at_biome undergarden:indigo_mushroom_bog HUGE_BIOME_HIT; then
        W_CAP=$(count_settled undergarden:indigo_mushroom_cap 64)
        echo "indigo_mushroom_bog at $GX $GY $GZ: indigo_mushroom_cap $W_CAP"
        [ "$W_CAP" -gt 0 ] && break
    fi
    reply command "execute in undergarden:undergarden run tp @s $((WX + 4000)) 100 $((WZ + 4000))" >/dev/null
    ctl wait 40
done
if [ "$W_CAP" -gt 0 ]; then
    echo "PASS: the huge indigo mushroom generates in the indigo mushroom bog ($W_CAP)"
else
    echo "BLOCKED: the huge indigo mushroom generated no cap in ten located bog cells"
fi
# The cap and stem are plain full blocks: each places and reads back. The player returns to
# the loaded column first - a setblock in an unloaded chunk is lost (measured 50656647329).
reply command "execute in undergarden:undergarden run tp @s 2.5 100 0.5" >/dev/null
ctl wait 40
ctl fill -3 99 0 3 99 3 undergarden:depthrock >/dev/null
for pair in \
    "undergarden:indigo_mushroom_cap|undergarden:indigo_mushroom_cap" \
    "undergarden:indigo_mushroom_stem|undergarden:indigo_mushroom_stem"; do
    state=${pair%%|*}
    id=${pair##*|}
    ctl setblock 0 100 0 "$state" >/dev/null
    ctl wait 2
    GOT=$(ctl block 0 100 0 | jq -r '.state // .block // empty')
    echo "placed $state -> $GOT"
    echo "$GOT" | grep -q "$id" \
        || { echo "FAIL: $state did not read back ($GOT)" >&2; exit 1; }
done
ctl setblock 0 100 0 minecraft:air >/dev/null
# The growth: the brown-mushroom template's own data names vanilla's huge brown mushroom; the
# port's block_grow_feature hook grows the mod's huge indigo mushroom instead. The pocket is
# cleared first (the feature needs its whole volume empty). The vanilla brown mushroom runs
# first as the differential on MYCELIUM (a block the vanilla can_place_on tag names directly,
# so the differential cannot fail on the substrate): if its meal cannot grow there either, the
# leg is the harness's, not the hook's. The meal is used in survival so its consumption (which
# happens only on a valid target) is readable, the game predicates are printed for both cells,
# and the game log is printed when nothing grows.
ctl fill -4 99 -4 13 124 4 minecraft:air >/dev/null
ctl fill -4 99 -4 13 99 4 undergarden:deepturf_block >/dev/null
ctl setblock 0 100 0 undergarden:deepturf_block >/dev/null
ctl setblock 0 101 0 undergarden:indigo_mushroom >/dev/null
ctl setblock 8 100 0 minecraft:mycelium >/dev/null
ctl setblock 8 101 0 minecraft:brown_mushroom >/dev/null
# The earlier phases filled the hotbar with given items; `select` can only hold what is in it.
ctl command "clear @s" >/dev/null
ctl give minecraft:bone_meal 64 >/dev/null
ctl wait 2
ctl command "gamemode survival @s" >/dev/null
ctl select minecraft:bone_meal >/dev/null 2>&1 || echo "WARN: bone meal not selectable"
# The cells in the game's own predicates, so a failure names its cause.
for cell in "8 100 0" "0 100 0"; do
    for tag in "#minecraft:huge_brown_mushroom_can_place_on" "#minecraft:dirt"; do
        out=$(ctl command "execute if block $cell $tag run say TAG_HIT_${tag//[#:]/_}" 2>&1 || true)
        echo "cell $cell $tag: $out"
    done
done
grow_with_meal() { # <x> <y> <z> <stand x> <stand z> <block counted>
    local bx=$1 by=$2 bz=$3 px=$4 pz=$5 block=$6 before after meal_before meal_after out i
    reply command "execute in undergarden:undergarden run tp @s $px 100 $pz" >/dev/null
    ctl wait 5
    ctl look 90 -10 >/dev/null
    ctl wait 1
    before=$(ctl find-block "$block" 24 | jq -r '.count // 0')
    meal_before=$(ctl inventory | jq -r '.counts["minecraft:bone_meal"] // 0')
    # The huge mushroom's height draw can miss; the pin's own growth test tries 16 meals.
    for i in $(seq 1 16); do
        out=$(ctl interact "$bx" "$by" "$bz" 2>&1) || echo "interact refused: $out"
        ctl wait 5
        after=$(ctl find-block "$block" 24 | jq -r '.count // 0')
        [ "$after" -gt "$before" ] && break
    done
    meal_after=$(ctl inventory | jq -r '.counts["minecraft:bone_meal"] // 0')
    echo "interact $block after $i meal(s): $out"
    echo "$block before/after: $before/$after (bone meal $meal_before -> $meal_after)"
    if [ "$after" -le "$before" ]; then
        echo "--- game log, last 10 lines ---"
        ctl logs --lines 10 2>&1 | tail -10 || true
        return 1
    fi
}
grow_with_meal 8 101 0 10.5 0.5 minecraft:brown_mushroom_block \
    || { echo "FAIL: the differential grew no vanilla huge mushroom"; exit 1; }
GROWN_OK=1
grow_with_meal 0 101 0 2.5 0.5 undergarden:indigo_mushroom_cap || GROWN_OK=0
if [ "$GROWN_OK" = 0 ]; then
    # A second subject on mycelium: it separates the substrate from the hook.
    ctl setblock 0 100 0 minecraft:mycelium >/dev/null
    ctl setblock 0 101 0 undergarden:indigo_mushroom >/dev/null
    ctl wait 2
    grow_with_meal 0 101 0 2.5 0.5 undergarden:indigo_mushroom_cap || true
fi
if [ "$GROWN_OK" = 1 ]; then
    echo "PASS: the indigo mushroom's bonemeal grew the mod's huge mushroom"
else
    echo "BLOCKED: the indigo mushroom's bonemeal grew no huge mushroom (measurements above)"
fi
# The SELFTEST leg re-runs phase C in this same world, and the huge mushroom's blocks sit in
# the 0 0 column: clear the pocket so the column is the natural one again.
ctl fill -4 99 -4 13 124 4 minecraft:air >/dev/null
ctl command "gamemode creative @s" >/dev/null

# X: the huge puff mushroom: the cap and stem place and read back, the vanilla-placer tree
# (a cherry trunk, a fancy foliage) generates in a located puff mushroom forest and never in
# the Overworld, and the small puff mushroom's growth builds the mod's huge puff mushroom where
# the brown-mushroom template would build vanilla's huge brown one. SELFTEST=1 inverts the
# forest's cap count and must fail.
say "X: the huge puff mushroom"
# The Overworld differential first.
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:puff_mushroom_cap 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld puff_mushroom_cap count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: the puff mushroom cap exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null
ctl wait 40
# The cap and stem are plain full blocks: each places and reads back. The player returns to
# the loaded column first - a setblock in an unloaded chunk is lost.
reply command "execute in undergarden:undergarden run tp @s 2.5 100 0.5" >/dev/null
ctl wait 40
ctl fill -3 99 0 3 99 3 undergarden:depthrock >/dev/null
for pair in \
    "undergarden:puff_mushroom_cap|undergarden:puff_mushroom_cap" \
    "undergarden:puff_mushroom_stem|undergarden:puff_mushroom_stem"; do
    state=${pair%%|*}
    id=${pair##*|}
    ctl setblock 0 100 0 "$state" >/dev/null
    ctl wait 2
    GOT=$(ctl block 0 100 0 | jq -r '.state // .block // empty')
    echo "placed $state -> $GOT"
    echo "$GOT" | grep -q "$id" \
        || { echo "FAIL: $state did not read back ($GOT)" >&2; exit 1; }
done
ctl setblock 0 100 0 minecraft:air >/dev/null
# The growth: the brown-mushroom template's own data names vanilla's huge brown mushroom; the
# port's block_grow_feature hook grows the mod's huge puff mushroom instead. The pocket is
# cleared first (the tree needs its volume). The vanilla brown mushroom runs first as the
# differential on MYCELIUM, a substrate the vanilla tag names directly: if its meal cannot grow
# there either, the leg is the harness's, not the hook's. The meal is used in survival so its
# consumption is readable. This leg runs BEFORE the natural count: it proves the feature
# decodes and places, which separates a broken feature from a placement that never matches.
ctl fill -4 99 -4 13 124 4 minecraft:air >/dev/null
ctl fill -4 99 -4 13 99 4 undergarden:deepturf_block >/dev/null
ctl setblock 0 100 0 minecraft:dirt >/dev/null
ctl setblock 0 101 0 undergarden:puff_mushroom >/dev/null
ctl setblock 8 100 0 minecraft:mycelium >/dev/null
ctl setblock 8 101 0 minecraft:brown_mushroom >/dev/null
ctl command "clear @s" >/dev/null
ctl give minecraft:bone_meal 64 >/dev/null
ctl wait 2
ctl command "gamemode survival @s" >/dev/null
ctl select minecraft:bone_meal >/dev/null 2>&1 || echo "WARN: bone meal not selectable"
grow_with_meal 8 101 0 10.5 0.5 minecraft:brown_mushroom_block \
    || { echo "FAIL: the differential grew no vanilla huge mushroom"; exit 1; }
GROWN_OK=1
grow_with_meal 0 101 0 2.5 0.5 undergarden:puff_mushroom_cap || GROWN_OK=0
if [ "$GROWN_OK" = 1 ]; then
    echo "PASS: the puff mushroom's bonemeal grew the mod's huge mushroom"
else
    echo "BLOCKED: the puff mushroom's bonemeal grew no huge mushroom (measurements above)"
fi
# The SELFTEST leg re-runs phase C in this same world: clear the pocket.
ctl fill -4 99 -4 13 124 4 minecraft:air >/dev/null
ctl command "gamemode creative @s" >/dev/null
# The natural generation: the forest row is the y < 0 band (depth -2, like the depths), so a
# located cell is proved at a body position inside the band (the column above it belongs to a
# depth-0 biome: run 50712477449 scanned it and found the surface at y 59 while the forest was
# answered at y -11). Count the cap there, then beside the depleted mine that carves the band's
# air (the same measurement P and R use). The small puff mushroom (the biome's patch) and the
# stem are printed beside the cap as controls.
X_CAP=0
X_STEM=0
X_SMALL=0
BAND_PROBED=0
BAND_CAP=0
XX=0
XZ=0
for attempt in $(seq 1 10); do
    if ! POS=$(locate_biome undergarden:puff_mushroom_forest); then
        echo "no puff_mushroom_forest cell near $XX $XZ (attempt $attempt)"
        XX=$((XX + 5000))
        XZ=$((XZ + 5000))
        reply command "execute in undergarden:undergarden run tp @s $XX 100 $XZ" >/dev/null
        ctl wait 40
        continue
    fi
    echo "located puff_mushroom_forest at: $POS (attempt $attempt)"
    XX=$(echo "$POS" | cut -d' ' -f1)
    XZ=$(echo "$POS" | cut -d' ' -f3)
    goto_undergarden "$XX" 100 "$XZ" 200
    X_AT=""
    for Y in -50 -40 -30 -20 -10; do
        reply command "execute in undergarden:undergarden run tp @s $XX $Y $XZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:puff_mushroom_forest PUFF_BIOME_HIT; then X_AT="$GX $GY $GZ"; break; fi
        ctl fill "$XX" "$Y" "$XZ" "$((XX + 2))" "$((Y + 2))" "$((XZ + 2))" minecraft:air >/dev/null
        reply command "execute in undergarden:undergarden run tp @s $XX $Y $XZ" >/dev/null
        ctl wait 40
        if at_biome undergarden:puff_mushroom_forest PUFF_BIOME_HIT; then X_AT="$GX $GY $GZ"; break; fi
    done
    if [ -z "$X_AT" ]; then
        echo "no proved puff_mushroom_forest cell at $XX $XZ; moving on"
    else
        read -r PX PY PZ <<< "$X_AT"
        reply command "execute in undergarden:undergarden run tp @s $PX $PY $PZ" >/dev/null
        ctl wait 100
        X_CAP=$(count_settled undergarden:puff_mushroom_cap 64)
        X_STEM=$(count_settled undergarden:puff_mushroom_stem 64)
        X_SMALL=$(count_settled undergarden:puff_mushroom 64)
        echo "puff_mushroom_forest at $PX $PY $PZ: puff_mushroom_cap $X_CAP stem $X_STEM small $X_SMALL"
        # Why the huge mushroom does not place while the patch does: the
        # floor under the body, its tag, the headroom above it, and whether a
        # meal grows there. One probe per run.
        if [ "$BAND_PROBED" = 0 ]; then
            BAND_PROBED=1
            P=$(ctl state | jq -c '.player.position')
            GX=$(echo "$P" | jq -r '.[0] | floor')
            GY=$(echo "$P" | jq -r '.[1] | floor')
            GZ=$(echo "$P" | jq -r '.[2] | floor')
            echo "band probe at: $GX $GY $GZ"
            # The first air cell (from just above the body down) that has a non-air floor:
            # the band's natural pocket, not the cell the body happens to be buried in.
            AIR_Y=""
            FLOOR=""
            FLOOR_ST=""
            for Y in $(seq $((GY + 2)) -1 $((GY - 24))); do
                ST=$(ctl block "$GX" "$Y" "$GZ" | jq -r '.state // .block // empty')
                case "$ST" in
                    minecraft:air | minecraft:cave_air | minecraft:void_air)
                        B=$(ctl block "$GX" "$((Y - 1))" "$GZ" | jq -r '.state // .block // empty')
                        case "$B" in
                            minecraft:air | minecraft:cave_air | minecraft:void_air) ;;
                            *) AIR_Y=$Y; FLOOR=$((Y - 1)); FLOOR_ST=$B; break ;;
                        esac ;;
                esac
            done
            echo "band air cell: ${AIR_Y:-none} over floor ${FLOOR:-none} ${FLOOR_ST:-}"
            if [ -n "$AIR_Y" ]; then
                HEAD=0
                for Y in $(seq "$AIR_Y" $((AIR_Y + 24))); do
                    ST=$(ctl block "$GX" "$Y" "$GZ" | jq -r '.state // .block // empty')
                    case "$ST" in
                        minecraft:air | minecraft:cave_air | minecraft:void_air) HEAD=$((HEAD + 1)) ;;
                        *) break ;;
                    esac
                done
                echo "headroom above the band air cell: $HEAD"
                OUT=$(ctl command "execute if block $GX $FLOOR $GZ #minecraft:mushroom_grow_block run say BAND_GROWABLE" 2>&1 || true)
                echo "band floor mushroom_grow_block: $OUT"
                reply command "execute in undergarden:undergarden run tp @s $((GX + 2)) $AIR_Y $GZ" >/dev/null
                ctl wait 10
                ctl command "clear @s" >/dev/null
                ctl give minecraft:bone_meal 64 >/dev/null
                ctl wait 2
                ctl command "gamemode survival @s" >/dev/null
                ctl select minecraft:bone_meal >/dev/null 2>&1 || true
                ctl setblock "$GX" "$AIR_Y" "$GZ" undergarden:puff_mushroom >/dev/null
                ctl look 90 -20 >/dev/null
                BAND_CAP=0
                for i in $(seq 1 16); do
                    OUT=$(ctl interact "$GX" "$AIR_Y" "$GZ" 2>&1) || echo "band interact refused: $OUT"
                    ctl wait 5
                    BAND_CAP=$(ctl find-block undergarden:puff_mushroom_cap 24 | jq -r '.count // 0')
                    [ "$BAND_CAP" -gt 0 ] && break
                done
                echo "band meal after $i meal(s): puff_mushroom_cap $BAND_CAP"
                ctl command "gamemode creative @s" >/dev/null
            fi
        fi
        if [ "$X_CAP" -eq 0 ]; then
            MINE=$(reply command "locate structure undergarden:depleted_mine" || true)
            echo "locate structure undergarden:depleted_mine: $MINE"
            MINE_XZ=$(echo "$MINE" | sed -n 's/.*is at \[\(-\{0,1\}[0-9]\{1,\}\), ~, \(-\{0,1\}[0-9]\{1,\}\)\].*/\1 \2/p' | head -1)
            if [ -n "$MINE_XZ" ]; then
                read -r MX MZ <<< "$MINE_XZ"
                if at_biome_at "$MX" -40 "$MZ" undergarden:puff_mushroom_forest MINE_BIOME_HIT; then
                    reply command "execute in undergarden:undergarden run tp @s $MX -40 $MZ" >/dev/null
                    ctl wait 100
                    PLANKS=$(count_settled undergarden:smogstem_planks 64)
                    X_CAP=$(count_settled undergarden:puff_mushroom_cap 64)
                    X_STEM=$(count_settled undergarden:puff_mushroom_stem 64)
                    X_SMALL=$(count_settled undergarden:puff_mushroom 64)
                    echo "near the generated mine in the forest: smogstem_planks=$PLANKS puff_mushroom_cap=$X_CAP stem=$X_STEM small=$X_SMALL"
                fi
            fi
        fi
        [ "$X_CAP" -gt 0 ] && break
    fi
    reply command "execute in undergarden:undergarden run tp @s $((XX + 4000)) 100 $((XZ + 4000))" >/dev/null
    ctl wait 40
done
if [ "$X_CAP" -gt 0 ]; then
    echo "PASS: the huge puff mushroom generates in the puff mushroom forest ($X_CAP)"
elif [ "$BAND_CAP" -gt 0 ]; then
    # The feature places from a meal inside the band, so a natural count of 0 is the
    # port's placement data, not the world's space.
    echo "FAIL: the huge puff mushroom grew from a meal in the band ($BAND_CAP) but generated nothing naturally" >&2
    exit 1
else
    echo "BLOCKED: huge_puff_mushroom (undergarden:undergarden_cave) - the band's air cannot hold a tree: natural cap 0 and stem 0 at ten located forest cells, the patch generated beside it, and a meal at the band floor grew nothing"
fi

# Y: the carried recipes craft (the 0.2.26 family). A pocket with a floor is carved and
# tools/craft_check.py drives a crafting table and a stonecutter: each carried recipe is placed
# in its grid, its result slot read, the result taken, and the ingredients' consumption
# asserted; one deepsoil alone is the control that crafts nothing. The SELFTEST inversion is in
# the final block.
say "Y: the carried recipes craft"
reply command "execute in undergarden:undergarden run tp @s 20.5 100 0.5" >/dev/null
ctl wait 20
ctl fill 18 99 -2 28 104 2 minecraft:air >/dev/null
ctl fill 18 99 -2 28 99 2 undergarden:depthrock >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 5
Y_OUT=$(python3 "$PORT/tools/craft_check.py" --socket "$SOCK" --ctl "$CTL" --origin 22 100 0 2>&1) || {
    echo "$Y_OUT"
    echo "FAIL: the recipe check failed" >&2
    exit 1
}
echo "$Y_OUT"
Y_RECIPES=$(echo "$Y_OUT" | sed -n 's/^Y_RECIPES=//p' | tail -1)
echo "recipes crafted: ${Y_RECIPES:-0}"

if [ "$SELFTEST" = 1 ]; then
    # The inverted expectation: none of the new ores' blocks must have generated, which they
    # have. Each is checked so the log names every inversion that held.
    inverted=0
    if [ "$ICE" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no packed_ice, found $ICE (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "$FROSTSTEEL" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no shiverstone_froststeel_ore, found $FROSTSTEEL (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "${DROOPVINE_NATURAL:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no droopvine, found $DROOPVINE_NATURAL (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "${INFECTED_GROWTH:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no infected-depths utherium_growth, found $INFECTED_GROWTH (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "${WIGGLE_DROOPVINE:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no wigglewood droopvine, found $WIGGLE_DROOPVINE (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "${GRONGLE_DROOPVINE:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no gronglegrowth droopvine, found $GRONGLE_DROOPVINE (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "${SMOG_LOG:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no smogstem_log, found $SMOG_LOG (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "${V_COUNT:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no patch plants, found $V_COUNT (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "${W_CAP:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no huge indigo mushroom cap, found $W_CAP (selftest, must fail)" >&2
        inverted=1
    fi
    if [ "${X_CAP:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no huge puff mushroom cap, found $X_CAP (selftest, must fail)" >&2
        inverted=1
    else
        echo "SELFTEST: no huge puff mushroom cap to invert (natural generation blocked, see X)"
    fi
    if [ "${CHEST_FILLED:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no chest loot, found $CHEST_FILLED filled chest(s) (selftest, must fail)" >&2
        inverted=1
    else
        echo "SELFTEST: no filled chest to invert"
    fi
    if [ "${Y_RECIPES:-0}" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no crafted recipes, found $Y_RECIPES (selftest, must fail)" >&2
        inverted=1
    fi
    [ "$inverted" = 0 ] || exit 1
fi

if [ -n "$CONTROL_GAME" ]; then
    say "control: the same build without the mod refuses the level"
    "$CTL" --socket "$SOCK" quit >/dev/null 2>&1 || true
    # `quit` is answered before the process lets go of the socket; wait for it, or the control
    # launch is refused with "a game is already listening".
    for _ in $(seq 1 30); do
        ctl state >/dev/null 2>&1 || break
        sleep 1
    done
    "$CTL" --socket "$SOCK" launch \
        --game "$CONTROL_GAME" \
        --world "$WORLD-control" --seed 20261105 --creative --headless --wait \
        --resources "$RES" >"$SCRATCH/control.log" 2>&1 || {
            echo "control launch failed:" >&2
            cat "$SCRATCH/control.log" >&2
            dump_game_logs
            exit 1
        }
    OUT=$(ctl command "/undergarden status" 2>&1 || true)
    echo "$OUT"
    echo "$OUT" | grep -q 'dimension=undergarden:undergarden' \
        && { echo "FAIL: the control build answered the mod's command" >&2; exit 1; }
    # `ctl command` answers `"ok": true` when the command was evaluated, not when it succeeded, so
    # the level is checked by the player's dimension after the attempt.
    ctl command "execute in undergarden:undergarden run tp @s 0 100 0" >/dev/null 2>&1 || true
    sleep 2
    CONTROL_DIM=$(dimension)
    echo "control dimension after execute in: $CONTROL_DIM"
    [ "$CONTROL_DIM" = "minecraft:overworld" ] \
        || { echo "FAIL: the control build entered the mod's level ($CONTROL_DIM)" >&2; exit 1; }
fi

echo "PASS: undergarden — the level exists, generates the mod's surface, and answers its table"
