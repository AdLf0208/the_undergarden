//! The mod feature types this slice carries, with every number in [`crate::runtime`].
//!
//! | type | jar class | what it places |
//! |---|---|---|
//! | `undergarden:boulder` | `UGBlockBlobFeature` | a blob of one block state on the first floor below the origin, three times |
//! | `undergarden:delta` | `UGDeltaFeature` | a rim around a shifted blob of contents, over the first clear cells of a manhattan box |
//! | `undergarden:utherium_growth` | `UtheriumCrystalFeature` | a dripstone-shaped crystal and cluster on cave floors and ceilings |
//! | `undergarden:smog_vent` | `SmogVentFeature` | a tapering depthrock cone topped by one vent block, over the first floor below the origin |
//! | `undergarden:ice_pillar` | `IcePillarFeature` | a packed-ice column hanging from a ceiling, with side hang-offs and a 7x7 base |
//! | `undergarden:glitterkelp` | `GlitterkelpFeature` | a kelp column grown upward through water from a supported origin, topped by an aged head |
//! | `undergarden:droopvine` | `DroopvineFeature` | a hanging vine column under an air cell capped by base stone, with a glowy draw per segment and an aged head |
//!
//! Three things the pin's [`FeatureContext`] cannot express, all recorded in the notes:
//!
//! - the jar's floor test is `isDirt(state) || state.is(UGTags.Blocks.BASE_STONE_UNDERGARDEN)`,
//!   two tag reads; a feature is handed no [`mod_api::Tags`], so no [`mod_api::TagKey`] can be
//!   made and the port takes the first non-air block below as the floor;
//! - the jar's config carries a full block state (`{"Name": …, "Properties": …}`), and a
//!   decoded config value is a bool, a number, text or a list/object of those, never a block
//!   state. The carried feature JSONs are converted to name the state as a block id, and the
//!   ids the carried features use are resolved to keys at registration (a placement has no
//!   registry to resolve a name);
//! - `BlockState.isSolidRender` has no equivalent: the delta's clear test takes a non-air
//!   block that is not one of the known fluids, which accepts plants the jar would refuse.

use crate::runtime;
use mod_api::{
    BlockKey, BlockState, BlockUpdateFlags, DatapackField, DatapackFieldKind, DatapackValue,
    Direction, FeatureContext, FeatureError, FeatureType, HeightmapType,
};

/// The block ids the jar's two carried boulder features name (`depthrock_rock`,
/// `shiverstone_rock`), resolved at registration.
const BOULDER_STATES: [&str; 2] = ["undergarden:depthrock", "undergarden:shiverstone"];

/// The config schema of `undergarden:boulder`: the block state it places, as a block id.
fn boulder_config() -> Vec<DatapackField> {
    vec![DatapackField::required(
        "state",
        DatapackFieldKind::Identifier,
    )]
}

/// `undergarden:boulder`: the jar's `UGBlockBlobFeature`.
struct Boulder {
    /// Every state the carried data may name, with its registration-time block key.
    states: Vec<(String, BlockKey)>,
}

impl FeatureType for Boulder {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let Some(DatapackValue::Text(id)) = context.config().get("state") else {
            return Ok(false);
        };
        let Some((_, block)) = self.states.iter().find(|(name, _)| name == id) else {
            return Ok(false);
        };
        let block = *block;
        let Some(min_y) = context.min_y() else {
            return Ok(false);
        };
        // The jar's floor search: descend until the block below is a floor.
        let mut pos = origin;
        while pos[1] > min_y + runtime::BOULDER_FLOOR_MARGIN {
            match context.block([pos[0], pos[1] - 1, pos[2]]) {
                Some(state) if !context.is_air(state) => break,
                Some(_) => pos[1] -= 1,
                None => return Ok(false),
            }
        }
        if !runtime::boulder_origin_usable(pos[1], min_y) {
            return Ok(false);
        }
        let state = context.state(block);
        // Java's flag 3 is `Block.UPDATE_NEIGHBORS | Block.UPDATE_CLIENTS`.
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        for _ in 0..runtime::BOULDER_BLOBS {
            let x = context.random().next_int_bound(runtime::BOULDER_SPAN);
            let y = context.random().next_int_bound(runtime::BOULDER_SPAN);
            let z = context.random().next_int_bound(runtime::BOULDER_SPAN);
            let radius_squared = runtime::boulder_radius_squared(x, y, z);
            for dy in -y..=y {
                for dz in -z..=z {
                    for dx in -x..=x {
                        let target = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                        if runtime::in_boulder_blob(pos, radius_squared, target) {
                            context.set_block(target, state, flags);
                        }
                    }
                }
            }
            let draws = [
                context.random().next_int_bound(2),
                context.random().next_int_bound(2),
                context.random().next_int_bound(2),
            ];
            pos = runtime::next_boulder_centre(pos, draws);
        }
        Ok(true)
    }
}

/// The block ids the carried delta data names: the contents and the rim of every carried delta
/// (`bog_delta` fills virulent mix with a coarse-deepsoil rim; `gronglegrowth_delta` fills water
/// with a sediment rim).
const DELTA_STATES: [&str; 4] = [
    "undergarden:virulent_mix",
    "undergarden:coarse_deepsoil",
    "minecraft:water",
    "undergarden:sediment",
];

/// The jar's `CANNOT_REPLACE` list, restricted to ids this port carries (or vanilla always has).
///
/// The jar also lists leaves, mushroom caps and other blocks no carried package registers; a
/// name with no block cannot be resolved to a key, so it is left out and recorded in the notes.
const DELTA_CANNOT_REPLACE: [&str; 8] = [
    "minecraft:bedrock",
    "minecraft:chest",
    "minecraft:spawner",
    "minecraft:packed_ice",
    "minecraft:snow_block",
    "undergarden:depthrock",
    "undergarden:shiverstone",
    "undergarden:dreadrock",
];

