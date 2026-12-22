#!/usr/bin/env python3
"""Carry this slice's content out of The Undergarden 0.9.6's jar into the package.

The jar is the artefact. Everything this script writes is either a byte-for-byte copy of a jar
file or a conversion of one, and the conversion is the code below, so a reviewer can re-derive
every byte and audit a change. `--check` recomputes the whole mapping in memory and compares it
with the files on disk, which is the package's carry proof; `--write-manifest` records the
result as `carry-manifest.json`.

    python3 tools/carry.py --check
    python3 tools/carry.py --write-manifest

Two conversions beside the plain copies, both from vanilla 26.3's own data:

* 1.21.1 loot tables become 26.3's shape (a `condition` type tag instead of a `condition` name,
  `minecraft:tool/can_silk_touch` for the silk-touch predicate), exactly as the pin's
  `horizon-port-pack/src/carry.rs::upgrade_loot` does it.
* 1.21.1 worldgen JSON becomes 26.3's: `surface_rule` splits out into a `worldgen/material_rule`
  entry with block-id `result_state`s, `aquifers_enabled` becomes the absent `aquifers` object,
  `configured_feature`/`configured_carver` are 26.3's `feature`/`carver`, density-function
  arguments become `input`/`left`/`right`, `shifted_noise` becomes `noise`, the interpolator's
  cell sizes become explicit, and a biome's `effects.sky_color`/`fog_color` become the
  `minecraft:visual/*` attributes (the shape 26.3's own `worldgen/biome/plains.json` uses).
"""

from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import os
import re
import sys
import zipfile
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
JAR = (
    PORT.parent
    / "_shared"
    / "licence-cache"
    / "The_Undergarden-1.21.1-0.9.6.jar"
)
NAMESPACE = "undergarden"

#: Where the world data the game reads becomes a server data pack. A native mod's package `data/`
#: is merged as passive content (tags, blocks), not mounted as a pack: the generator reads
#: worldgen only from packs, so `src/lib.rs::add_pack_finders` registers this directory (a
#: `pack.mcmeta` plus a `data/` tree) as an always-active, hidden `ServerData` pack. It lives
#: under `assets/` because the content preparer parses everything under the package's `data/`
#: as content (a nested `data/` tree there was read as a malformed tag); the `horizon/` registry
#: declarations stay in the package's own `data/` tree, where the registry loader reads them.
PACK_ROOT = f"assets/{NAMESPACE}/datapack"

#: The twenty biomes this slice carries, one per distinct id: the first slice's five plus
#: `dead_sea` and `barren_abyss`, whose table rows (jar rows 7, 9, 12, 13 and 15) are carried by
#: `src/runtime.rs`, `indigo_mushroom_bog` (jar row 4), the delta family's home,
#: `ink_mushroom_bog` (jar row 2) and `veil_mushroom_bog` (jar row 6), the delta family's two
#: remaining homes, `blood_mushroom_bog` (jar row 8), the droopvine family's home,
#: `gronglegrowth` (jar row 10), the delta family's fourth home (its delta fills water),
#: `smog_spires` (jar row 14), the smog vent family's home, `wigglewood_forest` (jar row 16),
#: the droopvine family's forest, `frostfields` (jar row 24),
#: the ice pillar family's home, `frosty_smogstem_forest` (jar row 22), the ice pillar and
#: boulder families' third home, `icy_sea` (jar rows 23 and 25), the glitterkelp family's sea,
#: `puff_mushroom_forest` (jar row 28), the utherium growth's second home,
#: `infected_depths` (jar row 27), the utherium growth's third home, and
#: `rogdorium_grove` (jar row 29), the table's last row and the smogstem bush's second home.
BIOMES = [
    "forgotten_field",
    "ancient_sea",
    "dead_sea",
    "barren_abyss",
    "dense_forest",
    "smogstem_forest",
    "depths",
    "indigo_mushroom_bog",
    "ink_mushroom_bog",
    "veil_mushroom_bog",
    "blood_mushroom_bog",
    "gronglegrowth",
    "smog_spires",
    "wigglewood_forest",
    "frostfields",
    "frosty_smogstem_forest",
    "icy_sea",
    "puff_mushroom_forest",
    "infected_depths",
    "rogdorium_grove",
]

#: The jar's ore placed features, one per ore family (configured and placed share the id). Every
#: carried biome lists them in decoration step 6; `depths` lists only `utherium_ore`.
ORE_FEATURES = [
    "coal_ore",
    "deepsoil_ore",
    "sediment_ore",
    "shiverstone_ore",
    "iron_ore",
    "gold_ore",
    "diamond_ore",
    "cloggrum_ore",
    "utherium_ore",
    "regalium_ore",
    # The two the frosty smogstem forest lists and the ten above did not cover: ice_ore is a
    # vanilla ore replacing base stone with packed ice, froststeel_ore places the froststeel ore.
    "ice_ore",
    "froststeel_ore",
]

#: The mod's block tags the ore targets name, filtered to the carried blocks.
ORE_TAGS = [
    "base_stone_undergarden",
    "depthrock_ore_replaceables",
    "dreadrock_ore_replaceables",
    "shiverstone_ore_replaceables",
    "tremblecrust_ore_replaceables",
]

