# The Undergarden — port notes

**Class + tier:** `content` / `deep` (principal, P0). `ports/_shared/source-map/atm10-sources.csv`
and the ledger row mirror `horizon/docs/modpacks/atm10-mods.csv`.
**Licence:** MIT → rank 0 permissive, read from the jar's `META-INF/neoforge.mods.toml`
(`license = "MIT"`). Local-only until the maintainer approves publishing (`ARCHITECTURE.md` §8);
provenance in [`LICENSE-NOTICE.md`](LICENSE-NOTICE.md).
**Approach:** the tier's own shape from `horizon/docs/modpacks.md` — **carry-over** for everything
the jar states as data (blocks, loot, biomes, noise settings, surface rule, one feature, one
structure) and an **agent port** for the one code half the SDK needs (registering the level and
answering its table), with the numbers in a pure `runtime.rs`.
**Pin:** SDK `0b14f8acfd97fa2c750e42795249dcc981178ca4`, mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, `api = "0.2"`, game 26.3, launcher ≥ 0.2.70.
**Delivery:** one flat `.hmod` (`undergarden.hmod`), `version = "0.2.2"` (the first publication was
`0.2.0`, PR #1272; 0.2.2 carries the licence-record corrections and this rebuild, with no behaviour
change).

## Provenance

| | |
|---|---|
| jar | `The_Undergarden-1.21.1-0.9.6.jar`, **45,294,936 B**, SHA-256 `49e3db6ce2cf6864e9d45f0633de95bc3ef72cbd5ebffee493fca7198d30ccb0`, in `ports/_shared/licence-cache/` |
| jar's manifest | `modId = "undergarden"`, `version = "0.9.6"`, `authors = "quek"`, `license = "MIT"`, `minecraft = "[1.21]"` |
| upstream repo | `https://github.com/quek04/undergarden`, branch **`1.21`** at **`6d7f02deab3e2ad44692f7edf2dea1cca3ba747f`** (2026-04-02, `version bump`; its `gradle.properties` reads `undergarden_version=0.9.6`, `minecraft_version=1.21.1`) — the source point of this jar |

The repository's **default** branch is `26.1` (head `d901b870…`, 0.9.8 for Minecraft 26.1.2), but the
jar's source point is branch **`1.21`** at **`6d7f02de…`**. The repository has **no tags at all**
(`git/tags` is empty), so the 1.21.1 release is cited by **branch + commit**, never by tag. It was
read there as an **analysis aid only**, for the behaviour and property values the jar cannot show
(its classes are compiled), and every number taken from it is named below. Where the two disagree
the **jar wins** — it is the artefact.

`LICENSE` at `6d7f02de` is `MIT License` / `Copyright (c) 2019 quek` (1,061 B, unchanged since 2019)
and **no `ASSET_LICENSE` or art carve-out exists at that ref**; the separate `26.1` branch deleted
the file in `f4427753` (2026-06-16), **after** 0.9.6 shipped. The **Modrinth project field is All
Rights Reserved with no licence text**, set after 0.9.6 shipped (the project record was last
modified 2026-08-24) — a project-wide value the jar's own metadata and the `1.21` `LICENSE`
contradict, so the artefact governs. Evidence, URLs and statuses:
[`../_shared/licence-undergarden.md`](../_shared/licence-undergarden.md); the port's own statement is
[`LICENSE-NOTICE.md`](LICENSE-NOTICE.md).