/// The config schema of `undergarden:delta`: the two ids and four inclusive size bounds.
///
/// 1.21.1 named `IntProvider`s (`minecraft:uniform`); a decoded field is a plain number, so the
/// uniforms flatten to their inclusive bounds and the port samples them itself.
fn delta_config() -> Vec<DatapackField> {
    let int = || DatapackFieldKind::Int {
        min: 0,
        max: i64::from(runtime::DELTA_SIZE_BOUND),
    };
    vec![
        DatapackField::required("contents", DatapackFieldKind::Identifier),
        DatapackField::required("rim", DatapackFieldKind::Identifier),
        DatapackField::required("size_min", int()),
        DatapackField::required("size_max", int()),
        DatapackField::required("rim_min", int()),
        DatapackField::required("rim_max", int()),
    ]
}

/// One text config value, if the field is text.
fn config_text(context: &dyn FeatureContext, name: &str) -> Option<String> {
    match context.config().get(name) {
        Some(DatapackValue::Text(value)) => Some(value.clone()),
        _ => None,
    }
}

/// One integral config value, if the field is an int the port can use.
fn config_int(context: &dyn FeatureContext, name: &str) -> Option<i32> {
    match context.config().get(name) {
        Some(DatapackValue::Int(value)) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// One `minecraft:uniform` sample: the jar's `IntProvider.sample`.
fn sample(context: &mut dyn FeatureContext, min: i32, max: i32) -> i32 {
    let bound = (max - min + 1).max(1);
    let draw = context.random().next_int_bound(bound);
    runtime::delta_uniform(min, max, draw)
}

/// Whether `state` occludes as vanilla's `isSolidRender` mostly does: not air, not a fluid.
///
/// The pin has no shape query; plants still read as solid, but the air-ring rule rejects them
/// wherever they stand exposed, which is nearly everywhere.
fn solid_like(context: &dyn FeatureContext, state: BlockState) -> bool {
    if context.is_air(state) {
        return false;
    }
    !matches!(
        context.metadata().name(state.block()),
        Ok("minecraft:water" | "minecraft:lava" | "undergarden:virulent_mix")
    )
}

/// `undergarden:delta`: the jar's `UGDeltaFeature`.
struct Delta {
    /// Every state the carried data may name, with its registration-time block key.
    states: Vec<(String, BlockKey)>,
    /// The blocks the jar refuses to replace, resolved at registration.
    blocked: Vec<BlockKey>,
}

/// One delta placement's shared values, carried through the jar's loop.
struct DeltaBlob {
    /// The contents' offset from the clear cell (`contents.offset(i, 0, j)`).
    shift: [i32; 3],
    /// Whether this delta drew a rim.
    rim_wanted: bool,
    /// The contents block.
    contents: BlockKey,
    /// The rim block.
    rim: BlockKey,
    /// Whether anything was written.
    placed: bool,
}

impl Delta {
    /// The jar's inner write: a rim on a clear cell, then the shifted contents if clear.
    fn place_at(&self, context: &mut dyn FeatureContext, pos: [i32; 3], blob: &mut DeltaBlob) {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if !self.is_clear(context, pos, blob.contents) {
            return;
        }
        if blob.rim_wanted {
            let state = context.state(blob.rim);
            if context.set_block(pos, state, flags) {
                blob.placed = true;
            }
        }
        let shifted = [
            pos[0] + blob.shift[0],
            pos[1] + blob.shift[1],
            pos[2] + blob.shift[2],
        ];
        if self.is_clear(context, shifted, blob.contents) {
            let state = context.state(blob.contents);
            if context.set_block(shifted, state, flags) {
                blob.placed = true;
            }
        }
    }

    /// The jar's `isClear`: not the contents, not on the no-replace list, solid, and every
    /// neighbour non-air except above, which must be air.
    fn is_clear(
        &self,
        context: &mut dyn FeatureContext,
        pos: [i32; 3],
        contents: BlockKey,
    ) -> bool {
        let Some(state) = context.block(pos) else {
            return false;
        };
        if state.block() == contents || self.blocked.contains(&state.block()) {
            return false;
        }
        if !solid_like(context, state) {
            return false;
        }
        let mut air = [false; 6];
        for (index, direction) in Direction::ALL.into_iter().enumerate() {
            let [dx, dy, dz] = direction.normal();
            let Some(neighbour) = context.block([pos[0] + dx, pos[1] + dy, pos[2] + dz]) else {
                return false;
            };
            air[index] = context.is_air(neighbour);
        }
        runtime::delta_ring_accepts(air)
    }
}

impl FeatureType for Delta {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let (Some(contents_id), Some(rim_id)) = (
            config_text(context, "contents"),
            config_text(context, "rim"),
        ) else {
            return Ok(false);
        };
        let (Some(size_min), Some(size_max), Some(rim_min), Some(rim_max)) = (
            config_int(context, "size_min"),
            config_int(context, "size_max"),
            config_int(context, "rim_min"),
            config_int(context, "rim_max"),
        ) else {
            return Ok(false);
        };
        let (Some((_, contents)), Some((_, rim))) = (
            self.states.iter().find(|(name, _)| name == &contents_id),
            self.states.iter().find(|(name, _)| name == &rim_id),
        ) else {
            return Ok(false);
        };
        let (contents, rim) = (*contents, *rim);
        let chance = context.random().next_double();
        let (rim_x, rim_z) = if chance < runtime::DELTA_RIM_CHANCE {
            (
                sample(context, rim_min, rim_max),
                sample(context, rim_min, rim_max),
            )
        } else {
            (0, 0)
        };
        let rim_wanted = runtime::delta_rim_drawn(chance, rim_x, rim_z);
        let size_x = sample(context, size_min, size_max);
        let size_z = sample(context, size_min, size_max);
        let mut blob = DeltaBlob {
            shift: [rim_x, 0, rim_z],
            rim_wanted,
            contents,
            rim,
            placed: false,
        };
        for [dx, dz] in runtime::delta_offsets(size_x, size_z) {
            self.place_at(
                context,
                [origin[0] + dx, origin[1], origin[2] + dz],
                &mut blob,
            );
        }
        Ok(blob.placed)
    }
}

/// The block the utherium growth feature places (and one it may grow on).
const UTHERIUM_BLOCK: &str = "undergarden:utherium_growth";

/// The jar's `CAN_PLACE_ON` list, restricted to the ids this port carries: the jar also lists
/// `undergarden:dreadrock_rogdorium_ore`, a block of the rogdorium family this slice does not
/// carry (a name with no block cannot be resolved to a key; recorded in the notes).
const UTHERIUM_CAN_PLACE_ON: [&str; 4] = [
    "undergarden:dreadrock",
    "undergarden:dreadrock_utherium_ore",
    "undergarden:utherium_growth",
    "undergarden:coarse_deepsoil",
];

/// A required integral config field.
fn required_int(name: &str) -> DatapackField {
    DatapackField::required(
        name,
        DatapackFieldKind::Int {
            min: 0,
            max: i64::from(i32::MAX),
        },
    )
}

/// A required float config field.
fn required_float(name: &str) -> DatapackField {
    DatapackField::required(
        name,
        DatapackFieldKind::Float {
            min: -1.0e6,
            max: 1.0e6,
        },
    )
}

/// The config schema of `undergarden:utherium_growth`.
///
/// The jar's config nests vanilla providers (`cluster.height`, `crystal.column_radius`, the
/// bluntnesses, ...) and ends with `Codec.BOOL.optionalFieldOf("ceiling_crystals", false)`. A
/// decoded config value is never a provider, so every `minecraft:uniform` is carried as its two
/// bounds and the port samples them itself (the int ones inclusive, the float ones keeping their
/// exclusive maximum).
fn utherium_config() -> Vec<DatapackField> {
    vec![
        required_int("cluster_height_min"),
        required_int("cluster_height_max"),
        required_int("cluster_reach_min"),
        required_int("cluster_reach_max"),
        required_int("crystal_column_radius_min"),
        required_int("crystal_column_radius_max"),
        required_int("crystal_search_range"),
        required_float("crystal_height_scale_min"),
        required_float("crystal_height_scale_max"),
        required_float("crystal_max_radius_ratio"),
        required_float("crystal_min_bluntness_for_wind"),
        required_int("crystal_min_radius_for_wind"),
        required_float("crystal_stalactite_bluntness_min"),
        required_float("crystal_stalactite_bluntness_max"),
        required_float("crystal_stalagmite_bluntness_min"),
        required_float("crystal_stalagmite_bluntness_max"),
        required_float("crystal_wind_speed"),
        required_float("crystal_chance"),
        DatapackField::with_default(
            "ceiling_crystals",
            DatapackFieldKind::Bool,
            DatapackValue::Bool(false),
        ),
    ]
}

/// One float config value, if the field is a number.
fn config_float(context: &dyn FeatureContext, name: &str) -> Option<f32> {
    match context.config().get(name) {
        Some(DatapackValue::Float(value)) => Some(*value as f32),
        // A `Float` field accepts an integral JSON number; the decoded value keeps its type.
        Some(DatapackValue::Int(value)) => Some(*value as f32),
        _ => None,
    }
}

/// One bool config value, if the field is a bool.
fn config_bool(context: &dyn FeatureContext, name: &str) -> Option<bool> {
    match context.config().get(name) {
        Some(DatapackValue::Bool(value)) => Some(*value),
        _ => None,
    }
}

/// One `minecraft:uniform` int sample: the jar's `IntProvider.sample`.
fn sample_int(context: &mut dyn FeatureContext, min: i32, max: i32) -> i32 {
    let bound = (max - min + 1).max(1);
    let draw = context.random().next_int_bound(bound);
    runtime::int_uniform(min, max, draw)
}

/// One `minecraft:uniform` float sample: `min + nextFloat() * (max - min)`.
fn sample_float(context: &mut dyn FeatureContext, min: f32, max: f32) -> f32 {
    let draw = context.random().next_float();
    runtime::float_uniform(min, max, draw)
}

/// One large crystal's shape: the jar's `UtheriumCrystalFeature.LargeCrystal`.
struct Crystal {
    /// The base position the shape grows from.
    root: [i32; 3],
    /// Whether it points up (a stalagmite) or down (a stalactite).
    pointing_up: bool,
    /// The base radius.
    radius: i32,
    /// The shape's bluntness.
    bluntness: f64,
    /// The height scale.
    scale: f64,
}

/// `undergarden:utherium_growth`: the jar's `UtheriumCrystalFeature`.
struct UtheriumGrowth {
    /// The block the feature places.
    growth: BlockKey,
    /// The blocks it may start against, resolved at registration.
    can_place_on: Vec<BlockKey>,
    /// `minecraft:water`, which counts as empty for the column scan.
    water: BlockKey,
    /// `minecraft:lava`, which the crystal's base search refuses.
    lava: BlockKey,
    /// `undergarden:dreadrock`, which stops a crystal's column once it has placed.
    dreadrock: BlockKey,
}

impl UtheriumGrowth {
    /// `DripstoneUtils.isEmptyOrWater`.
    fn empty_or_water(&self, context: &dyn FeatureContext, state: BlockState) -> bool {
        context.is_air(state) || state.block() == self.water
    }

    /// `DripstoneUtils.isEmptyOrWaterOrLava`.
    fn empty_water_or_lava(&self, context: &dyn FeatureContext, state: BlockState) -> bool {
        self.empty_or_water(context, state) || state.block() == self.lava
    }

    /// The jar's `canPlaceAt`: the origin is air and the block it grows from (below, or above
    /// for a ceiling crystal) is non-air and on the `CAN_PLACE_ON` list.
    fn can_place_at(&self, context: &mut dyn FeatureContext, pos: [i32; 3], ceiling: bool) -> bool {
        let Some(state) = context.block(pos) else {
            return false;
        };
        if !context.is_air(state) {
            return false;
        }
        let against = [pos[0], pos[1] + if ceiling { 1 } else { -1 }, pos[2]];
        let Some(state) = context.block(against) else {
            return false;
        };
        !context.is_air(state) && self.can_place_on.contains(&state.block())
    }

    /// One direction of vanilla's `Column.scan`: walk up to `range` empty-or-water blocks from
    /// `pos` and answer the first edge's y when it is a `CAN_PLACE_ON` block.
    fn scan_edge(
        &self,
        context: &mut dyn FeatureContext,
        pos: [i32; 3],
        range: i32,
        step: i32,
    ) -> Option<i32> {
        let mut y = pos[1];
        for _ in 0..range {
            y += step;
            let state = context.block([pos[0], y, pos[2]])?;
            if !self.empty_or_water(context, state) {
                return self.can_place_on.contains(&state.block()).then_some(y);
            }
        }
        None
    }

    /// Vanilla's `Column.scan` for this feature: `None` when the origin is not empty or water,
    /// else the floor and ceiling edges (each absent when that direction found none).
    fn scan(
        &self,
        context: &mut dyn FeatureContext,
        pos: [i32; 3],
        range: i32,
    ) -> Option<(Option<i32>, Option<i32>)> {
        let state = context.block(pos)?;
        if !self.empty_or_water(context, state) {
            return None;
        }
        let ceiling = self.scan_edge(context, pos, range, 1);
        let floor = self.scan_edge(context, pos, range, -1);
        Some((floor, ceiling))
    }

    /// The crystal's height at a radius, the jar's `getHeightAtRadius`.
    fn crystal_height_at(&self, radius: f32, crystal: &Crystal) -> i32 {
        runtime::speleothem_height(
            f64::from(radius),
            f64::from(crystal.radius),
            crystal.scale,
            crystal.bluntness,
        ) as i32
    }

    /// `DripstoneUtils.isCircleMostlyEmbeddedInStone`: the centre is not empty, and no sampled
    /// ring block is.
    fn circle_embedded(
        &self,
        context: &mut dyn FeatureContext,
        centre: [i32; 3],
        radius: i32,
    ) -> bool {
        let Some(state) = context.block(centre) else {
            return false;
        };
        if self.empty_water_or_lava(context, state) {
            return false;
        }
        for [dx, dz] in runtime::circle_offsets(radius) {
            let Some(state) = context.block([centre[0] + dx, centre[1], centre[2] + dz]) else {
                return false;
            };
            if self.empty_water_or_lava(context, state) {
                return false;
            }
        }
        true
    }

    /// The jar's `moveBackUntilBaseIsInsideStoneAndShrinkRadiusIfNecessary`.
    fn move_back(&self, context: &mut dyn FeatureContext, crystal: &mut Crystal) -> bool {
        while crystal.radius > 1 {
            let mut root = crystal.root;
            let tries = 10.min(self.crystal_height_at(0.0, crystal));
            for _ in 0..tries {
                let Some(state) = context.block(root) else {
                    return false;
                };
                if state.block() == self.lava {
                    return false;
                }
                if self.circle_embedded(context, root, crystal.radius) {
                    crystal.root = root;
                    return true;
                }
                root[1] += if crystal.pointing_up { -1 } else { 1 };
            }
            crystal.radius /= 2;
        }
        false
    }

    /// The jar's `LargeCrystal.placeBlocks`: one shape column per offset inside the radius.
    fn place_crystal_blocks(&self, context: &mut dyn FeatureContext, crystal: &Crystal) {
        let growth = context.state(self.growth);
        // Only NEIGHBORS | CLIENTS is backed; the jar writes with flag 2 (CLIENTS), recorded.
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let radius = crystal.radius;
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                let distance = ((dx * dx + dz * dz) as f32).sqrt();
                if distance > radius as f32 {
                    continue;
                }
                let mut height = self.crystal_height_at(distance, crystal);
                if height <= 0 {
                    continue;
                }
                if context.random().next_float() < 0.2 {
                    let draw = context.random().next_float();
                    height = (height as f32 * runtime::float_uniform(0.8, 1.0, draw)) as i32;
                }
                if height <= 0 {
                    continue;
                }
                let mut pos = [crystal.root[0] + dx, crystal.root[1], crystal.root[2] + dz];
                let limit = if crystal.pointing_up {
                    context
                        .height(HeightmapType::WorldSurfaceWg, pos[0], pos[2])
                        .unwrap_or(i32::MAX)
                } else {
                    i32::MAX
                };
                let mut placed_any = false;
                for _ in 0..height {
                    if pos[1] >= limit {
                        break;
                    }
                    let Some(state) = context.block(pos) else {
                        break;
                    };
                    if context.is_air(state) {
                        placed_any = true;
                        context.set_block(pos, growth, flags);
                    } else if placed_any && state.block() == self.dreadrock {
                        break;
                    }
                    pos[1] += if crystal.pointing_up { 1 } else { -1 };
                }
            }
        }
    }

    /// The jar's crystal half: `Column.scan` then the two large crystals, or one at the origin.
    fn place_crystal(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
        ceiling: bool,
    ) -> bool {
        let (Some(search), Some(ratio)) = (
            config_int(context, "crystal_search_range"),
            config_float(context, "crystal_max_radius_ratio"),
        ) else {
            return false;
        };
        let Some(scan) = self.scan(context, origin, search) else {
            return self.place_single_crystal(context, origin, ceiling);
        };
        let (Some(floor), Some(ceiling_edge)) = scan else {
            return self.place_single_crystal(context, origin, ceiling);
        };
        let height = ceiling_edge - floor - 1;
        if height < 4 {
            return false;
        }
        let (Some(min_radius), Some(max_radius)) = (
            config_int(context, "crystal_column_radius_min"),
            config_int(context, "crystal_column_radius_max"),
        ) else {
            return false;
        };
        let max_radius = runtime::crystal_radius(height, ratio, min_radius, max_radius);
        let radius = context
            .random()
            .next_int_between_inclusive(min_radius, max_radius);
        let (Some(scale_min), Some(scale_max)) = (
            config_float(context, "crystal_height_scale_min"),
            config_float(context, "crystal_height_scale_max"),
        ) else {
            return false;
        };
        let (Some(stal_min), Some(stal_max)) = (
            config_float(context, "crystal_stalactite_bluntness_min"),
            config_float(context, "crystal_stalactite_bluntness_max"),
        ) else {
            return false;
        };
        let (Some(stag_min), Some(stag_max)) = (
            config_float(context, "crystal_stalagmite_bluntness_min"),
            config_float(context, "crystal_stalagmite_bluntness_max"),
        ) else {
            return false;
        };
        let mut stalactite = Crystal {
            root: [origin[0], ceiling_edge - 1, origin[2]],
            pointing_up: false,
            radius,
            bluntness: f64::from(sample_float(context, stal_min, stal_max)),
            scale: f64::from(sample_float(context, scale_min, scale_max)),
        };
        let mut stalagmite = Crystal {
            root: [origin[0], floor + 1, origin[2]],
            pointing_up: true,
            radius,
            bluntness: f64::from(sample_float(context, stag_min, stag_max)),
            scale: f64::from(sample_float(context, scale_min, scale_max)),
        };
        if self.move_back(context, &mut stalactite) {
            self.place_crystal_blocks(context, &stalactite);
        }
        if self.move_back(context, &mut stalagmite) {
            self.place_crystal_blocks(context, &stalagmite);
        }
        true
    }

    /// The jar's one-crystal fallback of the crystal half (taken whenever the scan is not a full
    /// range, the no-column case included).
    fn place_single_crystal(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
        ceiling: bool,
    ) -> bool {
        let (Some(min_radius), Some(max_radius)) = (
            config_int(context, "crystal_column_radius_min"),
            config_int(context, "crystal_column_radius_max"),
        ) else {
            return false;
        };
        let radius = sample_int(context, min_radius, max_radius);
        let (Some(stag_min), Some(stag_max)) = (
            config_float(context, "crystal_stalagmite_bluntness_min"),
            config_float(context, "crystal_stalagmite_bluntness_max"),
        ) else {
            return false;
        };
        let (Some(scale_min), Some(scale_max)) = (
            config_float(context, "crystal_height_scale_min"),
            config_float(context, "crystal_height_scale_max"),
        ) else {
            return false;
        };
        let mut crystal = Crystal {
            root: origin,
            pointing_up: ceiling,
            radius,
            bluntness: f64::from(sample_float(context, stag_min, stag_max)),
            scale: f64::from(sample_float(context, scale_min, scale_max)),
        };
        if self.move_back(context, &mut crystal) {
            self.place_crystal_blocks(context, &crystal);
        }
        true
    }

    /// The jar's cluster half: `count` random columns around the origin.
    fn place_cluster(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
        ceiling: bool,
    ) -> bool {
        let (Some(height_min), Some(height_max)) = (
            config_int(context, "cluster_height_min"),
            config_int(context, "cluster_height_max"),
        ) else {
            return false;
        };
        let height_sample = sample_int(context, height_min, height_max);
        let nine_in_ten = context.random().next_float() < 0.9;
        let (half_width, attempts) = runtime::cluster_bounds(height_sample, nine_in_ten);
        let (Some(reach_min), Some(reach_max)) = (
            config_int(context, "cluster_reach_min"),
            config_int(context, "cluster_reach_max"),
        ) else {
            return false;
        };
        let span = 2 * half_width + 1;
        let mut placed = false;
        for _ in 0..attempts {
            let x = origin[0] + context.random().next_int_bound(span) - half_width;
            let z = origin[2] + context.random().next_int_bound(span) - half_width;
            let manhattan = (x - origin[0]).abs() + (z - origin[2]).abs();
            let distance = height_sample - manhattan;
            if distance < 0 {
                continue;
            }
            let reach = sample_int(context, reach_min, reach_max);
            placed |= self.place_column(context, [x, origin[1], z], distance, reach, ceiling);
        }
        placed
    }

    /// The jar's `placeColumn`: one column of growth around `centre`, out to `reach`.
    fn place_column(
        &self,
        context: &mut dyn FeatureContext,
        centre: [i32; 3],
        distance: i32,
        reach: i32,
        ceiling: bool,
    ) -> bool {
        let growth = context.state(self.growth);
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let mut placed = false;
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                let pos = [centre[0] + dx, centre[1], centre[2] + dz];
                let manhattan = dx.abs() + dz.abs();
                let Some(state) = context.block(pos) else {
                    continue;
                };
                let found = if context.is_air(state) {
                    self.find_surface(context, pos, manhattan, ceiling)
                } else {
                    self.find_air(context, pos, manhattan)
                };
                let Some(mut target) = found else {
                    continue;
                };
                let mut j = runtime::cluster_column_height(distance, manhattan);
                while j >= 0 {
                    let Some(state) = context.block(target) else {
                        break;
                    };
                    if context.is_air(state) {
                        context.set_block(target, growth, flags);
                        target[1] += if ceiling { -1 } else { 1 };
                        placed = true;
                    } else {
                        if state.block() != self.growth {
                            break;
                        }
                        target[1] += if ceiling { -1 } else { 1 };
                    }
                    j -= 1;
                }
            }
        }
        placed
    }

    /// The jar's `findSurface`: descend until a cell can be grown in, at most `distance` times.
    fn find_surface(
        &self,
        context: &mut dyn FeatureContext,
        mut pos: [i32; 3],
        mut distance: i32,
        ceiling: bool,
    ) -> Option<[i32; 3]> {
        let min_y = context.min_y()?;
        while pos[1] > min_y + 1 && distance > 0 {
            distance -= 1;
            if self.can_place_at(context, pos, ceiling) {
                return Some(pos);
            }
            pos[1] -= 1;
        }
        None
    }

    /// The jar's `findAir`, with its inverted test fixed (see the notes' upstream defects): the
    /// jar checks `CAN_PLACE_ON` before air, and air is never on that list, so the branch could
    /// never place. Here air is answered first, then the walk continues only through the list.
    fn find_air(
        &self,
        context: &mut dyn FeatureContext,
        mut pos: [i32; 3],
        mut distance: i32,
    ) -> Option<[i32; 3]> {
        let max_y = context.max_y()?;
        while pos[1] < max_y && distance > 0 {
            distance -= 1;
            let state = context.block(pos)?;
            if context.is_air(state) {
                return Some(pos);
            }
            if !self.can_place_on.contains(&state.block()) {
                return None;
            }
            pos[1] += 1;
        }
        None
    }
}