#: The blocks the carried surfaces and the one carried feature place, with the declaration that
#: reproduces the jar's class: `template` is the vanilla block of the same class, and every
#: `properties` value is the Java block's own (`UGBlocks.java`, read from the upstream repository
#: at d901b87 and unchanged for these blocks since 0.9.6).
BLOCKS = {
    # strength(1.5F, 6.0F), SoundType.BASALT, requiresCorrectToolForDrops
    "depthrock": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "requires_tool": True,
            "sounds": "minecraft:basalt",
        },
    },
    # strength(3.5F, 12F), SoundType.NETHER_BRICKS, requiresCorrectToolForDrops, friction(0.98F)
    "shiverstone": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 3.5,
            "explosion_resistance": 12.0,
            "requires_tool": True,
            "friction": 0.98,
            "sounds": "minecraft:nether_bricks",
        },
    },
    # strength(0.5F), SoundType.SAND; a plain Block, so dirt's template keeps it from falling as
    # the sand template's FallingBlock would
    "sediment": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:sand"},
    },
    # ofFullCopy(Blocks.DIRT)
    "deepsoil": {"template": "minecraft:dirt", "properties": {}},
    # ofFullCopy(deepsoil)
    "coarse_deepsoil": {"template": "minecraft:coarse_dirt", "properties": {}},
    # SpreadingSnowyDirtBlock over ofFullCopy(GRASS_BLOCK): grass_block's own class and `snowy`
    "deepturf_block": {"template": "minecraft:grass_block", "properties": {}},
    # BasicDeepturfBlock, strength(0.6F), SoundType.GRASS
    "ashen_deepturf_block": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.6, "explosion_resistance": 0.6, "sounds": "minecraft:short_grass"},
    },
    # the same class and properties, in the frozen colour
    "frozen_deepturf_block": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.6, "explosion_resistance": 0.6, "sounds": "minecraft:short_grass"},
    },
    # strength(3.0F, 12.0F), the mod's own SoundType.DREADROCK
    "dreadrock": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 12.0,
            "requires_tool": True,
            "sounds": "minecraft:deepslate",
        },
    },
    # TallDeepturfBlock extends VegetationBlock (short_grass's own class) with a 12x13x12 box
    "deepturf": {
        "template": "minecraft:short_grass",
        "properties": {},
        "shapes": {"default": [[0.125, 0.0, 0.125, 0.875, 0.8125, 0.875]]},
    },
    # The four blocks the one carried structure's templates are built from.
    # Block with ofFullCopy(Blocks.OAK_PLANKS)
    "smogstem_planks": {"template": "minecraft:oak_planks", "properties": {}},
    # RotatedPillarBlock, strength(2.0F), SoundType.WOOD, ignitedByLava
    "stripped_smogstem_log": {"template": "minecraft:oak_log", "properties": {}},
    # FenceBlock with ofFullCopy(Blocks.OAK_FENCE)
    "smogstem_fence": {"template": "minecraft:oak_fence", "properties": {}},
    # CloggrumLanternBlock is a FaceAttachedHorizontalDirectionalBlock with `face`/`facing` and a
    # wall form; the vanilla lantern is the closest template (floor and ceiling, waterlogged), so
    # the jar's blockstate is replaced by one over the template's states.
    "cloggrum_lantern": {"template": "minecraft:lantern", "properties": {}},
    # The blocks the ore features place (the next slice's family). Every ore is a
    # DropExperienceBlock over ofFullCopy(its host stone) with `strength` overridden, so the
    # template is a vanilla ore and the properties are the host stone's plus that strength.
    # depthrock ores: full copy of depthrock (1.5/6.0, BASALT, requires tool), strength(3.0, 6.0)
    "depthrock_coal_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "requires_tool": True, "sounds": "minecraft:basalt"},
    },
    "depthrock_iron_ore": {
        "template": "minecraft:iron_ore",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "requires_tool": True, "sounds": "minecraft:basalt"},
    },
    "depthrock_gold_ore": {
        "template": "minecraft:gold_ore",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "requires_tool": True, "sounds": "minecraft:basalt"},
    },
    "depthrock_diamond_ore": {
        "template": "minecraft:diamond_ore",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "requires_tool": True, "sounds": "minecraft:basalt"},
    },
    "depthrock_cloggrum_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "requires_tool": True, "sounds": "minecraft:basalt"},
    },
    "depthrock_utherium_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "requires_tool": True, "sounds": "minecraft:basalt"},
    },
    "depthrock_regalium_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "requires_tool": True, "sounds": "minecraft:basalt"},
    },
    # shiverstone ores: full copy of shiverstone (3.5/12.0, NETHER_BRICKS, friction 0.98),
    # strength(4.5, 12.0)
    "shiverstone_coal_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 4.5, "explosion_resistance": 12.0, "requires_tool": True, "friction": 0.98, "sounds": "minecraft:nether_bricks"},
    },
    "shiverstone_iron_ore": {
        "template": "minecraft:iron_ore",
        "properties": {"hardness": 4.5, "explosion_resistance": 12.0, "requires_tool": True, "friction": 0.98, "sounds": "minecraft:nether_bricks"},
    },
    "shiverstone_diamond_ore": {
        "template": "minecraft:diamond_ore",
        "properties": {"hardness": 4.5, "explosion_resistance": 12.0, "requires_tool": True, "friction": 0.98, "sounds": "minecraft:nether_bricks"},
    },
    "shiverstone_cloggrum_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 4.5, "explosion_resistance": 12.0, "requires_tool": True, "friction": 0.98, "sounds": "minecraft:nether_bricks"},
    },
    "shiverstone_utherium_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 4.5, "explosion_resistance": 12.0, "requires_tool": True, "friction": 0.98, "sounds": "minecraft:nether_bricks"},
    },
    "shiverstone_regalium_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 4.5, "explosion_resistance": 12.0, "requires_tool": True, "friction": 0.98, "sounds": "minecraft:nether_bricks"},
    },
    # tremblecrust_utherium_ore: full copy of tremblecrust (6.0/24.0, STONE), strength(7.0, 24.0)
    "tremblecrust_utherium_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 7.0, "explosion_resistance": 24.0, "requires_tool": True, "sounds": "minecraft:stone"},
    },
    # dreadrock_utherium_ore: DreadrockOreBlock (DropExperienceBlock + Dreadrock), full copy of
    # dreadrock (3.0/12.0, DREADROCK), strength(4.5, 12.0). The Dreadrock destroy-progress tweak is
    # a recorded gap; the template is the plain DropExperienceBlock.
    "dreadrock_utherium_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 4.5, "explosion_resistance": 12.0, "requires_tool": True, "sounds": "minecraft:deepslate"},
    },
    # tremblecrust: plain Block, strength(6.0, 24.0), STONE sound; carried because utherium_ore's
    # fourth target replaces it and the target tag names it.
    "tremblecrust": {
        "template": "minecraft:stone",
        "properties": {"hardness": 6.0, "explosion_resistance": 24.0, "requires_tool": True, "sounds": "minecraft:stone"},
    },
    # shiverstone_froststeel_ore: DropExperienceBlock(ConstantInt.of(0)) over ofFullCopy(shiverstone)
    # with strength(4.5F, 12.0F) and requiresCorrectToolForDrops (UGBlocks.java:113 at 6d7f02de),
    # so the host stone's friction and sound ride along like the other shiverstone ores.
    "shiverstone_froststeel_ore": {
        "template": "minecraft:coal_ore",
        "properties": {"hardness": 4.5, "explosion_resistance": 12.0, "requires_tool": True, "friction": 0.98, "sounds": "minecraft:nether_bricks"},
    },
    # --- the patch family -----------------------------------------------------------------
    # UGMushroomBlock extends MushroomBlock: vanilla's own mushroom class. noCollission,
    # instabreak, GRASS sound; random ticks are switched OFF because the mod's huge-mushroom
    # features are not carried and vanilla's huge brown mushroom would be the wrong content
    # (recorded gap: the mod's own growth).
    "blood_mushroom": {
        "template": "minecraft:brown_mushroom",
        "properties": {"sounds": "minecraft:short_grass", "random_ticks": False},
        "shapes": {"default": [[0.125, 0.0, 0.125, 0.875, 0.75, 0.875]]},
    },
    "indigo_mushroom": {
        "template": "minecraft:brown_mushroom",
        "properties": {"sounds": "minecraft:short_grass", "random_ticks": False},
        "shapes": {"default": [[0.125, 0.0, 0.125, 0.875, 0.75, 0.875]]},
    },
    "ink_mushroom": {
        "template": "minecraft:brown_mushroom",
        "properties": {"sounds": "minecraft:short_grass", "random_ticks": False},
        "shapes": {"default": [[0.125, 0.0, 0.125, 0.875, 0.75, 0.875]]},
    },
    "veil_mushroom": {
        "template": "minecraft:brown_mushroom",
        "properties": {"sounds": "minecraft:short_grass", "random_ticks": False},
        "shapes": {"default": [[0.125, 0.0, 0.125, 0.875, 0.75, 0.875]]},
    },
    "puff_mushroom": {
        "template": "minecraft:brown_mushroom",
        "properties": {"sounds": "minecraft:short_grass", "random_ticks": False},
        "shapes": {"default": [[0.125, 0.0, 0.125, 0.875, 0.75, 0.875]]},
    },
    # DepthrockPebblesBlock extends Block: pebbles 1..2, instabreak, BASALT sound, no occlusion
    # or collision, shape 16x5x16. Stone is the plain-Block template; the `pebbles` property is
    # the block's own, and src/blocks.rs answers the survival a plain Block does not have.
    "depthrock_pebbles": {
        "template": "minecraft:stone",
        "properties": {"hardness": 0.0, "sounds": "minecraft:basalt", "random_ticks": False},
        "state_properties": {"pebbles": {"type": "enum", "values": ["1", "2"]}},
        "default_state": {"pebbles": "1"},
        "shapes": {"default": [[0.0, 0.0, 0.0, 1.0, 0.3125, 1.0]]},
    },
    # DitchbulbBlock extends BushBlock (BonemealableBlock): age 0..1, random ticks while
    # ungrown, light 6 at age 1. short_grass is the VegetationBlock template; the age property
    # is the block's own and src/blocks.rs grows it.
    "ditchbulb_plant": {
        "template": "minecraft:short_grass",
        "properties": {
            "hardness": 0.0,
            "sounds": "minecraft:short_grass",
            "random_ticks": {"property": "age", "values": ["0"]},
        },
        "state_properties": {"age": {"type": "enum", "values": ["0", "1"]}},
        "default_state": {"age": "0"},
        "state_light": {"properties": ["age"], "values": {"1": 6}, "default": 0},
        "shapes": {"default": [[0.3125, 0.0, 0.3125, 0.6875, 0.625, 0.6875]]},
        "item": False,
        "block_item": "undergarden:ditchbulb",
        "pick_item": "undergarden:ditchbulb",
    },
    # The 0.2.21 patch plants. Each class is read from the upstream repository (branch 1.21):
    # ShimmerweedBlock extends BushBlock (short_grass's class), ofFullCopy(SHORT_GRASS) with
    # light 12 and shape 2..14 x 0..13 x 2..14; its bonemeal grows the tall shimmerweed (a part).
    "shimmerweed": {
        "template": "minecraft:short_grass",
        "properties": {"light": 12},
        "shapes": {"default": [[0.125, 0.0, 0.125, 0.875, 0.8125, 0.875]]},
    },
    # TallShimmerweedBlock extends DoublePlantBlock, ofFullCopy(TALL_GRASS) with light 14.
    "tall_shimmerweed": {
        "template": "minecraft:tall_grass",
        "properties": {"light": 14},
    },
    # UGFlowerBlock extends FlowerBlock, ofFullCopy(POPPY) / ofFullCopy(CORNFLOWER).
    "amorous_bristle": {"template": "minecraft:poppy", "properties": {}},
    "miserabell": {"template": "minecraft:cornflower", "properties": {}},
    # UnderbeanBushBlock extends BushBlock with `age` 0..3 (sweet berry bush's own property and
    # full-copy properties), the baby shape at age 0 and the normal one above; its growth and
    # bonemeal are the port's part, its right-click harvest a recorded gap. BushBlock keeps it
    # from being the sweet berry template, whose harvest would give the wrong item.
    "underbean_bush": {
        "template": "minecraft:short_grass",
        "properties": {"random_ticks": {"property": "age", "values": ["0", "1", "2"]}},
        "state_properties": {"age": {"type": "enum", "values": ["0", "1", "2", "3"]}},
        "default_state": {"age": "0"},
        "shapes": {
            "properties": ["age"],
            "values": {"0": [[0.3125, 0.0, 0.3125, 0.6875, 0.625, 0.6875]]},
            "default": [[0.125, 0.0, 0.125, 0.875, 0.75, 0.875]],
        },
        "item": False,
        "block_item": "undergarden:underbeans",
    },
    # DroopvineBlock extends GrowingPlantHeadBlock(Direction.DOWN): the `glowy` property, age
    # 17..25 drawn by the feature, light 10 when glowy. weeping_vines is the vanilla head that
    # hangs down and owns `age` 0..25; `glowy` is the block's own, and `growing_plant` pairs it
    # with the body so both get the right survival check.
    "droopvine": {
        "template": "minecraft:weeping_vines",
        "properties": {"hardness": 0.1, "sounds": "minecraft:cave_vines"},
        "growing_plant": {
            "head": "undergarden:droopvine",
            "body": "undergarden:droopvine_plant",
            "direction": "down",
        },
        "state_properties": {"glowy": {"type": "boolean"}},
        "default_state": {"glowy": "false"},
        "state_light": {"properties": ["glowy"], "values": {"true": 10}, "default": 0},
        "shapes": {"default": [[0.25, 0.3125, 0.25, 0.75, 1.0, 0.75]]},
        "item": False,
        "block_item": "undergarden:droopvine_item",
        "pick_item": "undergarden:droopvine_item",
    },
    # DroopvinePlantBlock extends GrowingPlantBodyBlock(Direction.DOWN), the same `glowy` and light.
    "droopvine_plant": {
        "template": "minecraft:weeping_vines_plant",
        "properties": {"hardness": 0.1, "sounds": "minecraft:cave_vines"},
        "state_properties": {"glowy": {"type": "boolean"}},
        "default_state": {"glowy": "false"},
        "state_light": {"properties": ["glowy"], "values": {"true": 10}, "default": 0},
        "shapes": {"default": [[0.0625, 0.0, 0.0625, 0.9375, 1.0, 0.9375]]},
        "item": False,
    },
    # GlitterkelpBlock extends KelpBlock over ofFullCopy(Blocks.KELP).lightLevel(10): the kelp
    # head with its age 0..25. `growing_plant` pairs it with the body so both get the family's
    # survival check, and `kelp: true` is the refusal of `cannot_support_kelp` supports.
    "glitterkelp": {
        "template": "minecraft:kelp",
        "properties": {"light": 10},
        "growing_plant": {
            "head": "undergarden:glitterkelp",
            "body": "undergarden:glitterkelp_plant",
            "direction": "up",
            "kelp": True,
        },
    },
    # GlitterkelpPlantBlock extends KelpPlantBlock over ofFullCopy(Blocks.KELP_PLANT).lightLevel(10).
    "glitterkelp_plant": {
        "template": "minecraft:kelp_plant",
        "properties": {"light": 10},
        "item": False,
    },
    # new Block(Properties.ofFullCopy(Blocks.AMETHYST_BLOCK).mapColor(MapColor.COLOR_RED)
    #   .lightLevel(state -> 15)): a full cube that glows.
    "utherium_growth": {
        "template": "minecraft:amethyst_block",
        "properties": {"light": 15},
    },
    # SmogVentBlock extends Block over ofFullCopy(DEPTHROCK).lightLevel(10).isValidSpawn(false):
    # a full cube, hot to stand on, that pushes an upward bubble column. magma_block is the
    # vanilla full cube with the hot-floor step; the bubble column, its scheduled tick, the
    # vent's particles and its no-spawn flag are recorded gaps.
    "smog_vent": {
        "template": "minecraft:magma_block",
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "requires_tool": True,
            "sounds": "minecraft:basalt",
            "light": 10,
        },
    },
    # --- the smogstem tree family ---------------------------------------------------------
    # RotatedPillarBlock over ofFullCopy(oak log): strength(2.0F), SoundType.WOOD, ignitedByLava
    # (UGBlocks.java:210 at 6d7f02de). The template's axis is the jar's.
    "smogstem_log": {"template": "minecraft:oak_log", "properties": {}},
    "smogstem_wood": {"template": "minecraft:oak_wood", "properties": {}},
    # LeavesBlock over ofFullCopy(oak leaves): strength(0.2F), SoundType.AZALEA_LEAVES,
    # noOcclusion, randomTicks (UGBlocks.java:214). Its states are the template's, and the jar's
    # blockstate is the same single `""` variant vanilla's oak_leaves ships, so it is copied.
    "smogstem_leaves": {
        "template": "minecraft:oak_leaves",
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:azalea_leaves",
            "occludes": False,
        },
    },
    # UGSaplingBlock(UGTreeGrowers.SMOGSTEM) extends SaplingBlock (UGBlocks.java:209): the jar's
    # `stage` is the template's. Its grower is the smogstem tree, recorded blocked on the mod's
    # trunk placer, so random ticks are off and it never grows a vanilla oak on its own.
    "smogstem_sapling": {
        "template": "minecraft:oak_sapling",
        "properties": {"random_ticks": False},
    },
    # --- the gloomgourd ----------------------------------------------------------------
    # GloomgourdBlock extends PumpkinBlock (UGBlocks.java:168 at 0.9.7: mapColor COLOR_PURPLE,
    # pushReaction DESTROY, strength(1.0F), sound WOOD - the pumpkin template's own numbers).
    # The map colour is not carried (the port's convention). Its shears carve is refused by
    # src/blocks.rs: the jar carves into carved_gloomgourd and four gloomgourd_seeds, neither
    # carried, and the pumpkin template's carve would make vanilla content instead.
    "gloomgourd": {"template": "minecraft:pumpkin", "properties": {}},
    # --- the huge indigo mushroom ------------------------------------------------------
    # Both are plain Blocks (UGBlocks.java:186-187 at 0.9.7: mapColor COLOR_BLUE,
    # strength(0.2F), SoundType.WOOD). oak_planks is vanilla's plain full block with the same
    # wood sound; the strength is overridden to the jar's 0.2.
    "indigo_mushroom_cap": {
        "template": "minecraft:oak_planks",
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:oak_planks",
        },
    },
    "indigo_mushroom_stem": {
        "template": "minecraft:oak_planks",
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:oak_planks",
        },
    },
    # --- the huge puff mushroom ----------------------------------------------------------
    # PuffMushroomCapBlock extends Block (UGBlocks.java:205 at 0.9.7: mapColor COLOR_BROWN,
    # strength(0.2F), SoundType.WOOD). oak_planks is vanilla's plain full block with the same
    # wood sound; the strength is overridden to the jar's 0.2. Its fall bounce and white-smoke
    # particles are recorded gaps (a template cannot express them).
    "puff_mushroom_cap": {
        "template": "minecraft:oak_planks",
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:oak_planks",
        },
    },
    # ofFullCopy(Blocks.MUSHROOM_STEM): the vanilla stem's class and every property.
    "puff_mushroom_stem": {"template": "minecraft:mushroom_stem", "properties": {}},
}

