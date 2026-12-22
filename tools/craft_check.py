#!/usr/bin/env python3
"""Craft every carried recipe in a real game: five at a crafting table, one at a stonecutter.

Called by `tools/e2e.sh` with an open game's control socket (the leg launches `--offscreen`,
because `click-slot` needs a renderer). The six recipes are the ones `tools/carry.py` selected
from the jar (its result is carried and every ingredient resolves to a carried id or tag):
`smogstem_planks` (shapeless, through the `undergarden:smogstem_logs` tag), `smogstem_wood`,
`coarse_deepsoil`, `coarse_deepsoil_to_normal`, `pebbles_to_depthrock` at a crafting table, and
`depthrock_pebble_stonecutting` (`depthrock` -> 9 `depthrock_pebble`) at a stonecutter.

Each case gives the declared ingredients, places them in the grid the way the recipe declares,
reads the result slot (200) from `ctl screen` before taking it, takes it, and asserts the
**output id and count** and that the **ingredients were consumed** by the declared amounts. The
last crafting case is a control that must craft nothing: one deepsoil alone is not the shaped
coarse-deepsoil pattern (it needs its pebble), so the shaped assertion discriminates the
pattern rather than "something can be made".

Menu slots (the harness's numbering): hotbar 0-8, crafting grid 100-108 row-major, result 200,
station input 600 and station result 650 (the pin's `stations.rs`). The stonecutter's recipe rows
are not slots: they are drawn at `(52 + col*16, 14 + row*18)` from the GUI's top-left corner and
clicked there with `ctl click-gui`.

Prints `Y_RECIPES=<n>` as its last line and exits 0; on the first mismatch prints `FAIL:` and
exits 1.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys

#: The crafting result slot; `ctl screen` lists it with its item and count.
RESULT = 200
#: The station slots (`horizon-client/src/game/blocks/stations.rs`: INPUT 600, RESULT 650);
#: the stonecutter is the only station this check drives.
STATION_INPUT = 600
STATION_RESULT = 650
#: The crafting grid, row-major.
GRID = [100, 101, 102, 103, 104, 105, 106, 107, 108]

#: (label, given [(item, count)], placements [(hotbar slot, mode, grid slots)], result id,
#: result count, consumed {item: count}).
TABLE_CASES = [
    (
        "smogstem_planks (shapeless, the smogstem_logs tag)",
        [("undergarden:smogstem_log", 2)],
        [(0, "right", [100])],
        "undergarden:smogstem_planks",
        4,
        {"undergarden:smogstem_log": 1},
    ),
    (
        "smogstem_wood (shaped 2x2)",
        [("undergarden:smogstem_log", 4)],
        [(0, "right", [100, 101, 103, 104])],
        "undergarden:smogstem_wood",
        3,
        {"undergarden:smogstem_log": 4},
    ),
    (
        "coarse_deepsoil (shaped, two ingredients)",
        [("undergarden:deepsoil", 2), ("undergarden:depthrock_pebble", 2)],
        [(0, "right", [100, 104]), (1, "right", [101, 103])],
        "undergarden:coarse_deepsoil",
        4,
        {"undergarden:deepsoil": 2, "undergarden:depthrock_pebble": 2},
    ),
    (
        "coarse_deepsoil_to_normal (shapeless)",
        [("undergarden:coarse_deepsoil", 1)],
        [(0, "left", [100])],
        "undergarden:deepsoil",
        1,
        {"undergarden:coarse_deepsoil": 1},
    ),
    (
        "pebbles_to_depthrock (shaped 3x3)",
        [("undergarden:depthrock_pebble", 9)],
        [(0, "right", GRID)],
        "undergarden:depthrock",
        1,
        {"undergarden:depthrock_pebble": 9},
    ),
]


def fail(message: str) -> None:
    print(f"FAIL: {message}", file=sys.stderr)
    raise SystemExit(1)


class Game:
    """The control socket, one JSON reply per command."""

    def __init__(self, sock: str, ctl: str) -> None:
        self.sock = sock
        self.ctl = ctl

    def run(self, *args: str) -> dict:
        out = subprocess.run(
            [self.ctl, "--socket", self.sock, *args],
            text=True,
            capture_output=True,
        )
        text = out.stdout.strip()
        try:
            return json.loads(text)
        except json.JSONDecodeError:
            return {"reply": text, "stderr": out.stderr.strip(), "exit": out.returncode}

    def wait(self, ticks: int = 2) -> None:
        self.run("wait", str(ticks))

    def counts(self) -> dict[str, int]:
        return self.run("inventory").get("counts", {})

    def open_menu(self, block: str, x: int, y: int, z: int, screen_name: str = "inventory") -> None:
        # The interact ray is the player's view: face the block first.
        self.run("look-at", "block", str(x), str(y), str(z))
        self.wait(1)
        reply = self.run("interact", str(x), str(y), str(z))
        self.wait(5)
        screen = self.run("screen")
        # A workstation menu reports `station` (measured, run 50857997445), the crafting
        # table `inventory`.
        if screen.get("screen") != screen_name:
            fail(f"the {block} at {x} {y} {z} did not open: {reply} {screen}")
        self.wait(3)

    def setup(
        self,
        block: str,
        x: int,
        y: int,
        z: int,
        given: list[tuple[str, int]],
        screen_name: str = "inventory",
    ) -> None:
        self.run("close")
        self.wait(3)
        # A fresh block per case: its menu holds the grid, so nothing leaks between cases.
        self.run("setblock", str(x), str(y), str(z), "minecraft:air")
        self.run("setblock", str(x), str(y), str(z), block)
        self.wait(2)
        self.run(
            "command", f"execute in undergarden:undergarden run tp @s {x - 0.5} {y} {z + 0.5}"
        )
        self.wait(3)
        self.run("command", "clear @s")
        for item, count in given:
            self.run("give", item, str(count))
        self.wait(3)
        self.open_menu(block, x, y, z, screen_name)

    def place(self, source: int, mode: str, targets: list[int]) -> None:
        self.run("click-slot", str(source))
        self.wait(1)
        for target in targets:
            if mode == "right":
                self.run("click-slot", str(target), "right")
            else:
                self.run("click-slot", str(target))
            self.wait(1)
        # Whatever the cursor still holds goes back where it came from.
        self.run("click-slot", str(source))
        self.wait(2)

    def result_slot(self, slot: int = RESULT) -> tuple[str | None, int]:
        for entry in self.run("screen").get("slots", []):
            if entry.get("slot") == slot:
                return entry.get("item"), entry.get("count") or 0
        return None, 0

    def take_result(self, slot: int = RESULT) -> None:
        self.run("click-slot", str(slot), "shift")
        self.wait(3)




def table_case(game: Game, x: int, y: int, z: int, case) -> bool:
    label, given, placements, result, count, consumed = case
    game.setup("minecraft:crafting_table", x, y, z, given)
    for source, mode, targets in placements:
        game.place(source, mode, targets)
    got, got_count = game.result_slot()
    print(f"{label}: result slot {RESULT} -> {got} x{got_count}")
    if got != result or got_count != count:
        fail(f"{label}: the result slot reads {got} x{got_count}, want {result} x{count}")
    game.take_result()
    game.run("close")
    game.wait(3)
    counts = game.counts()
    for item, used in consumed.items():
        want = dict(given)[item] - used
        if counts.get(item, 0) != want:
            fail(
                f"{label}: {item} left {counts.get(item, 0)}, want {want} "
                f"(was not consumed by {used})"
            )
    if counts.get(result, 0) != count:
        fail(f"{label}: the inventory holds {counts.get(result, 0)} {result}, want {count}")
    print(f"{label}: took {result} x{count}")
    return 1


def control_case(game: Game, x: int, y: int, z: int) -> bool:
    """One deepsoil alone: the shaped coarse-deepsoil pattern needs its pebble, so no result."""
    label = "control: one deepsoil alone crafts nothing"
    game.setup("minecraft:crafting_table", x, y, z, [("undergarden:deepsoil", 1)])
    game.place(0, "left", [100])
    got, got_count = game.result_slot()
    print(f"{label}: result slot {RESULT} -> {got} x{got_count}")
    if got is not None:
        fail(f"{label}: the result slot reads {got} x{got_count}")
    game.take_result()
    game.run("close")
    game.wait(3)
    if game.counts().get("undergarden:deepsoil", 0) != 1:
        fail(f"{label}: the deepsoil was consumed")
    return 0


def stonecutting_case(game: Game, x: int, y: int, z: int) -> bool:
    """The stonecutting recipe in a stonecutter: its row selected, its result taken."""
    label = "depthrock_pebble_stonecutting (stonecutter)"
    game.setup("minecraft:stonecutter", x, y, z, [("undergarden:depthrock", 1)], "station")
    # Put the depthrock in the input slot, then read the recipe list the menu built.
    game.run("click-slot", "0")
    game.wait(1)
    game.run("click-slot", str(STATION_INPUT))
    game.wait(5)
    menu = game.run("menu")
    recipes = (menu.get("info") or {}).get("recipes", [])
    index = next(
        (i for i, r in enumerate(recipes) if r.endswith("depthrock_pebble_stonecutting")),
        None,
    )
    if index is None:
        fail(f"{label}: the stonecutter does not list the recipe (recipes: {recipes})")
    if index >= 12:
        fail(f"{label}: the recipe row {index} is past the visible page (12 rows)")
    # The row is drawn at (52 + col*16, 14 + row*18) from the GUI's top-left corner;
    # `click-gui` clicks there directly (a station open does not list slot widgets, so no
    # absolute origin is available).
    col, row = index % 4, index // 4
    click = (52.0 + col * 16.0 + 8.0, 14.0 + row * 18.0 + 9.0)
    print(f"{label}: recipe row {index} -> click-gui {click[0]} {click[1]}")
    game.run("click-gui", str(click[0]), str(click[1]))
    game.wait(3)
    got, got_count = game.result_slot(STATION_RESULT)
    print(f"{label}: result slot {STATION_RESULT} -> {got} x{got_count}")
    if got != "undergarden:depthrock_pebble" or got_count != 9:
        fail(f"{label}: the result slot reads {got} x{got_count}")
    game.take_result(STATION_RESULT)
    game.run("close")
    game.wait(3)
    counts = game.counts()
    if counts.get("undergarden:depthrock", 0) != 0:
        fail(f"{label}: the depthrock was not consumed ({counts.get('undergarden:depthrock')})")
    if counts.get("undergarden:depthrock_pebble", 0) != 9:
        fail(
            f"{label}: the inventory holds {counts.get('undergarden:depthrock_pebble', 0)} "
            "depthrock_pebble, want 9"
        )
    print(f"{label}: took undergarden:depthrock_pebble x9")
    return 1


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--socket", required=True, help="the game's control socket")
    parser.add_argument("--ctl", required=True, help="the horizon-ctl binary")
    parser.add_argument("--origin", nargs=3, type=int, required=True, help="X Y Z of the table")
    args = parser.parse_args()
    x, y, z = args.origin
    game = Game(args.socket, args.ctl)
    crafted_count = 0
    for case in TABLE_CASES:
        crafted_count += table_case(game, x, y, z, case)
    crafted_count += control_case(game, x, y, z)
    crafted_count += stonecutting_case(game, x + 3, y, z)
    print(f"PASS: {crafted_count} recipe(s) crafted and their ingredients consumed")
    print(f"Y_RECIPES={crafted_count}")


if __name__ == "__main__":
    main()