impl FeatureType for UtheriumGrowth {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let ceiling = config_bool(context, "ceiling_crystals").unwrap_or(false);
        if !self.can_place_at(context, origin, ceiling) {
            return Ok(false);
        }
        let Some(chance) = config_float(context, "crystal_chance") else {
            return Ok(false);
        };
        if context.random().next_float() < chance {
            Ok(self.place_crystal(context, origin, ceiling))
        } else {
            Ok(self.place_cluster(context, origin, ceiling))
        }
    }
}

/// The depthrock the smog vent's cone and floor are built from.
const SMOG_VENT_DEPTHROCK: &str = "undergarden:depthrock";

/// The vent block the cone tops out with.
const SMOG_VENT_BLOCK: &str = "undergarden:smog_vent";

/// `undergarden:smog_vent`: the jar's `SmogVentFeature` - a tapering cone of depthrock with one
/// vent block at its top, over the first floor below the origin.
struct SmogVent {
    /// The cone and floor block.
    depthrock: BlockKey,
    /// The vent block placed at the cone's top.
    vent: BlockKey,
}

impl FeatureType for SmogVent {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        // The jar descends while the cell is air and above y 2 - an absolute height, not min_y.
        let mut pos = origin;
        loop {
            let Some(state) = context.block(pos) else {
                return Ok(false);
            };
            if !context.is_air(state) || pos[1] <= 2 {
                break;
            }
            pos[1] -= 1;
        }
        let Some(above) = context.block([pos[0], pos[1] + runtime::SMOG_VENT_HEIGHT, pos[2]])
        else {
            return Ok(false);
        };
        if !context.is_air(above) {
            return Ok(false);
        }
        let lift = context.random().next_int_bound(4);
        pos[1] += lift;
        let spread = runtime::smog_vent_spread(context.random().next_int_bound(2));
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let depthrock = context.state(self.depthrock);
        let vent = context.state(self.vent);
        let vent_pos = [pos[0], pos[1] + runtime::SMOG_VENT_HEIGHT, pos[2]];
        for layer in 0..runtime::SMOG_VENT_HEIGHT {
            let reach = runtime::smog_vent_reach(layer, spread);
            let radius = runtime::smog_vent_radius(layer, spread);
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    if !runtime::smog_vent_inside(dx, dz, reach) {
                        continue;
                    }
                    let ring = runtime::smog_vent_on_ring(dx, dz, radius);
                    // The jar draws only on the ring (its `&&` short-circuits).
                    let draw = if ring {
                        context.random().next_float()
                    } else {
                        1.0
                    };
                    if !runtime::smog_vent_keeps(true, ring, draw) {
                        continue;
                    }
                    let target = [pos[0] + dx, pos[1] + layer, pos[2] + dz];
                    if let Some(state) = context.block(target)
                        && context.is_air(state)
                    {
                        context.set_block(target, depthrock, flags);
                    }
                    context.set_block(vent_pos, vent, flags);
                    if layer != 0 && radius > 1 {
                        let mirror = [pos[0] + dx, pos[1] - layer, pos[2] + dz];
                        if let Some(state) = context.block(mirror)
                            && context.is_air(state)
                        {
                            context.set_block(mirror, depthrock, flags);
                        }
                    }
                }
            }
        }
        let k1 = spread - 1;
        let floor = runtime::smog_vent_floor_cells(k1, |[dx, dz]| {
            let cell = [pos[0] + dx, pos[1] - 1, pos[2] + dz];
            context
                .block(cell)
                .is_none_or(|state| !context.is_air(state))
        });
        // The jar writes the floor with flag 1 (NEIGHBORS only); only NEIGHBORS | CLIENTS is
        // backed at this pin, so the port writes 3 (recorded in the notes).
        for [dx, dz] in floor {
            context.set_block([pos[0] + dx, pos[1] - 1, pos[2] + dz], depthrock, flags);
        }
        Ok(true)
    }
}