#: Standalone items (not block items) the carried patch family names: the pebble the pebbles
#: drop and the ditchbulb the plant drops (and its item places).
ITEMS = {
    # DepthrockPebbleItem: a plain item that places the pebbles block.
    "depthrock_pebble": {"template": "minecraft:flint", "block": "depthrock_pebbles"},
    # ItemNameBlockItem of the plant.
    "ditchbulb": {"template": "minecraft:wheat_seeds", "block": "ditchbulb_plant"},
    # UnderbeanBushBlock's item is the bush's (`ItemNameBlockItem`), a food item in the jar;
    # sweet berries are vanilla's food item that places its bush, so the placement is faithful
    # and the food values are the template's (recorded).
    "underbeans": {"template": "minecraft:sweet_berries", "block": "underbean_bush"},
    # DroopfruitItem: an ItemNameBlockItem of the vine head whose use on a sign makes its text
    # glow. minecraft:vine's item is the vanilla item that places a hanging plant; the food and
    # the sign behaviour are recorded gaps.
    "droopvine_item": {"template": "minecraft:vine", "block": "droopvine"},
    # RawFroststeel: a plain Item (UGItems.java:44 at 6d7f02de), the froststeel ore's loot drop.
    # raw_iron is vanilla's plain raw-material item; without it the ore's table would name an
    # item no registry holds and drop nothing.
    "raw_froststeel": {"template": "minecraft:raw_iron"},
}

#: The mod's own block tags this carry writes into the pack (the tag loop and the ore targets),
#: so a vanilla tag's reference to one of them stays resolvable and is kept.
CARRIED_MOD_TAGS = {"mushrooms", *ORE_TAGS}

#: The blockstates whose jar form does not fit the template's states.
BLOCKSTATES = {
    # deepturf_block keeps the jar's file: grass_block's `snowy` is SpreadingSnowyDirtBlock's.
    # CloggrumLanternBlock's `face`/`facing` are its own class's states, which `minecraft:lantern`
    # does not have: the blockstate is written over the template's `hanging` and `waterlogged`,
    # and the mod's own floor and ceiling models draw it.
    "cloggrum_lantern": {
        "variants": {
            "hanging=false,waterlogged=false": {
                "model": "undergarden:block/cloggrum_lantern_floor"
            },
            "hanging=false,waterlogged=true": {
                "model": "undergarden:block/cloggrum_lantern_floor"
            },
            "hanging=true,waterlogged=false": {
                "model": "undergarden:block/cloggrum_lantern_ceiling"
            },
            "hanging=true,waterlogged=true": {
                "model": "undergarden:block/cloggrum_lantern_ceiling"
            },
        }
    },
    # The jar's `pebbles` property is declared on the stone template by the port, so the
    # blockstate keys stay the jar's; only the model names (pebble for 1, pebbles for 2) and the
    # four rotations the jar gives each variant are written out.
    "depthrock_pebbles": {
        "variants": {
            "pebbles=1": [
                {"model": "undergarden:block/depthrock_pebble"},
                {"model": "undergarden:block/depthrock_pebble", "y": 90},
                {"model": "undergarden:block/depthrock_pebble", "y": 180},
                {"model": "undergarden:block/depthrock_pebble", "y": 270},
            ],
            "pebbles=2": [
                {"model": "undergarden:block/depthrock_pebbles"},
                {"model": "undergarden:block/depthrock_pebbles", "y": 90},
                {"model": "undergarden:block/depthrock_pebbles", "y": 180},
                {"model": "undergarden:block/depthrock_pebbles", "y": 270},
            ],
        }
    },
    # The jar's `age` property is declared on the short_grass template by the port.
    "ditchbulb_plant": {
        "variants": {
            "age=0": {"model": "undergarden:block/ditchbulb_plant_ungrown"},
            "age=1": {"model": "undergarden:block/ditchbulb_plant_grown"},
        }
    },
}

#: Models carried beside the block's own (`<id>`), because a blockstate names them.
EXTRA_MODELS = {
    "deepturf_block": ["deepturf_block_snowy"],
    "stripped_smogstem_log": ["stripped_smogstem_log_horizontal"],
    "smogstem_fence": ["smogstem_fence_post", "smogstem_fence_side"],
    "cloggrum_lantern": ["cloggrum_lantern_floor", "cloggrum_lantern_ceiling"],
    "depthrock_pebbles": ["depthrock_pebble"],
    "ditchbulb_plant": ["ditchbulb_plant_grown", "ditchbulb_plant_ungrown", "cross_emissive"],
    "droopvine": ["droopvine_glowy"],
    "droopvine_plant": ["droopvine_plant_glowy"],
    "smogstem_log": ["smogstem_log_horizontal"],
    "smogstem_wood": ["smogstem_wood_horizontal"],
    "tall_shimmerweed": ["tall_shimmerweed_bottom", "tall_shimmerweed_top"],
    "underbean_bush": [
        "underbean_bush_0",
        "underbean_bush_1",
        "underbean_bush_2",
        "underbean_bush_3",
    ],
}

#: The one state with properties the jar's material rule names, and its template's default
#: (`minecraft:grass_block`, whose `snowy=false` is the blockstate's first variant).
DEFAULT_STATES = {
    "undergarden:deepturf_block": {"snowy": "false"},
}

#: The patch family: every configured feature the carried biomes list, and the block its
#: `random_patch` inner `simple_block` places. 26.3 has no `minecraft:random_patch` feature type
#: (gap 5), so each is carried as the inner block and the spreading moves to placement modifiers.
PATCHES = {
    "deepturf_patch": "deepturf",
    "blood_mushroom_patch": "blood_mushroom",
    "indigo_mushroom_patch": "indigo_mushroom",
    "ink_mushroom_patch": "ink_mushroom",
    "veil_mushroom_patch": "veil_mushroom",
    "puff_mushroom_patch": "puff_mushroom",
    "depthrock_pebble_patch": "depthrock_pebbles",
    "ditchbulb_patch": "ditchbulb_plant",
    # The 0.2.21 families: the remaining patch plants the carried biomes list.
    "shimmerweed_patch": "shimmerweed",
    "tall_shimmerweed_patch": "tall_shimmerweed",
    "amorous_bristle_patch": "amorous_bristle",
    "miserabell_patch": "miserabell",
    "underbean_bush_patch": "underbean_bush",
    # The 0.2.22 family: the gourd patch, a random_patch whose inner predicate (air above,
    # deepturf below) rides the placed half after the offset.
    "gloomgourd_patch": "gloomgourd",
}

#: Every placed patch feature carried, and the configured feature it places. `ditchbulb_patch_sparse`
#: is the jar's second placed file over the same configured `ditchbulb_patch`.
PLACED_PATCHES = {name: name for name in PATCHES}
PLACED_PATCHES["ditchbulb_patch_sparse"] = "ditchbulb_patch"

#: The two boulder features (the jar's `UGBlockBlobFeature`), a mod feature type this port
#: registers as `undergarden:boulder`, so their JSONs are carried and decoded by the port's own
#: schema.
BOULDER_FEATURES = ["depthrock_rock", "shiverstone_rock"]

#: The delta features (the jar's `UGDeltaFeature`), a mod feature type this port registers as
#: `undergarden:delta`, carried through the port's schema (ids and inclusive bounds):
#: `bog_delta` fills virulent mix in the mushroom bogs, `gronglegrowth_delta` fills water in the
#: gronglegrowth with a sediment rim.
DELTA_FEATURES = ["bog_delta", "gronglegrowth_delta"]

#: The utherium growth features the carried biomes list at decoration step 4 (the jar's
#: `UtheriumCrystalFeature`), carried through the port's own config schema: the two the depths
#: and the puff mushroom forest list, and `utherium_growth_extra`, which the infected depths
#: lists beside `ceiling_utherium_growth`.
UTHERIUM_FEATURES = ["utherium_growth", "ceiling_utherium_growth", "utherium_growth_extra"]

