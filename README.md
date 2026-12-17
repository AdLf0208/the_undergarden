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
- Answers its **multi-noise table** for eight of the mod's biomes
  (`forgotten_field`, `ancient_sea`, `dead_sea`, `barren_abyss`, `dense_forest`,
  `smogstem_forest`, `depths`, `indigo_mushroom_bog`) through the registrar's own `Points` biome
  source, so the table is data, not a rewrite.
- Carries 37 blocks with their blockstates, models, textures, loot tables, lang and tags: the
  surface blocks, the **ore family** (15 ores plus `tremblecrust`, with their 10 ore features) and
  the **patch family** (five mushrooms, depthrock pebbles and the ditchbulb plant, with their
  patch features reshaped into 26.3 placement modifiers). The ditchbulb's growth and the
  pebbles' support are the port's own block behaviour.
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
  `undergarden:bog_delta` into `indigo_mushroom_bog` at its step 4 (`count_on_every_layer 40`).
- Adds **`/undergarden status`** and **`/undergarden climate …`**, which answer the registered
  level id, the biome and row counts, and one seed-independent cell per row.

## What it does not do (recorded in `notes.md`)

The other 12 biomes, every mob, the Java chunk generator (`undergarden:noise`), the Java carver,
the three `undergarden:bigger_jigsaw` structures, trees, crops, progression and the custom
`effects` id. A Java type the game cannot express is a stated gap, never a vanilla substitute.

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
column, one of the eight carried biomes at the sample cell, `/undergarden status|climate`
answering, the carried structure placing its smogstem pieces, the ores generating in the
Undergarden and not in the Overworld, the patch family generating, placing, reading back,
growing and dropping, the boulder family generating in its biome and never in a depth-band
control, and the delta family filling the bog with `virulent_mix` and never the Overworld.
Evidence: `ports/_shared/evidence/undergarden-e2e/` and the mirrored hosted logs under
`ports/_shared/evidence/github-actions-probes/undergarden/`.

## Licence

MIT (rank 0), read from the jar's `META-INF/neoforge.mods.toml` and from the `LICENSE` at the
source commit that produced it (branch `1.21` @ `6d7f02de`, `Copyright (c) 2019 quek`). Local-only
until the maintainer approves publishing. `LICENSE` and `LICENSE-NOTICE.md` record the provenance.