/// The block the ice pillar is built from: the jar places vanilla's packed ice.
const ICE_PILLAR_BLOCK: &str = "minecraft:packed_ice";

/// The four sides the jar hangs ice off, in its draw order (north, south, west, east).
const ICE_PILLAR_SIDES: [[i32; 3]; 4] = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

/// `undergarden:ice_pillar`: the jar's `IcePillarFeature` - a packed-ice column hanging from a
/// ceiling, with side hang-offs and a 7x7 base over the first floor below.
struct IcePillar {
    /// The block it places.
    ice: BlockKey,
}

impl FeatureType for IcePillar {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        // The jar's origin test: an empty cell with a non-empty one above it (a ceiling).
        let Some(state) = context.block(origin) else {
            return Ok(false);
        };
        if !context.is_air(state) {
            return Ok(false);
        }
        let Some(above) = context.block([origin[0], origin[1] + 1, origin[2]]) else {
            return Ok(false);
        };
        if context.is_air(above) {
            return Ok(false);
        }
        let Some(min_y) = context.min_y() else {
            return Ok(false);
        };
        let ice = context.state(self.ice);
        // Java's flag 3 is `Block.UPDATE_NEIGHBORS | Block.UPDATE_CLIENTS`; the jar's flag 2 is
        // not backed at this pin.
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        // The jar's descent: every empty cell down to the first floor.
        let column = runtime::ice_pillar_column(origin[1], min_y, |y| {
            context
                .block([origin[0], y, origin[2]])
                .is_some_and(|state| context.is_air(state))
        });
        let Some(&lowest) = column.last() else {
            return Ok(true);
        };
        // The hang-offs: one draw per side per filled layer, while that side still places.
        let mut hanging = [true; 4];
        for y in &column {
            context.set_block([origin[0], *y, origin[2]], ice, flags);
            for (index, side) in ICE_PILLAR_SIDES.iter().enumerate() {
                if !hanging[index] {
                    continue;
                }
                hanging[index] = runtime::ice_pillar_hang_off(context.random().next_int_bound(10));
                if hanging[index] {
                    context.set_block([origin[0] + side[0], *y, origin[2] + side[2]], ice, flags);
                }
            }
        }
        // The base ring: one boolean draw per side at the column's lowest filled cell.
        for side in ICE_PILLAR_SIDES {
            if context.random().next_boolean() {
                context.set_block(
                    [origin[0] + side[0], lowest, origin[2] + side[2]],
                    ice,
                    flags,
                );
            }
        }
        // The 7x7 pad below, each kept cell dropping at most three cells onto a floor.
        let radius = runtime::ICE_PILLAR_PAD_RADIUS;
        for i in -radius..=radius {
            for j in -radius..=radius {
                let draw = context.random().next_int_bound(10);
                if !runtime::ice_pillar_pad_keeps(i, j, draw) {
                    continue;
                }
                let y = runtime::ice_pillar_pad_y(lowest - 1, |y| {
                    context
                        .block([origin[0] + i, y, origin[2] + j])
                        .is_some_and(|state| context.is_air(state))
                });
                let below = context.block([origin[0] + i, y - 1, origin[2] + j]);
                if below.is_some_and(|state| !context.is_air(state)) {
                    context.set_block([origin[0] + i, y, origin[2] + j], ice, flags);
                }
            }
        }
        Ok(true)
    }
}