#: The smog vent feature the carried `smog_spires` lists at decoration step 2 (the jar's
#: `SmogVentFeature`), carried through the port's own feature type with an empty config.
SMOG_VENT_FEATURES = ["smog_vent"]

#: The ice pillar feature the carried `frostfields` lists at decoration step 2 (the jar's
#: `IcePillarFeature`, which hangs vanilla packed ice from a ceiling), carried through the port's
#: own feature type with an empty config.
ICE_PILLAR_FEATURES = ["ice_pillar"]

#: The glitterkelp feature the carried `icy_sea` lists at decoration step 9 (the jar's
#: `GlitterkelpFeature`), carried through the port's own feature type with an empty config.
GLITTERKELP_FEATURES = ["glitterkelp"]

#: Its placed half, which is already 26.3's shape (`noise_based_count` + `in_square` +
#: `height_range` + `biome`). The biome lists the placed id, so that is what the filter keeps.
GLITTERKELP_PLACED = ["glitterkelp_patch"]

#: The droopvine feature the carried bogs and forests list at decoration step 9 (the jar's
#: `DroopvineFeature`), carried through the port's own feature type with an empty config.
DROOPVINE_FEATURES = ["droopvine"]

#: Its placed half, already 26.3's shape (`count` + `in_square` + `height_range` + `biome`).
DROOPVINE_PLACED = ["droopvine_patch"]

#: The smogstem bush, the family's vanilla-placer half: `minecraft:tree` with a straight trunk and
#: a bush foliage placer. The two big smogstem trees name the mod's own
#: `undergarden:smogstem_trunk_placer` (a tapered trunk), which the pin's tree decoder does not
#: read (its trunk placer set is `minecraft:*` only) and the SDK has no trunk-placer registrar
#: for: recorded blocked in notes.md, never substituted with a vanilla placer.
SMOGSTEM_BUSH = ["smogstem_bush"]

#: The huge indigo mushroom: vanilla's `huge_brown_mushroom` decoder with the mod's own cap and
#: stem providers. Its placed halves are listed by `indigo_mushroom_bog` (`count_on_every_layer
#: 8`) and `smogstem_forest` (`count_on_every_layer 1`). 26.3's decoder requires a
#: `can_place_on` predicate (`crates/horizon-world/src/worldgen/vegetation.rs:427-432`) that
#: 1.21.1's config has no field for; `huge_mushroom_feature` derives it from the mod's own
#: canSurvive.
HUGE_MUSHROOM_FEATURES = ["huge_indigo_mushroom"]
HUGE_MUSHROOM_PLACED = ["huge_indigo_mushroom", "huge_indigo_mushroom_smogstem_forest"]

#: The huge puff mushroom: vanilla's `minecraft:tree` with vanilla placers only (a cherry trunk
#: placer, a fancy foliage placer, a two-layer size), listed by `puff_mushroom_forest`
#: (`count_on_every_layer 8`) and by `depths` (the sparse half). No mod type is involved, so
#: both halves are carried as data.
HUGE_PUFF_MUSHROOM = ["huge_puff_mushroom"]
HUGE_PUFF_MUSHROOM_PLACED = ["huge_puff_mushroom", "huge_puff_mushroom_sparse"]


#: The world fluid the bog's delta fills. The jar's `VirulentMixFluid` is a fluid of its own with
#: a bucket and a virulence effect; the content API lets a mod declare a world fluid that is
#: water's behaviour under its own id (no custom fluid class), so that is what is carried, with
#: the jar's still texture. The bucket and the effect are recorded gaps.
FLUIDS = {
    "virulent_mix": {
        "sprite": "undergarden:fluid/virulent_mix_still",
        "world": {"bucket": False},
    },
}

#: Every placed feature id a carried biome keeps: the patches, the ores, the boulders, the
#: deltas, the utherium growths, the smog vents, the ice pillars, the glitterkelp, the
#: droopvine and the smogstem bush.
CARRIED_FEATURE_IDS = {
    f"{NAMESPACE}:{name}"
    for name in [
        *PLACED_PATCHES,
        *ORE_FEATURES,
        *BOULDER_FEATURES,
        *DELTA_FEATURES,
        *UTHERIUM_FEATURES,
        *SMOG_VENT_FEATURES,
        *ICE_PILLAR_FEATURES,
        *GLITTERKELP_PLACED,
        *DROOPVINE_PLACED,
        *SMOGSTEM_BUSH,
        *HUGE_MUSHROOM_PLACED,
        *HUGE_PUFF_MUSHROOM_PLACED,
    ]
}


def fail(message: str) -> None:
    print(f"carry: {message}", file=sys.stderr)
    raise SystemExit(1)


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def colour(rgb: int) -> str:
    return f"#{rgb:06x}"


def read_json(data: bytes) -> object:
    return json.loads(data.decode("utf-8"))


def dump(value: object) -> bytes:
    """The deterministic JSON this package writes: two-space indent, sorted keys, a final newline."""
    return (json.dumps(value, indent=2, sort_keys=True) + "\n").encode("utf-8")


# --- loot ---------------------------------------------------------------------------


def upgrade_loot(value: object) -> object:
    """One 1.21.1 loot value in 26.3's shape, as the pin's `upgrade_loot` does it."""
    if isinstance(value, list):
        return [upgrade_loot(item) for item in value]
    if not isinstance(value, dict):
        return value
    out = {}
    for key, item in value.items():
        if key == "conditions":
            terms = [upgrade_condition(term) for term in item]
            out["condition"] = terms[0] if len(terms) == 1 else {
                "type": "minecraft:all_of",
                "terms": terms,
            }
        elif key == "functions":
            out["modifier"] = [upgrade_function(function) for function in item]
        elif key == "rolls" or key == "bonus_rolls":
            out[key] = type_number(item)
        elif key == "condition":
            out[key] = upgrade_condition(item)
        else:
            out[key] = upgrade_loot(item)
    return out


def upgrade_function(function: object) -> object:
    """One 1.21.1 item function as 26.3's item modifier: its kind moves to `type`.

    1.21.1 wrote `{"function": "minecraft:apply_bonus", …}`; 26.3 dispatches on `type`
    (`{"type": "minecraft:apply_bonus", …}`) and refuses an entry without it.
    """
    if not isinstance(function, dict):
        return function
    out = {}
    for key, item in function.items():
        if key == "function":
            out["type"] = item
        else:
            out[key] = upgrade_loot(item)
    return out


def type_number(value: object) -> object:
    """A number provider with its `type`, which 26.3 dispatches on and 1.21.1 inferred."""
    if not isinstance(value, dict):
        return value
    out = dict(value)
    if "type" not in out and "min" in out and "max" in out:
        out["type"] = "minecraft:uniform"
    return out


def upgrade_condition(condition: object) -> object:
    if not isinstance(condition, dict):
        return condition
    out = dict(condition)
    if "condition" in out and "type" not in out:
        out["type"] = out.pop("condition")
    for key in ("term",):
        if key in out:
            out[key] = upgrade_condition(out[key])
    if "terms" in out:
        out["terms"] = [upgrade_condition(term) for term in out["terms"]]
    if out.get("type") == "minecraft:match_tool" and silk_touch(out.get("predicate")):
        return "minecraft:tool/can_silk_touch"
    return out


def silk_touch(predicate: object) -> bool:
    if not isinstance(predicate, dict) or list(predicate) != ["predicates"]:
        return False
    inner = predicate["predicates"]
    if not isinstance(inner, dict) or list(inner) != ["minecraft:enchantments"]:
        return False
    list_ = inner["minecraft:enchantments"]
    if not isinstance(list_, list) or len(list_) != 1:
        return False
    entry = list_[0]
    return (
        entry.get("enchantments") == "minecraft:silk_touch"
        and entry.get("levels", {}).get("min", 1) <= 1
        and "max" not in entry.get("levels", {})
    )


# --- worldgen -----------------------------------------------------------------------


def density(node: object) -> object:
    """One 1.21.1 density function in 26.3's shape."""
    if isinstance(node, (int, float)):
        return node
    if isinstance(node, str):
        return node
    if not isinstance(node, dict):
        fail(f"density function {node!r} is not a function")
    kind = node["type"]
    if kind == "minecraft:y_clamped_gradient":
        low, high = sorted((node["from_value"], node["to_value"]))
        return {
            "type": "minecraft:clamp",
            "min": low,
            "max": high,
            "input": {
                "type": "minecraft:gradient",
                "axis": "y",
                "from_coordinate": node["from_y"],
                "from_value": node["from_value"],
                "to_coordinate": node["to_y"],
                "to_value": node["to_value"],
            },
        }
    out: dict[str, object] = {"type": kind}
    for key, value in node.items():
        if key == "type":
            continue
        if key == "argument":
            out["input"] = density(value)
        elif key == "argument1":
            out["left"] = density(value)
        elif key == "argument2":
            out["right"] = density(value)
        elif key == "shift_y":
            continue  # 26.3's shifted noise has no vertical shift
        elif key == "shifted_noise":
            out["type"] = "minecraft:noise"
            out["noise"] = value
        elif kind == "minecraft:shifted_noise" and key == "noise":
            out["noise"] = value
        elif key in ("when_in_range", "when_out_of_range", "input"):
            if isinstance(value, (dict, int, float)) and not isinstance(value, bool):
                out[key] = density(value)
            else:
                out[key] = value
        else:
            out[key] = value
    if kind == "minecraft:shifted_noise" or out.get("type") == "minecraft:noise":
        out["type"] = "minecraft:noise"
    if kind == "minecraft:interpolated":
        # 1.21.1 read the cell size from the noise settings' size_horizontal/size_vertical,
        # here 2 and 2; 26.3 writes it out, and vanilla's own 4/8 for the Nether's 1/2 fix the
        # relation cell = 2^(size + 1).
        out["cell_size_xz"] = 8
        out["cell_size_y"] = 8
    return out


def noise_settings(source: dict) -> dict:
    """The jar's noise settings as a 26.3 entry, its surface rule split out."""
    router = source["noise_router"]
    return {
        "noise": {"height": source["noise"]["height"], "min_y": source["noise"]["min_y"]},
        "default_block": source["default_block"]["Name"],
        "default_fluid": source["default_fluid"]["Name"],
        "sea_level": source["sea_level"],
        "disable_mob_generation": source["disable_mob_generation"],
        "legacy_random_source": source["legacy_random_source"],
        # `aquifers_enabled: false` is 26.3's absent `aquifers` object.
        "material_rule": f"{NAMESPACE}:{NAMESPACE}",
        "noise_router": {
            "chunk_surface_level": 0.0,
            "continents": router["continents"],
            "depth": density(router["depth"]),
            "erosion": router["erosion"],
            "final_density": density(router["final_density"]),
            "ridges": router["ridges"],
            "temperature": density(router["temperature"]),
            "vegetation": density(router["vegetation"]),
        },
        "spawn_target": [],
    }


