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
#  A. `/undergarden status` answers with the level id, fifteen biomes, nineteen climate rows and
#     one sample cell per row (a seed-independent answer per carried row).
#  B. `/undergarden climate …` answers the table's own rows and a cell outside it, from the typed
#     command path — the same numbers `cargo test` pins in `src/runtime.rs`.
#  C. `execute in undergarden:undergarden` reaches the level: `ctl state` reports the dimension,
#     the roof cell (y=127) and the floor cell (y=-64) are both bedrock, and the column between
#     them holds the mod's own blocks — the mod's surfaces, not vanilla's.
#  D. The biome the player stands in is one of the fifteen carried ids (`ctl state` has no
#     biome; `/execute if biome` is the predicate).
#  E. `/place structure undergarden:depleted_mine` builds a piece in the depths: a smogstem plank
#     or stripped log appears where there was air (the trap: the start box must be loaded first,
#     so the run places the player, waits, and only then places the structure).
#  F. The ore family generates in the Undergarden and never in the Overworld: the biomes' step 6
#     ore placed features leave `depthrock_coal_ore`, `depthrock_iron_ore` and
#     `depthrock_utherium_ore` in the world (count > 0 each), and the Overworld, whose stone the
#     ore targets do not match, has no `depthrock_coal_ore` (count == 0) — the differential.
#     (`/place feature undergarden:<ore>` cannot be used: the command's registry ids come from the
#     vanilla export, so a pack-added feature is not nameable there at this pin.)
#  G. The patch family generates, places, reads back and grows (the 0.2.4 families).
#  H. The boulder family (the port's own `undergarden:boulder` FeatureType) generates
#     `undergarden:shiverstone` in a located `dense_forest` cell and none in a depth-band control
#     cell, where no boulder feature can be listed.
#  I. The delta family (the port's own `undergarden:delta` FeatureType) fills
#     `undergarden:virulent_mix` in a located `indigo_mushroom_bog` cell and none in the
#     Overworld; the block places and reads back.
#  J. The droopvine blocks and the blood mushroom bog: the biome is located and named, the two
#     vine blocks place under a ceiling and read back, the item is given, and the natural
#     droopvine count is measured and printed (blocked: the bog has no carver at this pin).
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
#     its air. SELFTEST=1 inverts the forest count and must fail.
#
#   GAME=… tools/e2e.sh                  # the scenario (+ CONTROL_GAME= control when given)
#   SELFTEST=1 GAME=… tools/e2e.sh       # corrupt expectation: no utherium_growth must have
#                                       # generated in the puff mushroom forest, which it has;
#                                       # exits 1, proving P can fail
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
EXPECTED_BIOMES=15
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
    'cell(-0.15, 0.00, -0.20, 0.00, -0.90, 0.00)=undergarden:barren_abyss' \
    'cell(-0.15, 0.00, -0.20, 0.00, -0.90, -1.00)=undergarden:dead_sea' \
    'cell(-0.20, 0.00, 0.00, 0.00, -0.91, 0.00)=undergarden:smog_spires' \
    'cell(-0.20, 0.00, 0.00, 0.00, -0.91, -1.00)=undergarden:dead_sea' \
    'cell(-0.15, 0.00, 0.00, 0.00, 0.45, 0.00)=undergarden:dense_forest' \
    'cell(0.10, 0.00, 0.00, 0.00, 0.60, 0.00)=undergarden:smogstem_forest' \
    'cell(0.40, 0.00, 0.00, 0.00, 0.85, -1.00)=undergarden:icy_sea' \
    'cell(0.90, 0.00, 0.00, 0.00, 1.00, 0.00)=undergarden:frostfields' \
    'cell(0.90, 0.00, 0.00, 0.00, 1.00, -1.00)=undergarden:icy_sea' \
    'cell(0.00, 0.00, 0.00, 0.00, 0.00, -2.00)=undergarden:depths' \
    'cell(0.00, 0.00, 0.00, 1.50, 0.00, -2.00)=undergarden:puff_mushroom_forest'; do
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

say "D: the cell belongs to one of the fifteen carried biomes"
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
         undergarden:puff_mushroom_forest; do
    OUT=$(ctl command "execute if biome 0 100 0 $b run say BIOME_HIT_$b" 2>&1)
    echo "$OUT"
    if echo "$OUT" | grep -q "BIOME_HIT_$b"; then
        HITS=$((HITS + 1))
        HIT_BIOME=$b
    fi
done
echo "biome at 0 100 0: ${HIT_BIOME:-none} ($HITS of 15 carried ids matched)"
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
# The patch blocks, one per carried patch feature: the five mushrooms, the pebbles and the
# ditchbulb. Each is placed by its random_patch's inner simple_block, reshaped into placement
# modifiers (26.3 has no random_patch type).
PATCH_BLOCKS="blood_mushroom indigo_mushroom ink_mushroom veil_mushroom depthrock_pebbles ditchbulb_plant"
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
# droopvine_patch joined step 9). Three far-apart positions, each block required at one.
PATCH_FOUND=""
for spot in "0 60 0" "3000 60 3000" "-3000 60 -3000"; do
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
done
for block in $PATCH_BLOCKS; do
    case " $PATCH_FOUND " in
        *" $block "*) ;;
        *) echo "FAIL: no $block generated at any spot" >&2; exit 1 ;;
    esac
done
reply command "execute in undergarden:undergarden run tp @s 0 60 0" >/dev/null
ctl wait 40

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
    "undergarden:ditchbulb_plant|undergarden:ditchbulb_plant"; do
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

# G3: every item exists in the inventory.
for item in blood_mushroom indigo_mushroom ink_mushroom veil_mushroom depthrock_pebble ditchbulb; do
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