/// The head and body of the glitterkelp family, and the fluid it grows through.
const GLITTERKELP_HEAD: &str = "undergarden:glitterkelp";
const GLITTERKELP_BODY: &str = "undergarden:glitterkelp_plant";
const GLITTERKELP_WATER: &str = "minecraft:water";

/// `undergarden:glitterkelp`: the jar's `GlitterkelpFeature` - a kelp column grown upward
/// through water from a supported origin, up to eleven cells, topped by an aged head.
struct Glitterkelp {
    /// The head block, which the family's survival rule accepts below a column.
    head: BlockKey,
    /// The body block the column is built from.
    body: BlockKey,
    /// The fluid the column grows through.
    water: BlockKey,
}

impl Glitterkelp {
    /// The kelp family's survival rule at `pos`: the cell below is the family or a support.
    ///
    /// The pin hands a feature no shape query and no tags, so a sturdy face is approximated as
    /// a non-air block that is not the water it grows through, and the
    /// `minecraft:cannot_support_kelp` refusal is not modelled (both recorded in the notes).
    fn survives(&self, context: &mut dyn FeatureContext, pos: [i32; 3]) -> bool {
        let Some(below) = context.block([pos[0], pos[1] - 1, pos[2]]) else {
            return false;
        };
        below.block() == self.head
            || below.block() == self.body
            || (!context.is_air(below) && below.block() != self.water)
    }
}