def carried_biome_ids() -> list[str]:
    return [f"{NAMESPACE}:{biome}" for biome in BIOMES]


def material_rule(source: dict) -> dict:
    """The jar's surface rule as a 26.3 `material_rule` entry, trimmed to the carried biomes."""
    return rule(source["surface_rule"])


def rule(node: object) -> object:
    if isinstance(node, str):
        return node
    if not isinstance(node, dict):
        fail(f"material rule {node!r} is not a rule")
    kind = node["type"]
    if kind == "minecraft:condition":
        condition = node["if_true"]
        if isinstance(condition, dict) and condition.get("type") == "minecraft:biome":
            kept = [biome for biome in condition["biome_is"] if biome in carried_biome_ids()]
            if not kept:
                return None  # a branch for a biome this slice does not carry
            condition = dict(condition, biome_is=kept)
        return {
            "type": "minecraft:condition",
            "if_true": condition if isinstance(condition, str) else condition,
            "then_run": rule(node["then_run"]),
        }
    if kind == "minecraft:sequence":
        steps = [rule(step) for step in node["sequence"]]
        return {"type": "minecraft:sequence", "sequence": [step for step in steps if step is not None]}
    if kind == "minecraft:block":
        state = node["result_state"]
        name = state["Name"]
        properties = state.get("Properties", {})
        # 26.3 writes a bare block id; a state with non-default properties has no spelling there,
        # so only the template's own default is carried (grass_block's is `snowy=false`).
        if properties and DEFAULT_STATES.get(name) != properties:
            fail(f"surface state {state!r} is not the template's default state")
        return {"type": "minecraft:block", "result_state": name}
    # not, stone_depth, vertical_gradient, y_above and noise_threshold are already 26.3's shape
    return node


def biome(source: dict, name: str) -> dict:
    """One 1.21.1 biome as 26.3's entry: colours in attributes, no mobs, carried features only."""
    effects = source.get("effects", {})
    features: list[list[str]] = [[] for _ in range(11)]
    for slot, entries in enumerate(source.get("features") or []):
        kept = [entry for entry in entries if entry in CARRIED_FEATURE_IDS]
        if kept and slot < len(features):
            features[slot] = kept
    attributes = {
        "minecraft:visual/sky_color": colour(effects["sky_color"]),
        "minecraft:visual/fog_color": colour(effects["fog_color"]),
        "minecraft:visual/water_fog_color": colour(effects["water_fog_color"]),
    }
    out = {
        "temperature": source["temperature"],
        "downfall": source["downfall"],
        "has_precipitation": source["has_precipitation"],
        "effects": {
            "water_color": colour(effects["water_color"]),
            "grass_color": colour(effects["grass_color"]),
            "foliage_color": colour(effects["foliage_color"]),
        },
        "attributes": attributes,
        # The one carver this slice's biomes name is `undergarden:undergarden_cave`, whose type is
        # a Java CaveWorldCarver: recorded as a gap, not carried.
        "carvers": [],
        "features": features,
    }
    del name
    return out


def patch_inner(source: dict) -> dict:
    """The jar's patch inner feature: the `simple_block` and the placement it applies.

    `minecraft:random_patch` and `minecraft:flower` share this config shape (`feature` around
    the inner feature, plus `tries`/`xz_spread`/`y_spread`), and 26.3 has neither type.
    """
    if source.get("type") not in ("minecraft:random_patch", "minecraft:flower"):
        fail(f"patch type {source.get('type')!r} is not a random_patch or flower")
    return source["config"]["feature"]


def state_provider(source: dict) -> dict:
    """A 1.21.1 state provider as 26.3's state shorthand or `minecraft:randomized_int`.

    26.3 writes a state as `{"id": …, "properties": {…}}` and the randomized provider as
    `{"type": "minecraft:randomized_int", "source": …, "property": …, "values": …}`.
    """
    kind = source["type"]
    if kind == "minecraft:simple_state_provider":
        state = source["state"]
        out = {"id": state["Name"]}
        if state.get("Properties"):
            out["properties"] = state["Properties"]
        return out
    if kind == "minecraft:randomized_int_state_provider":
        return {
            "type": "minecraft:randomized_int",
            "source": state_provider(source["source"]),
            "property": source["property"],
            "values": source["values"],
        }
    fail(f"state provider {kind!r} is not carried")
    raise AssertionError("unreachable")


def patch_feature(source: dict) -> dict:
    """The configured half: the jar's inner `simple_block`, without its `random_patch` wrapper."""
    inner = patch_inner(source)
    feature = inner["feature"]
    if feature.get("type") != "minecraft:simple_block":
        fail(f"patch inner feature {feature.get('type')!r} is not a simple_block")
    return {
        "type": "minecraft:simple_block",
        "to_place": state_provider(feature["config"]["to_place"]),
    }


def patch_placed(source: dict, configured: dict) -> dict:
    """The placed half: the jar's origin modifiers, then `random_patch`'s own spread.

    26.3 has no `random_patch`, so its work becomes placement modifiers: `count` for the jar's
    `tries`, a trapezoid `offset` for its `xz_spread`/`y_spread`, and the inner feature's own
    predicate *after* the offset, so the predicate tests the block's real position (the 0.2.2
    carry put the offset after it).
    """
    inner = patch_inner(configured)
    xz = configured["config"]["xz_spread"]
    y = configured["config"]["y_spread"]
    placement: list[dict] = []
    for op in source.get("placement", []):
        if op.get("type") == "minecraft:biome":
            break
        placement.append(op)
    placement.append({"type": "minecraft:count", "count": configured["config"]["tries"]})
    placement.append(
        {
            "type": "minecraft:offset",
            "x": {"type": "minecraft:trapezoid", "min": -xz, "max": xz, "plateau": 0},
            "y": {"type": "minecraft:trapezoid", "min": -y, "max": y, "plateau": 0},
            "z": {"type": "minecraft:trapezoid", "min": -xz, "max": xz, "plateau": 0},
        }
    )
    placement.extend(inner.get("placement") or [])
    placement.append({"type": "minecraft:biome"})
    return {"feature": source["feature"], "placement": placement}


def ore_feature(source: dict) -> dict:
    """An ore configured feature in 26.3's shape: flattened, and a target's `state` is a string.

    1.21.1 wrapped the settings in `config` and wrote a target's state as `{"Name": id}`; 26.3
    reads them at the top level (vanilla's own `ore_coal.json`: `"type": "minecraft:ore"`,
    `"size"`, `"targets"`) and the state as the block id string (`"state": "minecraft:coal_ore"`).
    Every carried ore state is the block's default, so a state carrying properties is refused
    rather than silently dropped.
    """
    out = {"type": source["type"]}
    for key, value in source["config"].items():
        if key != "targets":
            out[key] = value
            continue
        targets = []
        for target in value:
            state = target["state"]
            if state.get("Properties"):
                fail(f"ore state {state!r} carries properties this carry does not express")
            targets.append({**target, "state": state["Name"]})
        out["targets"] = targets
    return out


def boulder_feature(source: dict) -> dict:
    """A mod-typed configured feature in 26.3's shape: its state as a block id.

    The port registers `undergarden:boulder` with a `state` field of the id kind, so the
    1.21.1 `config.state` object becomes the block id string at the top level (26.3 keeps no
    `config` wrapper, and a decoded config value is never a block state).
    """
    state = source["config"]["state"]
    if state.get("Properties"):
        fail(f"boulder state {state!r} carries properties this carry does not express")
    return {"type": source["type"], "state": state["Name"]}


def delta_feature(source: dict) -> dict:
    """A mod-typed delta configured feature in the port's schema.

    The jar's `contents`/`rim` are block states and its sizes `minecraft:uniform` int
    providers; a decoded config value is never either, so the states become block ids (the
    contents' `level=0` is the water template's default) and the providers their inclusive
    bounds - the port samples them with the same uniform draw.
    """
    config = source["config"]
    contents = config["contents"]
    rim = config["rim"]
    if contents.get("Properties") not in (None, {"level": "0"}):
        fail(f"delta contents {contents!r} carries properties this carry does not express")
    if rim.get("Properties"):
        fail(f"delta rim {rim!r} carries properties this carry does not express")
    out: dict[str, object] = {
        "type": source["type"],
        "contents": contents["Name"],
        "rim": rim["Name"],
    }
    for key, prefix in (("size", "size"), ("rim_size", "rim")):
        provider = config[key]
        if provider.get("type") != "minecraft:uniform":
            fail(f"delta {key} {provider!r} is not a uniform provider")
        out[f"{prefix}_min"] = provider["min_inclusive"]
        out[f"{prefix}_max"] = provider["max_inclusive"]
    return out


def utherium_feature(source: dict) -> dict:
    """A mod-typed utherium growth feature in the port's schema.

    The jar's config nests vanilla providers (`cluster.height`, `crystal.column_radius`, the
    bluntnesses, ...); a decoded config value is never an object with a `type`, so every
    `minecraft:uniform` provider flattens to its bounds the way the delta's sizes do. The int
    providers keep their inclusive maximum; the float ones keep their exclusive maximum, and
    the port samples them as `min + draw * (max - min)`.
    """
    config = source["config"]
    cluster = config["cluster"]
    crystal = config["crystal"]
    out: dict[str, object] = {"type": source["type"]}

    def uniform(key: str, provider: dict, bound: str) -> None:
        if provider.get("type") != "minecraft:uniform":
            fail(f"utherium {key} {provider!r} is not a uniform provider")
        out[f"{key}_min"] = provider["min_inclusive"]
        out[f"{key}_max"] = provider[bound]

    uniform("cluster_height", cluster["height"], "max_inclusive")
    uniform("cluster_reach", cluster["reach"], "max_inclusive")
    uniform("crystal_column_radius", crystal["column_radius"], "max_inclusive")
    out["crystal_search_range"] = crystal["floor_to_ceiling_search_range"]
    uniform("crystal_height_scale", crystal["height_scale"], "max_exclusive")
    out["crystal_max_radius_ratio"] = crystal["max_column_radius_to_cave_height_ratio"]
    out["crystal_min_bluntness_for_wind"] = crystal["min_bluntness_for_wind"]
    out["crystal_min_radius_for_wind"] = crystal["min_radius_for_wind"]
    uniform("crystal_stalactite_bluntness", crystal["stalactite_bluntness"], "max_exclusive")
    uniform("crystal_stalagmite_bluntness", crystal["stalagmite_bluntness"], "max_exclusive")
    out["crystal_wind_speed"] = crystal["wind_speed"]
    out["crystal_chance"] = config["crystal_chance"]
    if config.get("ceiling_crystals"):
        out["ceiling_crystals"] = True
    return out


def empty_config_feature(source: dict, family: str) -> dict:
    """A mod-typed configured feature with an empty config: only the type is kept."""
    if source.get("config"):
        fail(f"{family} config {source['config']!r} is not empty")
    return {"type": source["type"]}