Files read there: `world/gen/UGNoiseBasedChunkGenerator.java` (the generator's whole body),
`registry/UGDimensions.java` (the dimension type and noise settings bootstrap),
`registry/UGBlocks.java` (block ids, classes and `Properties`), `block/TallDeepturfBlock.java`,
`block/CloggrumLanternBlock.java`. The clone under `/tmp/opencode/` is deleted; nothing from the
repository is copied, and the port is a clean-room Rust rewrite of the behaviour.

## The jar, measured (`ports/_shared/evidence/undergarden/inventory.txt`)

3,880 files, 45,294,936 B, **427 classes**, and:

| family | files | | family | files |
|---|---:|---|---|---:|
| `assets/undergarden/blockstates` | 238 | | `data/undergarden/loot_table` | 261 |
| `assets/undergarden/models` | 774 | | `data/undergarden/recipe` | 340 |
| `assets/undergarden/textures` | 489 | | `data/undergarden/structure` (`.nbt`) | 142 |
| `assets/undergarden/sounds` | 312 | | `data/undergarden/tags` | 43 |
| `assets/undergarden/lang` | 11 | | `data/undergarden/advancement` | 377 |
| `assets/undergarden/particles` | 23 | | `data/undergarden/dimension(_type)` | 2 |

`data/undergarden/worldgen`, **175 files**: `biome` 20, `configured_carver` 1,
`configured_feature` 60, `noise_settings` 1, `placed_feature` 65, `processor_list` 5,
`structure` 4, `structure_set` 4, `template_pool` 15.

**The brief's counts were high and the artefact wins:** 35 → **20** `worldgen/biome` files, 206 →
**175** worldgen JSONs, "10 structure files" → **4 structures + 4 structure sets**, 239 → **238**
blockstates. The number that did match is the mod's 427 classes and the full-dimension shape.

## The slice's boundary

In (the ceiling in the brief):

1. **The level exists and is enterable** — `undergarden:undergarden` registered through
   `Registrar::register_dimension` with the jar's dimension type: `min_y -64`, `height 192`,
   `logical_height 192`, `has_ceiling`, fixed time, no skylight, `coordinate_scale 4.0`,
   `ambient_light 0.1`, monster light 0–7 / block-light limit 0, `infiniburn` the Overworld's,
   no raids, piglins do not zombify, `skybox` none, `cardinal_light` nether, sky light level 4.
   Registering it makes the level and its type pack entries *below every data pack*, so a pack can
   still replace either.
2. **The biome source is the jar's table, as data** — `BiomeSourceKind::Points`, the SDK's
   `minecraft:multi_noise` with an **inline `biomes` list**, for five rows. **Carried as data;
   no `BiomeSource` trait implementation was written** (the brief's "say which of the two").
3. **The surfaces and the blocks they place** — the jar's `noise_settings` and its surface rule as
   26.3 data (a `worldgen/material_rule` entry), and the 9 blocks the rule names plus the one
   plant a carried feature places: **14 blocks** carrying 14 blockstates, 18 block models, 14 item models, 20 textures,
   loot tables, lang, the three vanilla tags the jar adds to, and the four 26.3 item-model
   definitions.
4. **One data-defined structure** — `undergarden:depleted_mine`, whose type is vanilla's
   `minecraft:jigsaw`: 18 templates, 2 template pools, 1 processor list, its structure set and the
   two biome tags, trimmed to the carried biome.
5. **`/undergarden status`** — the level id, the biome/row counts, the depth bands and one
   seed-independent cell per carried row, plus `/undergarden climate <six numbers>` for any cell.
6. **`src/runtime.rs`** — the table, `depth_at`, `biome_at` (vanilla's fitness: the six squared
   distances plus the row's offset), the surface model and the readout; 14 tests, no `mod_api` type.

Out, and recorded under *Gaps* below: the other 15 biomes, every mob, the Java generator, carver
and structure types, ores, trees, crops, the progression and the custom effects id.

## The biome source, and its stated simplification

`minecraft:multi_noise` is a vanilla *type*, so the table is data. The SDK's `Points` kind writes
exactly the jar's shape back out — `"type": "minecraft:multi_noise"` with an inline `biomes` list
of `Climate.ParameterPoint`s — and vanilla's sampler then computes the climate and picks the
nearest row. `possible_biomes` is the five ids.

The five rows carried, verbatim from
`data/undergarden/dimension/undergarden.json` (`generator.biome_source.biomes`), in the jar's own
order (which is also the tie-break order):

| biome | continentalness | erosion | humidity | temperature | weirdness | depth | offset |
|---|---:|---:|---:|---:|---:|---:|---:|
| `undergarden:forgotten_field` | 0.0 | 0.0 | 0.0 | 0.0 | −0.75 | 0.0 | 0.0 |
| `undergarden:ancient_sea` | 0.0 | 0.0 | 0.0 | 0.0 | −0.75 | −1.0 | 0.0 |
| `undergarden:dense_forest` | −0.15 | 0.0 | 0.0 | 0.0 | 0.45 | 0.0 | 0.0 |
| `undergarden:smogstem_forest` | 0.1 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 |
| `undergarden:depths` | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | −2.0 | 0.0 |

They are the table's **origin column**: the rows whose erosion, humidity and temperature are the
origin's `0.0` at depth 0 and at the router's two deeper bands, plus the two surface rows at that
same erosion nearest the origin by weirdness (`dense_forest`, `smogstem_forest`). The jar's own
order is kept because vanilla's nearest-row test is a strict `<`, so an exact tie answers the
earlier row.

**Simplification, stated:** cells outside these five points answer the **nearest carried row**
(vanilla's fitness over the rows that exist). Nothing is mapped to a vanilla biome and no cell
falls through to an unregistered one; the dimension therefore generates with five biomes where the
jar has 20, and which of the five a given cell gets is decided by the same fitness the jar's 30-row
table uses. `src/runtime.rs`'s `biome_at` is that same function, tested at each row, at a tie, at
an offset and at cells outside the table.

The depth bands are the jar's, not vanilla's: `noise_settings.underground.noise_router.depth` is
two `range_choice`s on `minecraft:y` — **0 ≤ y < 32 → −1.0**, **−64 ≤ y < 0 → −2.0**, else **0.0** —
so the sea rows sit under y 32 (the jar's `sea_level`) and the depths rows under y 0.
`runtime::depth_at` is that function, tested at both boundaries and outside them.

## 1.21.1 → 26.3 conversions (all in `tools/carry.py`, reversible by reading it)

Every carried file is either a byte-for-byte jar copy or one of these conversions. The conversion
is code, not a hand edit, so `tools/carry.py --check` re-derives all 147 files and compares them.

| 1.21.1 | 26.3 | evidence for the target shape |
|---|---|---|
| `data/<ns>/loot_table/…` with `conditions: [{"condition": …}]` | one `condition` object with a `type`, `minecraft:tool/can_silk_touch` for the silk-touch predicate, `modifier` for `functions` | the pin's own `horizon-port-pack/src/carry.rs::upgrade_loot` |
| biome `effects.sky_color`/`fog_color`/`water_fog_color` | the `minecraft:visual/*` attributes; `effects` keeps `water_color`, `grass_color`, `foliage_color` | `worldgen/biome/plains.json` and `horizon-client-render/src/biome.rs:239-248` |
| biome `spawners`/`spawn_costs`/`creature_spawn_probability` | the `minecraft:gameplay/natural_mob_spawns` attribute | same (not carried: the mobs are out of the slice) |
| biome `carvers: {"air": id}` | `carvers: [id]` | `plains.json` |
| `worldgen/configured_feature`, `worldgen/configured_carver` | `worldgen/feature`, `worldgen/carver` | `horizon-world/src/worldgen/overrides.rs:29` ("26.3's names") |
| `noise_settings.surface_rule` | a `worldgen/material_rule` entry, `"material_rule": "…"`, with block-id `result_state` strings | `worldgen/material_rule/overworld.json`, `bedrock_floor.json` |
| `noise_settings.aquifers_enabled: false` | the absent `aquifers` object | `worldgen/noise_settings/nether.json` |
| `noise_settings.noise.{size_horizontal,size_vertical}` | the interpolator's explicit `cell_size_xz`/`cell_size_y` (**8/8**, from the jar's 2/2 and vanilla's 1/2 → 4/8) | `nether.json`'s `interpolated` |
| a 15-key `noise_router` | 26.3's 8 keys (`chunk_surface_level` 0.0, `continents`, `depth`, `erosion`, `final_density`, `ridges`, `temperature`, `vegetation`) | `nether.json` |
| density `argument`/`argument1`/`argument2` | `input`/`left`/`right` | `density_function/overworld/*.json` |
| `minecraft:shifted_noise` (with `shift_y`) | `minecraft:noise` with `shift_x`/`shift_z` | `density_function/overworld/temperature.json` |
| `minecraft:y_clamped_gradient` | `minecraft:clamp` over `minecraft:gradient` | `density_function/overworld/caves/*.json`, `end/islands.json` |
| a block declared in Java | `data/<ns>/horizon/block/<id>.json` naming a vanilla **template** of the same class | `docs/mods.md` §"Content mods (API 0.2)" |
| a block item | `assets/<ns>/items/<id>.json`, 26.3's item-model definition, pointing at the carried item model | `assets/minecraft/items/stone.json` |
| a processor rule's `output_state: {"Name": id}` | the block id string (`"output_state": "minecraft:air"`) | vanilla `worldgen/processor_list/*.json`; the object form fails with "missing block identifier", which drops the whole template pool |
| a native mod's `data/` world data | a registered server data pack: `pack.mcmeta` (format 121) + `data/` under `assets/<ns>/datapack/` | `Hooks::add_pack_finders`; without it the generator finds no `noise_settings` and the level cannot open |

## Jar → package map

In the package column, `<pack>` is `assets/undergarden/datapack` — the registered server data pack
(see *The registered data pack* below). Only the `horizon/` block declarations stay in the
package's own `data/` tree, where the registry loader reads them.

| jar | package |
|---|---|
| `data/undergarden/dimension/undergarden.json`, `dimension_type/undergarden.json` | `src/support.rs::settings()` — the registrar writes both entries |
| `dimension.…biome_source.biomes` (30 rows) | `src/runtime.rs::POINTS` (5 rows) → `BiomePoint`s in `settings()` |
| `data/undergarden/worldgen/noise_settings/undergarden.json` | `<pack>/data/undergarden/worldgen/noise_settings/undergarden.json` (converted) + `…/material_rule/undergarden.json` (the surface rule, converted, trimmed to the carried biomes) |
| `data/undergarden/worldgen/biome/{forgotten_field,ancient_sea,dense_forest,smogstem_forest,depths}.json` | the same five paths under `<pack>/data/`, converted |
| `data/undergarden/worldgen/configured_feature/deepturf_patch.json`, `placed_feature/deepturf_patch.json` | `<pack>/data/undergarden/worldgen/feature/deepturf_patch.json`, `placed_feature/deepturf_patch.json` (re-shaped, see Gaps 5) |
| `data/undergarden/worldgen/structure/depleted_mine.json` + `structure_set` + 2 `template_pool` + 1 `processor_list` + `structure/depleted_mine/**/*.nbt` (18) | the same paths under `<pack>/data/` (`spawn_overrides` emptied; the processor list's `output_state` converted) |
| `data/undergarden/tags/worldgen/biome/is_depths_biome.json`, `…/has_structure/depleted_mine.json` | the same paths under `<pack>/data/`, trimmed to `undergarden:depths` |
| `data/minecraft/tags/block/{dirt,animals_spawnable_on,bamboo_plantable_on}.json` | the same three paths under `<pack>/data/`, filtered to the carried blocks |
| `assets/undergarden/blockstates/{14}.json`, `models/block/**` (18), `models/item/**` (14), `textures/**` (20), `lang/en_us.json`, `data/…/loot_table/blocks/{14}.json` | the same asset paths (unchanged) and `<pack>/data/…/loot_table/blocks/{14}.json` (loot converted); the lang file keeps the 14 carried keys |
| 14 Java block classes | `data/undergarden/horizon/block/{14}.json` — template + the class's own numbers |
| — | `src/lib.rs`, `src/runtime.rs`, `src/support.rs`, `horizon-mod.toml`, `Cargo.toml` |

The 14 blocks: `depthrock`, `shiverstone`, `sediment`, `deepsoil`, `coarse_deepsoil`,
`deepturf_block`, `ashen_deepturf_block`, `frozen_deepturf_block`, `dreadrock`, `deepturf` (the one
plant), `smogstem_planks`, `stripped_smogstem_log`, `smogstem_fence`, `cloggrum_lantern`. Nine are
what the surface rule names, one is what the carried feature places, four are what the carried
structure's templates are built from.

Templates, each the vanilla block of the same class (`block-behaviours.json` of the prepared 26.3
resources gave the class chains): `stone` for depthrock/shiverstone/dreadrock, `dirt` for
sediment/deepsoil/ashen/frozen deepturf, `coarse_dirt` for coarse deepsoil, `grass_block` for
deepturf_block (both are `SpreadingSnowyDirtBlock`, with the `snowy` state the jar's blockstate
uses), `short_grass` for deepturf (`VegetationBlock`), `oak_planks`/`oak_log`/`oak_fence`/`lantern`.

## The registered data pack (why the world data lives under `assets/`)

A native mod's package `data/` is merged as **passive content** (its `horizon/` declarations, its
tags), not mounted as a pack — and the chunk generator reads worldgen only from packs. Without a
pack the level cannot open at all:

```
[Server thread/ERROR]: could not open undergarden:undergarden:
  invalid generator resources: missing noise settings undergarden:undergarden
```

`src/lib.rs::add_pack_finders` therefore registers `assets/undergarden/datapack/` — a real pack
root (`pack.mcmeta`, `pack_format` 121 = 26.3's `horizon-core::version::DATA_PACK_FORMAT`, plus a
`data/` tree) — as an **always-active, hidden `ServerData`** pack, so it loads in every world
without a screen entry. It sits under `assets/` because the content preparer parses everything under
the package's `data/` as content: a nested `data/` tree there was read as a malformed tag
(`invalid tag identifier: undergarden/datapack/data/minecraft:animals_spawnable_on`) and took the
whole resource load down with it. `tools/carry.py::PACK_ROOT` is that directory, and
`--check` proves all 147 carried files, `pack.mcmeta` included.

## Verification

| step | command | result |
|---|---|---|
| unit tests | `cargo test --offline` | **14 passed**, 0 failed (1 doc-test harness, 0 cases) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | **0 warnings** |
| format | `cargo fmt --check` | clean |
| package | `cargo horizon-mod build` | `undergarden.hmod`, **93,138 B**, SHA-256 `2561d47a5413e51ce1bbffa6d314c543a4cb49adc3c203375be81c77ae8c33e7`, **156 entries** |
| reproducible | `rm -f Cargo.lock` + the full ladder, run twice | byte-identical (`2561d47a…` both times, 93,138 B) |
| registry check | `cargo horizon-mod check undergarden.hmod` | exit 0 — `undergarden 0.2.2 (native-mod, format native-1/0b14f8ac…/e59da909…, for 26.3)` |
| fits | `cargo horizon-mod fits undergarden.hmod --build 0b14f8a` | exit 0 — `0b14f8a made for` |
| carry proof | `python3 tools/carry.py --check` | **147 files** (146 carried + `pack.mcmeta`) match the mapping from the jar |
| in game | `ports/tools/launcher-game.sh run undergarden` | **PASS + EXIT:0** — the level opens, the ceiling/floor are bedrock, the column holds `undergarden:depthrock`, one of the five biomes answers at the sample cell, both commands answer, and the placed mine holds 8,539 `undergarden:smogstem_planks` |
| in game, control | the same Nightly without the package (`GAME=$CONTROL_GAME`) | **FAIL + EXIT:1** — the mod's command is unknown and `execute in undergarden:undergarden` leaves the player in the overworld |
| e2e audit | `python3 ports/tools/check-e2e-logs.py undergarden-e2e --strict` | exit 0 — `logs=2 ok=2` |

The package holds `horizon-mod.toml`, `Cargo.toml`, `src/`, `assets/`, `data/`, `LICENSE`,
`LICENSE-NOTICE.md` and the generated `uses.json`, and **no `Cargo.lock`** (the ladder deletes the
root one `cargo test` writes before packing). Logs:
`ports/_shared/evidence/undergarden/{ladder-0.2.2.log,ladder-0.2.2b.log,package.txt,inventory.txt,references.txt}`;
the in-game transcripts are `ports/_shared/evidence/undergarden-e2e/{e2e-launcher.log,e2e-launcher-control.log}`.

`tools/e2e.sh` is fail-capable by construction and was shown to fail for the right reasons: the
control leg (same Nightly, no package) stops at assertion A with `FAIL`, and `SELFTEST=1` corrupts
the expected biome count, so a run that passed for the wrong reason still exits 1.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Gaps (each with the artefact's file and line)

1. **`blocked(undergarden:noise)` — the Java chunk generator.** `data/undergarden/dimension/undergarden.json:1`
   names `"generator": {"type": "undergarden:noise", …}`;
   `world/gen/UGNoiseBasedChunkGenerator.java:14-37` shows the class is a `NoiseBasedChunkGenerator`
   whose only change is the fluid picker (`globalFluidPicker = y <= 0 ? air : water`). The SDK
   names only the built-in `minecraft:noise` (`world/dimension.rs:10`), and the *shape* — a
   noise-based generator fed by the carried `noise_settings` — is exactly expressible, so the port
   uses `minecraft:noise` and records the difference: below y 0 the game's own fluid picker runs
   instead of the mod's "air". Faithful terrain, surface rule, depth bands and sea level (32) come
   from the carried settings.
2. **`blocked(undergarden:undergarden_cave)` — the Java carver.**
   `data/undergarden/worldgen/configured_carver/undergarden_cave.json:1` is
   `"type": "undergarden:undergarden_cave"` (a `CaveWorldCarver` subclass), and 26.3's carver shape
   also gained a `count` (`worldgen/carver/cave.json`). The five carried biomes therefore have
   `"carvers": []`: no caves are carved, and the world is the noise generator's rock plus the
   material rule.
3. **`blocked(undergarden:bigger_jigsaw)` — three of the four structures.**
   `…/worldgen/structure/{catacombs,denizen_camp,forgotten_vestige}.json:1` each name
   `"type": "undergarden:bigger_jigsaw"`; only `depleted_mine.json:1` is `minecraft:jigsaw` and is
   the one carried.
4. **`blocked(undergarden:boulder)` — the two rock features.**
   `…/configured_feature/{depthrock_rock,shiverstone_rock}.json:1` are
   `{"type": "undergarden:boulder"}`, a Java feature type; `docs/modpacks.md:170` carries only the
   vanilla feature types. Dropped rather than substituted.
5. **`minecraft:random_patch` has no 26.3 feature type.** The jar's `deepturf_patch`
   (`…/configured_feature/deepturf_patch.json:1`) is a `random_patch` of 64 tries in a 7×3×7 box
   around a `simple_block`. 26.3's own patches (`worldgen/feature/grass.json`,
   `placed_feature/patch_grass_plain.json`) spread with placement modifiers instead, so the carried
   feature is the inner `simple_block` and the spreading is a `count` + `in_square` +
   `height_range` + floor filter + `biome` + trapezoid `offset` in the placed half. **Deviation:**
   one plant per attempt with a trapezoid spread, not 64 tries per patch cell; the density is
   comparable, the per-attempt clustering is not reproduced.
6. **No mobs.** The biomes' `spawners` (`…/biome/forgotten_field.json:… "spawners"`) and the
   structure's `spawn_overrides` (`…/structure/depleted_mine.json:1`) name `undergarden:forgotten`
   and 15 more entity types; no entity type is carried, so the spawn lists are omitted and the
   override is emptied. The attribute the game reads for natural spawns
   (`minecraft:gameplay/natural_mob_spawns`) is therefore absent and the level has no natural mobs.
7. **The custom `effects` id.** `dimension_type/undergarden.json` names
   `"effects": "undergarden:undergarden"`, a 1.21 `DimensionSpecialEffects` id with no 26.3
   equivalent in the SDK. Its two colours are reproduced from the only place the jar spells them
   (the biomes' `effects`): `sky_color`/`fog_color` `#121909`. Music, ambience, mood sounds, the
   ash particle and the fog distances are not carried.
8. **Java block behaviour beyond a template.** Four small ones, all recorded rather than faked:
   `deepturf_block`'s spreading onto deepsoil (`SpreadingDeepturfBlock`; on the `grass_block`
   template the game spreads vanilla grass onto vanilla dirt, of which this level has none);
   `ashen`/`frozen_deepturf_block`'s random ticks (`BasicDeepturfBlock`, on `dirt` with no
   `random_ticks`); `deepsoil`'s farmland conversion (`DeepsoilBlock`); `cloggrum_lantern`'s wall
   placement (`CloggrumLanternBlock extends FaceAttachedHorizontalDirectionalBlock`, `face`+`facing`)
   — the carried blockstate is written over the vanilla lantern's `hanging`/`waterlogged` and draws
   the mod's own floor and ceiling models, so it stands and hangs but does not attach to walls.
9. **The other 15 biomes, ores, trees, crops, the progression and the GUI** — out of the slice by
   the brief's ceiling, not by an API gap. They are the next slices.
10. **Closed in 0.2.2: the game runs what this file describes.** The load-time questions that
    were open are answered by the launcher leg: the converted `noise_settings`/`material_rule` build
    a generator (bedrock at y 127 and y −64, `undergarden:depthrock` under the surface), the five
    biomes resolve (exactly one `execute if biome` answer at 0 100 0), and `depleted_mine` places
    (8,539 `smogstem_planks` around the start). What is **not** tested in game: the other 15 biomes
    and every mob (not carried), the Java generator's fluid picker and the Java carver
    (gaps 1–3), and the 26.3 loot-condition edge cases inside the 14 carried loot tables.

11. **The mine's chest loot.** The templates' chest block entities name
    `undergarden:chests/depleted_mine/{mound,normal}`; this slice carries the 14 blocks' loot tables
    only, so a placed mine's chests generate empty. The two chest tables are a content carry for the
    biomes/ores slice, not an API gap.

## Upstream defects fixed

**None found in this slice's scope.** How that was checked, against the artefact rather than by
reading:

- The dimension's table and its biome registry agree: all **30** rows name one of the **20**
  `worldgen/biome` files, and all 20 biomes appear in the table (`references.txt`).
- The surface rule names exactly **9** mod blocks, and every one exists as a blockstate in the jar;
  no `result_state` names a block the jar does not register.
- The one carried structure's biome tag resolves
  (`#undergarden:is_depths_biome` → four existing biomes), and its start height band
  (−31…−54) lies inside the depth −2 band its biome is chosen for.
- The biome table's depth values are the router's own: every row is keyed to one of the three
  bands `0.0` / `−1.0` / `−2.0` that `noise_router.depth` produces, so no row is unreachable.

Two things that *look* like defects and are not: the four biomes the table never names are absent
because every one of the 20 is named; and `deepturf_patch`'s three-block floor filter (it omits the
ashen and frozen deepturf blocks) is the mod's design — those two biomes have their own patch
features, which this slice does not carry.

## Traps this port paid for (new ones first)

**From the 0.2.2 in-game leg** (each cost a run; all three are fixed):

- **A native mod's `data/` is not a data pack.** The package's `data/` is merged as passive content
  and the generator reads worldgen only from packs, so `register_dimension` opened the level with
  `invalid generator resources: missing noise settings undergarden:undergarden`. The fix is
  `add_pack_finders` + a real `pack.mcmeta`/`data/` root (see *The registered data pack*).
- **The pack cannot live under the package's `data/`.** The content preparer parses that tree and
  read `data/.../datapack/data/minecraft/tags/...` as a tag with a namespace containing slashes
  (`invalid tag identifier: undergarden/datapack/data/minecraft:animals_spawnable_on`), which took
  the whole resource load (and the vanilla tags) down with it. It lives under `assets/` instead.
- **Two 1.21.1 shapes the first ladder did not cover**, both load-time: a block declaration's
  `sounds` names a vanilla **block**, and `minecraft:grass` is not a block in 26.3 (`short_grass`
  is) — the game dropped the resource pack; and a processor rule's `output_state` is a block id
  string in 26.3, not `{Name: …}` — the object form made the game drop the whole `walkway_pool`
  and `/place structure` answered `Failed to place structure`.

**From the first slice** (0.2.0):

1. **`cargo test` writes a root `Cargo.lock` and the packer ships it.** The ladder deletes it
   before `cargo horizon-mod build`, or the package carries a lock the brief forbids.
2. **This box's `/tmp` tmpfs was 100 % full**, and `rustdoc` failed with `StorageFull` *after* the
   14 tests passed — a green test run that is not a green `cargo test`. The ladder exports
   `TMPDIR` beside the crate so the doctest step has scratch space.
3. **A tag reference is not a biome id.** Filtering a carried biome tag to "values that are carried
   biomes" emptied `has_structure/depleted_mine` (its only value is `#undergarden:is_depths_biome`),
   which would have left the structure with no biome. Tag references to carried tags are kept.
4. **26.3 splits what 1.21.1 kept together**: the surface rule is now its own registry entry
   (`worldgen/material_rule`), `aquifers` is an object (absent = off) and the noise router has 8
   keys, so a verbatim carry of `noise_settings` cannot load.
5. **`result_state` is a block id string in 26.3**, not a `{Name, Properties}` object; the jar sets
   `snowy=false` on one surface state, which is the template's default, so the id alone is exact —
   the converter refuses any state that is not the template's default rather than dropping it.
6. **A blockstate's states must be the template's.** `cloggrum_lantern`'s jar blockstate is keyed by
   `face`, which `minecraft:lantern` does not have; carrying it verbatim would have been a load
   error, so it is rewritten over the template's states.
7. **A fence and a lantern have no `models/block/<id>.json`**: their blockstates name parts. The
   carry copies the parts (`_post`, `_side`, `_floor`, `_ceiling`) instead.
8. The brief's inventory counts are high (see above); the jar's are the ones in this file.

## Round-2 gate (2026-11-25) — the 15 remaining biomes

Gate-first result, full evidence in `../_shared/evidence/undergarden/biome-recheck-round2.txt`.

- **The pin can register a biome and attach features by id**, but **cannot define a feature type**.
  Grep of the declared pin's SDK (`0b14f8a/api-source`): no `register_feature_type` /
  `FeatureType` / `declare_feature` symbol; `surface.json`'s only feature hooks are the
  `block_grow_feature` notice. `BiomeModifiersRegistrar::declare_biome_modifier` adds/removes
  features and spawns **by id** and skips ids the world lacks. So a configured feature whose
  `"type"` is `undergarden:*` cannot be carried; it is dropped as the carver already is (gap 2).
- **13 of the 15 biomes are `blocked(<feature type>)`**, each needing at least one mod feature
  type with no registrar: `blood_mushroom_bog`/`veil_mushroom_bog`/`wigglewood_forest` →
  `undergarden:droopvine`; `gronglegrowth`/`indigo_mushroom_bog`/`ink_mushroom_bog`/
  `veil_mushroom_bog` → `undergarden:delta`; `frostfields`/`frosty_smogstem_forest`/
  `wigglewood_forest` → `undergarden:boulder` (+ `undergarden:ice_pillar` on the first two);
  `infected_depths`/`puff_mushroom_forest` → `undergarden:utherium_growth`;
  `rogdorium_grove` → `undergarden:ancient_root`; `smog_spires` → `undergarden:smog_vent`;
  `icy_sea` → `undergarden:glitterkelp` + `undergarden:ice_pillar` (and one unresolved id).
- **2 rows have no mod feature type and are expressible**: `barren_abyss` (table row 12) and
  `dead_sea` (rows 7, 9, 13, 15). Their features are `minecraft:ore` (10) and
  `minecraft:random_patch` (5–6), which need a data-tier carry of ~20 un-carried ore/plant
  blocks plus the 0.2.2 `random_patch`→`simple_block` reshape (gap 5). Data work, not an API gap.
- **The game leg cannot run**: `launcher-game.sh build undergarden` exits 5 at `check_pins` —
  the wrapper's Nightly is `0a875da` while this port declares `0b14f8a` (the brief forbids
  repinning) — and no `runtime-*.tar.xz` exists anywhere in the launcher cache
  (`SDK-OUTAGE.md`, 2026-11-25). Per that ruling this slice is
  **`blocked(in-game-green: launcher-sdk-assets)`**: no new game proof, no version bump, no
  repackage, no held-list entry. The delivered 0.2.2 package is unchanged and all gates re-read
  green (sha `2561d47a…`, 93,138 B, 156 entries; e2e audit 2/2; skills PASS; package gate 1/1).

Coverage added by this gate (family → status):

| family | status | evidence |
|---|---|---|
| 13 mod-feature-type biomes | `blocked(undergarden:<type>)` | grep: no feature-type registrar at pin |
| `barren_abyss`, `dead_sea` rows + ore/patch features | `blocked(in-game-green: launcher-sdk-assets)` | data expressible; game leg unavailable |
| mobs / spawns (all 15) | `not ported` | gap 6: no entity type carried; spawn lists omitted |

## Next slices

1. **Biomes** — the two expressible rows first (`barren_abyss` row 12, `dead_sea` rows 7/9/13/15)
   and their `minecraft:ore` + reshaped `minecraft:random_patch` features, once the game leg is
   unblocked: carry the ~20 ore/plant blocks as data with templates, add the rows to `POINTS`, and
   assert in game that `execute if biome` answers each new id in turn and that
   `ctl find-block undergarden:depthrock_coal_ore 48` counts > 0 where the ore feature ran. The
   13 remaining rows stay `blocked(<feature type>)` until a feature-type registrar exists at the
   pin — see `../_shared/evidence/undergarden/biome-recheck-round2.txt` for the exact symbols.
2. **The carver** — revisit only if the SDK gains a carver type a mod may register
   (`blocked(undergarden:undergarden_cave)`); until then caves stay out.
3. **The three `bigger_jigsaw` structures** — revisit when a Java structure type can be expressed,
   or carry their templates with a vanilla jigsaw shape if the pieces allow it (they were built for
   the bigger type's own connector placement).
4. **Mobs** — the Forgotten, the Rotspawn and the rest, with the biomes' spawn lists restored and
   the structure's `spawn_overrides` back.
5. **In game** — extend the leg as slices land: the ores/trees features, the remaining biomes and
   the mobs each need an assertion in `tools/e2e.sh`, and the current five are the baseline.

## Slice 2026-12-16 — recut to `7ec3f5b` (0.2.3) + `dead_sea`/`barren_abyss` and the ore family (GH-first)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Gate (first, before any edit)

- **Scoped goal (notes tail, verbatim):** "1. **Biomes** — the two expressible rows first (`barren_abyss` row 12, `dead_sea` rows 7/9/13/15) and their `minecraft:ore` + reshaped `minecraft:random_patch` features, once the game leg is unblocked: carry the ~20 ore/plant blocks as data with templates, add the rows to `POINTS`, and assert in game that `execute if biome` answers each new id in turn and that `ctl find-block undergarden:depthrock_coal_ore 48` counts > 0 where the ore feature ran."
- **Re-gate at `7ec3f5b`** (the round-2 gate's two reasons were the pin's missing feature-type registrar and the missing game leg):
  - feature types: `crates/horizon-mod-vocab/src/parts/features.rs:20` `pub fn register_feature_type<T: FeatureType>(` and `crates/horizon-mod-vocab/src/world/feature_type.rs:25` `pub trait FeatureType: Send + Sync + 'static` → **the registrar exists at this pin**; the 13 mod-feature-type biomes are no longer `blocked(<feature type>)`, each now needs its own Rust `FeatureType` implementation (next slices).
  - carver: `grep -rn "register_carver\|CarverType" crates --include=*.rs` → no match → `blocked(undergarden:undergarden_cave)` stays.
  - game leg: hosted e2e on `test/github-actions-undergarden` (Tier G primary) → the round-2 `blocked(in-game-green: launcher-sdk-assets)` is lifted by this slice's runs.
  - ore features: `minecraft:ore` is a vanilla type (26.3's own `data/minecraft/worldgen/feature/ore_coal.json` is `"type": "minecraft:ore"`), so the 10 ore features are data-expressible; the `random_patch` half is deferred with the mushroom/pebble/ditchbulb blocks (gap 5's reshape).
- **Licence:** `python3 var/autopilot/licence-gate.py undergarden` → `undergarden: MIT status=ported -> dispatchable`, exit 0 (jar-read MIT, `LICENSE-NOTICE.md`).
- **Dispatch:** `python3 var/autopilot/dispatch-gate.py undergarden` → `registry -> OURS on main (status=ported): publish an Update, never an Add`, exit 0. `precheck-mod.py` exit 3 = continuation slice ("already in the horizon-mods registry - this campaign's port is merged; work only continuation slices of ports/undergarden").
- **Manifest before:** `version = "0.2.2"`, `horizon = "0b14f8acfd97fa2c750e42795249dcc981178ca4"` (retired pin), delivered `undergarden.hmod` **93,138 B** sha256 `2561d47a5413e51ce1bbffa6d314c543a4cb49adc3c203375be81c77ae8c33e7` → **recut required**.
- **Merge state:** upstream `main` entry `mods/undergarden.toml` head = `0.2.2` / `2561d47a…` (matches the delivered bytes), `owners = ["AdLf0208"]`, `kind = "native-mod"`; the first publication is merged PR #1272 (`Add undergarden 0.2.0`, merged 2026-11-19T17:35:07Z); no open version PR. Next patch `0.2.3` verified unused on main.
- **Author repo:** `AdLf0208/the_undergarden` exists (public, default branch `main`) → Tier G applies; nothing created.
- **Resume-check:** no hosted run existed for this port; `evidence/undergarden/` held only the retired-pin ladder (0.2.2) and `undergarden-e2e/` the 0.2.2 launcher logs. Nothing to adopt; the baseline was re-measured: 16 unit tests (14 original + 2 new).
- **Route:** `gh-slice.sh route undergarden --kind full` printed `ROUTE_BACKEND=circle` (spend-Circle-first, `remaining 28169 > 25% of 30000`); the Circle token probe answered **HTTP 401 Invalid token provided**, so dispatch ran with `--backend github`: `ROUTE_DECISION backend=github kind=full override=--backend (route said circle)`.

### Recut

`ports/tools/repin-port.sh undergarden --bump patch --apply` → exit 0: `version 0.2.2 → 0.2.3`, `horizon 0b14f8ac… → 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, mixins unchanged `e59da909…`, SDK re-staged from `ports/_shared/sdk/7ec3f5b/`. `Cargo.toml` version synced to 0.2.3 (not identity, kept consistent). No pin-breakage: the recut bytes compile and behave unchanged (unit 16/16; hosted ladder fmt/test/clippy `EXIT:0`).

### Per-part verdicts

| Part | Verdict |
|---|---|
| 2 biomes + their 5 table rows (`dead_sea` 7/9/13/15, `barren_abyss` 12) | **Done** — `POINTS` 5→10 rows in jar order, `BIOMES` 5→7 distinct ids; the abyss pair's material-rule branch is carried and modelled on its deterministic arm (`coarse_deepsoil`'s noise arm not modelled). Hosted A greps each row's cell line and D requires exactly one of the 7 ids at 0 100 0. |
| 10 ore features (configured flattened + placed) in every carried biome | **Done** — hosted F counts natural generation: `depthrock_coal_ore` 4964, `depthrock_iron_ore` 214, `depthrock_utherium_ore` 53 in the Undergarden; `depthrock_coal_ore` 0 in the Overworld (the differential). |
| 16 ore blocks (15 ores + `tremblecrust`) with templates, assets, loot | **Done** — `tools/carry.py` carries them (286 files total, `--check` green); all are in the 0.2.3 package. |
| 5 ore-replaceable block tags | **Done** — carried filtered; `tremblecrust_ore_replaceables` loses `loose_tremblecrust` (a Java block class not carried). |
| A–E headline legs (level, surfaces, structure, commands) of 0.2.2 | Re-proved green in the same hosted run, plus the control leg. |
| 13 mod-feature-type biomes | **Not blocked any more at this pin** (`register_feature_type` exists) but not in this slice: each needs its own `FeatureType` implementation; next slice. |
| The carver | `blocked(undergarden:undergarden_cave)` — the pin has no carver type registrar. |
| The 2 new biomes' `random_patch` features | `not ported` this slice — the mushroom/pebble/ditchbulb blocks are the next carry (gap 5's reshape applies). |
| `/place feature undergarden:<ore>` | **Pin limitation**: the command's registry ids come from the vanilla export (`horizon-client-core/src/registries.rs:353`), so a pack-added feature cannot be named there; the family is asserted through generation instead. |

### TDD (hosted red → green)

- Run **49792126901** (first hosted attempt): e2e launch failed (`{"error":"game exited"}`); the harness then had no game-log dump, so the next run added one.
- Run **49793575125**: the game refused the carried ore loot tables: `No key type in item_modifier {"function":"minecraft:explosion_decay"}` etc. → fixed `upgrade_function` (1.21.1's `function` key is 26.3's `type`).
- Run **49794538285**: worldgen loaded but F's `/place feature undergarden:coal_ore` answered `Can't find element 'undergarden:coal_ore' in registry 'minecraft:worldgen/feature'`; and the SELFTEST leg was refused (`a game is already listening …`) so its `EXIT:1` was vacuous.
- Run **49795927313** was green but **hollow**: the same place-feature refusal, F passing only through natural generation, and the SELFTEST exiting 1 on the socket refusal. No claim was recorded from it.
- Fixes: `ore_feature` flattens 1.21.1's `config` into the top level (26.3's shape); F is now a generation count with the Overworld differential; cleanup waits (bounded 60 s) for the game to stop answering before the next workflow leg starts.
- Run **49798261825** (final, conclusion `success`): e2e `PASS: undergarden — the level exists, generates the mod's surface, and answers its table` + `EXIT:0`; inverted leg `FAIL: status does not report 8 biomes` + `EXIT:1`; control leg: `Unknown or incomplete command` for the mod's command and `control dimension after execute in: minecraft:overworld`.

### Package (duty ×2, bumped)

`cargo horizon-mod build` twice (bare, `rm -f Cargo.lock` before each) → byte-identical (`REBUILD_IDENTICAL`), deployed to the port root: **0.2.3, 149,598 B, sha256 `e3810c7753723b1b99966e9da499e308eb6b6926e549eaf6643fe6f42af93281`**, 295 entries, version-inside `0.2.3` and `[native] horizon = 7ec3f5b…`. `cargo horizon-mod check` → `undergarden 0.2.3 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)` `EXIT:0`. `cargo horizon-mod fits undergarden.hmod --build 7ec3f5b46c…` → `7ec3f5b made for` `EXIT:0` (the bare `--build nightly` alias answers `nightly-2026-12-13-7ec3f5b has no SDK in Horizon's releases list`, exit 2 — environment fact; the hosted `native-build` `EXIT:0` is the fits proof at the pin).

### Coverage

| family | status | evidence |
|---|---|---|
| `dead_sea` (4 rows), `barren_abyss` (1 row) | tested | hosted run 49798261825: A cell lines, D 7-id loop |
| 10 ore features / 16 ore blocks / 5 tags | tested | hosted run 49798261825 F: coal 4964, iron 214, utherium 53; Overworld coal 0 |
| `tremblecrust` (the utherium target) | tested | carried with the ore family; `tremblecrust_ore_replaceables` filtered |
| `random_patch` family (mushrooms, pebble, ditchbulb) | not ported | not in this slice; the blocks are the next carry |
| 13 mod-feature-type biomes | not ported | `register_feature_type` exists at the pin; a `FeatureType` per family is the next work |
| Carver `undergarden:undergarden_cave` | blocked | `blocked(undergarden:undergarden_cave)` — no carver type registrar at the pin |
| `/place feature` of a pack feature | blocked | pin command registry ids come from the export; generation is the oracle |

### Changelog (0.2.3)

Re-cut to Horizon 7ec3f5b; carries the dead_sea and barren_abyss biomes and the ore family (16 ore blocks, the 10 ore features every carried biome lists). Hosted e2e proves ore generation in the Undergarden and none in the Overworld.

## Next slice

**Family:** the patch features the carried biomes list (`blood_mushroom_patch`, `indigo_mushroom_patch`, `ink_mushroom_patch`, `veil_mushroom_patch`, `depthrock_pebble_patch`, `ditchbulb_patch`) with their plant blocks. **Exact gap line:** "5. **`minecraft:random_patch` has no 26.3 feature type.**" plus the round-2 coverage row "`barren_abyss`, `dead_sea` rows + ore/patch features". **Tier fit:** `deep` (data carry + the reshape the deepturf patch already proves; no new API). **In-game assertion:** after the carry, in the Undergarden `ctl find-block undergarden:blood_mushroom 64` counts > 0 and the Overworld counts 0, and `ctl command "execute if block <nearest> undergarden:blood_mushroom"` answers true; `SELFTEST=1` flips the count expectation to exit 1.

## Slice 2026-12-17 — the patch family and its plant blocks (0.2.4, GH-first)

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Respawn note: a provider outage ended the first session mid-slice. The tree was
already recut to 0.2.4 with the patch family carried; this session adopted the partial
work finish-only, fixed what the hosted runs exposed, and recorded the slice.

### Gate (first, before any edit)

- **Scoped goal (notes tail, verbatim):** "**Family:** the patch features the carried biomes list (`blood_mushroom_patch`, `indigo_mushroom_patch`, `ink_mushroom_patch`, `veil_mushroom_patch`, `depthrock_pebble_patch`, `ditchbulb_patch`) with their plant blocks." + gap line "5. **`minecraft:random_patch` has no 26.3 feature type.**"
- **Licence:** `python3 var/autopilot/licence-gate.py undergarden` → `undergarden: MIT  status=ported -> dispatchable`, **exit 0**.
- **Dispatch:** `python3 var/autopilot/dispatch-gate.py undergarden` → `undergarden: registry -> OURS on main (status=ported): publish an Update, never an Add`, **exit 0**; `precheck-mod.py undergarden` → "already in the horizon-mods registry - this campaign's port is merged; work only continuation slices of ports/undergarden".
- **Merge state (checked this session):** `gh api repos/horizon-rust/horizon-mods/contents/mods/undergarden.toml` → `[[versions]]` head `0.2.3` (published 2026-12-16), then `0.2.2`; `owners = ["AdLf0208"]`, `kind = "native-mod"`; `gh pr list -R horizon-rust/horizon-mods --search "undergarden in:title" --state open` → `[]`; **0.2.4 verified unused**.
- **Manifest before:** 0.2.3, delivered `undergarden.hmod` 149,598 B sha256 `e3810c77…` → bumped to 0.2.4 (the patch family changes behaviour).
- **Route:** `gh-slice.sh route undergarden --kind full` → `ROUTE_BACKEND=github`, `ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 88%)`; every dispatch ran GitHub, no other backend tried.

### What the slice adds

- The seven patch features the carried biomes list (five mushrooms, `depthrock_pebble`, `ditchbulb`) as 26.3 `simple_block` features, with their spreading reshaped into placement modifiers (`count` + `in_square` + `height_range` + trapezoid `offset` + air filter + `biome`) — 26.3 has no `random_patch` type (gap 5).
- The deepturf patch's reshape completed the same way (it had been left at the filter-only form).
- The plant blocks and items: five mushroom block items, `depthrock_pebbles` (`pebbles` 1/2) and its `depthrock_pebble` item, `ditchbulb_plant` (`age` 0/1) and the `ditchbulb` item, with blockstates, models, textures, loot tables and tags.
- Two `BlockPart`s: the ditchbulb grows one in ten random ticks (`runtime::ditchbulb_grows`, `DITCHBULB_GROW_CHANCE`), the pebbles lose their block when unsupported; both decisions live in `runtime.rs` with unit tests.

### Per-part verdicts

| Part | Verdict |
|---|---|
| 7 patch features in every carried biome | **Done** — run 49914569040 G: blood 14, indigo 11, ink 3, veil 16, pebbles 311, ditchbulb_plant 11; Overworld blood 0 (differential) |
| 7 blocks place and read back | **Done** — each `setblock` read back its declared state; `pebbles=2` and `ditchbulb_plant[age=1]` read back by value |
| 6 items exist | **Done** — each `give` landed (after the next-tick wait) and the inventory counted 1 |
| Unknown id refused | **Done** — `undergarden:no_such_block` → `{"error":"unknown block name"}`, exit 1 |
| Ditchbulb growth | **Done** — `random_tick_speed 1000` grew `age=0` → `age=1` |
| Ditchbulb loot | **Done** — grown break 1→2 ditchbulb, ungrown 2→2 (counterfactual) |
| Mushroom sound ids | **Fixed** — `minecraft:grass` is not a 26.3 block (the game crashed at load); `minecraft:short_grass` is, with the same grass sound group |

### TDD (hosted red → green)

- **49895140508** (red, dispatched before the carry reached the branch): `FAIL: no blood_mushroom generated (0)`.
- **49907776491** (crash): `undergarden:blood_mushroom: sounds minecraft:grass is not a block` → fixed the six declarations.
- **49911845809**: G generation green (blood 14, indigo 11, ink 3, veil 16, pebbles 309, ditchbulb 11) but `FAIL: undergarden:blood_mushroom was not given (0)` → `ctl give` lands on the next tick; the harness now waits 2 ticks before reading the inventory.
- **49914569040** (final, conclusion `success`): default `PASS: undergarden — the level exists, generates the mod's surface, and answers its table` + `EXIT:0`; inverted `FAIL: SELFTEST expected no blood_mushroom, found 15` + `EXIT:1`; control leg: the level is refused without the mod and the player stays in the Overworld.

### Package

`cargo horizon-mod build` ×2 byte-identical (`REBUILD_IDENTICAL`), deployed to
`ports/undergarden/undergarden.hmod`: **0.2.4, 185,515 B,
sha256 `f7953a9aa770338729ea394ebeb347f947d791ba3da906d680ea638103d8c1ea`**, 375 files,
version-inside `0.2.4`, `[native] horizon = 7ec3f5b…`. `cargo horizon-mod check` `EXIT:0`.
`verify-sdk-package.py undergarden` → **1/1 verified, exit 0**; `check-slice.py undergarden --strict` → ok;
`check-e2e-logs.py undergarden-e2e --strict` → **logs=6 ok=6**.

### Coverage (this slice's families)

| family | status | evidence |
|---|---|---|
| 5 mushroom blocks + items + patch features | tested | run 49914569040 G: generate/place/read-back; Overworld 0 |
| `depthrock_pebbles` (+ `pebbles` state, support) | tested | count 311; `pebbles=2` read back; `depthrock_pebble` in inventory |
| `ditchbulb_plant` (+ item, growth, loot) | tested | count 11; growth and the age-gated drop above |
| `puff_mushroom` (depths patch) | tested | placed and read back (its patch is in the depths biome) |
| Mushrooms' huge-mushroom growth | not ported | vanilla's huge brown mushroom is the wrong content; recorded in `src/blocks.rs` |

Visual: screenshots read-open 1 frame(s), sha256 83c11b07bde76acbab51909af5145955209379d389ca0b2eaa05b36bde8b1e06, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Known cosmetic debt

`horizon-mod.toml`'s description still says "five of the mod's biomes" (the 0.2.2 wording); seven are carried since 0.2.3. It is a description string, not behaviour, and it was already published that way, so this slice keeps the proved bytes and the next slice corrects it (the hosted run must then carry the corrected manifest).

### Changelog (0.2.4)

Carries the patch family (five mushrooms, depthrock pebbles, the ditchbulb plant) with their patch features reshaped into 26.3 placement modifiers, the ditchbulb's 1-in-10 random-tick growth and its age-gated loot, and the pebbles' two-value state and support rule. Hosted e2e proves each patch block generates in the Undergarden and never in the Overworld, places and reads back, and that the ditchbulb grows and drops only when grown.

## Next slice

**Family:** the 13 biomes whose features are mod-defined types (now that `register_feature_type` exists at this pin), starting with one family per slice. **Exact gap line:** "13 mod-feature-type biomes | `blocked(undergarden:<type>)` | grep: no feature-type registrar at pin" (round-2 table), re-gated at `7ec3f5b`: `crates/horizon-mod-vocab/src/parts/features.rs:20` `pub fn register_feature_type<T: FeatureType>(` exists. **Tier fit:** `deep` (a Rust `FeatureType` implementation per family). **In-game assertion:** the first family's biome (e.g. `ancient_sea`'s `undergarden:sea_ore`-style feature) generates its block in that biome and not in a control biome, counted with `ctl find-block`, with `SELFTEST=1` inverting the count to exit 1.

## Slice 2026-12-17b — the boulder feature type (0.2.5, GH-first)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Gate (first, before any edit)

- **Scoped goal (notes tail, verbatim):** "**Family:** the 13 biomes whose features are mod-defined types (now that `register_feature_type` exists at this pin), starting with one family per slice. **Exact gap line:** \"13 mod-feature-type biomes | `blocked(undergarden:<type>)` | grep: no feature-type registrar at pin\" (round-2 table), re-gated at `7ec3f5b`: `crates/horizon-mod-vocab/src/parts/features.rs:20` `pub fn register_feature_type<T: FeatureType>(` exists. **Tier fit:** `deep` (a Rust `FeatureType` implementation per family). **In-game assertion:** the first family's biome (e.g. `ancient_sea`'s `undergarden:sea_ore`-style feature) generates its block in that biome and not in a control biome, counted with `ctl find-block`, with `SELFTEST=1` inverting the count to exit 1."
- **Re-gate at `7ec3f5b`:** the registrar is present (`crates/horizon-mod-vocab/src/parts/features.rs:20`) and the trait it takes is `crates/horizon-mod-vocab/src/world/feature_type.rs:25` `pub trait FeatureType: Send + Sync + 'static`. The carver re-gate stays blocked (`blocked(undergarden:undergarden_cave)`), so the family chosen is one the carried biomes already list: `undergarden:boulder` (the jar's `UGBlockBlobFeature`), the type of `depthrock_rock` and `shiverstone_rock` in `dense_forest`, `forgotten_field` and `smogstem_forest`.
- **Licence:** `python3 var/autopilot/licence-gate.py undergarden` → `undergarden: MIT  status=ported -> dispatchable`, **exit 0**.
- **Dispatch:** `python3 var/autopilot/dispatch-gate.py undergarden` → `undergarden: registry -> OURS on main (status=ported): publish an Update, never an Add`, **exit 0**; `precheck-mod.py undergarden` → "already in the horizon-mods registry - this campaign's port is merged; work only continuation slices of ports/undergarden", exit 3.
- **Manifest before:** 0.2.4, `horizon = 7ec3f5b46c…` (the current pin), delivered `undergarden.hmod` **185,515 B** sha256 `f7953a9aa770338729ea394ebeb347f947d791ba3da906d680ea638103d8c1ea` → bumped to **0.2.5** (the boulder family changes behaviour).
- **Merge state (checked at gate):** upstream `main` entry `mods/undergarden.toml` head `0.2.3` / `e3810c77…` (published 2026-12-16), `owners = ["AdLf0208"]`, `kind = "native-mod"`; `gh pr view 2692 -R horizon-rust/horizon-mods` → `{"number":2692,"state":"OPEN","mergedAt":null,"headRefName":"submit/undergarden-0.2.4","title":"Update undergarden 0.2.4"}`; **0.2.5 verified unused** (not on main, not on the open PR).
- **Author repo:** `AdLf0208/the_undergarden` exists (public, default branch `main`) → Tier G applies; nothing created.
- **Resume-check:** the latest hosted run for this port was **49914569040** (conclusion `success`, the 0.2.4 bytes); no run was in flight and no partial tree work existed. Baseline re-measured from its `unit.log`: **19 unit tests**.
- **Route:** `gh-slice.sh route undergarden --kind full` → `ROUTE_BACKEND=github`, `ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 88%)`; every dispatch in this slice ran GitHub, no other backend tried.

### What the slice adds

- **`undergarden:boulder`, a Rust `FeatureType`** (`src/features.rs`): the jar's `UGBlockBlobFeature`. It descends from the origin to the first floor, refuses an origin at or below `min_y + 6` or at or above y 110, then writes three blobs whose box and squared radius are the jar's (`nextInt(5)` per axis, `f = (x+y+z) * 0.333F + 0.5F`, `distSqr <= f * f`), moving the centre by the jar's own offset draws. The geometry is pure and unit-tested in `src/runtime.rs`.
- **The two boulder features carried**: `depthrock_rock` and `shiverstone_rock` (configured + placed) under the registered data pack, with `state` flattened from 1.21.1's `{Name: …}` object to the block id the config schema declares.
- **The manifest description corrected**: it claimed "five of the mod's biomes"; seven have been carried since 0.2.3.
- **A root-cause fix in the carry generator**: the 0.2.4 package shipped `sounds: minecraft:short_grass` for the mushrooms and the ditchbulb, but `tools/carry.py` still derived `minecraft:grass`, so the 0.2.5 rebuild reverted the hand-fix and the game refused the resource pack at load. The generator now derives `short_grass`, so `carry.py --check` and the package agree.

### Two deviations the pin forces (recorded, not faked)

- The jar's floor test is `isDirt(state) || state.is(UGTags.Blocks.BASE_STONE_UNDERGARDEN)`, two tag reads; a `FeatureType` is handed no `Tags`, so no `TagKey` can be made and the port takes the first non-air block below as the floor.
- The jar's config carries a full block state; a decoded config value can never be one, so the carried JSONs name the state as a block id and the type resolves the ids it knows at registration (`undergarden:depthrock`, `undergarden:shiverstone`).

### Upstream read (analysis aid only)

`https://github.com/quek04/undergarden`, branch `1.21` at **`6d7f02deab3e2ad44692f7edf2dea1cca3ba747f`** (the jar's source point), shallow-cloned to `ports/_shared/upstream/undergarden` and deleted after the findings were recorded. Read: `world/gen/feature/UGBlockBlobFeature.java` (the boulder's floor search, three blobs, radius formula, y cap, offset draws), `AncientRootFeature.java`, `DroopvineFeature.java`, `SmogVentFeature.java`, `GlitterkelpFeature.java`, `IcePillarFeature.java`, `config/AncientRootConfiguration.java`, `registry/UGFeatures.java`. Behaviours extracted: the boulder algorithm above; the family inventory (8 mod feature types across the 13 biomes). Nothing was copied; the Rust is a clean-room rewrite of the behaviour, and the two differences are the deviations above.

### Per-part verdicts

| Part | Verdict |
|---|---|
| `undergarden:boulder` FeatureType | **Done** — registered in `support::register`; run 49978674340 H places it |
| 2 boulder features in `dense_forest`, `forgotten_field`, `smogstem_forest` | **Done** — carried (369 carry files, `--check` green); the three biomes keep them in step 2 |
| In-game positive: `shiverstone` in `dense_forest` | **Done** — 9358 blocks at radius 48, the biome proved first |
| In-game control: depth-band cell of the same column | **Done** — 0 blocks at radius 32; no boulder origin below y 0, blob <= 4 below it, so the box tops out at y -8 |
| SELFTEST inversion | **Done** — `FAIL: SELFTEST expected no shiverstone, found 9358 (selftest, must fail)` + `EXIT:1` |
| Manifest description | **Corrected** — seven biomes |
| The other 12 mod-feature-type biomes | `not ported` — seven feature types remain (droopvine, delta, ice_pillar, utherium_growth, ancient_root, smog_vent, glitterkelp) |

### TDD (hosted red → green)

- **Unit red:** the four boulder geometry tests did not compile before `runtime::` had the functions; green after (**23 passed**, from the 0.2.4 baseline of 19).
- **49929859764** (red, crash): the game refused the pack at load, `undergarden:blood_mushroom: sounds minecraft:grass is not a block` → the carry generator fix above.
- **49934454849** (red): H's positive read 9358 but the control read 1322 — the control tp into solid rock was resolved up to the surface, so it counted the positive biome again.
- **49952554932** (red): the position assertion was too tight (the body falls 39 blocks from the located y 100 to the surface at 61).
- **49961725896** (red): the control at y -30 read 44 leaked blocks at y -3/-4, from boulder origins in the depth -1 band (y 0..32), where a boulder row can legitimately be chosen; the control moved below the lowest possible blob.
- **49963662506** (green e2e, red workflow): default leg `PASS` + `EXIT:0`, control leg refused the level, and the inverted leg printed `FAIL: SELFTEST expected no shiverstone, found 9358` + `EXIT:1` — but the workflow's marker contract requires `(selftest, must fail)` in that line, so the job failed; the marker was added.
- **49971370713** (red): G5's ditchbulb growth missed on random ticks (100-tick wait, ~8 % of runs by the plant's pick rate); the wait is now 400 ticks. Not a regression.
- **49978674340** (final, conclusion `success`): default `PASS: undergarden — the level exists, generates the mod's surface, and answers its table` + `EXIT:0`; inverted `FAIL: SELFTEST expected no shiverstone, found 9358 (selftest, must fail)` + `EXIT:1`; control leg: the level is refused without the mod and the player stays in the Overworld. Ladder `fmt/test/clippy` all green (23 unit tests); the e2e job's native-build `EXIT:0`.

### Package (duty ×2, bumped)

`cargo horizon-mod build` twice (bare, `rm -f Cargo.lock` before each) → byte-identical
(`REBUILD_IDENTICAL`), deployed to `ports/undergarden/undergarden.hmod`: **0.2.5, 191,371 B,
sha256 `cadf306e21ce8d39a78ee597def2209e7a41158b92b1a70470af555ab6776bf7`**, 380 files,
version-inside `0.2.5`, `[native] horizon = 7ec3f5b…`. `cargo horizon-mod check` → `undergarden 0.2.5 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)` `EXIT:0`;
`cargo horizon-mod fits undergarden.hmod --build 7ec3f5b46c…` → `7ec3f5b  made for` `EXIT:0`.

### Coverage (this slice's families)

| family | status | evidence |
|---|---|---|
| `undergarden:boulder` feature type (2 features) | tested | run 49978674340 H: 9358 in `dense_forest`, 0 in the depth-band control |
| The 12 other mod-feature-type biomes | not ported | 7 mod feature types remain; one family per slice |
| Carver `undergarden:undergarden_cave` | blocked | `blocked(undergarden:undergarden_cave)` — no carver type registrar at the pin |

Visual: screenshots read-open 1 frame(s), sha256 226f1c8190a94b351391c3d458ed977f1fead59c72af0e97b0b2e1de27c20759, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

The read frame is the harness's family display (`undergarden-patch-family.png`): the dark Undergarden cavern with the carried patch plants (five mushrooms, the pebbles and the ditchbulb) in a row on a depthrock platform. It corroborates the parsed placement assertions; it is a visual check, not the fail-capable evidence (that is H's count plus the inverted SELFTEST).