impl FeatureType for Glitterkelp {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        // The jar's two origin tests, in order: `pos.getY() < oceanY`, then water.
        let Some(state) = context.block(origin) else {
            return Ok(false);
        };
        if !runtime::glitterkelp_in_ocean(origin[1]) || state.block() != self.water {
            return Ok(false);
        }
        // `int k = 1 + random.nextInt(10)`, drawn only after both tests.
        let draw = context
            .random()
            .next_int_bound(runtime::GLITTERKELP_LENGTH_BOUND);
        let length = runtime::glitterkelp_length(draw);
        // The two reads the plan cannot make itself, taken before the water closure borrows the
        // context.
        let supports_origin = self.survives(context, origin);
        let head_below_origin = context
            .block([origin[0], origin[1] - 1, origin[2]])
            .is_some_and(|below| below.block() == self.head);
        let plan = runtime::glitterkelp_plan(
            origin[1],
            length,
            |y| {
                context
                    .block([origin[0], y, origin[2]])
                    .is_some_and(|cell| cell.block() == self.water)
            },
            supports_origin,
            head_below_origin,
        );
        // Java's flag 2 is `Block.UPDATE_CLIENTS`; only NEIGHBORS | CLIENTS is backed.
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let body = context.state(self.body);
        for y in &plan.bodies {
            context.set_block([origin[0], *y, origin[2]], body, flags);
        }
        if let Some(y) = plan.head {
            let draw = context
                .random()
                .next_int_bound(runtime::GLITTERKELP_AGE_SPREAD);
            let age = runtime::glitterkelp_age(draw).to_string();
            let head = context.state_with(self.head, &[("age", age.as_str())]);
            context.set_block([origin[0], y, origin[2]], head, flags);
        }
        Ok(plan.head.is_some())
    }
}