def placed_state(value: object) -> object:
    """One 1.21.1 block-state object as 26.3's block-state JSON.

    1.21.1 spells a state `{"Name": id, "Properties": {...}}`; 26.3's block-state codec reads a
    block id string or `{"id": id, "properties": {...}}` (its own placed features name a
    sapling as `"minecraft:acacia_sapling"`). Property values stay strings; the game parses an
    integer property.
    """
    if not isinstance(value, dict) or "Name" not in value:
        return value
    state = {"id": value["Name"]}
    if value.get("Properties"):
        state["properties"] = value["Properties"]
    return state


def placed_survive_filter(source: dict) -> dict:
    """A jar placed feature with a `would_survive` filter in 26.3's shape.

    Every placement modifier (`count_on_every_layer`, `biome`, `block_predicate_filter`) is
    26.3's own type; only the `would_survive` state is 1.21.1's `{Name, Properties}` object form.
    Used by the smog vent and the smogstem bush.
    """
    placement = []
    for modifier in source.get("placement", []):
        predicate = modifier.get("predicate")
        if isinstance(predicate, dict) and predicate.get("type") == "minecraft:would_survive":
            modifier = {
                **modifier,
                "predicate": {**predicate, "state": placed_state(predicate.get("state"))},
            }
        placement.append(modifier)
    return {**source, "placement": placement}


def tree_provider(source: dict) -> dict:
    """A 1.21.1 tree state provider as 26.3's direct state shorthand.

    26.3's tree feature reads a state provider where a plain state is `{"id": …,
    "properties": …}` (vanilla's own oak feature), so the jar's `simple_state_provider`
    wrapper goes.
    """
    if source.get("type") != "minecraft:simple_state_provider":
        fail(f"tree provider {source.get('type')!r} is not carried")
    state = source["state"]
    out = {"id": state["Name"]}
    if state.get("Properties"):
        out["properties"] = state["Properties"]
    return out


def tree_below_trunk(config: dict) -> str:
    """26.3's `below_trunk_provider` for a 1.21.1 tree's `dirt_provider`/`force_dirt`.

    The pin's own upgrade (`horizon-port-pack/src/upgrade/features.rs::tree_soil`) writes the
    `minecraft:soil_beneath_tree` tag when the dirt provider is vanilla dirt and the tree does
    not force it; any other shape is refused here rather than guessed.
    """
    dirt = tree_provider(config["dirt_provider"])
    if config.get("force_dirt") is True or dirt != {"id": "minecraft:dirt"}:
        fail(f"tree dirt provider {dirt!r} (force_dirt={config.get('force_dirt')}) is not carried")
    return "minecraft:soil_beneath_tree"


def vanilla_tree_feature(source: dict) -> dict:
    """A jar `minecraft:tree` in 26.3's shape.

    `config` is unwrapped, the two state providers become 26.3's direct states, and 1.21.1's
    `dirt_provider`/`force_dirt` become 26.3's `below_trunk_provider`. Every placer is kept
    verbatim: the caller only reaches this for trees whose placers are all `minecraft:*`.
    """
    if source.get("type") != "minecraft:tree":
        fail(f"bush type {source.get('type')!r} is not a tree")
    config = source["config"]
    out: dict[str, object] = {"type": "minecraft:tree"}
    for key, value in config.items():
        if key in ("dirt_provider", "force_dirt"):
            continue
        out[key] = tree_provider(value) if key in ("trunk_provider", "foliage_provider") else value
    out["below_trunk_provider"] = tree_below_trunk(config)
    return out


def huge_mushroom_feature(source: dict) -> dict:
    """The jar's huge indigo mushroom in 26.3's flat shape, with a derived `can_place_on`.

    26.3 keeps no `config` wrapper, so the cap/stem providers sit at the top level and the
    1.21.1 `simple_state_provider` objects become 26.3's state shorthand. The pin's decoder
    also requires `can_place_on` (vegetation.rs:427-432), which 1.21.1's
    `HugeMushroomFeatureConfiguration` has no field for. It is derived from the mod's own
    canSurvive: the indigo mushroom (`UGMushroomBlock`, a `MushroomBlock`) survives only on the
    soil below it, so the huge mushroom may grow exactly where the small one could be planted.
    `can_place_on` is tested at the soil (the origin's below), so the survival test is offset
    one block back up to the mushroom's own base.
    """
    if source.get("type") != "minecraft:huge_brown_mushroom":
        fail(f"huge mushroom type {source.get('type')!r} is not huge_brown_mushroom")
    config = source["config"]
    out: dict[str, object] = {
        "type": "minecraft:huge_brown_mushroom",
        "cap_provider": state_provider(config["cap_provider"]),
        "stem_provider": state_provider(config["stem_provider"]),
        "can_place_on": {
            "type": "minecraft:would_survive",
            "state": {"id": f"{NAMESPACE}:indigo_mushroom"},
            "offset": [0, 1, 0],
        },
    }
    if "foliage_radius" in config:
        out["foliage_radius"] = config["foliage_radius"]
    return out


def block_tag(source: dict) -> dict:
    """A mod block tag filtered to the carried blocks.

    `tremblecrust_ore_replaceables` names `loose_tremblecrust` (a Java block class this slice does
    not carry); the ore target then simply never matches it.
    """
    return carried_tag(source, {f"{NAMESPACE}:{block}" for block in BLOCKS})


def carried_tag(source: dict, carried: set[str]) -> dict:
    """One jar tag with only its carried members kept."""
    return {"values": [value for value in source["values"] if value in carried]}


def ingredient(value: object) -> object | None:
    """A 1.21.1 ingredient as 26.3 reads it: an id, a `#tag`, or a list of ids.

    The pin's own `horizon-port-pack::carry::ingredient`: `{"item": id}` becomes `"id"`,
    `{"tag": t}` becomes `"#t"`, and a list keeps its ids (a tag cannot be in one). `None` for
    what has no 26.3 form (a custom ingredient type).
    """
    if isinstance(value, str):
        return value
    if isinstance(value, dict) and len(value) == 1:
        if isinstance(value.get("item"), str):
            return value["item"]
        if isinstance(value.get("tag"), str):
            return f"#{value['tag']}"
        return None
    if isinstance(value, list):
        entries = []
        for entry in value:
            converted = ingredient(entry)
            if not isinstance(converted, str):
                return None
            entries.append(converted)
        if len(entries) == 1:
            return entries[0]
        if any(entry.startswith("#") for entry in entries):
            return None
        return entries
    return None


def recipe(source: dict) -> dict | None:
    """A jar recipe with every ingredient in 26.3's shape, or `None` when one has no form.

    `ingredients` stays a list (26.3's shapeless codec reads an array; a bare value matches
    nothing), each entry converted on its own; `key` values, `ingredient` and the smithing
    fields are single ingredients.
    """
    out = json.loads(json.dumps(source))
    for field in ("key", "ingredients", "ingredient", "base", "addition", "template"):
        value = out.get(field)
        if value is None:
            continue
        if field == "key":
            for slot, entry in value.items():
                converted = ingredient(entry)
                if converted is None:
                    return None
                value[slot] = converted
        elif field == "ingredients":
            if not isinstance(value, list):
                return None
            converted = [ingredient(entry) for entry in value]
            if any(entry is None for entry in converted):
                return None
            out[field] = converted
        else:
            converted = ingredient(value)
            if converted is None:
                return None
            out[field] = converted
    return out


def recipe_refs(source: dict) -> list[str]:
    """Every id or `#tag` an upgraded recipe's ingredients name."""
    refs = []
    for field in ("key", "ingredients", "ingredient", "base", "addition", "template"):
        value = source.get(field)
        if value is None:
            continue
        for entry in value.values() if field == "key" else [value]:
            for one in entry if isinstance(entry, list) else [entry]:
                if isinstance(one, str):
                    refs.append(one)
    return refs


def jar_item_tag(
    jar: zipfile.ZipFile, names: set[str], tag: str, seen: set[str] | None = None
) -> list[str]:
    """The ids a jar item tag names, its tag references resolved, in file order."""
    seen = set() if seen is None else seen
    if tag in seen:
        return []
    seen.add(tag)
    namespace, name = tag.lstrip("#").split(":", 1)
    path = f"data/{namespace}/tags/item/{name}.json"
    if path not in names:
        return []
    found = []
    for value in read_json(jar.read(path)).get("values", []):
        if isinstance(value, dict):
            value = value.get("id", "")
        if value.startswith("#"):
            found.extend(jar_item_tag(jar, names, value, seen))
        else:
            found.append(value)
    return found


#: The one structure this slice carries: the jar's only structure whose type is vanilla's jigsaw
#: (`minecraft:jigsaw`). The other four are `undergarden:bigger_jigsaw`, a Java structure type.
STRUCTURE = "depleted_mine"

#: The mine's two chest loot tables, named by the carried templates' chest block entities
#: (`clutter/chest_1` the normal one, `clutter/dirt_mound_1` and `clutter/dreadrock_mound_1`
#: the mound). They are the mine's chest contents: without them an opened chest rolls nothing.
CHEST_LOOT = ["chests/depleted_mine/mound", "chests/depleted_mine/normal"]


def structure_chest_tables(raw_templates: list[tuple[str, bytes]]) -> dict[str, set[str]]:
    """Every chest loot table the carried `depleted_mine` templates name, per template.

    The templates are gzip-compressed NBT and a table id is one length-prefixed string, so the
    decompressed bytes are scanned for the mod's chest-table prefix. A template whose chests
    name a table this carry does not carry would generate empty chests - the gap this closes.
    """
    found = {}
    for name, data in raw_templates:
        tables = {
            match.decode()
            for match in re.findall(rb"undergarden:chests/[a-z0-9_/]+", gzip.decompress(data))
        }
        if tables:
            found[name] = tables
    return found


def structure(source: dict) -> dict:
    """The jar's `depleted_mine` with its spawn override emptied.

    The override names `undergarden:forgotten`, a mob this slice does not carry, so it cannot be
    spelled here; the pin does not read `spawn_overrides` for a carried structure either.
    """
    out = dict(source)
    out["spawn_overrides"] = {}
    return out


def processor_list(source: dict) -> dict:
    """26.3's block-state shape: a rule's `output_state` is a block id string, not `{Name, ...}`.

    1.21.1 wrote `"output_state": {"Name": "minecraft:air"}`; 26.3's codec reads the string form
    (vanilla's own `processor_list/*.json` use `"output_state": "minecraft:air"`), and the object
    form fails with "missing block identifier", which makes the whole pool unusable.
    """
    for processor in source.get("processors", []):
        for rule in processor.get("rules", []):
            state = rule.get("output_state")
            if state is None:
                continue
            name = state["Name"]
            if state.get("Properties"):
                fail(f"processor output_state {name} carries properties this carry does not express")
            rule["output_state"] = name
    return source


