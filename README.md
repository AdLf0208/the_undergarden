# The Undergarden — a ceiling dimension for Horizon

A partial port of **The Undergarden 0.9.6** (quek, MIT) for Minecraft Java **26.3** on Horizon's
SDK (`api = "0.2"`, build `7ec3f5b…`, launcher 0.2.110). One flat `.hmod` carries the code and
the content.

## What this slice does

- Registers the level **`undergarden:undergarden`** with the jar's dimension type: a bedrock
  ceiling, fixed time, `min_y -64`, height 192, coordinate scale 4, ambient light 0.1, no
  skylight, no raids.
- Carries the jar's **noise settings** as 26.3 data (`worldgen/noise_settings` plus
  `worldgen/material_rule`), so the level's terrain and the mod's **surfaces** — depthrock,
  sediment, deepsoil, coarse deepsoil, the three deepturf blocks, dreadrock, shiverstone — are the
  mod's own.
- Answers its **multi-noise table** for twenty of the mod's biomes
  (`forgotten_field`, `ancient_sea`, `ink_mushroom_bog`, `indigo_mushroom_bog`,
  `veil_mushroom_bog`, `dead_sea`, `barren_abyss`, `dense_forest`, `smogstem_forest`,
  `frosty_smogstem_forest`, `depths`, `infected_depths`,
  `blood_mushroom_bog`, `gronglegrowth`, `smog_spires`, `wigglewood_forest`, `icy_sea`,
  `frostfields`, `puff_mushroom_forest`, `rogdorium_grove`)
  through the registrar's own `Points` biome source, so the table is data, not a rewrite.
- Carries 58 blocks with their blockstates, models, textures, loot tables, lang and tags: the
  surface blocks, the **ore family** (16 ores plus `tremblecrust`, with their 12 ore features -
  `ice_ore` places vanilla packed ice and `froststeel_ore` places the carried
  `shiverstone_froststeel_ore`, whose loot drops the carried `raw_froststeel`) and
  the **patch family** (five mushrooms, depthrock pebbles, the ditchbulb plant, the
  shimmerweed, tall shimmerweed, amorous bristle, miserabell and underbean bush of 0.2.21 with
  their patch features reshaped into 26.3 placement modifiers, and the gloomgourd of 0.2.22),
  plus the **droopvine** head and
  body, the glowing **`utherium_growth`** crystal, the **`smog_vent`** and the **smogstem tree
  family** (`smogstem_log`, `smogstem_wood`, `smogstem_leaves`, `smogstem_sapling`). The
  ditchbulb's growth, the pebbles' support, the underbean bush's growth and the shimmerweed's
  bonemeal into the tall plant are the port's own block behaviour.
- Carries the **huge indigo mushroom** (`huge_indigo_mushroom`, vanilla's
  `huge_brown_mushroom` decoder with the mod's `indigo_mushroom_cap`/`_stem` providers) into
  `indigo_mushroom_bog` and `smogstem_forest`, the two biomes that list it. 26.3's decoder
  requires a `can_place_on` predicate the 1.21.1 config does not have; it is derived from the
  mod's own canSurvive (the small indigo mushroom's soil rule), never invented. The indigo
  mushroom sapling's growth is redirected by a `block_grow_feature` hook to the mod's huge
  mushroom instead of the brown-mushroom template's vanilla one.