/// The members of the jar's `undergarden:base_stone_undergarden` tag, resolved at registration.
///
/// A feature is handed no `Tags`, so a `TagKey` cannot be made here and
/// [`FeatureContext::block_in_tag`] cannot be asked; the tag's three entries are compared as
/// block keys instead (its carried file is exactly these three ids).
const DROOPVINE_BASE_STONE: [&str; 3] = [
    "undergarden:depthrock",
    "undergarden:shiverstone",
    "undergarden:dreadrock",
];

/// `undergarden:droopvine`: the jar's `DroopvineFeature` - hanging vine columns under air cells
/// capped by base stone, drawn one hundred times from the origin.
struct Droopvine {
    /// The head block, which carries `age` and `glowy`.
    head: BlockKey,
    /// The body block, which carries `glowy`.
    body: BlockKey,
    /// The blocks the jar's `BASE_STONE_UNDERGARDEN` test accepts.
    base_stone: Vec<BlockKey>,
}

impl Droopvine {
    /// The jar's origin test at `pos`: an empty cell with base stone directly above.
    fn hangs_from(&self, context: &mut dyn FeatureContext, pos: [i32; 3]) -> bool {
        let Some(state) = context.block(pos) else {
            return false;
        };
        if !context.is_air(state) {
            return false;
        }
        context
            .block([pos[0], pos[1] + 1, pos[2]])
            .is_some_and(|above| self.base_stone.contains(&above.block()))
    }
}