def biome_tag(source: dict) -> dict:
    """A biome tag trimmed to the biomes this slice carries, keeping the carried tag references."""
    carried = set(carried_biome_ids())
    carried_tags = {f"#{NAMESPACE}:is_depths_biome"}
    values = [
        value
        for value in source["values"]
        if value in carried or value in carried_tags
    ]
    return {"values": values}


# --- assets -------------------------------------------------------------------------


def item_definition(block: str) -> dict:
    """26.3's item model definition, which points at the carried item model."""
    return {"model": {"type": "minecraft:model", "model": f"{NAMESPACE}:item/{block}"}}


def block_declaration(block: str) -> dict:
    spec = BLOCKS[block]
    out: dict[str, object] = {
        "template": spec["template"],
        "item": spec.get("item", True),
    }
    for key in ("properties", "shapes", "state_properties", "default_state", "state_light"):
        if spec.get(key):
            out[key] = spec[key]
    if spec.get("block_item"):
        out["block_item"] = spec["block_item"]
    if spec.get("pick_item"):
        out["pick_item"] = spec["pick_item"]
    return out


def item_declaration(item: str) -> dict:
    """A standalone item's declaration: its template and the block it places, if any."""
    spec = ITEMS[item]
    out: dict[str, object] = {"template": spec["template"]}
    if "block" in spec:
        out["block"] = f"{NAMESPACE}:{spec['block']}"
    return out


def upgrade_model(data: bytes) -> bytes:
    """A model with 1.21.1's NeoForge-only face key dropped; unchanged bytes stay byte-identical.

    26.3 reads no `neoforge_data` on a face (it was NeoForge's emissive/light hint); the
    ditchbulb's `cross_emissive` parent carries it, so the key goes and the model keeps its
    elements and overlay texture. Emissiveness itself is not carried (recorded).
    """

    def strip(node: object) -> bool:
        changed = False
        if isinstance(node, dict):
            if "neoforge_data" in node:
                del node["neoforge_data"]
                changed = True
            for value in node.values():
                changed = strip(value) or changed
        elif isinstance(node, list):
            for value in node:
                changed = strip(value) or changed
        return changed

    value = read_json(data)
    return dump(value) if strip(value) else data


def model_textures(model: dict) -> list[str]:
    return [
        value
        for value in (model.get("textures") or {}).values()
        if isinstance(value, str) and value.startswith(f"{NAMESPACE}:")
    ]


def texture_path(name: str) -> str:
    _, path = name.split(":", 1)
    return f"assets/{NAMESPACE}/textures/{path}.png"


# --- the mapping --------------------------------------------------------------------


