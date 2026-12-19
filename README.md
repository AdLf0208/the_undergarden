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
- Answers its **multi-noise table** for fifteen of the mod's biomes
  (`forgotten_field`, `ancient_sea`, `ink_mushroom_bog`, `indigo_mushroom_bog`,
  `veil_mushroom_bog`, `dead_sea`, `barren_abyss`, `dense_forest`, `smogstem_forest`, `depths`,
  `blood_mushroom_bog`, `smog_spires`, `icy_sea`, `frostfields`, `puff_mushroom_forest`)
  through the registrar's own `Points` biome source, so the table is data, not a rewrite.
- Carries 43 blocks with their blockstates, models, textures, loot tables, lang and tags: the
  surface blocks, the **ore family** (15 ores plus `tremblecrust`, with their 10 ore features) and
  the **patch family** (five mushrooms, depthrock pebbles and the ditchbulb plant, with their
  patch features reshaped into 26.3 placement modifiers), plus the **droopvine** head and body,
  the glowing **`utherium_growth`** crystal and the **`smog_vent`**. The ditchbulb's growth and
  the pebbles' support are the port's own block behaviour.
- Carries the bog's liquid **`undergarden:virulent_mix`** as a world fluid under its own id
  (water's behaviour at this pin; the jar's own fluid class, bucket and virulence effect are
  recorded gaps), with the jar's still and flowing textures.
- Carries the one structure whose structure type is vanilla's jigsaw, **`depleted_mine`**, with its
  two template pools, processor list, structure set, biome tags and 18 templates.
- Registers the mod's own feature type **`undergarden:boulder`** (the jar's `UGBlockBlobFeature`)
  and carries its two features into the biomes that list them (`dense_forest`, `forgotten_field`,
  `smogstem_forest`), so the rock blobs generate through the mod's own placement code.
- Registers the mod's own feature type **`undergarden:delta`** (the jar's `UGDeltaFeature`: the
  rim draw, the shifted contents, the no-replace list and the air ring) and carries
  `undergarden:bog_delta` into the three mushroom bogs that list it (`indigo_mushroom_bog`,
  `ink_mushroom_bog` and `veil_mushroom_bog`) at step 4 (`count_on_every_layer 40`).
- Registers the mod's own feature type **`undergarden:utherium_growth`** (the jar's
  `UtheriumCrystalFeature`: a dripstone-shaped crystal and cluster grown from the air cells the
  `depths`' mines leave between dreadrock) and carries its two features into `depths` at step 4.
  The **`puff_mushroom_forest`** biome (jar row 28) is carried too, and it lists the same two
  features at step 4: it is in the jar's `#undergarden:is_depths_biome` tag, so the carried
  `depleted_mine` carves the air the crystals grow in there as well.
- Registers the mod's own feature type **`undergarden:smog_vent`** (the jar's `SmogVentFeature`:
  a tapering disc stack of depthrock with a ring dropout, one vent block at the top, and a floor
  pad) and carries its feature into `smog_spires` at step 2 (`count_on_every_layer 8`, the
  jar's sapling-survival filter).
- Registers the mod's own feature type **`undergarden:ice_pillar`** (the jar's `IcePillarFeature`:
  a packed-ice column hung from a ceiling, with side hang-offs and a 7x7 base) and carries its
  feature into `frostfields` at step 2 (`count 50` over the full height range), with the
  `frostfields` biome (jar row 24).
- Registers the mod's own feature type **`undergarden:glitterkelp`** (the jar's
  `GlitterkelpFeature`: a kelp column grown upward through water from a supported origin, up to
  eleven cells, topped by an aged head) and carries its feature into `icy_sea` at step 9
  (`noise_based_count` over the height range up to y 31), with the `icy_sea` biome (jar rows 23
  and 25) and the `glitterkelp` head and body blocks.
- Carries the **droopvine** head and body blocks (hanging plants with the jar's `glowy` state and
  its light) and their item, and the **`blood_mushroom_bog`** biome (jar row 8). The
  `undergarden:droopvine` feature itself is **blocked** at this pin: it hangs an air cell off base
  stone, and the bog has no carver (`undergarden:undergarden_cave`) to make one - measured 0 in
  game, recorded in `notes.md`.
- Adds **`/undergarden status`** and **`/undergarden climate …`**, which answer the registered
  level id, the biome and row counts, and one seed-independent cell per row.

## What it does not do (recorded in `notes.md`)

The other 5 biomes, every mob, the Java chunk generator (`undergarden:noise`), the Java carver,
the three `undergarden:bigger_jigsaw` structures, trees, crops, progression, the droopvine feature
and the custom `effects` id. A Java type the game cannot express is a stated gap, never a vanilla substitute.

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
column, one of the fifteen carried biomes at the sample cell, `/undergarden status|climate`
answering, the carried structure placing its smogstem pieces, the ores generating in the
Undergarden and not in the Overworld, the patch family generating, placing, reading back,
growing and dropping, the boulder family generating in its biome and never in a depth-band
control, and the delta family filling the three mushroom bogs with `virulent_mix` and never the
Overworld, the
droopvine blocks hanging in the blood mushroom bog under a built ceiling and reading back, the
utherium growth family growing in the depths and in the puff mushroom forest and never the
Overworld, and the smog vent family
building vents in the smog spires and never the Overworld, the ice pillar family hanging
packed ice in the frostfields and never the Overworld, and the glitterkelp family growing kelp
in the icy sea and never the Overworld.
Evidence: `ports/_shared/evidence/undergarden-e2e/` and the mirrored hosted logs under
`ports/_shared/evidence/github-actions-probes/undergarden/`.

## Licence

MIT (rank 0), read from the jar's `META-INF/neoforge.mods.toml` and from the `LICENSE` at the
source commit that produced it (branch `1.21` @ `6d7f02de`, `Copyright (c) 2019 quek`). Local-only
until the maintainer approves publishing. `LICENSE` and `LICENSE-NOTICE.md` record the provenance.