impl FeatureType for Droopvine {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        if !self.hangs_from(context, origin) {
            return Ok(false);
        }
        // The jar returns true from here whatever the attempts place (its `place` only tests
        // the origin), so a successful origin is reported as a placement.
        for _ in 0..runtime::DROOPVINE_TRIES {
            // The six draws are taken before the candidate is tested, in the jar's order.
            let x1 = context.random().next_int_bound(8);
            let x2 = context.random().next_int_bound(8);
            let y1 = context.random().next_int_bound(2);
            let y2 = context.random().next_int_bound(7);
            let z1 = context.random().next_int_bound(8);
            let z2 = context.random().next_int_bound(8);
            let offset = runtime::droopvine_offset(x1, x2, y1, y2, z1, z2);
            let pos = [
                origin[0] + offset[0],
                origin[1] + offset[1],
                origin[2] + offset[2],
            ];
            if !self.hangs_from(context, pos) {
                continue;
            }
            let base = 1 + context
                .random()
                .next_int_bound(runtime::DROOPVINE_LENGTH_BOUND);
            let double = context.random().next_int_bound(6);
            let short = context.random().next_int_bound(5);
            let length = runtime::droopvine_length(base, double, short);
            let plan = runtime::droopvine_plan(length, |i| {
                context
                    .block([pos[0], pos[1] - i, pos[2]])
                    .is_some_and(|cell| context.is_air(cell))
            });
            // Java's flag 2 is `Block.UPDATE_CLIENTS`; only NEIGHBORS | CLIENTS is backed.
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            for i in &plan.bodies {
                // The jar draws `glowy` from the level's random, not the feature's; the pin hands
                // a feature only the feature random, so it is drawn from that one.
                let glowy = if context.random().next_boolean() {
                    "true"
                } else {
                    "false"
                };
                let body = context.state_with(self.body, &[("glowy", glowy)]);
                context.set_block([pos[0], pos[1] - i, pos[2]], body, flags);
            }
            if let Some(i) = plan.head {
                let glowy = if context.random().next_boolean() {
                    "true"
                } else {
                    "false"
                };
                let age_draw = context
                    .random()
                    .next_int_bound(runtime::DROOPVINE_AGE_SPREAD);
                let age = runtime::droopvine_age(age_draw).to_string();
                let props = [("glowy", glowy), ("age", age.as_str())];
                let head = context.state_with(self.head, &props);
                context.set_block([pos[0], pos[1] - i, pos[2]], head, flags);
            }
        }
        Ok(true)
    }
}

/// Attach this slice's feature types.
pub fn register(r: &mut dyn mod_api::Registrar) {
    let states = BOULDER_STATES
        .iter()
        .map(|id| ((*id).to_owned(), r.block_key(id)))
        .collect();
    r.register_feature_type("boulder", boulder_config(), Boulder { states });

    let delta_states = DELTA_STATES
        .iter()
        .map(|id| ((*id).to_owned(), r.block_key(id)))
        .collect();
    let blocked = DELTA_CANNOT_REPLACE
        .iter()
        .map(|id| r.block_key(id))
        .collect();
    r.register_feature_type(
        "delta",
        delta_config(),
        Delta {
            states: delta_states,
            blocked,
        },
    );

    let growth = r.block_key(UTHERIUM_BLOCK);
    let can_place_on = UTHERIUM_CAN_PLACE_ON
        .iter()
        .map(|id| r.block_key(id))
        .collect();
    let water = r.block_key("minecraft:water");
    let lava = r.block_key("minecraft:lava");
    let dreadrock = r.block_key("undergarden:dreadrock");
    r.register_feature_type(
        "utherium_growth",
        utherium_config(),
        UtheriumGrowth {
            growth,
            can_place_on,
            water,
            lava,
            dreadrock,
        },
    );

    let depthrock = r.block_key(SMOG_VENT_DEPTHROCK);
    let vent = r.block_key(SMOG_VENT_BLOCK);
    r.register_feature_type("smog_vent", Vec::new(), SmogVent { depthrock, vent });

    let ice = r.block_key(ICE_PILLAR_BLOCK);
    r.register_feature_type("ice_pillar", Vec::new(), IcePillar { ice });

    let head = r.block_key(GLITTERKELP_HEAD);
    let body = r.block_key(GLITTERKELP_BODY);
    let water = r.block_key(GLITTERKELP_WATER);
    let glitterkelp = Glitterkelp { head, body, water };
    r.register_feature_type("glitterkelp", Vec::new(), glitterkelp);

    // Bound one at a time: a second `block_key` inside the call borrows the registrar again.
    let head = r.block_key("undergarden:droopvine");
    let body = r.block_key("undergarden:droopvine_plant");
    let base_stone = DROOPVINE_BASE_STONE
        .iter()
        .map(|id| r.block_key(id))
        .collect();
    r.register_feature_type(
        "droopvine",
        Vec::new(),
        Droopvine {
            head,
            body,
            base_stone,
        },
    );
}