def build() -> dict[str, bytes]:
    """Every file this package carries, path → bytes."""
    if not JAR.is_file():
        fail(f"missing the jar: {JAR}")
    files: dict[str, bytes] = {}
    jar = zipfile.ZipFile(JAR)
    names = set(jar.namelist())

    def put(path: str, data: bytes) -> None:
        # Everything under `data/` is world data except the registry declarations, which the
        # package's own tree carries; the rest becomes the registered data pack.
        if (
            path.startswith("data/")
            and not path.startswith(PACK_ROOT + "/")
            and not path.startswith(f"data/{NAMESPACE}/horizon/")
        ):
            path = f"{PACK_ROOT}/{path}"
        files[path] = data

    def copy(path: str) -> None:
        if path not in names:
            fail(f"the jar has no {path}")
        put(path, jar.read(path))

    def jsonfile(path: str) -> dict:
        if path not in names:
            fail(f"the jar has no {path}")
        return read_json(jar.read(path))

    lang = jsonfile(f"assets/{NAMESPACE}/lang/en_us.json")
    carried_lang = {}

    for block in BLOCKS:
        spec = BLOCKS[block]
        # The blockstate: the jar's own, or the written one where the template's states differ.
        blockstate = f"assets/{NAMESPACE}/blockstates/{block}.json"
        if block in BLOCKSTATES:
            put(blockstate, dump(BLOCKSTATES[block]))
        else:
            copy(blockstate)
        # The jar's models; a block drawn by parts (a fence, a lantern) has no block model.
        models = []
        block_model = f"assets/{NAMESPACE}/models/block/{block}.json"
        if block_model in names:
            put(block_model, upgrade_model(jar.read(block_model)))
            models.append(block_model)
        for extra in EXTRA_MODELS.get(block, []):
            path = f"assets/{NAMESPACE}/models/block/{extra}.json"
            put(path, upgrade_model(jar.read(path)))
            models.append(path)
        if spec.get("item", True):
            copy(f"assets/{NAMESPACE}/models/item/{block}.json")
            put(f"assets/{NAMESPACE}/items/{block}.json", dump(item_definition(block)))
            models.append(f"assets/{NAMESPACE}/models/item/{block}.json")
        # The item model's sprites are the block's textures or an item sprite of their own.
        for model in models:
            data = jsonfile(model)
            for texture in model_textures(data):
                path = texture_path(texture)
                if path in names:
                    copy(path)
                    # An animated texture keeps its frame metadata (glitterkelp is animated).
                    if f"{path}.mcmeta" in names:
                        copy(f"{path}.mcmeta")
                elif not texture.startswith("minecraft:"):
                    fail(f"{model} names the missing texture {texture}")

        put(
            f"data/{NAMESPACE}/loot_table/blocks/{block}.json",
            dump(upgrade_loot(jsonfile(f"data/{NAMESPACE}/loot_table/blocks/{block}.json"))),
        )
        put(f"data/{NAMESPACE}/horizon/block/{block}.json", dump(block_declaration(block)))

        for key in (f"block.{NAMESPACE}.{block}", f"item.{NAMESPACE}.{block}"):
            if key in lang:
                carried_lang[key] = lang[key]

    # Standalone items: the pebble the pebbles drop and the ditchbulb the plant drops.
    for item in ITEMS:
        model = f"assets/{NAMESPACE}/models/item/{item}.json"
        copy(model)
        put(f"assets/{NAMESPACE}/items/{item}.json", dump(item_definition(item)))
        for texture in model_textures(jsonfile(model)):
            path = texture_path(texture)
            if path in names:
                copy(path)
            elif not texture.startswith("minecraft:"):
                fail(f"{model} names the missing texture {texture}")
        put(f"data/{NAMESPACE}/horizon/item/{item}.json", dump(item_declaration(item)))
        key = f"item.{NAMESPACE}.{item}"
        if key in lang:
            carried_lang[key] = lang[key]

    put(f"assets/{NAMESPACE}/lang/en_us.json", dump(carried_lang))

    # The jar's additions to vanilla's block and item tags, filtered to what this port carries.
    # They are not decoration: `mineable/pickaxe` is what makes a pickaxe the "correct tool" for
    # a block, and a block that requires the correct tool drops nothing when it is missing -
    # measured in run 50562587373, where the carried froststeel ore broke in 450 ticks (hand
    # speed for hardness 4.5) with empty drops. They go into the package's OWN `data/` tree, not
    # the registered world pack: the mining path reads the content root's tags (the
    # actuallyadditions precedent at this pin), while worldgen reads the pack. The `needs_*_tool`
    # tiers ride along, and so do the vanilla tags the block and item ids belong to (dirt,
    # planks, the ore groups...). A pack's tag file is merged into vanilla's, never replacing it
    # (none of the jar's sets `replace`).
    carried_items = {
        f"{NAMESPACE}:{name}"
        for name in (*BLOCKS, *ITEMS)
        if name in ITEMS or BLOCKS[name].get("item", True)
    }
    for path in sorted(names):
        if not (path.startswith("data/minecraft/tags/") and path.endswith(".json")):
            continue
        if "/block/" in path:
            pool = {f"{NAMESPACE}:{block}" for block in BLOCKS}
            refs = {f"#{NAMESPACE}:{tag}" for tag in CARRIED_MOD_TAGS}
        elif "/item/" in path:
            pool = carried_items
            refs = set()
        else:
            continue
        members = [
            value
            for value in (jsonfile(path).get("values") or [])
            if isinstance(value, str) and (value in pool or value in refs)
        ]
        if members:
            data = dump({"values": members})
            files[path] = data
            # Block tags are read by worldgen too (a placed feature's `matching_block_tag`,
            # a feature's survival rule), and worldgen reads the registered pack - so the
            # block tags live in BOTH trees: the content root for the mining/gameplay path
            # (measured above) and the pack for worldgen. Item tags are gameplay-only.
            if "/block/" in path:
                files[f"{PACK_ROOT}/{path}"] = data

    # The recipes that work with this port's items: the result is carried and every ingredient
    # resolves to a carried id or to a tag with at least one carried member (the tag is then
    # carried filtered, as every tag here is). A recipe of the mod's own type
    # (`undergarden:infuser_conversion`, `undergarden:item_infusing`) has no serializer in any
    # carried mod; the others name uncarried ids. Recipes are gameplay data, so they go in the
    # package's own `data/` tree (the recipe manager reads content namespaces there), not the
    # registered world pack.
    recipe_tags: dict[str, set[str]] = {}
    for path in sorted(names):
        if not (path.startswith(f"data/{NAMESPACE}/recipe/") and path.endswith(".json")):
            continue
        source = read_json(jar.read(path))
        result = source.get("result")
        result_id = result.get("id") if isinstance(result, dict) else result
        if result_id not in carried_items:
            continue
        if not str(source.get("type", "")).startswith("minecraft:"):
            continue
        upgraded = recipe(source)
        if upgraded is None:
            continue
        usable = True
        for ref in recipe_refs(upgraded):
            if ref.startswith("#"):
                members = {
                    member
                    for member in jar_item_tag(jar, names, ref)
                    if member in carried_items
                }
                if not members:
                    usable = False
                    break
                recipe_tags.setdefault(ref, set()).update(members)
            elif ref not in carried_items:
                usable = False
                break
        if usable:
            files[path] = dump(upgraded)
    for tag, members in sorted(recipe_tags.items()):
        namespace, name = tag.lstrip("#").split(":", 1)
        files[f"data/{namespace}/tags/item/{name}.json"] = dump(
            {"values": sorted(members)}
        )

    # The mod's own tags that name the new blocks/items, filtered to what is carried.
    for kind, members in (
        ("block", [*BLOCKS]),
        ("item", [*BLOCKS, *ITEMS]),
    ):
        path = f"data/{NAMESPACE}/tags/{kind}/mushrooms.json"
        if path not in names:
            continue
        carried = {
            f"{NAMESPACE}:{name}"
            for name in members
            if not (kind == "item" and BLOCKS.get(name, {}).get("item", True) is False)
        }
        put(path, dump(carried_tag(jsonfile(path), carried)))

    put(
        f"data/{NAMESPACE}/worldgen/noise_settings/{NAMESPACE}.json",
        dump(noise_settings(jsonfile(f"data/{NAMESPACE}/worldgen/noise_settings/{NAMESPACE}.json"))),
    )
    put(
        f"data/{NAMESPACE}/worldgen/material_rule/{NAMESPACE}.json",
        dump(material_rule(jsonfile(f"data/{NAMESPACE}/worldgen/noise_settings/{NAMESPACE}.json"))),
    )
    for name in BIOMES:
        put(
            f"data/{NAMESPACE}/worldgen/biome/{name}.json",
            dump(biome(jsonfile(f"data/{NAMESPACE}/worldgen/biome/{name}.json"), name)),
        )
    # The patch family: the inner simple_block as the configured half, and the jar's placed
    # half with random_patch's spread as modifiers (26.3 has no random_patch type).
    for name in PATCHES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(patch_feature(jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json"))),
        )
    for name, configured in PLACED_PATCHES.items():
        put(
            f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json",
            dump(
                patch_placed(
                    jsonfile(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json"),
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{configured}.json"),
                )
            ),
        )

    # The ore family: the jar's configured features (block-state strings) and its placed halves
    # (already 26.3's shape), plus the block tags their targets name.
    for name in ORE_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(ore_feature(jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json"))),
        )
        copy(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")
    for tag in ORE_TAGS:
        put(
            f"data/{NAMESPACE}/tags/block/{tag}.json",
            dump(block_tag(jsonfile(f"data/{NAMESPACE}/tags/block/{tag}.json"))),
        )

    # The boulder family: the mod-typed features this port registers a FeatureType for, with
    # their state flattened to a block id, and the jar's placed halves unchanged.
    for name in BOULDER_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                boulder_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json")
                )
            ),
        )
        copy(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")

    # The delta family: the port's own feature type, its sizes flattened to inclusive bounds,
    # and the jar's placed half unchanged (count_on_every_layer + biome are 26.3's own).
    for name in DELTA_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                delta_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json")
                )
            ),
        )
        copy(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")

    # The utherium growth family: the port's own feature type with the jar's nested providers
    # flattened to bounds, and the jar's placed halves unchanged.
    for name in UTHERIUM_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                utherium_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json")
                )
            ),
        )
        copy(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")

    # The smog vent family: an empty config, and the jar's placed half with its sapling
    # filter in 26.3's block-state shape (count_on_every_layer + biome are 26.3's own types).
    for name in SMOG_VENT_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                empty_config_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json"),
                    "smog_vent",
                )
            ),
        )
        put(
            f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json",
            dump(
                placed_survive_filter(
                    jsonfile(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")
                )
            ),
        )

    # The ice pillar family: an empty config, and the jar's placed half unchanged
    # (count + in_square + height_range + biome are 26.3's own types).
    for name in ICE_PILLAR_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                empty_config_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json"),
                    "ice_pillar",
                )
            ),
        )
        copy(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")

    # The glitterkelp family: an empty config, and the jar's placed half unchanged
    # (noise_based_count + in_square + height_range + biome are 26.3's own types).
    for name in GLITTERKELP_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                empty_config_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json"),
                    "glitterkelp",
                )
            ),
        )
    for name in GLITTERKELP_PLACED:
        copy(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")

    # The droopvine family: an empty config, and the jar's placed half unchanged
    # (count + in_square + height_range + biome are 26.3's own types).
    for name in DROOPVINE_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                empty_config_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json"),
                    "droopvine",
                )
            ),
        )
    for name in DROOPVINE_PLACED:
        copy(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")

    # The smogstem bush: the family's vanilla-placer tree, its configured half converted to
    # 26.3's shape (direct states, below_trunk_provider) and its placed half's sapling filter
    # converted (count_on_every_layer + biome are 26.3's own types).
    for name in SMOGSTEM_BUSH:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                vanilla_tree_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json")
                )
            ),
        )
        put(
            f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json",
            dump(
                placed_survive_filter(
                    jsonfile(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")
                )
            ),
        )

    # The huge mushroom family: vanilla's huge_brown_mushroom decoder with the mod's cap/stem
    # providers flattened to 26.3's state shorthand and the `can_place_on` the pin requires,
    # derived from the mod's own canSurvive; the jar's placed halves keep their modifiers with
    # the sapling filter in 26.3's state shape.
    for name in HUGE_MUSHROOM_FEATURES:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                huge_mushroom_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json")
                )
            ),
        )
    for name in HUGE_MUSHROOM_PLACED:
        put(
            f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json",
            dump(
                placed_survive_filter(
                    jsonfile(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")
                )
            ),
        )

    # The huge puff mushroom: a vanilla tree with vanilla placers only (a cherry trunk placer,
    # a fancy foliage placer, a two-layer size), its configured half converted to 26.3's shape
    # (direct states, below_trunk_provider) and its placed halves' sapling filter converted
    # (matching_block_tag and biome are 26.3's own types).
    for name in HUGE_PUFF_MUSHROOM:
        put(
            f"data/{NAMESPACE}/worldgen/feature/{name}.json",
            dump(
                vanilla_tree_feature(
                    jsonfile(f"data/{NAMESPACE}/worldgen/configured_feature/{name}.json")
                )
            ),
        )
    for name in HUGE_PUFF_MUSHROOM_PLACED:
        put(
            f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json",
            dump(
                placed_survive_filter(
                    jsonfile(f"data/{NAMESPACE}/worldgen/placed_feature/{name}.json")
                )
            ),
        )

    # The bog's liquid: a world fluid under its own id (water's behaviour at this pin), with
    # the jar's still and flowing textures.
    for fluid, spec in FLUIDS.items():
        put(f"data/{NAMESPACE}/horizon/fluid/{fluid}.json", dump(spec))
        for texture in ("virulent_mix_still", "virulent_mix_flow"):
            png = f"assets/{NAMESPACE}/textures/fluid/{texture}.png"
            copy(png)
            if f"{png}.mcmeta" in names:
                copy(f"{png}.mcmeta")

    # The one structure, its pools, its processor list, its set, its biome tags and its templates.
    put(
        f"data/{NAMESPACE}/worldgen/structure/{STRUCTURE}.json",
        dump(structure(jsonfile(f"data/{NAMESPACE}/worldgen/structure/{STRUCTURE}.json"))),
    )
    copy(f"data/{NAMESPACE}/worldgen/structure_set/{STRUCTURE}.json")
    put(
        f"data/{NAMESPACE}/worldgen/processor_list/{STRUCTURE}_lantern_processor.json",
        dump(
            processor_list(
                jsonfile(f"data/{NAMESPACE}/worldgen/processor_list/{STRUCTURE}_lantern_processor.json")
            )
        ),
    )
    for pool in ("walkway_pool", "clutter_pool"):
        copy(f"data/{NAMESPACE}/worldgen/template_pool/{STRUCTURE}/{pool}.json")
    templates = [
        name
        for name in sorted(names)
        if name.startswith(f"data/{NAMESPACE}/structure/{STRUCTURE}/") and name.endswith(".nbt")
    ]
    for name in templates:
        copy(name)
    # The mine's chest loot: the tables the templates' chest block entities name. A template
    # naming a table this carry does not carry would generate empty chests, so the set is
    # proved complete against the jar's own templates before the tables are written.
    named = set().union(
        *structure_chest_tables([(name, jar.read(name)) for name in templates]).values()
    )
    missing = named - {f"{NAMESPACE}:{table}" for table in CHEST_LOOT}
    if missing:
        fail(f"the carried templates name chest tables not carried: {sorted(missing)}")
    for table in CHEST_LOOT:
        put(
            f"data/{NAMESPACE}/loot_table/{table}.json",
            dump(upgrade_loot(jsonfile(f"data/{NAMESPACE}/loot_table/{table}.json"))),
        )
    for tag in (f"has_structure/{STRUCTURE}", "is_depths_biome"):
        put(
            f"data/{NAMESPACE}/tags/worldgen/biome/{tag}.json",
            dump(biome_tag(jsonfile(f"data/{NAMESPACE}/tags/worldgen/biome/{tag}.json"))),
        )
    # The pack's declaration: format 121 is 26.3's `DATA_PACK_FORMAT` (horizon-core's version.rs).
    put(
        f"{PACK_ROOT}/pack.mcmeta",
        dump(
            {
                "pack": {
                    "description": "The Undergarden: worldgen, loot, tags and structure templates",
                    "pack_format": 121,
                    "min_format": [121, 0],
                    "max_format": [121, 0],
                }
            }
        ),
    )
    return files


# --- the manifest -------------------------------------------------------------------


def manifest_path() -> Path:
    return PORT / "carry-manifest.json"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="write the mapping into the package")
    parser.add_argument("--check", action="store_true", help="compare the package with the mapping")
    parser.add_argument("--write-manifest", action="store_true", help="record the carry proof")
    parser.add_argument("--list", action="store_true", help="print the mapping")
    args = parser.parse_args()

    expected = build()
    jar_hash = sha256(JAR.read_bytes())

    if args.write:
        for path, data in sorted(expected.items()):
            target = PORT / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        print(f"carry: wrote {len(expected)} files from {JAR.name}")
        return

    if args.list:
        for path in sorted(expected):
            print(f"{len(expected[path]):>8}  {sha256(expected[path])[:16]}  {path}")
        print(f"{len(expected)} files from {JAR.name} sha256 {jar_hash}")
        return

    if args.check:
        status = 0
        for path, data in sorted(expected.items()):
            target = PORT / path
            if not target.is_file():
                print(f"MISSING  {path}", file=sys.stderr)
                status = 1
                continue
            if target.read_bytes() != data:
                print(f"DIFFERS  {path}", file=sys.stderr)
                status = 1
        recorded = manifest_path()
        if recorded.is_file():
            manifest = read_json(recorded.read_bytes())
            if manifest.get("jar", {}).get("sha256") != jar_hash:
                print("the jar's sha256 is not the one the manifest recorded", file=sys.stderr)
                status = 1
            for path, entry in manifest.get("files", {}).items():
                if path not in expected:
                    print(f"EXTRA    {path}", file=sys.stderr)
                    status = 1
                elif sha256(expected[path]) != entry["sha256"]:
                    print(f"CHANGED  {path}", file=sys.stderr)
                    status = 1
        else:
            print("no carry-manifest.json: run --write-manifest", file=sys.stderr)
            status = 1
        if status == 0:
            print(f"carry: {len(expected)} files match the mapping from {JAR.name}")
        raise SystemExit(status)

    if args.write_manifest:
        manifest = {
            "jar": {"name": JAR.name, "bytes": JAR.stat().st_size, "sha256": jar_hash},
            "files": {
                path: {"bytes": len(data), "sha256": sha256(data)}
                for path, data in sorted(expected.items())
            },
        }
        manifest_path().write_bytes(dump(manifest))
        print(f"carry: {len(expected)} files recorded in {manifest_path()}")
        return

    parser.print_help()


if __name__ == "__main__":
    main()