- Carries the **huge puff mushroom** (`huge_puff_mushroom`, vanilla's `minecraft:tree`
  with vanilla placers only - a cherry trunk placer, a fancy foliage placer, a two-layer
  size - and the mod's `puff_mushroom_cap`/`_stem` providers) into `puff_mushroom_forest`
  and, sparse, into `depths`. The small puff mushroom's growth is redirected by the same
  `block_grow_feature` hook as the indigo one. The cap's fall bounce and smoke particles
  are recorded gaps (a template cannot express them).
- Carries the **smogstem bush** (`minecraft:tree` with a straight trunk and a bush foliage
  placer) into the two biomes that list it (`indigo_mushroom_bog`, `rogdorium_grove`). The two
  big smogstem trees are **blocked**: they name the mod's own `undergarden:smogstem_trunk_placer`
  (a tapered trunk), which the pin's tree decoder does not read and the SDK has no trunk-placer
  registrar for; no vanilla placer is substituted.
- Carries the bog's liquid **`undergarden:virulent_mix`** as a world fluid under its own id
  (water's behaviour at this pin; the jar's own fluid class, bucket and virulence effect are
  recorded gaps), with the jar's still and flowing textures.
- Carries the one structure whose structure type is vanilla's jigsaw, **`depleted_mine`**, with its
  two template pools, processor list, structure set, biome tags and 18 templates, and the mine's two
  chest tables (`undergarden:chests/depleted_mine/{mound,normal}`) the templates' chest block
  entities name, so an opened mine chest rolls its loot instead of reading empty.
- Carries the jar's **recipes that work with this port's items** - the result is carried and
  every ingredient resolves to a carried id or tag: `smogstem_planks` from the `smogstem_logs`
  tag, `smogstem_wood`, `coarse_deepsoil`, `coarse_deepsoil_to_normal`, `pebbles_to_depthrock`
  at a crafting table, and `depthrock_pebble_stonecutting` at a stonecutter - with the
  `smogstem_logs` item tag filtered to the carried logs. A recipe of the mod's own type
  (`undergarden:infuser_conversion`, `undergarden:item_infusing`) has no serializer in any
  carried mod, and the rest name uncarried ids.
- Registers the mod's own feature type **`undergarden:boulder`** (the jar's `UGBlockBlobFeature`)
  and carries its two features into the biomes that list them (`dense_forest`, `forgotten_field`,
  `smogstem_forest`), so the rock blobs generate through the mod's own placement code.
- Registers the mod's own feature type **`undergarden:delta`** (the jar's `UGDeltaFeature`: the
  rim draw, the shifted contents, the no-replace list and the air ring) and carries
  `undergarden:bog_delta` into the three mushroom bogs that list it (`indigo_mushroom_bog`,
  `ink_mushroom_bog` and `veil_mushroom_bog`) at step 4 (`count_on_every_layer 40`), and
  `undergarden:gronglegrowth_delta` into `gronglegrowth` (jar row 10) at step 4, where it fills
  **water** over the surface with a `sediment` rim.
- Registers the mod's own feature type **`undergarden:utherium_growth`** (the jar's
  `UtheriumCrystalFeature`: a dripstone-shaped crystal and cluster grown from the air cells the
  `depths`' mines leave between dreadrock) and carries its two features into `depths` at step 4.
  The **`puff_mushroom_forest`** biome (jar row 28) is carried too, and it lists the same two
  features at step 4: it is in the jar's `#undergarden:is_depths_biome` tag, so the carried
  `depleted_mine` carves the air the crystals grow in there as well. The
  **`infected_depths`** biome (jar row 27, the table's one row with an erosion interval) is
  carried too, with its `utherium_growth_extra` configured feature: it lists both utherium
  features at step 4 and `utherium_ore` at step 6 beside the mine.
- Registers the mod's own feature type **`undergarden:smog_vent`** (the jar's `SmogVentFeature`:
  a tapering disc stack of depthrock with a ring dropout, one vent block at the top, and a floor
  pad) and carries its feature into `smog_spires` at step 2 (`count_on_every_layer 8`, the
  jar's sapling-survival filter).
- Registers the mod's own feature type **`undergarden:ice_pillar`** (the jar's `IcePillarFeature`:
  a packed-ice column hung from a ceiling, with side hang-offs and a 7x7 base) and carries its
  feature into `frostfields` at step 2 (`count 50` over the full height range), with the
  `frostfields` biome (jar row 24). The **`frosty_smogstem_forest`** biome (jar row 22) is
  carried too: it lists the ice pillar beside `undergarden:depthrock_rock`, so both the ice
  pillar and the boulder families generate there.
- Registers the mod's own feature type **`undergarden:glitterkelp`** (the jar's
  `GlitterkelpFeature`: a kelp column grown upward through water from a supported origin, up to
  eleven cells, topped by an aged head) and carries its feature into `icy_sea` at step 9
  (`noise_based_count` over the height range up to y 31), with the `icy_sea` biome (jar rows 23
  and 25) and the `glitterkelp` head and body blocks.