# G6: one offscreen frame of the family, for the read-open evidence (hosted legs export it).
if [ -n "$SHOT_DIR" ]; then
    mkdir -p "$SHOT_DIR"
    ctl fill -4 99 -2 4 99 2 undergarden:depthrock >/dev/null
    i=0
    for block in $PATCH_BLOCKS; do
        x=$((i - 3))
        ctl setblock "$x" 100 0 "undergarden:$block" >/dev/null
        i=$((i + 1))
    done
    # The newest family in the same frame: the glitterkelp head on the platform.
    ctl setblock 3 100 0 undergarden:glitterkelp >/dev/null
    reply command "execute in undergarden:undergarden run tp @s 0.5 100 2.5" >/dev/null
    ctl look 180 15 >/dev/null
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

# J: the droopvine blocks are carried and the blood mushroom bog (jar row 8) is in the table.
# The feature cannot be carried yet: it hangs an air cell off base stone, and the bog's air under
# stone comes only from the carver this pin lacks (undergarden:undergarden_cave) - the same gap
# ancient_root recorded. The natural count is measured and printed (not required); the blocks are
# proven by placement and read-back.
say "J: the droopvine blocks are carried and the blood mushroom bog is in the table"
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
FOUND=$(ctl find-block undergarden:droopvine 64 || true)
NATURAL=$(echo "${FOUND:-null}" | jq -r '.count // 0')
echo "blood_mushroom_bog naturally generated droopvine count: $NATURAL (blocked: no carver at this pin)"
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
# Locate `$1`, stand on a surface inside the depth-0 band and prove the cell is that biome.
# Sets OX OY OZ; returns 1 when no proved column was found in six locates.
find_bog_surface() {
    local biome=$1 marker=$2 surf="" pos x y z b out attempt wy
    OX=""; OY=""; OZ=""
    for attempt in 1 2 3 4 5 6; do
        surf=""
        pos=$(locate_biome "$biome")
        echo "located $biome at: $pos (attempt $attempt)"
        x=$(echo "$pos" | cut -d' ' -f1)
        y=$(echo "$pos" | cut -d' ' -f2)
        z=$(echo "$pos" | cut -d' ' -f3)
        goto_undergarden "$x" "$y" "$z" 200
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
                OX=$GX; OY=$surf; OZ=$GZ
                return 0
            fi
        fi
        # Move far away so the next locate answers another region.
        reply command "execute in undergarden:undergarden run tp @s $((GX + 3000)) 100 $((GZ + 3000))" >/dev/null
        ctl wait 40
    done
    return 1
}
# The Overworld differential first (the same block as I's, the family's only block).
reply command "execute in minecraft:overworld run tp @s 0 100 0" >/dev/null
ctl wait 20
NEG=$(ctl find-block undergarden:virulent_mix 64 || true)
NEG_COUNT=$(echo "${NEG:-null}" | jq -r '.count // 0')
echo "overworld virulent_mix count: $NEG_COUNT"
[ "$NEG_COUNT" = 0 ] \
    || { echo "FAIL: virulent_mix exists in the Overworld ($NEG_COUNT)" >&2; exit 1; }
find_bog_surface undergarden:ink_mushroom_bog INK_DELTA_BIOME_HIT \
    || { echo "FAIL: no ink_mushroom_bog column with a surface in the depth-0 band" >&2; exit 1; }
INK_X=$OX; INK_Y=$OY; INK_Z=$OZ
reply command "execute in undergarden:undergarden run tp @s $INK_X $((INK_Y + 1)) $INK_Z" >/dev/null
ctl wait 40
INK_MIX=$(ctl find-block undergarden:virulent_mix 64 | jq -r '.count // 0')
echo "ink_mushroom_bog virulent_mix count: $INK_MIX"
find_bog_surface undergarden:veil_mushroom_bog VEIL_DELTA_BIOME_HIT \
    || { echo "FAIL: no veil_mushroom_bog column with a surface in the depth-0 band" >&2; exit 1; }
reply command "execute in undergarden:undergarden run tp @s $OX $((OY + 1)) $OZ" >/dev/null
ctl wait 40
VEIL_MIX=$(ctl find-block undergarden:virulent_mix 64 | jq -r '.count // 0')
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
for attempt in 1 2 3 4 5 6; do
    POS=$(locate_biome undergarden:puff_mushroom_forest)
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
        FOUND=$(ctl find-block undergarden:utherium_growth 64 || true)
        PUFF_GROWTH=$(echo "${FOUND:-null}" | jq -r '.count // 0')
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
                PLANKS=$(ctl find-block undergarden:smogstem_planks 64 | jq -r '.count // 0')
                FOUND=$(ctl find-block undergarden:utherium_growth 64 || true)
                PUFF_GROWTH=$(echo "${FOUND:-null}" | jq -r '.count // 0')
                echo "near the generated mine in the forest: smogstem_planks=$PLANKS utherium_growth=$PUFF_GROWTH"
                if [ "$PUFF_GROWTH" -gt 0 ]; then break; fi
            fi
        fi
    fi
    # Move far away so the next locate answers another region.
    reply command "execute in undergarden:undergarden run tp @s $((FX + 3000)) 100 $((FZ + 3000))" >/dev/null
    ctl wait 40
done
if [ "$SELFTEST" = 1 ]; then
    # The inverted expectation: no utherium_growth must have generated in the forest, which it has.
    if [ "$PUFF_GROWTH" -gt 0 ]; then
        echo "FAIL: SELFTEST expected no utherium_growth, found $PUFF_GROWTH (selftest, must fail)" >&2
        exit 1
    fi
else
    [ "$PUFF_GROWTH" -gt 0 ] \
        || { echo "FAIL: no utherium_growth generated in puff_mushroom_forest ($PUFF_GROWTH)" >&2; exit 1; }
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