### Changelog (0.2.5)

Registers the mod's own `undergarden:boulder` feature type and carries its two rock features into the biomes that list them; corrects the description's biome count and the carry generator's mushroom sound ids. Hosted e2e proves the boulder's shiverstone generates in `dense_forest` and none in a depth-band control, and the inverted SELFTEST leg fails as required.

## Next slice

**Family:** `undergarden:ancient_root` (the jar's `AncientRootFeature`, config `rogdoric_probability`) in the already-carried `depths` biome, with the `ancient_root` and `rogdoric_ancient_root` blocks. **Exact gap line:** "13 mod-feature-type biomes | `blocked(undergarden:<type>)` | grep: no feature-type registrar at pin" (round-2 table), re-gated: the registrar exists at `crates/horizon-mod-vocab/src/parts/features.rs:20`; the remaining types are droopvine, delta, ice_pillar, utherium_growth, ancient_root, smog_vent and glitterkelp. **Tier fit:** `deep` (a Rust `FeatureType`). **In-game assertion:** in the Undergarden `ctl find-block undergarden:ancient_root 64` counts > 0 and the Overworld counts 0, with `SELFTEST=1` inverting the count to exit 1. Measure first whether the cave-less depths has enough air pockets under ceilings for the feature to place at all; if it does not, take `undergarden:delta` with a carried mushroom-bog biome instead.

## Slice 2026-12-17c — the ancient-root family: measured blocked, audit-close (no version bump)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Gate (first, before any edit)

- **Scoped goal (notes tail, verbatim):** "**Family:** `undergarden:ancient_root` (the jar's `AncientRootFeature`, config `rogdoric_probability`) in the already-carried `depths` biome, with the `ancient_root` and `rogdoric_ancient_root` blocks. **Exact gap line:** \"13 mod-feature-type biomes | `blocked(undergarden:<type>)` | grep: no feature-type registrar at pin\" (round-2 table), re-gated: the registrar exists at `crates/horizon-mod-vocab/src/parts/features.rs:20`; the remaining types are droopvine, delta, ice_pillar, utherium_growth, ancient_root, smog_vent and glitterkelp. **Tier fit:** `deep` (a Rust `FeatureType`). **In-game assertion:** in the Undergarden `ctl find-block undergarden:ancient_root 64` counts > 0 and the Overworld counts 0, with `SELFTEST=1` inverting the count to exit 1. Measure first whether the cave-less depths has enough air pockets under ceilings for the feature to place at all; if it does not, take `undergarden:delta` with a carried mushroom-bog biome instead."
- **Licence:** `python3 var/autopilot/licence-gate.py undergarden` → `undergarden: MIT  status=ported -> dispatchable`, **exit 0**.
- **Dispatch:** `python3 var/autopilot/dispatch-gate.py undergarden` → `undergarden: registry -> OURS on main (status=ported): publish an Update, never an Add`, **exit 0**; `precheck-mod.py undergarden` → "already in the horizon-mods registry - this campaign's port is merged; work only continuation slices of ports/undergarden", exit 3.
- **Manifest before:** 0.2.5, `horizon = 7ec3f5b46c…`; delivered `undergarden.hmod` **191,371 B** sha256 `cadf306e21ce8d39a78ee597def2209e7a41158b92b1a70470af555ab6776bf7`.
- **Merge state (checked at gate):** registry `main` entry `mods/undergarden.toml` head `0.2.3` (published 2026-12-16), then `0.2.2`; `owners = ["AdLf0208"]`, `kind = "native-mod"`; `gh pr view 2692` → `{"number":2692,"state":"OPEN","mergedAt":null,"headRefName":"submit/undergarden-0.2.4","title":"Update undergarden 0.2.5"}`; **0.2.6 was verified unused**, and the measurement below made it unnecessary: no bump.
- **Author repo:** `AdLf0208/the_undergarden` exists (public, default branch `main`) → Tier G applies.
- **Resume-check:** the last hosted run for the port was 49978674340 (success, 0.2.5 bytes); the run list then answered HTTP 403 (shared token rate limit) and the local evidence tree was the record. Baseline: **23 unit tests** (0.2.5's notes).
- **Route:** `gh-slice.sh route undergarden --kind full` → `ROUTE_BACKEND=github`, `ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 88%)`. Under the owner's 2026-12-17 capacity-aware queue the dispatches rode GitHub-hosted, Sengi, Groundbox and BuildPulse managed runners (`ROUTE_DECISION backend=sengi|groundbox|buildpulse|github … runner_label=…`); one BuildPulse dispatch was cancelled for an unconfigured `bp-ubuntu-24-x64-4x` label (run 50068084727) and re-dispatched after the owner's label fix. CircleCI and Cloudflare were never tried.

### The measurement (the gate's first ask): the depths has no air at the root's step

Run 49992803771 (harness-only probe, package bytes unchanged) measured the band, and run 50079006229 measured the feature:

- **Air exists in the band:** `find-block minecraft:air` read **10651** within 32 of (1,-40,1), **1675** within 16 of (1,-20,1), **8603** within 32 of (49,-40,49), **894** within 16 of (-47,-31,-47); `minecraft:cave_air` 0. Water is present too (5200 within 16 of the I body).
- **The feature runs:** the probe printed `ROOTPROBE register`, then `ROOTPROBE call #0 origin=[-4, -45, -7]` … over **9216** calls, uniformly spread over the four 16-y bands of the band (`bands=[2319, 2302, 2238, 2358]`).
- **Its reads are the world's:** `[1,-64,1]` and `[1,127,1]` read `minecraft:bedrock` (the exact floor and roof), and a marker the feature wrote at `[20,-20,20]` was read back by ctl as `undergarden:ancient_root[axis=y]`.
- **But no origin is ever air:** over the 9216 calls the origin histogram was `minecraft:bedrock:415 minecraft:water:2840 undergarden:deepsoil:1 undergarden:depthrock:2 undergarden:dreadrock:5956`; **air 0, and the cell above was air 0 times**. A column scan found 2 ceiling cells, and the 4.5 % of the cube that is air is real - it belongs to the `depleted_mine` structure, whose `structure_set` is `spacing 1, separation 0, frequency 0.004` and whose step is `surface_structures` (step 4), placed **after** the ancient root's `raw_generation` (step 0). In the jar, the depths' air is carved by `undergarden:undergarden_cave` before features; this port does not carry that carver.
- **Verdict:** `blocked(undergarden:undergarden_cave)` for this family - the same gap the carver row already records. The delta fallback was not folded in: a delta slice needs a newly carried mushroom-bog biome **and its climate row** (which changes the pinned table and the status readout) plus the `virulent_mix` liquid block whose fluid registry the content API does not expose; it is the next slice, not part of this one.

### Per-part verdicts (the interim tree; reverted by the audit-close)

| Part | Verdict |
|---|---|
| `undergarden:ancient_root` FeatureType | **Code done, hosted-green in the ladder** (27 unit tests incl. 4 new; fmt/clippy clean) but **blocked**: 0 origins accepted over 9216 calls, measured above |
| `ancient_root` + `rogdoric_ancient_root` blocks | Carried; `setblock` read both back (`undergarden:ancient_root[axis=y]`, `undergarden:rogdoric_ancient_root[axis=y]`) |
| `rogdorium_nugget` item | Carried; given and read back in the inventory |
| The configured `undergarden:ancient_root` feature (rogdoric_probability 25), its placed half and the depths step-0 entry | Carried (`carry.py --check` green, 392 files) |
| In-game generation of the family | **blocked(undergarden:undergarden_cave)** - 0 generated; the roof-band and mine air is not at the feature's step |

The audit-close restored the delivered 0.2.5 tree exactly (`.hmod` rebuild byte-identical: `cadf306e…`, 191,371 B, twice), so nothing unproven ships.

### TDD (hosted red → green → blocked)

- **50003065553 (red, after 49994534543 failed fmt first):** `error[E0425]: cannot find value ROOT_CROSS in this scope`, `cannot find function root_is_rogdoric`, `root_branches` - the red the TDD cycle needs.
- **50015409703 (green ladder):** fmt/test/clippy green, 27 unit tests from the 23-test baseline.
- **50079006229 (e2e red, the measurement):** `depths ancient_root count: 0` + `FAIL: no ancient_root generated in the depths (0)` + `EXIT:1` after the probes quoted above.
- **50072272261 / 50038288626 / 50048962004 / 50056550996 / 50074423863 / 50075928310:** the probe iterations that narrowed the cause (see the measurement).

### Coverage (this slice's families)

| family | status | evidence |
|---|---|---|
| `undergarden:ancient_root` feature type | blocked(undergarden:undergarden_cave) | 0 origins air over 9216 calls; the band's air is the mine's, at step 4 |
| `ancient_root`, `rogdoric_ancient_root` blocks + `rogdorium_nugget` | tested (registration) | setblock read-back, give read-back (run 50025325038) |
| `undergarden:delta` (the fallback) | not taken | needs a new bog biome + climate row + `virulent_mix`; the Next slice |

Visual: screenshots read-open 1 frame(s), sha256 a3753f6e6caba8d8162ddf2304a328d3d5c31baee5e7624851458c5bfa6fd8cd, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried (Sengi/Groundbox/BuildPulse are managed GitHub Actions runners, not another backend; CircleCI and Cloudflare were never tried)

The frame (run 50079006229, `undergarden-patch-family.png`) is the harness's family display: the dark Undergarden backdrop with the patch blocks (five mushrooms, pebbles, ditchbulb) in a row on a depthrock platform and the two ancient-root pillars at the right end. It corroborates the parsed read-backs; it is a visual check, not the fail-capable evidence (that is the count plus the inverted SELFTEST).

## Next slice

**Family:** `undergarden:delta` (the jar's `UGDeltaFeature`, a vanilla `DeltaFeature` with a no-replace list) in a newly carried mushroom bog, e.g. `indigo_mushroom_bog` (the jar's table row 4: continentalness -0.2, erosion 0.85, weirdness -0.65, depth 0; it lists `undergarden:bog_delta` at step 4, `count_on_every_layer 40`). **Exact gap line:** "`gronglegrowth`/`indigo_mushroom_bog`/`ink_mushroom_bog`/`veil_mushroom_bog` → `undergarden:delta`" (round-2 gate, notes above), re-gated: the feature-type registrar exists at `crates/horizon-mod-vocab/src/parts/features.rs:20`. **Tier fit:** `deep` (a Rust `FeatureType`), plus the table/status change the new biome needs (`POINTS`, the pinned table test, `biomes=` in `/undergarden status`). **In-game assertion:** `ctl find-block undergarden:virulent_mix 64` counts > 0 in the bog and the Overworld counts 0, with `SELFTEST=1` inverting the count to exit 1. The `virulent_mix` liquid has no fluid registry at this pin - carry it on a water template or record the gap before the delta is placed.

## Slice 2026-12-17d — the delta family, the indigo mushroom bog and the virulent mix (0.2.6, GH-first)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Gate (first, before any edit)

- **Scoped goal (notes tail, verbatim):** the `## Next slice` paragraph above.
- **Re-derived jar facts (the artefact, not memory):** `indigo_mushroom_bog` is table **row 4** (continentalness -0.2, erosion 0.85, humidity 0, temperature 0, weirdness -0.65, depth 0, offset 0); its feature steps list `undergarden:bog_delta` at **step 4**; `bog_delta` is `{"type":"undergarden:delta","config":{"contents":{"Name":"undergarden:virulent_mix","Properties":{"level":"0"}},"rim":{"Name":"undergarden:coarse_deepsoil"},"rim_size":{"type":"minecraft:uniform","min_inclusive":2,"max_inclusive":4},"size":{"type":"minecraft:uniform","min_inclusive":6,"max_inclusive":8}}}` and its placed half is `count_on_every_layer 40` + `biome`; `UGDeltaFeature` is vanilla's `DeltaFeature` re-implemented with a `CANNOT_REPLACE` list (bedrock, chest, spawner, smogstem/wigglewood/grongle leaves, the five mushroom caps, depthrock, shiverstone, dreadrock, packed ice, snow block). Jar sha256 `49e3db6c…0ccb0`, 45,294,936 B.
- **Licence:** `python3 var/autopilot/licence-gate.py undergarden` → `undergarden: MIT  status=ported -> dispatchable`, **exit 0**.
- **Dispatch:** `python3 var/autopilot/dispatch-gate.py undergarden` → `undergarden: licence -> MIT: ok` and `undergarden: registry -> OURS on main (status=ported): publish an Update, never an Add`, **exit 0**; `precheck-mod.py undergarden` → "already in the horizon-mods registry - this campaign's port is merged; work only continuation slices of ports/undergarden", exit 3.
- **Merge state (checked at gate):** registry `main` entry `mods/undergarden.toml` head **0.2.3** (published 2026-12-16), then 0.2.2; `owners = ["AdLf0208"]`, `kind = "native-mod"`; `gh pr view 2692 -R horizon-rust/horizon-mods` → `{"number":2692,"state":"OPEN","mergedAt":null,"headRefName":"submit/undergarden-0.2.4","title":"Update undergarden 0.2.5"}`; **0.2.6 verified unused** on main, on the open PR and in the port.
- **Manifest before:** 0.2.5 at `horizon = 7ec3f5b46c…`; the recorded delivered `.hmod` **191,371 B** sha256 `cadf306e…` → bumped to **0.2.6** (the delta family changes behaviour).
- **Author repo:** `AdLf0208/the_undergarden` exists (public; `main` + `test/github-actions-undergarden`) → Tier G applies.
- **Resume-check:** the latest hosted run for the port was 49978674340 (success, the 0.2.5 bytes); the tree was at the audit-closed 0.2.5 state (its slice report is `var/migration/slice-the_undergarden-topup.md`). Baseline: **23 unit tests**.
- **Route:** `gh-slice.sh route undergarden --kind full --dry-run` → `ROUTE_BACKEND=sengi … Sengi third ready … [active 7/8]`; the dispatches rode the queue (Sengi/Groundbox/GitHub) and the final evidence run printed `ROUTE_DECISION backend=groundbox kind=full override=--backend (route said groundbox)`. Cloudflare and CircleCI were never tried.

### What the slice adds

- **`undergarden:delta`, a Rust `FeatureType`** (`src/features.rs`): the jar's `UGDeltaFeature`. Rim draw `nextDouble() < 0.9` with both rim widths sampled from the uniform (else 0), the manhattan box walk with the `distManhattan > max(size_x, size_z)` break, a rim on each clear cell and the shifted contents (`+ (rim_x, 0, rim_z)`) if that cell is clear too. `isClear` refuses the contents block and the carried `CANNOT_REPLACE` ids, needs a solid non-fluid block, every side non-air and the cell above air. The pure parts (`delta_offsets`, `delta_rim_drawn`, `delta_uniform`, `delta_ring_accepts`) and their tests are in `src/runtime.rs`.
- **`bog_delta` carried** (`worldgen/feature/bog_delta.json` in the port's schema: ids plus inclusive bounds; `worldgen/placed_feature/bog_delta.json` copied) and added to the carried feature set, so the bog keeps it at step 4.
- **`indigo_mushroom_bog` carried**: its table row 4 added to `POINTS` (jar order, between rows 1 and 7), `BIOMES` 7 → 8, the biome JSON converted like the others (carvers emptied, mobs dropped, features filtered to carried ids).
- **`undergarden:virulent_mix` as a world fluid**: `data/undergarden/horizon/fluid/virulent_mix.json` = `{"sprite":"undergarden:fluid/virulent_mix_still","world":{"bucket":false}}` - the content API's world-fluid route makes it a block with water's behaviour under its own id. Its still/flowing textures and `.mcmeta`s are carried from the jar.

### Per-part verdicts

| Part | Verdict |
|---|---|
| `undergarden:delta` FeatureType | **Done** - registered in `support::register`; run 50126068593 I counts 217 |
| `indigo_mushroom_bog` biome + table row 4 | **Done** - `POINTS` 10→11, `BIOMES` 7→8; A greps its cell line, D requires exactly one of the 8 ids at 0 100 0, I locates it |
| `bog_delta` configured + placed | **Done** - carried (377 carry files, `--check` green) |
| `virulent_mix` block/fluid | **Done with a recorded gap** - generates (217 in the bog), places and reads back `undergarden:virulent_mix[level=0]`; no bucket, no virulence effect, no cauldron, water's behaviour |
| The other features the bog lists (shimmerweed, tall deepturf, droopvine, gloomgourd, huge indigo mushroom, smogstem bush) | `not ported` - their blocks/types are not carried |
| Carver `undergarden:undergarden_cave` | `blocked` - no carver type registrar at the pin; not reopened (the ancient-root audit already closed this) |

### TDD (hosted red → green)

- **Red, in game: 50092378250** (Groundbox, harness-only change against the 0.2.5 package): phases A-H green, then `FAIL: locate biome undergarden:indigo_mushroom_bog found no cell` + `EXIT:1` - the new assertion cannot pass before the bog is carried.
- **50096222018** (GitHub): fmt red on the new tests (rustfmt shapes) - fixed by hand.
- **50101079537 / 50123257093** (Sengi): queued over an hour behind a saturated Sengi pool (11 active > 8 max); cancelled and spilled to Groundbox per the capacity-aware queue.
- **50121450167** (Groundbox): e2e default `PASS` + `EXIT:0` and SELFTEST `FAIL: SELFTEST expected no virulent_mix, found 223 (selftest, must fail)` + `EXIT:1`, but clippy `error: this function has too many arguments (8/7)` (`EXIT:101`) → the write state was grouped into `DeltaBlob`.
- **50124497152** (Groundbox): fmt red on the refactored call - fixed by hand.
- **50126068593** (Groundbox, conclusion `success`): unit **27 passed** (23 baseline + 4 delta); e2e default `PASS: undergarden — the level exists, generates the mod's surface, and answers its table` + `EXIT:0`; inverted `FAIL: SELFTEST expected no virulent_mix, found 224 (selftest, must fail)` + `EXIT:1`; control leg refuses the level. Its deployed package did **not** match the port tree (the branch carried the author repo's older `LICENSE`, `LICENSE-NOTICE.md` and `README.md`, which `gh-slice.sh prepare` does not copy), so `verify-sdk-package` refused it and the tree's docs were synced to the repo before one more run.
- **50128833207** (final, conclusion `success`): the same ladder and e2e, re-cut after the docs sync - unit 27; default `PASS` + `EXIT:0`; inverted `FAIL: SELFTEST expected no virulent_mix, found 223 (selftest, must fail)` + `EXIT:1`; `verify-sdk-package` 1/1 (the package matches the tree).

### Package (deployed from the hosted run)

The workflow compiled the package twice and compared the bytes (`BUILD_CMP=identical`), then ran the registry check and the pin-fits probe (`CHECK_EXIT=0`, `FITS_EXIT=0`), and uploaded `hmod-package-50128833207`; `gh-slice.sh mirror` verified it against `package-manifest.txt` and deployed it to `ports/undergarden/undergarden.hmod`: **0.2.6, 217,244 B, sha256 `453f29405b795f810d5abacbf9dfbfb959e9b95a1a1828649f2df7115f305830`**, SDK pin `7ec3f5b46c…`. `verify-sdk-package.py undergarden` → **1/1 package(s) verified, exit 0** (every packed file is the tree's bytes). (An earlier green run, 50126068593, deployed 216,408 B `b7c7f087…`; it was superseded because its branch carried the author repo's stale LICENSE/NOTICE/README.)

### Coverage (this slice's families)

| family | status | evidence |
|---|---|---|
| `undergarden:delta` feature type (bog_delta) | tested | run 50128833207 I: 217 in the bog; Overworld 0 (differential); SELFTEST 223 inverted `EXIT:1` |
| `indigo_mushroom_bog` + its climate row | tested | A cell line `cell(-0.20, 0.85, 0.00, 0.00, -0.65, 0.00)=undergarden:indigo_mushroom_bog`; D 8-id loop; I locate + `execute if biome` |
| `virulent_mix` world fluid | tested (with gaps) | generated by the delta; `setblock` read back `undergarden:virulent_mix[level=0]`; no bucket/effect/cauldron/own fluid class |
| The bog's other features | not ported | their blocks/types are not carried |
| Carver `undergarden:undergarden_cave` | blocked | no carver type registrar at the pin |

Visual: screenshots read-open 1 frame(s), sha256 362ae15eda365284447b706de00aa3faba44d2101a4555963db296ac951bf027, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=groundbox kind=full override=--backend); single backend: no other backend tried (Groundbox is a managed GitHub Actions runner, not another backend; Cloudflare and CircleCI were never tried)

The frame (run 50128833207, `undergarden-patch-family.png`) is the harness's family display: the Undergarden platform with the carried patch blocks in a row. Verdict: it corroborates the displayed block ids; the delta's `virulent_mix` is not in the row, so the delta verdict rests on I's parsed count (217) plus the inverted SELFTEST (223, `EXIT:1`), not on the image.

### Changelog (0.2.6)

Carries the indigo mushroom bog and its climate row, the mod's `undergarden:delta` feature type (the jar's `UGDeltaFeature`) with its `bog_delta` feature, and the `virulent_mix` world fluid on water's behaviour. Hosted e2e proves the delta fills the bog with virulent mix, never the Overworld, and that the liquid places and reads back; the inverted SELFTEST leg fails as required.

## Next slice

**Family:** `undergarden:droopvine` (the jar's `DroopvineFeature`) in a newly carried mushroom bog that lists it - `blood_mushroom_bog` (row 8) or `veil_mushroom_bog` (row 6) - with its vine blocks. **Exact gap line:** "`blood_mushroom_bog`/`veil_mushroom_bog`/`wigglewood_forest` → `undergarden:droopvine`" (round-2 gate), re-gated: the feature-type registrar exists at `crates/horizon-mod-vocab/src/parts/features.rs:20`. **Tier fit:** `deep` (a Rust `FeatureType`) plus the table/status change the new bog needs (`POINTS`, the pinned table test, `biomes=`). **In-game assertion:** in the bog `ctl find-block undergarden:droopvine 64` (or the block the feature places) counts > 0 and the Overworld counts 0, with `SELFTEST=1` inverting the count to exit 1. `gronglegrowth_delta` (water contents) can ride along once its biome is carried.