- Carries the **droopvine** head and body blocks (hanging plants with the jar's `glowy` state and
  its light) and their item, and the **`blood_mushroom_bog`** biome (jar row 8). Registers the
  mod's own feature type **`undergarden:droopvine`** (the jar's `DroopvineFeature`: a hanging
  vine column under an air cell capped by base stone, a glowy draw per segment and an aged head)
  and carries `undergarden:droopvine_patch` into every carried biome that lists it (the bogs and
  the forests, at step 9), with the **`wigglewood_forest`** biome (jar row 16) and the
  **`rogdorium_grove`** biome (jar row 29, the table's last row and the last uncarried biome).
- Adds **`/undergarden status`** and **`/undergarden climate …`**, which answer the registered
  level id, the biome and row counts, and one seed-independent cell per row.

## What it does not do (recorded in `notes.md`)

Every mob, the Java chunk generator (`undergarden:noise`), the Java carver,
the three `undergarden:bigger_jigsaw` structures, the two big smogstem trees (the mod's trunk
placer), crops, progression and the custom `effects` id. A Java type the game cannot express is a
stated gap, never a vanilla substitute.

## Build and verify

```sh
bash ports/tools/gh-slice.sh prepare undergarden   # test/github-actions-undergarden
bash ports/tools/gh-slice.sh dispatch undergarden  # the hosted ladder, package and e2e
```

`tools/check.sh` runs `cargo test`, clippy, `cargo fmt --check`, `cargo horizon-mod build`, then
`check` and `fits` on the package, and finally `tools/carry.py --check`, which proves every
carried byte is what the mapping derives from the jar.

`tools/e2e.sh` is the in-game scenario; the hosted workflow builds the game at the SDK pin
carrying this package and runs it (default leg, inverted `SELFTEST` leg, and the control leg with
the same build without the package).

It ends `PASS` + `EXIT:0`: level entered, ceiling and floor bedrock, the mod's surface in the
column, one of the twenty carried biomes at the sample cell, `/undergarden status|climate`
answering, the carried structure placing its smogstem pieces, the ores generating in the
Undergarden and not in the Overworld, the patch family generating, placing, reading back,
growing and dropping (the 0.2.21 plants counted in their biomes, the shimmerweed's bonemeal
growing the tall plant), the gloomgourd generating in the smogstem forest and refusing the
shears carve (a vanilla pumpkin in the same run carves, so the refusal is a real
differential), the boulder family generating in its biome and never in a depth-band
control, and the delta family filling the three mushroom bogs with `virulent_mix` and never the
Overworld, the
droopvine blocks hanging in the blood mushroom bog under a built ceiling and reading back, the
droopvine feature generating 133 in that bog and none in the Overworld (SELFTEST inverts it), the
utherium growth family growing in the depths, the infected depths and the puff mushroom forest and
never the Overworld, and the smog vent family
building vents in the smog spires and never the Overworld, the ice pillar family hanging
packed ice in the frostfields and never the Overworld, and the glitterkelp family growing kelp
in the icy sea and never the Overworld, and the ice pillar and boulder families generating in
the frosty smogstem forest (packed ice and shiverstone at a proved cell, a depthrock boulder
smoke check, never the Overworld) with that forest's remaining step-6 ores (the ice ore's packed
ice found encased in stone, the froststeel ore generating and dropping its carried
`raw_froststeel` under a pickaxe and nothing in creative). The **wigglewood forest** (jar row 16)
is located and proved too, with its droopvine family counted and inverted under `SELFTEST`. The
**gronglegrowth** (jar row 10) is located and proved as well: its droopvine family is counted and
inverted under `SELFTEST`, and its carried `gronglegrowth_delta` (water contents, sediment rim)
is read back at a water cell beside its rim, or recorded blocked with the measurement when no
cell is attributable. The **smogstem bush** is counted in the indigo mushroom bog (inverted
under `SELFTEST`), the **rogdorium grove** (jar row 29) is located and proved in its depth band,
and the smogstem log/wood/leaves/sapling place, read back and exist as items.
The **carried recipes** are crafted at a placed crafting table and a stonecutter: each result
slot is read (id and count), the result taken, and the ingredients' consumption asserted, with
one deepsoil alone as the control that crafts nothing, and the crafted count inverted under
`SELFTEST`.
Evidence: `ports/_shared/evidence/undergarden-e2e/` and the mirrored hosted logs under
`ports/_shared/evidence/github-actions-probes/undergarden/`.

## Licence

MIT (rank 0), read from the jar's `META-INF/neoforge.mods.toml` and from the `LICENSE` at the
source commit that produced it (branch `1.21` @ `6d7f02de`, `Copyright (c) 2019 quek`). Local-only
until the maintainer approves publishing. `LICENSE` and `LICENSE-NOTICE.md` record the provenance.
