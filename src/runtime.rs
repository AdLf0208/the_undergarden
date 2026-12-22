//! The port's pure logic: the climate table, the depth bands, the surfaces and the readout.
//!
//! No `mod_api` type appears here, so `cargo test` proves every number without the game. The
//! numbers are the jar's own: twenty-four rows of `data/undergarden/dimension/undergarden.json`'s
//! `biome_source.biomes` this slice carries, verbatim, and the three depth bands its
//! `noise_settings` router hands to vanilla's climate sampler.

/// The twenty biomes this slice carries, one per distinct id, in the order the table first
/// names them (the jar's row order). [`POINTS`] keeps every row, including a biome's several rows.
pub const BIOMES: [&str; 20] = [
    "undergarden:forgotten_field",
    "undergarden:ancient_sea",
    "undergarden:ink_mushroom_bog",
    "undergarden:indigo_mushroom_bog",
    "undergarden:veil_mushroom_bog",
    "undergarden:dead_sea",
    "undergarden:blood_mushroom_bog",
    "undergarden:gronglegrowth",
    "undergarden:barren_abyss",
    "undergarden:smog_spires",
    "undergarden:wigglewood_forest",
    "undergarden:dense_forest",
    "undergarden:smogstem_forest",
    "undergarden:frosty_smogstem_forest",
    "undergarden:icy_sea",
    "undergarden:frostfields",
    "undergarden:depths",
    "undergarden:infected_depths",
    "undergarden:puff_mushroom_forest",
    "undergarden:rogdorium_grove",
];

/// The dimension's id, as `register_dimension` gives it.
pub const DIMENSION: &str = "undergarden:undergarden";
/// The noise settings the dimension reads, carried from the jar.
pub const NOISE_SETTINGS: &str = "undergarden:undergarden";
/// The game's own chunk generator, which the SDK names `NOISE_GENERATOR`.
pub const NOISE_GENERATOR: &str = "minecraft:noise";

/// The lowest block of the dimension (`min_y` of the jar's dimension type).
pub const MIN_Y: i32 = -64;
/// The build height (`height` of the jar's dimension type).
pub const HEIGHT: i32 = 192;
/// The highest block of the dimension, `min_y + height - 1`.
pub const MAX_Y: i32 = MIN_Y + HEIGHT - 1;

/// One row of a multi-noise table: the biome and the climate interval it is chosen for.
///
/// A field is `(min, max)` inside -2 to 2; the jar's single values are `(v, v)`, as vanilla's
/// `Climate.Parameter` reads a number as a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// The biome's id.
    pub biome: &'static str,
    /// `temperature`.
    pub temperature: (f32, f32),
    /// `humidity`.
    pub humidity: (f32, f32),
    /// `continentalness`.
    pub continentalness: (f32, f32),
    /// `erosion`.
    pub erosion: (f32, f32),
    /// `depth`.
    pub depth: (f32, f32),
    /// `weirdness`.
    pub weirdness: (f32, f32),
    /// `offset`, which makes the row count as farther away.
    pub offset: f32,
}

/// Where a position sits in the climate space: the six parameters vanilla's sampler computes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climate {
    /// `temperature`.
    pub temperature: f32,
    /// `humidity`.
    pub humidity: f32,
    /// `continentalness`.
    pub continentalness: f32,
    /// `erosion`.
    pub erosion: f32,
    /// `depth`, from [`depth_at`].
    pub depth: f32,
    /// `weirdness`.
    pub weirdness: f32,
}

/// Which part of a terrain column a cell is, as vanilla's `stone_depth` conditions name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// The top block of the floor (`stone_depth(offset 0, add_surface_depth false, floor)`).
    Surface,
    /// A block under the floor's top (`stone_depth(offset 0, add_surface_depth true, floor)`).
    UnderSurface,
    /// Neither: the rock the noise generator fills with.
    Filler,
}

/// The jar's table rows this slice carries, in the jar's order, which is also the tie-break order
/// (vanilla keeps the earlier row when two fitnesses are equal). The rows are the jar's 0, 1, 2,
/// 4, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 18, 20, 22, 23, 24, 25, 26, 27, 28 and 29: the origin column
/// the first slice carried, the ink, indigo and veil mushroom bogs, the blood mushroom bog, the
/// gronglegrowth, the smog spires, the wigglewood forest, the icy sea's two rows, the frostfields,
/// the frosty smogstem forest, every row of `dead_sea` and `barren_abyss`, the depths, the infected
/// depths, the puff mushroom forest and the rogdorium grove.
pub const POINTS: [Point; 24] = [
    Point {
        biome: "undergarden:forgotten_field",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.0, 0.0),
        erosion: (0.0, 0.0),
        depth: (0.0, 0.0),
        weirdness: (-0.75, -0.75),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:ancient_sea",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.0, 0.0),
        erosion: (0.0, 0.0),
        depth: (-1.0, -1.0),
        weirdness: (-0.75, -0.75),
        offset: 0.0,
    },
    Point {
        // Jar row 2: the ink mushroom bog, one of the delta family's three bogs.
        biome: "undergarden:ink_mushroom_bog",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.5, -0.5),
        erosion: (0.75, 0.75),
        depth: (0.0, 0.0),
        weirdness: (-0.7, -0.7),
        offset: 0.0,
    },
    Point {
        // Jar row 4: the indigo mushroom bog, the delta family's home.
        biome: "undergarden:indigo_mushroom_bog",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.2, -0.2),
        erosion: (0.85, 0.85),
        depth: (0.0, 0.0),
        weirdness: (-0.65, -0.65),
        offset: 0.0,
    },
    Point {
        // Jar row 6: the veil mushroom bog, the delta family's third bog.
        biome: "undergarden:veil_mushroom_bog",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.4, -0.4),
        erosion: (0.8, 0.8),
        depth: (0.0, 0.0),
        weirdness: (-0.6, -0.6),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:dead_sea",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.4, -0.4),
        erosion: (0.8, 0.8),
        depth: (-1.0, -1.0),
        weirdness: (-0.6, -0.6),
        offset: 0.0,
    },
    Point {
        // Jar row 8: the blood mushroom bog, the droopvine family's home.
        biome: "undergarden:blood_mushroom_bog",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.65, -0.65),
        erosion: (0.85, 0.85),
        depth: (0.0, 0.0),
        weirdness: (-0.6, -0.6),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:dead_sea",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.65, -0.65),
        erosion: (0.85, 0.85),
        depth: (-1.0, -1.0),
        weirdness: (-0.6, -0.6),
        offset: 0.0,
    },
    Point {
        // Jar row 10: the gronglegrowth, the delta family's fourth home (its delta fills water).
        biome: "undergarden:gronglegrowth",
        temperature: (0.2, 0.2),
        humidity: (0.0, 0.0),
        continentalness: (-0.3, -0.3),
        erosion: (-0.6, -0.6),
        depth: (0.0, 0.0),
        weirdness: (0.75, 0.75),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:barren_abyss",
        temperature: (0.0, 0.0),
        humidity: (-0.2, -0.2),
        continentalness: (-0.15, -0.15),
        erosion: (0.0, 0.0),
        depth: (0.0, 0.0),
        weirdness: (-1.0, -0.8),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:dead_sea",
        temperature: (0.0, 0.0),
        humidity: (-0.2, -0.2),
        continentalness: (-0.15, -0.15),
        erosion: (0.0, 0.0),
        depth: (-1.0, -1.0),
        weirdness: (-1.0, -0.8),
        offset: 0.0,
    },
    Point {
        // Jar row 14: the smog spires, the smog vent family's home.
        biome: "undergarden:smog_spires",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.2, -0.2),
        erosion: (0.0, 0.0),
        depth: (0.0, 0.0),
        weirdness: (-1.0, -0.825),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:dead_sea",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.2, -0.2),
        erosion: (0.0, 0.0),
        depth: (-1.0, -1.0),
        weirdness: (-1.0, -0.825),
        offset: 0.0,
    },
    Point {
        // Jar row 16: the wigglewood forest, the last carried biome; its step-9 patches are
        // carried, so the patch and droopvine families run there.
        biome: "undergarden:wigglewood_forest",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.2, -0.2),
        erosion: (0.0, 0.0),
        depth: (0.0, 0.0),
        weirdness: (0.45, 0.45),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:dense_forest",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (-0.15, -0.15),
        erosion: (0.0, 0.0),
        depth: (0.0, 0.0),
        weirdness: (0.45, 0.45),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:smogstem_forest",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.1, 0.1),
        erosion: (0.0, 0.0),
        depth: (0.0, 0.0),
        weirdness: (0.6, 0.6),
        offset: 0.0,
    },
    Point {
        // Jar row 22: the frosty smogstem forest, the ice pillar and boulder families' third home.
        biome: "undergarden:frosty_smogstem_forest",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.4, 0.4),
        erosion: (0.0, 0.0),
        depth: (0.0, 0.0),
        weirdness: (0.85, 0.85),
        offset: 0.0,
    },
    Point {
        // Jar row 23: the icy sea, the glitterkelp family's home.
        biome: "undergarden:icy_sea",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.4, 0.4),
        erosion: (0.0, 0.0),
        depth: (-1.0, -1.0),
        weirdness: (0.85, 0.85),
        offset: 0.0,
    },
    Point {
        // Jar row 24: the frostfields, the ice pillar family's home.
        biome: "undergarden:frostfields",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.9, 0.9),
        erosion: (0.0, 0.0),
        depth: (0.0, 0.0),
        weirdness: (1.0, 1.0),
        offset: 0.0,
    },
    Point {
        // Jar row 25: the icy sea's second row, at the frostfields' weirdness.
        biome: "undergarden:icy_sea",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.9, 0.9),
        erosion: (0.0, 0.0),
        depth: (-1.0, -1.0),
        weirdness: (1.0, 1.0),
        offset: 0.0,
    },
    Point {
        biome: "undergarden:depths",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.0, 0.0),
        erosion: (0.0, 0.0),
        depth: (-2.0, -2.0),
        weirdness: (0.0, 0.0),
        offset: 0.0,
    },
    Point {
        // Jar row 27: the infected depths, the utherium growth's third home (its erosion is an
        // interval, the jar's only non-point row).
        biome: "undergarden:infected_depths",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.0, 0.0),
        erosion: (0.7, 1.0),
        depth: (-2.0, -2.0),
        weirdness: (0.0, 0.0),
        offset: 0.0,
    },
    Point {
        // Jar row 28: the puff mushroom forest, the utherium growth's second home.
        biome: "undergarden:puff_mushroom_forest",
        temperature: (1.5, 1.5),
        humidity: (0.0, 0.0),
        continentalness: (0.0, 0.0),
        erosion: (0.0, 0.0),
        depth: (-2.0, -2.0),
        weirdness: (0.0, 0.0),
        offset: 0.0,
    },
    Point {
        // Jar row 29: the rogdorium grove, the table's last row; its material-rule branch is the
        // default cover without the y 0 gate.
        biome: "undergarden:rogdorium_grove",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.0, 0.0),
        erosion: (-1.0, -1.0),
        depth: (-2.0, -2.0),
        weirdness: (0.0, 0.0),
        offset: 0.0,
    },
];

/// How far `value` is outside `interval`, squared, as vanilla's `Climate.Parameter.distance`.
#[must_use]
pub fn distance(interval: (f32, f32), value: f32) -> f32 {
    let (min, max) = interval;
    let outside = if value < min {
        min - value
    } else if value > max {
        value - max
    } else {
        0.0
    };
    outside * outside
}

/// One row's fitness for `climate`: the six squared distances plus its `offset`.
///
/// Vanilla's `Climate.ParameterPoint.fitness` is the same sum in fixed point, and the row with
/// the lowest fitness wins.
#[must_use]
pub fn fitness(point: &Point, climate: &Climate) -> f32 {
    distance(point.temperature, climate.temperature)
        + distance(point.humidity, climate.humidity)
        + distance(point.continentalness, climate.continentalness)
        + distance(point.erosion, climate.erosion)
        + distance(point.depth, climate.depth)
        + distance(point.weirdness, climate.weirdness)
        + point.offset
}

/// The biome a climate cell answers: the row with the lowest fitness, the earlier row on a tie.
#[must_use]
pub fn biome_at(climate: &Climate) -> &'static str {
    let mut best = &POINTS[0];
    let mut best_fitness = fitness(best, climate);
    for point in &POINTS[1..] {
        let candidate = fitness(point, climate);
        if candidate < best_fitness {
            best = point;
            best_fitness = candidate;
        }
    }
    best.biome
}

/// The `depth` the jar's noise router gives a block column at height `y`.
///
/// Its `noise_router.depth` is two nested `range_choice`s on `minecraft:y`: 0 to 32 is -1, -64
/// to 0 is -2, everything else is 0.
#[must_use]
pub fn depth_at(y: i32) -> f32 {
    if (0..32).contains(&y) {
        -1.0
    } else if (MIN_Y..0).contains(&y) {
        -2.0
    } else {
        0.0
    }
}

/// The block the jar's material rule leaves at `layer` of a column at height `y` in `biome`.
///
/// The rule order is the jar's: bedrock floor and roof, depthrock under the roof, the sediment
/// band between y 0 and 32, the per-biome branches, the deepturf cover and the deepsoil under
/// it, and the noise default block (depthrock) everywhere else.
#[must_use]
pub fn block_at(layer: Layer, y: i32, biome: &str) -> &'static str {
    // The two bedrock rules come first and ignore the layer: a vertical gradient of five
    // blocks is drawn at each end, and the model takes its deterministic arm.
    if y <= MIN_Y || y >= MAX_Y {
        return "minecraft:bedrock";
    }
    // `SurfaceRules.yBlockCheck(VerticalAnchor.belowTop(5), 0)` fills depthrock under the roof.
    if y > MAX_Y - 5 {
        return "undergarden:depthrock";
    }
    // `stoneDepthCheck(0, true, FLOOR)` inside `yBlockCheck(absolute 0)` and
    // `not(yBlockCheck(absolute 33))`.
    if (0..=32).contains(&y) {
        return match layer {
            Layer::Filler => "undergarden:depthrock",
            Layer::Surface | Layer::UnderSurface => "undergarden:sediment",
        };
    }
    if let Some(block) = biome_branch(layer, biome) {
        return block;
    }
    match layer {
        // `stoneDepthCheck(0, false, FLOOR)` above y 0 is the deepturf cover, and
        // `stoneDepthCheck(0, true, FLOOR)` above y 0 is the deepsoil under it.
        Layer::Surface if y >= 0 => "undergarden:deepturf_block",
        Layer::UnderSurface if y >= 0 => "undergarden:deepsoil",
        // Below y 0 no cover rule holds; the noise default block is depthrock.
        Layer::Surface | Layer::UnderSurface | Layer::Filler => "undergarden:depthrock",
    }
}

/// The jar's per-biome surface branches for the carried biomes, or none.
fn biome_branch(layer: Layer, biome: &str) -> Option<&'static str> {
    match layer {
        Layer::Filler => None,
        Layer::Surface | Layer::UnderSurface => match biome {
            // Depths and infected depths mix coarse deepsoil by a powder-snow noise; the model
            // takes the branch's other arm, dreadrock, which covers the biome either way.
            "undergarden:depths" | "undergarden:infected_depths" => Some("undergarden:dreadrock"),
            // The abyss pair's branch fires on the under-surface depth only: a noise arm mixes
            // coarse deepsoil in and the sequence's fallback is depthrock. The model takes the
            // fallback; the surface layer falls through to the default cover below.
            "undergarden:barren_abyss" | "undergarden:dead_sea" if layer == Layer::UnderSurface => {
                Some("undergarden:depthrock")
            }
            // The spires' branch is the same shape on the under-surface depth: a noise arm
            // puts coarse deepsoil there and the sequence's fallback is ashen deepturf, which
            // the model takes; the surface layer keeps the default cover.
            "undergarden:smog_spires" if layer == Layer::UnderSurface => {
                Some("undergarden:ashen_deepturf_block")
            }
            // The frost branch: its under-surface arm is a powder-snow noise or frozen
            // deepturf (the model takes the deterministic arm), and a later branch turns
            // whatever the rule left into shiverstone. The filler layer keeps the noise
            // default in the model. The frosty smogstem forest is in the same branch as the
            // frostfields, so it takes the same two arms.
            "undergarden:frostfields" | "undergarden:frosty_smogstem_forest" => Some(match layer {
                Layer::Surface => "undergarden:frozen_deepturf_block",
                _ => "undergarden:shiverstone",
            }),
            // The icy sea is in both frost branches too, but its floor is under water: the
            // model takes only the later branch, shiverstone whatever the surface rule put
            // there.
            "undergarden:icy_sea" => Some("undergarden:shiverstone"),
            // The puff mushroom forest's branch writes coarse deepsoil on the under-surface
            // depth only; the surface layer keeps the y < 0 default (depthrock).
            "undergarden:puff_mushroom_forest" if layer == Layer::UnderSurface => {
                Some("undergarden:coarse_deepsoil")
            }
            // The rogdorium grove's branch is the default cover without the `y_above(0)` gate:
            // the row is depth -2, so below y 0 the default writes nothing and this still does.
            "undergarden:rogdorium_grove" => Some(match layer {
                Layer::Surface => "undergarden:deepturf_block",
                _ => "undergarden:deepsoil",
            }),
            _ => None,
        },
    }
}

/// One cell's answer, in the readout's shape.
#[must_use]
pub fn cell_line(climate: &Climate) -> String {
    format!(
        "undergarden: cell({:.2}, {:.2}, {:.2}, {:.2}, {:.2}, {:.2})={}",
        climate.continentalness,
        climate.erosion,
        climate.humidity,
        climate.temperature,
        climate.weirdness,
        climate.depth,
        biome_at(climate),
    )
}

/// The `/undergarden status` readout: the dimension, the counts and five cell answers.
#[must_use]
pub fn status_lines() -> Vec<String> {
    let mut lines = vec![
        format!(
            "undergarden: dimension={DIMENSION} generator={NOISE_GENERATOR} \
             settings={NOISE_SETTINGS}"
        ),
        format!(
            "undergarden: min_y={MIN_Y} height={HEIGHT} max_y={MAX_Y} ceiling=true \
             fixed_time=true coordinate_scale=4"
        ),
        format!(
            "undergarden: biomes={} points={} depth_bands=-2.0({MIN_Y}..0) -1.0(0..32) 0.0(32..)",
            BIOMES.len(),
            POINTS.len(),
        ),
    ];
    lines.extend(sample_cells().iter().map(|(climate, _)| cell_line(climate)));
    lines
}

/// One sample cell per carried row, `/undergarden status`'s answers, as `(climate, biome)`.
#[must_use]
pub fn sample_cells() -> Vec<(Climate, &'static str)> {
    POINTS
        .iter()
        .map(|point| (midpoint(point), point.biome))
        .collect()
}

/// The middle of a row's climate intervals.
#[must_use]
pub fn midpoint(point: &Point) -> Climate {
    let middle = |(min, max): (f32, f32)| (min + max) / 2.0;
    Climate {
        temperature: middle(point.temperature),
        humidity: middle(point.humidity),
        continentalness: middle(point.continentalness),
        erosion: middle(point.erosion),
        depth: middle(point.depth),
        weirdness: middle(point.weirdness),
    }
}

/// A climate cell from its six parameters, in the table's column order.
#[must_use]
pub fn sample(
    continentalness: f32,
    erosion: f32,
    humidity: f32,
    temperature: f32,
    weirdness: f32,
    depth: f32,
) -> Climate {
    Climate {
        temperature,
        humidity,
        continentalness,
        erosion,
        depth,
        weirdness,
    }
}

// --- the patch family -------------------------------------------------------------------

/// The ditchbulb grows on one random tick in ten: upstream's `random.nextInt(10) == 0`.
pub const DITCHBULB_GROW_CHANCE: u32 = 10;
/// The pebble block's highest `pebbles` value (`IntegerProperty.create("pebbles", 1, 2)`).
pub const PEBBLES_MAX: u8 = 2;

/// Whether a random roll of [`DITCHBULB_GROW_CHANCE`] values grows an ungrown ditchbulb.
///
/// The roll is `nextInt(10)`'s answer (0 to 9): the jar grows on exactly 0.
#[must_use]
pub fn ditchbulb_grows(roll: u32) -> bool {
    roll == 0
}

/// The `pebbles` value after placing another pebble on a block holding `current`.
///
/// Upstream's `Math.min(2, state.getValue(PEBBLES) + 1)`.
#[must_use]
pub fn pebbles_after_placement(current: u8) -> u8 {
    current.saturating_add(1).min(PEBBLES_MAX)
}

/// The `age` value a ditchbulb plant takes after a successful growth or a bonemeal.
#[must_use]
pub fn ditchbulb_grown_age() -> &'static str {
    "1"
}

/// The `age` value a ditchbulb plant keeps while it has not grown.
#[must_use]
pub fn ditchbulb_ungrown_age() -> &'static str {
    "0"
}

/// The underbean bush's highest `age` (`UnderbeanBushBlock.AGE` is `BlockStateProperties.AGE_3`).
pub const UNDERBEAN_MAX_AGE: u8 = 3;

/// The underbean bush grows on one random tick in five: upstream's `random.nextInt(5) == 0`.
pub const UNDERBEAN_GROW_CHANCE: u32 = 5;

/// The tall shimmerweed's block id, which a shimmerweed's bonemeal places.
pub const TALL_SHIMMERWEED: &str = "undergarden:tall_shimmerweed";

/// The tall shimmerweed's `half` property (`DoublePlantBlock.HALF`).
pub const TALL_HALF: &str = "half";

/// The `half` value of the lower cell.
pub const TALL_LOWER: &str = "lower";

/// The `half` value of the upper cell.
pub const TALL_UPPER: &str = "upper";

/// Whether a random roll of [`UNDERBEAN_GROW_CHANCE`] values grows an underbean bush.
///
/// The roll is `nextInt(5)`'s answer (0 to 4): the jar grows on exactly 0.
#[must_use]
pub fn underbean_grows(roll: u32) -> bool {
    roll == 0
}

/// The `age` value an underbean bush takes after a growth or a bonemeal.
///
/// Upstream's `Math.min(3, age + 1)`; a mature bush keeps its age.
#[must_use]
pub fn underbean_next_age(age: u8) -> u8 {
    age.saturating_add(1).min(UNDERBEAN_MAX_AGE)
}

/// Whether a bush of `age` is drawn with the small shape (`UnderbeanBushBlock.getShape`).
#[must_use]
pub fn underbean_is_baby(age: u8) -> bool {
    age == 0
}

/// Whether a bonemeal on a shimmerweed grows the tall plant.
///
/// Upstream's `ShimmerweedBlock.performBonemeal` places the tall double plant only when its
/// lower half can survive where it stands and `level.isEmptyBlock(pos.above())`; the lower
/// half survives on a supported floor and needs the cell above free.
#[must_use]
pub fn shimmerweed_grows(above_empty: bool, lower_supported: bool) -> bool {
    above_empty && lower_supported
}

// --- the huge mushrooms ------------------------------------------------------------------

/// The indigo mushroom sapling's block id (the jar's `UGBlocks.INDIGO_MUSHROOM`).
pub const INDIGO_MUSHROOM: &str = "undergarden:indigo_mushroom";

/// The huge mushroom the indigo mushroom's growth places (the jar's
/// `UGConfiguredFeatures.HUGE_INDIGO_MUSHROOM`).
pub const HUGE_INDIGO_MUSHROOM: &str = "undergarden:huge_indigo_mushroom";

/// The puff mushroom sapling's block id (the jar's `UGBlocks.PUFF_MUSHROOM`).
pub const PUFF_MUSHROOM: &str = "undergarden:puff_mushroom";

/// The huge mushroom the puff mushroom's growth places (the jar's
/// `UGConfiguredFeatures.HUGE_PUFF_MUSHROOM`).
pub const HUGE_PUFF_MUSHROOM: &str = "undergarden:huge_puff_mushroom";

/// The feature a block's growth places: the mod's own huge mushroom for the indigo and the
/// puff mushroom, the game's choice for every other block.
///
/// Both mushrooms are the `brown_mushroom` template, whose block data names vanilla's
/// `minecraft:huge_brown_mushroom`: growing that would make vanilla's huge brown mushroom.
/// The jar's `UGMushroomBlock` is a `MushroomBlock` handed its own configured feature
/// (`UGConfiguredFeatures.HUGE_INDIGO_MUSHROOM`, `HUGE_PUFF_MUSHROOM`), so each always grows
/// the mod's feature, even where the template had none.
#[must_use]
pub fn grown_feature<'a>(block: &str, feature: Option<&'a str>) -> Option<&'a str> {
    match block {
        INDIGO_MUSHROOM => Some(HUGE_INDIGO_MUSHROOM),
        PUFF_MUSHROOM => Some(HUGE_PUFF_MUSHROOM),
        _ => feature,
    }
}

/// The shears' item id: the item whose carve the gloomgourd refuses.
pub const SHEARS: &str = "minecraft:shears";

/// Whether the gloomgourd refuses the shears carve for a held item.
///
/// The jar's `GloomgourdBlock` (a `PumpkinBlock`) carves into `undergarden:carved_gloomgourd`
/// and pops four `gloomgourd_seeds`; neither id is carried, so the port refuses the carve. The
/// pumpkin template's own carve would make vanilla's `minecraft:carved_pumpkin` and
/// `minecraft:pumpkin_seeds` instead, which must never come out of this block.
#[must_use]
pub fn gloomgourd_refuses_carve(held_is_shears: bool) -> bool {
    held_is_shears
}

// --- the boulder feature ------------------------------------------------------------------

/// How many blobs one `undergarden:boulder` writes: the jar's `for (int l = 0; l < 3; l++)`.
pub const BOULDER_BLOBS: usize = 3;
/// The width of a blob's random box on each axis: the jar's `random.nextInt(5)`.
pub const BOULDER_SPAN: i32 = 5;
/// How fast a blob narrows per unit of box offset: the jar's `0.333F`.
pub const BOULDER_TIGHTNESS: f32 = 0.333;
/// The blob's radius at the centre: the jar's `+ 0.5F`.
pub const BOULDER_BASE_RADIUS: f32 = 0.5;
/// How far above the world's bottom the floor search gives up: the jar's `minBuildHeight + 6`.
pub const BOULDER_FLOOR_MARGIN: i32 = 6;
/// A boulder never places at or above this y: the jar's `pos.getY() >= 110`.
pub const BOULDER_CEILING_Y: i32 = 110;

/// A blob's squared radius, from the jar's `f = (x + y + z) * 0.333F + 0.5F`.
///
/// The jar keeps `f` as a `float` and compares against `(double) (f * f)`, so the product is
/// rounded in `f32` first and only then widened.
#[must_use]
pub fn boulder_radius_squared(x: i32, y: i32, z: i32) -> f64 {
    let f = (x + y + z) as f32 * BOULDER_TIGHTNESS + BOULDER_BASE_RADIUS;
    f64::from(f * f)
}

/// Whether `pos` is in the blob: vanilla's `BlockPos.distSqr(centre) <= (double) (f * f)`.
#[must_use]
pub fn in_boulder_blob(centre: [i32; 3], radius_squared: f64, pos: [i32; 3]) -> bool {
    let [dx, dy, dz] = [pos[0] - centre[0], pos[1] - centre[1], pos[2] - centre[2]];
    let distance_squared = f64::from(dx * dx + dy * dy + dz * dz);
    distance_squared <= radius_squared
}

/// Where the next blob goes: the jar's `pos.offset(-1 + nextInt(2), -nextInt(2), -1 + nextInt(2))`.
#[must_use]
pub fn next_boulder_centre(centre: [i32; 3], draws: [i32; 3]) -> [i32; 3] {
    [
        centre[0] - 1 + draws[0],
        centre[1] - draws[1],
        centre[2] - 1 + draws[2],
    ]
}

/// Whether the floor search ended on a usable origin.
///
/// The jar refuses an origin at or below `minBuildHeight + 6` and one at or above y 110.
#[must_use]
pub fn boulder_origin_usable(y: i32, min_y: i32) -> bool {
    y > min_y + BOULDER_FLOOR_MARGIN && y < BOULDER_CEILING_Y
}

// --- the delta feature --------------------------------------------------------------------

/// The chance the jar draws before giving a delta a rim: `random.nextDouble() < 0.9D`.
pub const DELTA_RIM_CHANCE: f64 = 0.9;
/// The `minecraft:uniform` int providers of the jar's delta configs stay inside this bound
/// (`DeltaFeatureConfiguration`: size and rim size are sampled per axis).
pub const DELTA_SIZE_BOUND: i32 = 16;

/// Whether the jar draws a rim this time: the chance hit and both sampled widths non-zero.
///
/// The jar samples the two rim widths only when the chance hits, and treats a zero width as no
/// rim (`boolean flag2 = flag1 && i != 0 && j != 0`).
#[must_use]
pub fn delta_rim_drawn(next_double: f64, rim_x: i32, rim_z: i32) -> bool {
    next_double < DELTA_RIM_CHANCE && rim_x != 0 && rim_z != 0
}

/// One uniform int draw of `minecraft:uniform(min_inclusive, max_inclusive)`.
///
/// `draw` is `RandomSource.next_int_bound`'s answer, already below the bound; the clamp keeps a
/// caller's out-of-range draw inside the provider's interval instead of leaving it.
#[must_use]
pub fn int_uniform(min: i32, max: i32, draw: i32) -> i32 {
    let bound = max - min + 1;
    min + draw.rem_euclid(bound.max(1))
}

/// One uniform int draw of the jar's delta `IntProvider`s; [`int_uniform`] is the general form.
#[must_use]
pub fn delta_uniform(min: i32, max: i32, draw: i32) -> i32 {
    int_uniform(min, max, draw)
}

/// The horizontal offsets of the jar's `BlockPos.withinManhattan(pos, x, 0, z)` loop, in order.
///
/// Vanilla walks a manhattan ball by increasing `|dx| + |dz|`; the jar's loop breaks once
/// `distManhattan > max(x, z)`, so the visited set is every offset with `|dx| <= x`,
/// `|dz| <= z` and `|dx| + |dz| <= max(x, z)`. Each depth lists `(dx, dz)` and, when `dz != 0`,
/// its mirror `(dx, -dz)` - the order the writes happen in.
#[must_use]
pub fn delta_offsets(x: i32, z: i32) -> Vec<[i32; 2]> {
    let farthest = x.max(z);
    let mut offsets = Vec::new();
    for depth in 0..=farthest {
        let widest = x.min(depth);
        for dx in -widest..=widest {
            let dz = depth - dx.abs();
            if dz > z {
                continue;
            }
            offsets.push([dx, dz]);
            if dz != 0 {
                offsets.push([dx, -dz]);
            }
        }
    }
    offsets
}

/// Whether a six-neighbour air ring lets the delta write at a position.
///
/// The jar tests every direction: a neighbour must be non-air unless it is above, and the
/// neighbour above must be air (`if (isAir && direction != UP || !isAir && direction == UP)
/// return false`). `air` is in the game's direction order: down, up, north, south, west, east.
#[must_use]
pub fn delta_ring_accepts(air: [bool; 6]) -> bool {
    air.into_iter()
        .enumerate()
        .all(|(index, is_air)| is_air == (index == 1))
}

// --- the utherium growth feature ----------------------------------------------------------

/// One uniform float draw of a `minecraft:uniform` float provider: `[min, max)`.
///
/// A 1.21.1 `FloatProvider` carries an inclusive minimum and an exclusive maximum; a decoded
/// config value is a plain number, so the port keeps both bounds and samples itself.
#[must_use]
pub fn float_uniform(min: f32, max: f32, draw: f32) -> f32 {
    min + draw * (max - min)
}

/// The vanilla speleothem height (`DripstoneUtils.getDripstoneHeight`): the pointed shape's
/// height at `distance` from its axis for a base of `radius`, `scale` and `bluntness`.
///
/// The same formula the pin's own large-dripstone feature uses
/// (`horizon-world/src/worldgen/dripstone.rs::speleothem_height`); the jar's utherium crystal
/// is vanilla's dripstone shape under another block.
#[must_use]
pub fn speleothem_height(distance: f64, radius: f64, scale: f64, bluntness: f64) -> f64 {
    let distance = distance.max(bluntness);
    let r = distance / radius * 0.384;
    let part1 = 0.75 * r.powf(1.333_333_333_333_333_3);
    let part2 = r.powf(0.666_666_666_666_666_6);
    let part3 = 0.333_333_333_333_333_3 * r.ln();
    (scale * (part1 - part2 - part3)).max(0.0) / 0.384 * radius
}

/// The crystal's radius from the cave's height: the jar's `Mth.clamp((int)(height * ratio),
/// min, max)`.
///
/// Java's `(int)` cast truncates toward zero, as Rust's `as i32` does; `clamp` reads
/// `max(min, min(max, value))` and the config keeps `min <= max`.
#[must_use]
pub fn crystal_radius(height: i32, ratio: f32, min_radius: i32, max_radius: i32) -> i32 {
    ((height as f32 * ratio) as i32).clamp(min_radius, max_radius)
}

/// The offsets `DripstoneUtils.isCircleMostlyEmbeddedInStone` samples around a centre.
///
/// Vanilla steps the angle by `6 / radius` from 0 while it is below 2π and reads
/// `(cos * radius, sin * radius)` truncated. Java's `Mth.cos`/`Mth.sin` are table
/// approximations; this uses the platform's `f32` functions, so a sample that lands exactly on
/// a cell boundary can differ by one block (recorded in the notes).
#[must_use]
pub fn circle_offsets(radius: i32) -> Vec<[i32; 2]> {
    let mut offsets = Vec::new();
    if radius <= 0 {
        return offsets;
    }
    let increment = 6.0 / radius as f32;
    let mut angle = 0.0f32;
    while angle < (std::f64::consts::PI * 2.0) as f32 {
        let dx = (angle.cos() * radius as f32) as i32;
        let dz = (angle.sin() * radius as f32) as i32;
        offsets.push([dx, dz]);
        angle += increment;
    }
    offsets
}

/// The jar's cluster loop bounds `(half_width, attempts)`: `k = min(height, flag ? 5 : 8)`,
/// `l = flag ? 50 : 15`, where `flag` is its one-in-ten draw `nextFloat() < 0.9`.
#[must_use]
pub fn cluster_bounds(height_sample: i32, nine_in_ten: bool) -> (i32, i32) {
    let half_width = height_sample.min(if nine_in_ten { 5 } else { 8 });
    let attempts = if nine_in_ten { 50 } else { 15 };
    (half_width, attempts)
}

/// One cluster column's height from its manhattan distance: the jar's `distance - i / 2`
/// (Java's truncating division, which Rust's `/` matches for these signs).
#[must_use]
pub fn cluster_column_height(distance: i32, manhattan: i32) -> i32 {
    distance - manhattan / 2
}

// --- the smog vent family ---------------------------------------------------------------

/// The smog vent's cone height (`ventHeight` in the jar's `SmogVentFeature`).
pub const SMOG_VENT_HEIGHT: i32 = 7;

/// The cone's spread `j`: `ventHeight / 4 + nextInt(2)`; the draw is the caller's.
#[must_use]
pub fn smog_vent_spread(draw: i32) -> i32 {
    SMOG_VENT_HEIGHT / 4 + draw
}

/// The cone's reach at `layer`: `(1 - k / ventHeight) * j`, in `f32` as the jar computes it.
#[must_use]
pub fn smog_vent_reach(layer: i32, spread: i32) -> f32 {
    (1.0 - layer as f32 / SMOG_VENT_HEIGHT as f32) * spread as f32
}

/// The cone's half-width at `layer`: `Mth.ceil` of [`smog_vent_reach`].
#[must_use]
pub fn smog_vent_radius(layer: i32, spread: i32) -> i32 {
    smog_vent_reach(layer, spread).ceil() as i32
}

/// Whether the cell `(dx, dz)` is inside the cone's disc: the jar's
/// `(i == 0 && j == 0) || !(f1 * f1 + f2 * f2 > f * f)` with `f1 = |i| - 0.25`.
///
/// The jar's negated `>` is written `<=` (equal for these finite values) to keep clippy's
/// `neg_cmp_op_on_partial_ord` quiet.
#[must_use]
pub fn smog_vent_inside(dx: i32, dz: i32, reach: f32) -> bool {
    if dx == 0 && dz == 0 {
        return true;
    }
    let x = dx.abs() as f32 - 0.25;
    let z = dz.abs() as f32 - 0.25;
    x * x + z * z <= reach * reach
}

/// Whether the cell lies on the cone's square ring: `i == -l || i == l || j == -l || j == l`.
#[must_use]
pub fn smog_vent_on_ring(dx: i32, dz: i32, radius: i32) -> bool {
    dx == -radius || dx == radius || dz == -radius || dz == radius
}

/// The jar's per-cell keep: inside the disc, and on the ring only when `nextFloat() <= 0.75`.
#[must_use]
pub fn smog_vent_keeps(inside: bool, on_ring: bool, draw: f32) -> bool {
    inside && (!on_ring || draw <= 0.75)
}

/// The floor cells the jar writes, in its double loop's order: for each row `dx`, the cells
/// until the first non-air one (the jar's `break` leaves only the inner loop).
#[must_use]
pub fn smog_vent_floor_cells(k1: i32, mut solid: impl FnMut([i32; 2]) -> bool) -> Vec<[i32; 2]> {
    let mut cells = Vec::new();
    for dx in -k1..=k1 {
        for dz in -k1..=k1 {
            if solid([dx, dz]) {
                break;
            }
            cells.push([dx, dz]);
        }
    }
    cells
}

/// The jar's `7x7` base: the pad's half-width (`for i in -3..4`).
pub const ICE_PILLAR_PAD_RADIUS: i32 = 3;

/// The jar's `placeHangOff`: `random.nextInt(10) != 0` places one side block.
#[must_use]
pub fn ice_pillar_hang_off(draw: i32) -> bool {
    draw != 0
}

/// The jar's `7x7` base test: `random.nextInt(10) < 10 - |i| * |j|`.
#[must_use]
pub fn ice_pillar_pad_keeps(i: i32, j: i32, draw: i32) -> bool {
    draw < 10 - i.abs() * j.abs()
}

/// The jar's descent: every empty cell from `origin_y` down to the first non-empty one.
///
/// The jar fills a cell then moves down, and returns early at the world's bottom (its
/// `isOutsideBuildHeight` check) without filling below `min_y`; the answer is top-down, the
/// origin first, so its last entry is the lowest filled cell.
#[must_use]
pub fn ice_pillar_column(
    origin_y: i32,
    min_y: i32,
    mut empty: impl FnMut(i32) -> bool,
) -> Vec<i32> {
    let mut filled = Vec::new();
    let mut y = origin_y;
    while empty(y) {
        if y < min_y {
            break;
        }
        filled.push(y);
        y -= 1;
    }
    filled
}

/// The jar's base drop: descend at most three empty cells from `start_y`.
#[must_use]
pub fn ice_pillar_pad_y(start_y: i32, mut empty: impl FnMut(i32) -> bool) -> i32 {
    let mut y = start_y;
    let mut left = 3;
    while empty(y - 1) {
        y -= 1;
        left -= 1;
        if left <= 0 {
            break;
        }
    }
    y
}

// --- the glitterkelp feature ---------------------------------------------------------------

/// The sea level the glitterkelp stops at: the jar's `int oceanY = 32`.
pub const GLITTERKELP_OCEAN_Y: i32 = 32;
/// The exclusive bound of the length draw: the jar's `random.nextInt(10)`.
pub const GLITTERKELP_LENGTH_BOUND: i32 = 10;
/// The first age a placed head may take: the jar's `random.nextInt(4) + 20`.
pub const GLITTERKELP_AGE_BASE: i32 = 20;
/// The exclusive bound of the age draw: the jar's `random.nextInt(4)`.
pub const GLITTERKELP_AGE_SPREAD: i32 = 4;

/// Whether the feature may start at this height: the jar's `if (pos.getY() < oceanY)`.
#[must_use]
pub fn glitterkelp_in_ocean(y: i32) -> bool {
    y < GLITTERKELP_OCEAN_Y
}

/// The column's length draw: the jar's `int k = 1 + random.nextInt(10)` (1 to 10).
#[must_use]
pub fn glitterkelp_length(draw: i32) -> i32 {
    1 + draw
}

/// The head's age: the jar's `random.nextInt(4) + 20` (20 to 23).
#[must_use]
pub fn glitterkelp_age(draw: i32) -> i32 {
    GLITTERKELP_AGE_BASE + draw
}

/// One glitterkelp column's plan: what the jar's loop writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlitterkelpPlan {
    /// The cells the body block goes in, bottom-up.
    pub bodies: Vec<i32>,
    /// The cell the head goes in, written after the bodies.
    pub head: Option<i32>,
}

/// The jar's `GlitterkelpFeature.place` loop over one column.
///
/// `water(y)` is whether the block at `y` is water, `supports_origin` the kelp family's survival
/// rule at the origin (the cell below it is a support or the family), and `head_below_origin`
/// whether the cell under the origin already holds a glitterkelp head.
#[must_use]
pub fn glitterkelp_plan(
    origin_y: i32,
    length: i32,
    mut water: impl FnMut(i32) -> bool,
    supports_origin: bool,
    head_below_origin: bool,
) -> GlitterkelpPlan {
    let mut plan = GlitterkelpPlan::default();
    if !glitterkelp_in_ocean(origin_y) || !water(origin_y) {
        return plan;
    }
    // Whether the cell below the current one can carry the column: the support at the origin,
    // then the bodies this plan has written.
    let anchored = supports_origin;
    for l in 0..=length {
        let y = origin_y + l;
        if water(y) && water(y + 1) && anchored {
            if l == length {
                plan.head = Some(y);
            } else {
                plan.bodies.push(y);
            }
        } else if l > 0 {
            if anchored && !(l == 1 && head_below_origin) {
                plan.head = Some(y - 1);
            }
            break;
        }
    }
    plan
}

// --- the droopvine feature ---------------------------------------------------------------

/// The jar's attempt count: `for (int i = 0; i < 100; ++i)`.
pub const DROOPVINE_TRIES: i32 = 100;
/// The exclusive bound of the base length draw: `Mth.nextInt(random, 1, 8)`.
pub const DROOPVINE_LENGTH_BOUND: i32 = 8;
/// The smallest head age: `Mth.nextInt(random, min, max)` with `min = 17`.
pub const DROOPVINE_AGE_MIN: i32 = 17;
/// The exclusive bound of the age draw, `max - min + 1` for `max = 25`.
pub const DROOPVINE_AGE_SPREAD: i32 = 9;

/// One attempt's offset from the origin, the six draws in the jar's argument order:
/// `(nextInt(8) - nextInt(8), nextInt(2) - nextInt(7), nextInt(8) - nextInt(8))`.
#[must_use]
pub fn droopvine_offset(x1: i32, x2: i32, y1: i32, y2: i32, z1: i32, z2: i32) -> [i32; 3] {
    [x1 - x2, y1 - y2, z1 - z2]
}

/// The column length: the base draw `1..=8`, doubled when `nextInt(6) == 0`, then forced to 1
/// when `nextInt(5) == 0` (the jar applies the short draw last, so it wins).
#[must_use]
pub fn droopvine_length(base: i32, double_draw: i32, short_draw: i32) -> i32 {
    let mut length = base;
    if double_draw == 0 {
        length *= 2;
    }
    if short_draw == 0 {
        length = 1;
    }
    length
}

/// The head's age: `Mth.nextInt(random, 17, 25)`.
#[must_use]
pub fn droopvine_age(draw: i32) -> i32 {
    DROOPVINE_AGE_MIN + draw
}

/// One droopvine column's plan: what the jar's `placeDroopvineColumn` loop writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DroopvinePlan {
    /// The cells the body block goes in, top-down, as offsets below the candidate origin.
    pub bodies: Vec<i32>,
    /// The cell the head goes in, written after the bodies.
    pub head: Option<i32>,
}

/// The jar's `placeDroopvineColumn` loop over one column.
///
/// `empty(i)` is whether the cell `i` below the candidate origin is empty. The loop runs
/// `0..=length`, moving one cell down each pass, and stops at the first cell it can head.
#[must_use]
pub fn droopvine_plan(length: i32, mut empty: impl FnMut(i32) -> bool) -> DroopvinePlan {
    let mut plan = DroopvinePlan::default();
    for i in 0..=length {
        if empty(i) {
            if i == length || !empty(i + 1) {
                plan.head = Some(i);
                break;
            }
            plan.bodies.push(i);
        }
    }
    plan
}

// --- the mine's chest loot ---------------------------------------------------------------

/// The two chest tables the carried `depleted_mine` templates name: `clutter/chest_1` rolls the
/// normal one, `clutter/dirt_mound_1` and `clutter/dreadrock_mound_1` the mound.
pub const MINE_CHEST_TABLES: [&str; 2] = [
    "undergarden:chests/depleted_mine/mound",
    "undergarden:chests/depleted_mine/normal",
];

/// Every item id a chest loot table declares, one per `"name"` entry, in file order.
///
/// A minimal scan rather than a JSON parser: the carried tables are the jar's own files and
/// `tools/carry.py --check` pins their bytes, so the one key this needs is an entry's `name`.
/// `minecraft:empty` (and a tag entry) declares none and is skipped.
#[must_use]
pub fn chest_entry_ids(table: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut rest = table;
    while let Some(at) = rest.find("\"name\"") {
        rest = &rest[at + "\"name\"".len()..];
        let Some(colon) = rest.find(':') else { break };
        let after = &rest[colon + 1..];
        let Some(open) = after.find('"') else { break };
        let tail = &after[open + 1..];
        let Some(close) = tail.find('"') else { break };
        ids.push(tail[..close].to_owned());
        rest = &tail[close + 1..];
    }
    ids
}

// --- the carried recipes ------------------------------------------------------------------

/// The recipes this port carries, and what each makes: (recipe id, result id, result count).
///
/// Every one is a jar recipe whose result and every ingredient resolve to ids or tags this port
/// carries (`tools/carry.py` selects them by exactly that rule); all but the stonecutting one
/// run at a crafting table.
pub const CARRIED_RECIPES: [(&str, &str, u32); 6] = [
    ("coarse_deepsoil", "undergarden:coarse_deepsoil", 4),
    ("coarse_deepsoil_to_normal", "undergarden:deepsoil", 1),
    (
        "depthrock_pebble_stonecutting",
        "undergarden:depthrock_pebble",
        9,
    ),
    ("pebbles_to_depthrock", "undergarden:depthrock", 1),
    ("smogstem_planks", "undergarden:smogstem_planks", 4),
    ("smogstem_wood", "undergarden:smogstem_wood", 3),
];

/// The result of one carried recipe, as (id, count), read from its JSON text.
///
/// A minimal scan rather than a JSON parser: the carried recipes are the jar's own files and
/// `tools/carry.py --check` pins their bytes, so the two keys this needs are the result's `id`
/// and its `count` (an absent `count` is one, vanilla's codec default). A recipe whose result is
/// not an object answers none.
#[must_use]
pub fn recipe_result(recipe: &str) -> Option<(String, u32)> {
    let result = &recipe[recipe.find("\"result\"")?..];
    let result = &result[..=result.find('}')?];
    let id = quoted_after(result, "\"id\"")?;
    let count = number_after(result, "\"count\"").unwrap_or(1);
    Some((id, count))
}

/// The quoted string after `key` in `text`.
fn quoted_after(text: &str, key: &str) -> Option<String> {
    let rest = &text[text.find(key)? + key.len()..];
    let tail = &rest[rest.find('"')? + 1..];
    Some(tail[..tail.find('"')?].to_owned())
}

/// The positive integer after `key` in `text`.
fn number_after(text: &str, key: &str) -> Option<u32> {
    let rest = &text[text.find(key)? + key.len()..];
    let digits: String = rest[rest.find(':')? + 1..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_carries_the_jars_rows_exactly() {
        // (jar row, biome, continentalness, erosion, humidity, temperature, weirdness, depth)
        type JarRow = (usize, &'static str, f32, f32, f32, f32, (f32, f32), f32);
        let jar: [JarRow; 23] = [
            (
                0,
                "undergarden:forgotten_field",
                0.0,
                0.0,
                0.0,
                0.0,
                (-0.75, -0.75),
                0.0,
            ),
            (
                1,
                "undergarden:ancient_sea",
                0.0,
                0.0,
                0.0,
                0.0,
                (-0.75, -0.75),
                -1.0,
            ),
            (
                2,
                "undergarden:ink_mushroom_bog",
                -0.5,
                0.75,
                0.0,
                0.0,
                (-0.7, -0.7),
                0.0,
            ),
            (
                4,
                "undergarden:indigo_mushroom_bog",
                -0.2,
                0.85,
                0.0,
                0.0,
                (-0.65, -0.65),
                0.0,
            ),
            (
                6,
                "undergarden:veil_mushroom_bog",
                -0.4,
                0.8,
                0.0,
                0.0,
                (-0.6, -0.6),
                0.0,
            ),
            (
                7,
                "undergarden:dead_sea",
                -0.4,
                0.8,
                0.0,
                0.0,
                (-0.6, -0.6),
                -1.0,
            ),
            (
                8,
                "undergarden:blood_mushroom_bog",
                -0.65,
                0.85,
                0.0,
                0.0,
                (-0.6, -0.6),
                0.0,
            ),
            (
                9,
                "undergarden:dead_sea",
                -0.65,
                0.85,
                0.0,
                0.0,
                (-0.6, -0.6),
                -1.0,
            ),
            (
                10,
                "undergarden:gronglegrowth",
                -0.3,
                -0.6,
                0.0,
                0.2,
                (0.75, 0.75),
                0.0,
            ),
            (
                12,
                "undergarden:barren_abyss",
                -0.15,
                0.0,
                -0.2,
                0.0,
                (-1.0, -0.8),
                0.0,
            ),
            (
                13,
                "undergarden:dead_sea",
                -0.15,
                0.0,
                -0.2,
                0.0,
                (-1.0, -0.8),
                -1.0,
            ),
            (
                14,
                "undergarden:smog_spires",
                -0.2,
                0.0,
                0.0,
                0.0,
                (-1.0, -0.825),
                0.0,
            ),
            (
                15,
                "undergarden:dead_sea",
                -0.2,
                0.0,
                0.0,
                0.0,
                (-1.0, -0.825),
                -1.0,
            ),
            (
                16,
                "undergarden:wigglewood_forest",
                -0.2,
                0.0,
                0.0,
                0.0,
                (0.45, 0.45),
                0.0,
            ),
            (
                18,
                "undergarden:dense_forest",
                -0.15,
                0.0,
                0.0,
                0.0,
                (0.45, 0.45),
                0.0,
            ),
            (
                20,
                "undergarden:smogstem_forest",
                0.1,
                0.0,
                0.0,
                0.0,
                (0.6, 0.6),
                0.0,
            ),
            (
                22,
                "undergarden:frosty_smogstem_forest",
                0.4,
                0.0,
                0.0,
                0.0,
                (0.85, 0.85),
                0.0,
            ),
            (
                23,
                "undergarden:icy_sea",
                0.4,
                0.0,
                0.0,
                0.0,
                (0.85, 0.85),
                -1.0,
            ),
            (
                24,
                "undergarden:frostfields",
                0.9,
                0.0,
                0.0,
                0.0,
                (1.0, 1.0),
                0.0,
            ),
            (
                25,
                "undergarden:icy_sea",
                0.9,
                0.0,
                0.0,
                0.0,
                (1.0, 1.0),
                -1.0,
            ),
            (
                26,
                "undergarden:depths",
                0.0,
                0.0,
                0.0,
                0.0,
                (0.0, 0.0),
                -2.0,
            ),
            (
                28,
                "undergarden:puff_mushroom_forest",
                0.0,
                0.0,
                0.0,
                1.5,
                (0.0, 0.0),
                -2.0,
            ),
            (
                29,
                "undergarden:rogdorium_grove",
                0.0,
                -1.0,
                0.0,
                0.0,
                (0.0, 0.0),
                -2.0,
            ),
        ];
        // Jar row 27 is the one row whose erosion is an interval ([0.7, 1.0]) instead of a
        // point, so it is pinned apart from the point-row tuples above.
        let infected = (
            27usize,
            "undergarden:infected_depths",
            0.0f32,
            (0.7f32, 1.0f32),
            0.0f32,
            0.0f32,
            (0.0f32, 0.0f32),
            -2.0f32,
        );
        assert_eq!(
            POINTS.len(),
            jar.len() + 1,
            "one carried row per table entry"
        );
        let (before, rest) = POINTS.split_at(21);
        let (row27, after) = rest.split_first().expect("row 27 is carried");
        assert_eq!(row27.biome, infected.1);
        assert_eq!(row27.continentalness, (infected.2, infected.2));
        assert_eq!(
            row27.erosion, infected.3,
            "row 27's erosion is the jar's interval"
        );
        assert_eq!(row27.humidity, (infected.4, infected.4));
        assert_eq!(row27.temperature, (infected.5, infected.5));
        assert_eq!(row27.weirdness, infected.6);
        assert_eq!(row27.depth, (infected.7, infected.7));
        assert_eq!(row27.offset, 0.0);
        for (
            point,
            (row, biome, continentalness, erosion, humidity, temperature, weirdness, depth),
        ) in before.iter().chain(after).zip(jar)
        {
            assert_eq!(point.biome, biome, "row {row}: the biome is the jar's");
            assert_eq!(
                point.continentalness,
                (continentalness, continentalness),
                "row {row}"
            );
            assert_eq!(point.depth, (depth, depth), "row {row}");
            assert_eq!(point.erosion, (erosion, erosion), "row {row}");
            assert_eq!(point.weirdness, weirdness, "row {row}");
            assert_eq!(point.temperature, (temperature, temperature), "row {row}");
            assert_eq!(point.humidity, (humidity, humidity), "row {row}");
            assert_eq!(point.offset, 0.0, "row {row}");
        }
    }

    #[test]
    fn the_possible_biomes_are_the_carried_rows_distinct_and_in_first_occurrence_order() {
        let mut first: Vec<&str> = Vec::new();
        for point in &POINTS {
            if !first.contains(&point.biome) {
                first.push(point.biome);
            }
        }
        assert_eq!(
            BIOMES.to_vec(),
            first,
            "one biome per distinct id, jar order"
        );
        let mut unique = BIOMES.to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), BIOMES.len(), "no biome repeats");
    }

    #[test]
    fn depth_follows_the_routers_range_choice() {
        assert_eq!(
            depth_at(-65),
            0.0,
            "below the floor is the out-of-range arm"
        );
        assert_eq!(depth_at(-64), -2.0, "the deepest band starts at min_y");
        assert_eq!(depth_at(-1), -2.0);
        assert_eq!(depth_at(0), -1.0, "0 to 32 is the sea band");
        assert_eq!(depth_at(31), -1.0);
        assert_eq!(depth_at(32), 0.0, "32 leaves the sea band");
        assert_eq!(depth_at(MAX_Y), 0.0);
        assert_eq!(depth_at(4096), 0.0);
    }

    #[test]
    fn every_carried_row_answers_itself() {
        for point in &POINTS {
            let climate = midpoint(point);
            assert_eq!(biome_at(&climate), point.biome, "{}", point.biome);
        }
    }

    #[test]
    fn a_cell_outside_the_table_answers_the_nearest_covered_biome() {
        // Frostfields sits at (0.9, 0, 0, 0, 1.0), 0.01 from this cell; smogstem_forest is
        // 0.81 + 0.16 away, so the corner answers the nearer one even though neither covers it.
        assert_eq!(
            biome_at(&sample(1.0, 0.0, 0.0, 0.0, 1.0, 0.0)),
            "undergarden:frostfields"
        );
        // A cell in the far corner of the climate space: wigglewood_forest sits 21.6425 away,
        // dense_forest 21.825, so the corner answers the nearer one even though neither covers it.
        assert_eq!(
            biome_at(&sample(-2.0, 2.0, 2.0, 2.0, 2.0, 2.0)),
            "undergarden:wigglewood_forest"
        );
        // The puff mushroom forest sits at temperature 1.5 on the depth -2 band, 4.25 from this
        // cell; depths is 8 away (its temperature is 0), so the forest answers it.
        assert_eq!(
            biome_at(&sample(0.0, 0.0, 2.0, 2.0, 0.0, -2.0)),
            "undergarden:puff_mushroom_forest"
        );
    }

    #[test]
    fn a_tie_keeps_the_earlier_row() {
        // The only distance between these two rows is depth: 0 and -1, so -0.5 is a tie.
        let tie = sample(0.0, 0.0, 0.0, 0.0, -0.75, -0.5);
        assert_eq!(fitness(&POINTS[0], &tie), fitness(&POINTS[1], &tie));
        assert_eq!(biome_at(&tie), "undergarden:forgotten_field");
    }

    #[test]
    fn an_offset_counts_as_farther_away() {
        // The two surface rows sit symmetrically about this cell: dense_forest is 0.125 short
        // of its continentalness and 0.075 over its weirdness, smogstem_forest the same the
        // other way, so their fitnesses are equal and the earlier row wins.
        let dense = *POINTS
            .iter()
            .find(|point| point.biome == "undergarden:dense_forest")
            .expect("dense_forest is carried");
        let smogstem = *POINTS
            .iter()
            .find(|point| point.biome == "undergarden:smogstem_forest")
            .expect("smogstem_forest is carried");
        let between = sample(-0.025, 0.0, 0.0, 0.0, 0.525, 0.0);
        let dense_fitness = fitness(&dense, &between);
        let smogstem_fitness = fitness(&smogstem, &between);
        assert!(
            (dense_fitness - smogstem_fitness).abs() < 1e-6,
            "{dense_fitness} vs {smogstem_fitness}"
        );
        assert_eq!(
            biome_at(&between),
            dense.biome,
            "a tie keeps the earlier row"
        );
        let mut offset = dense;
        offset.offset = 0.5;
        assert_eq!(
            fitness(&offset, &between),
            dense_fitness + 0.5,
            "an offset adds to the row's sum"
        );
        assert!(
            fitness(&offset, &between) > fitness(&smogstem, &between),
            "half a unit of offset outweighs a tie"
        );
    }

    #[test]
    fn bedrock_caps_both_ends_of_the_column() {
        for layer in [Layer::Surface, Layer::UnderSurface, Layer::Filler] {
            assert_eq!(block_at(layer, MIN_Y, BIOMES[0]), "minecraft:bedrock");
            assert_eq!(block_at(layer, MAX_Y, BIOMES[0]), "minecraft:bedrock");
        }
        assert_eq!(
            block_at(Layer::Surface, -63, BIOMES[0]),
            "undergarden:depthrock"
        );
        assert_eq!(
            block_at(Layer::Surface, 126, BIOMES[0]),
            "undergarden:depthrock"
        );
    }

    #[test]
    fn the_filler_is_depthrock_everywhere_between() {
        assert_eq!(
            block_at(Layer::Filler, 0, BIOMES[0]),
            "undergarden:depthrock"
        );
        assert_eq!(
            block_at(Layer::Filler, 64, BIOMES[2]),
            "undergarden:depthrock"
        );
        assert_eq!(
            block_at(Layer::Filler, -20, BIOMES[4]),
            "undergarden:depthrock"
        );
    }

    #[test]
    fn the_sediment_band_covers_y_0_to_32() {
        for biome in [BIOMES[0], BIOMES[2], BIOMES[3]] {
            assert_eq!(block_at(Layer::Surface, 0, biome), "undergarden:sediment");
            assert_eq!(block_at(Layer::Surface, 32, biome), "undergarden:sediment");
            assert_eq!(
                block_at(Layer::Surface, 33, biome),
                "undergarden:deepturf_block"
            );
            assert_eq!(
                block_at(Layer::UnderSurface, 0, biome),
                "undergarden:sediment"
            );
        }
    }

    #[test]
    fn deepturf_covers_the_floor_and_deepsoil_sits_under_it() {
        assert_eq!(
            block_at(Layer::Surface, 60, BIOMES[0]),
            "undergarden:deepturf_block"
        );
        assert_eq!(
            block_at(Layer::UnderSurface, 60, BIOMES[0]),
            "undergarden:deepsoil"
        );
        assert_eq!(
            block_at(Layer::Surface, -1, BIOMES[0]),
            "undergarden:depthrock",
            "the cover rule needs y >= 0, so the floor below 0 is the default block"
        );
    }

    #[test]
    fn the_depths_biome_is_dreadrock() {
        assert_eq!(
            block_at(Layer::Surface, 60, "undergarden:depths"),
            "undergarden:dreadrock"
        );
        assert_eq!(
            block_at(Layer::UnderSurface, -20, "undergarden:depths"),
            "undergarden:dreadrock"
        );
    }

    #[test]
    fn the_infected_depths_row_shares_the_depths_branch() {
        // The jar's surface branch names both biomes in one `biome_is`: dreadrock covers the
        // surface and the under-surface (the coarse-deepsoil noise arm is not modelled).
        assert_eq!(
            block_at(Layer::Surface, 60, "undergarden:infected_depths"),
            "undergarden:dreadrock"
        );
        assert_eq!(
            block_at(Layer::UnderSurface, -20, "undergarden:infected_depths"),
            "undergarden:dreadrock"
        );
    }

    #[test]
    fn the_abyss_pair_models_the_surface_rules_deterministic_arm() {
        // The jar's branch for barren_abyss/dead_sea runs on the under-surface layer: a noise
        // arm mixes coarse deepsoil in and the sequence's fallback is depthrock. The model takes
        // the fallback (the noise arm is not modelled); the surface layer keeps the default
        // deepturf cover because the branch only fires for the under-surface depth.
        for biome in ["undergarden:barren_abyss", "undergarden:dead_sea"] {
            assert_eq!(
                block_at(Layer::UnderSurface, 60, biome),
                "undergarden:depthrock",
                "{biome}"
            );
            assert_eq!(
                block_at(Layer::Surface, 60, biome),
                "undergarden:deepturf_block",
                "{biome}"
            );
        }
    }

    #[test]
    fn the_spires_branch_models_the_sequences_fallback() {
        // Same shape as the abyss pair's branch: a noise arm puts coarse deepsoil on the
        // under-surface depth and the fallback is ashen deepturf. The model takes the fallback.
        assert_eq!(
            block_at(Layer::UnderSurface, 60, "undergarden:smog_spires"),
            "undergarden:ashen_deepturf_block"
        );
        assert_eq!(
            block_at(Layer::Surface, 60, "undergarden:smog_spires"),
            "undergarden:deepturf_block"
        );
    }

    #[test]
    fn the_puff_forest_branch_is_coarse_deepsoil_under_the_surface() {
        // The jar's puff mushroom forest branch fires on the under-surface depth only and
        // writes coarse deepsoil there; the surface layer keeps the y < 0 default (depthrock).
        assert_eq!(
            block_at(Layer::UnderSurface, -20, "undergarden:puff_mushroom_forest"),
            "undergarden:coarse_deepsoil"
        );
        assert_eq!(
            block_at(Layer::Surface, -20, "undergarden:puff_mushroom_forest"),
            "undergarden:depthrock"
        );
    }

    #[test]
    fn the_frost_branch_models_its_sequence_arms() {
        // The jar's frost branch (frostfields/icy_sea/frosty_smogstem_forest): under the surface
        // depth a powder-snow noise arm mixes powder snow in and the deterministic arm is frozen
        // deepturf; a later branch turns what is left into shiverstone. The model takes the
        // deterministic arm at the surface and the later branch below it (the filler layer keeps
        // the noise default).
        assert_eq!(
            block_at(Layer::Surface, 60, "undergarden:frostfields"),
            "undergarden:frozen_deepturf_block"
        );
        assert_eq!(
            block_at(Layer::UnderSurface, 60, "undergarden:frostfields"),
            "undergarden:shiverstone"
        );
        // The icy sea is in both frost branches: a later one turns whatever the rule left into
        // shiverstone at either depth.
        assert_eq!(
            block_at(Layer::Surface, 60, "undergarden:icy_sea"),
            "undergarden:shiverstone"
        );
        assert_eq!(
            block_at(Layer::UnderSurface, 60, "undergarden:icy_sea"),
            "undergarden:shiverstone"
        );
        // The frosty smogstem forest shares the frostfields' branch: the deterministic surface
        // arm, then shiverstone below it.
        assert_eq!(
            block_at(Layer::Surface, 60, "undergarden:frosty_smogstem_forest"),
            "undergarden:frozen_deepturf_block"
        );
        assert_eq!(
            block_at(
                Layer::UnderSurface,
                60,
                "undergarden:frosty_smogstem_forest"
            ),
            "undergarden:shiverstone"
        );
    }

    #[test]
    fn the_frosty_forest_row_is_the_icy_seas_surface_twin() {
        // Jar row 22 is the icy sea's own climate (0.4, 0.0, 0.0, 0.0, 0.85) at depth 0: the two
        // rows differ only in depth, so one cell answers the forest above y 32 and the sea in
        // the 0..32 band the router gives depth -1.
        assert_eq!(
            biome_at(&sample(0.4, 0.0, 0.0, 0.0, 0.85, 0.0)),
            "undergarden:frosty_smogstem_forest"
        );
        assert_eq!(
            biome_at(&sample(0.4, 0.0, 0.0, 0.0, 0.85, -1.0)),
            "undergarden:icy_sea"
        );
    }

    #[test]
    fn the_wigglewood_forest_is_the_dense_forests_continental_neighbour() {
        // Jar rows 16 and 18 share weirdness 0.45 and differ only in continentalness (-0.2 and
        // -0.15): halfway between them the two fitnesses agree to f32 rounding, and a cell on
        // either side answers that row - the wigglewood row is carried between them.
        let wiggle = *POINTS
            .iter()
            .find(|point| point.biome == "undergarden:wigglewood_forest")
            .expect("wigglewood_forest is carried");
        let dense = *POINTS
            .iter()
            .find(|point| point.biome == "undergarden:dense_forest")
            .expect("dense_forest is carried");
        let between = sample(-0.175, 0.0, 0.0, 0.0, 0.45, 0.0);
        let wiggle_fitness = fitness(&wiggle, &between);
        let dense_fitness = fitness(&dense, &between);
        assert!(
            (wiggle_fitness - dense_fitness).abs() < 1e-6,
            "{wiggle_fitness} vs {dense_fitness}"
        );
        assert_eq!(
            biome_at(&sample(-0.19, 0.0, 0.0, 0.0, 0.45, 0.0)),
            "undergarden:wigglewood_forest"
        );
        assert_eq!(
            biome_at(&sample(-0.16, 0.0, 0.0, 0.0, 0.45, 0.0)),
            "undergarden:dense_forest"
        );
    }

    #[test]
    fn the_gronglegrowth_row_is_the_jars_only_mild_row() {
        // Jar row 10: (continentalness -0.3, erosion -0.6, humidity 0, temperature 0.2,
        // weirdness 0.75, depth 0). Its temperature is the jar's only one strictly between
        // the cold 0.0 rows and the puff forest's 1.5.
        let row = *POINTS
            .iter()
            .find(|point| point.biome == "undergarden:gronglegrowth")
            .expect("gronglegrowth is carried");
        assert_eq!(row.temperature, (0.2, 0.2));
        assert_eq!(row.continentalness, (-0.3, -0.3));
        assert_eq!(row.erosion, (-0.6, -0.6));
        assert_eq!(row.weirdness, (0.75, 0.75));
        assert_eq!(row.depth, (0.0, 0.0));
        let mild: Vec<&str> = POINTS
            .iter()
            .filter(|point| point.temperature.0 > 0.0 && point.temperature.0 < 1.5)
            .map(|point| point.biome)
            .collect();
        assert_eq!(
            mild,
            vec!["undergarden:gronglegrowth"],
            "the jar's only mild row"
        );
        // No material-rule branch names it: the default cover (deepturf above y 0, depthrock
        // below) is what the row gets.
        assert_eq!(
            block_at(Layer::Surface, 60, row.biome),
            "undergarden:deepturf_block"
        );
        assert_eq!(
            block_at(Layer::Filler, 60, row.biome),
            "undergarden:depthrock"
        );
        assert_eq!(
            block_at(Layer::Surface, -1, row.biome),
            "undergarden:depthrock"
        );
    }

    #[test]
    fn the_rogdorium_grove_writes_its_cover_below_the_default_covers_y_gate() {
        // Jar row 29 is the table's last row and a depth -2 row, and its material-rule branch is
        // the default cover without the `y_above(0)` gate: below y 0 the default cover writes
        // nothing and this branch still writes deepturf over deepsoil.
        let row = *POINTS
            .iter()
            .find(|point| point.biome == "undergarden:rogdorium_grove")
            .expect("rogdorium_grove is carried");
        assert_eq!(POINTS.last().map(|point| point.biome), Some(row.biome));
        assert_eq!(BIOMES.last(), Some(&row.biome));
        assert_eq!(row.continentalness, (0.0, 0.0));
        assert_eq!(row.erosion, (-1.0, -1.0));
        assert_eq!(row.humidity, (0.0, 0.0));
        assert_eq!(row.temperature, (0.0, 0.0));
        assert_eq!(row.weirdness, (0.0, 0.0));
        assert_eq!(row.depth, (-2.0, -2.0));
        assert_eq!(
            block_at(Layer::Surface, -10, row.biome),
            "undergarden:deepturf_block"
        );
        assert_eq!(
            block_at(Layer::UnderSurface, -10, row.biome),
            "undergarden:deepsoil"
        );
        assert_eq!(
            block_at(Layer::Filler, -10, row.biome),
            "undergarden:depthrock"
        );
        // The default cover is y-gated: a depth -2 row without a branch answers depthrock there.
        assert_eq!(
            block_at(Layer::Surface, -10, "undergarden:puff_mushroom_forest"),
            "undergarden:depthrock"
        );
        // Above the gate both answer the same cover.
        assert_eq!(
            block_at(Layer::Surface, 40, row.biome),
            "undergarden:deepturf_block"
        );
        assert_eq!(
            block_at(Layer::UnderSurface, 40, row.biome),
            "undergarden:deepsoil"
        );
    }

    #[test]
    fn status_names_the_dimension_the_counts_and_the_cells() {
        let lines = status_lines();
        let joined = lines.join("\n");
        assert!(
            lines
                .iter()
                .any(|line| line.contains("dimension=undergarden:undergarden")),
            "{joined}"
        );
        assert!(
            lines.iter().any(|line| line.contains("biomes=20")),
            "{joined}"
        );
        assert!(
            lines.iter().any(|line| line.contains("points=24")),
            "{joined}"
        );
        for (climate, biome) in sample_cells() {
            assert!(
                lines.iter().any(|line| line.contains(biome)
                    && line.contains(&format!("{:.2}", climate.weirdness))),
                "no cell line for {biome} in {joined}"
            );
        }
    }

    #[test]
    fn the_cell_lines_are_the_ones_the_in_game_leg_greps() {
        // `tools/e2e.sh` assertion A greps these exact strings; keep the two in step.
        let expected = [
            "undergarden: cell(0.00, 0.00, 0.00, 0.00, -0.75, 0.00)=undergarden:forgotten_field",
            "undergarden: cell(0.00, 0.00, 0.00, 0.00, -0.75, -1.00)=undergarden:ancient_sea",
            "undergarden: cell(-0.50, 0.75, 0.00, 0.00, -0.70, 0.00)=undergarden:ink_mushroom_bog",
            "undergarden: cell(-0.20, 0.85, 0.00, 0.00, -0.65, 0.00)=undergarden:indigo_mushroom_bog",
            "undergarden: cell(-0.40, 0.80, 0.00, 0.00, -0.60, 0.00)=undergarden:veil_mushroom_bog",
            "undergarden: cell(-0.40, 0.80, 0.00, 0.00, -0.60, -1.00)=undergarden:dead_sea",
            "undergarden: cell(-0.65, 0.85, 0.00, 0.00, -0.60, 0.00)=undergarden:blood_mushroom_bog",
            "undergarden: cell(-0.65, 0.85, 0.00, 0.00, -0.60, -1.00)=undergarden:dead_sea",
            "undergarden: cell(-0.30, -0.60, 0.00, 0.20, 0.75, 0.00)=undergarden:gronglegrowth",
            "undergarden: cell(-0.15, 0.00, -0.20, 0.00, -0.90, 0.00)=undergarden:barren_abyss",
            "undergarden: cell(-0.15, 0.00, -0.20, 0.00, -0.90, -1.00)=undergarden:dead_sea",
            "undergarden: cell(-0.20, 0.00, 0.00, 0.00, -0.91, 0.00)=undergarden:smog_spires",
            "undergarden: cell(-0.20, 0.00, 0.00, 0.00, -0.91, -1.00)=undergarden:dead_sea",
            "undergarden: cell(-0.20, 0.00, 0.00, 0.00, 0.45, 0.00)=undergarden:wigglewood_forest",
            "undergarden: cell(-0.15, 0.00, 0.00, 0.00, 0.45, 0.00)=undergarden:dense_forest",
            "undergarden: cell(0.10, 0.00, 0.00, 0.00, 0.60, 0.00)=undergarden:smogstem_forest",
            "undergarden: cell(0.40, 0.00, 0.00, 0.00, 0.85, 0.00)=undergarden:frosty_smogstem_forest",
            "undergarden: cell(0.40, 0.00, 0.00, 0.00, 0.85, -1.00)=undergarden:icy_sea",
            "undergarden: cell(0.90, 0.00, 0.00, 0.00, 1.00, 0.00)=undergarden:frostfields",
            "undergarden: cell(0.90, 0.00, 0.00, 0.00, 1.00, -1.00)=undergarden:icy_sea",
            "undergarden: cell(0.00, 0.00, 0.00, 0.00, 0.00, -2.00)=undergarden:depths",
            "undergarden: cell(0.00, 0.85, 0.00, 0.00, 0.00, -2.00)=undergarden:infected_depths",
            "undergarden: cell(0.00, 0.00, 0.00, 1.50, 0.00, -2.00)=undergarden:puff_mushroom_forest",
            "undergarden: cell(0.00, -1.00, 0.00, 0.00, 0.00, -2.00)=undergarden:rogdorium_grove",
        ];
        let got: Vec<String> = sample_cells()
            .iter()
            .map(|(climate, _)| cell_line(climate))
            .collect();
        assert_eq!(got, expected);
    }

    #[test]
    fn the_sample_cells_are_seed_independent_and_one_per_row() {
        let cells = sample_cells();
        assert_eq!(cells.len(), POINTS.len());
        for ((climate, biome), point) in cells.iter().zip(POINTS.iter()) {
            assert_eq!(*biome, point.biome);
            assert_eq!(*climate, midpoint(point));
        }
        let first = sample_cells();
        let second = sample_cells();
        assert_eq!(first, second, "the same call always answers the same cells");
    }

    #[test]
    fn the_ditchbulb_grows_on_one_roll_in_ten() {
        // The jar: `random.nextInt(10) == 0` on a random tick of an ungrown plant.
        let grown: Vec<u32> = (0..DITCHBULB_GROW_CHANCE)
            .filter(|roll| ditchbulb_grows(*roll))
            .collect();
        assert_eq!(grown, vec![0], "exactly nextInt(10)'s 0 grows");
        assert!(
            !ditchbulb_grows(DITCHBULB_GROW_CHANCE),
            "the roll is exclusive"
        );
    }

    #[test]
    fn the_pebbles_stack_up_to_two() {
        // The jar: `Math.min(2, state.getValue(PEBBLES) + 1)`.
        assert_eq!(pebbles_after_placement(0), 1);
        assert_eq!(pebbles_after_placement(1), 2);
        assert_eq!(pebbles_after_placement(2), PEBBLES_MAX, "capped, never 3");
    }

    #[test]
    fn the_ditchbulb_ages_are_the_blockstates_two_values() {
        // `assets/undergarden/blockstates/ditchbulb_plant.json` has exactly `age=0` and `age=1`.
        assert_eq!(ditchbulb_ungrown_age(), "0");
        assert_eq!(ditchbulb_grown_age(), "1");
        assert_ne!(ditchbulb_ungrown_age(), ditchbulb_grown_age());
    }

    #[test]
    fn the_underbean_grows_on_one_roll_in_five() {
        // The jar: `random.nextInt(5) == 0` on a random tick of an immature bush.
        let grown: Vec<u32> = (0..UNDERBEAN_GROW_CHANCE)
            .filter(|roll| underbean_grows(*roll))
            .collect();
        assert_eq!(grown, vec![0], "exactly nextInt(5)'s 0 grows");
        assert!(
            !underbean_grows(UNDERBEAN_GROW_CHANCE),
            "the roll is exclusive"
        );
    }

    #[test]
    fn the_underbean_ages_cap_at_three() {
        // The jar: `Math.min(3, age + 1)` for both the random tick and the bonemeal.
        assert_eq!(underbean_next_age(0), 1);
        assert_eq!(underbean_next_age(1), 2);
        assert_eq!(underbean_next_age(2), 3);
        assert_eq!(
            underbean_next_age(3),
            UNDERBEAN_MAX_AGE,
            "a mature bush stays at 3"
        );
    }

    #[test]
    fn the_underbean_is_baby_only_at_age_zero() {
        // `getShape`: `age == 0 ? BABY_SHAPE : NORMAL_SHAPE`.
        assert!(underbean_is_baby(0));
        for age in 1..=UNDERBEAN_MAX_AGE {
            assert!(!underbean_is_baby(age), "age {age} is not the baby shape");
        }
    }

    #[test]
    fn the_shimmerweed_needs_an_empty_cell_above_and_a_supported_floor() {
        // `canSurvive(pos) && level.isEmptyBlock(pos.above())`.
        assert!(shimmerweed_grows(true, true));
        assert!(
            !shimmerweed_grows(false, true),
            "a filled cell above refuses the tall plant"
        );
        assert!(
            !shimmerweed_grows(true, false),
            "an unsupported lower half refuses it"
        );
        assert!(!shimmerweed_grows(false, false));
    }

    #[test]
    fn the_gloomgourd_refuses_the_shears_carve() {
        // `GloomgourdBlock.useItemOn`: a SHEARS_CARVE stack carves the jar's own
        // carved_gloomgourd and pops four gloomgourd_seeds; the port carries neither, so the
        // shears click is refused instead of letting the pumpkin template carve vanilla content.
        assert_eq!(SHEARS, "minecraft:shears");
        assert!(
            gloomgourd_refuses_carve(true),
            "the shears carve is refused"
        );
        // Every other item goes the template's and the item's way, as the jar's super call.
        assert!(
            !gloomgourd_refuses_carve(false),
            "other items are not refused"
        );
    }

    #[test]
    fn the_indigo_mushroom_grows_the_mods_huge_mushroom() {
        // `UGMushroomBlock` is a `MushroomBlock` handed `UGConfiguredFeatures.HUGE_INDIGO_MUSHROOM`;
        // the brown-mushroom template's own data names vanilla's huge brown mushroom.
        assert_eq!(INDIGO_MUSHROOM, "undergarden:indigo_mushroom");
        assert_eq!(
            grown_feature(INDIGO_MUSHROOM, Some("minecraft:huge_brown_mushroom")),
            Some("undergarden:huge_indigo_mushroom"),
            "the template's vanilla feature is replaced"
        );
        // The jar's mushroom always has one, so an absent template feature is supplied too.
        assert_eq!(
            grown_feature(INDIGO_MUSHROOM, None),
            Some(HUGE_INDIGO_MUSHROOM)
        );
        // Every other block keeps the game's own choice, the other carried mushrooms included.
        for block in [
            "undergarden:ink_mushroom",
            "minecraft:brown_mushroom",
            "undergarden:smogstem_sapling",
        ] {
            assert_eq!(
                grown_feature(block, Some("minecraft:huge_brown_mushroom")),
                Some("minecraft:huge_brown_mushroom"),
                "{block} is not redirected"
            );
            assert_eq!(grown_feature(block, None), None, "{block} stays empty");
        }
    }

    #[test]
    fn the_puff_mushroom_grows_the_mods_huge_mushroom() {
        // `UGMushroomBlock` is a `MushroomBlock` handed `UGConfiguredFeatures.HUGE_PUFF_MUSHROOM`;
        // the brown-mushroom template's own data names vanilla's huge brown mushroom.
        assert_eq!(PUFF_MUSHROOM, "undergarden:puff_mushroom");
        assert_eq!(
            grown_feature(PUFF_MUSHROOM, Some("minecraft:huge_brown_mushroom")),
            Some("undergarden:huge_puff_mushroom"),
            "the template's vanilla feature is replaced"
        );
        // The jar's mushroom always has one, so an absent template feature is supplied too.
        assert_eq!(grown_feature(PUFF_MUSHROOM, None), Some(HUGE_PUFF_MUSHROOM));
        // Every other block keeps the game's own choice, the other carried mushrooms included.
        for block in [
            "undergarden:blood_mushroom",
            "undergarden:ink_mushroom",
            "undergarden:veil_mushroom",
            "minecraft:brown_mushroom",
            "undergarden:smogstem_sapling",
        ] {
            assert_eq!(
                grown_feature(block, Some("minecraft:huge_brown_mushroom")),
                Some("minecraft:huge_brown_mushroom"),
                "{block} is not redirected"
            );
            assert_eq!(grown_feature(block, None), None, "{block} stays empty");
        }
    }

    #[test]
    fn the_tall_shimmerweed_halves_are_the_blockstates_two_values() {
        // `DoublePlantBlock.HALF` is `half=lower` / `half=upper`, and the bonemeal writes both.
        assert_eq!(TALL_HALF, "half");
        assert_eq!(TALL_LOWER, "lower");
        assert_eq!(TALL_UPPER, "upper");
        assert_ne!(TALL_LOWER, TALL_UPPER);
        assert!(TALL_SHIMMERWEED.starts_with("undergarden:"));
    }

    #[test]
    fn a_boulder_blob_is_the_jars_squared_radius() {
        // UGBlockBlobFeature: `float f = (x + y + z) * 0.333F + 0.5F;` and `f * f` as the limit.
        // At the centre the radius is 0.5, so its square is exactly 0.25.
        assert_eq!(boulder_radius_squared(0, 0, 0), 0.25_f64);
        // The box only grows the radius: a wider box is never tighter.
        assert!(boulder_radius_squared(4, 4, 4) > boulder_radius_squared(2, 2, 2));
        assert!(boulder_radius_squared(2, 2, 2) > boulder_radius_squared(0, 0, 0));
        // f = 12 * 0.333 + 0.5 = 4.496 in f32, squared ~ 20.214.
        let wide = boulder_radius_squared(4, 4, 4);
        assert!((20.2..20.3).contains(&wide), "f*f for 12 is {wide}");
    }

    #[test]
    fn the_blob_test_is_vanillas_dist_sqr_against_the_squared_radius() {
        let centre = [10, 20, 30];
        let radius = 25.0; // 3-4-0 lands exactly on it, as distSqr does at the boundary
        assert!(
            in_boulder_blob(centre, radius, [10, 20, 30]),
            "the centre is inside"
        );
        assert!(
            in_boulder_blob(centre, radius, [13, 24, 30]),
            "3-4-0 is exactly on the sphere"
        );
        assert!(
            !in_boulder_blob(centre, radius, [14, 24, 30]),
            "one past is outside"
        );
        assert!(
            !in_boulder_blob(centre, radius, [10, 26, 30]),
            "5 away on one axis is outside"
        );
    }

    #[test]
    fn the_next_blob_centre_is_the_jars_offset() {
        // `pos.offset(-1 + nextInt(2), -nextInt(2), -1 + nextInt(2))`.
        assert_eq!(next_boulder_centre([5, 40, 5], [0, 0, 0]), [4, 40, 4]);
        assert_eq!(next_boulder_centre([5, 40, 5], [1, 1, 1]), [5, 39, 5]);
    }

    #[test]
    fn a_boulder_origin_below_the_margin_or_above_the_ceiling_is_refused() {
        let min_y = -64;
        assert!(!boulder_origin_usable(min_y + BOULDER_FLOOR_MARGIN, min_y));
        assert!(boulder_origin_usable(
            min_y + BOULDER_FLOOR_MARGIN + 1,
            min_y
        ));
        assert!(boulder_origin_usable(BOULDER_CEILING_Y - 1, min_y));
        assert!(!boulder_origin_usable(BOULDER_CEILING_Y, min_y));
    }

    #[test]
    fn the_delta_walks_the_jars_manhattan_box() {
        // withinManhattan(pos, 2, 0, 1) with the jar's `distManhattan > max(2, 1)` break: the
        // offsets with |x| <= 2, |z| <= 1 and |x| + |z| <= 2, each once, in depth order.
        let offsets = delta_offsets(2, 1);
        assert_eq!(offsets.len(), 11);
        assert_eq!(offsets[0], [0, 0], "the origin is first");
        let mut unique = offsets.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), offsets.len(), "no offset twice");
        for [x, z] in &offsets {
            assert!(x.abs() <= 2 && z.abs() <= 1, "({x}, {z}) leaves the box");
            assert!(x.abs() + z.abs() <= 2, "({x}, {z}) passes the break");
        }
        for wanted in [[2, 0], [-2, 0], [0, 1], [0, -1], [1, 1], [-1, -1]] {
            assert!(offsets.contains(&wanted), "{wanted:?} is missing");
        }
        // A zero-width box is the single column, and a wide one never leaves its box.
        assert_eq!(delta_offsets(0, 0), vec![[0, 0]]);
        assert!(
            delta_offsets(3, 2)
                .iter()
                .all(|[x, z]| x.abs() <= 3 && z.abs() <= 2 && x.abs() + z.abs() <= 3)
        );
    }

    #[test]
    fn the_delta_draws_the_rim_with_ninety_percent_chance() {
        assert!(delta_rim_drawn(0.0, 2, 3));
        assert!(delta_rim_drawn(0.8999, 2, 3));
        assert!(
            !delta_rim_drawn(0.9, 2, 3),
            "the jar draws strictly below 0.9"
        );
        assert!(!delta_rim_drawn(0.5, 0, 3), "a zero rim width is no rim");
        assert!(!delta_rim_drawn(0.5, 2, 0));
    }

    #[test]
    fn the_delta_ring_wants_every_side_solid_and_the_top_air() {
        // Direction order: down, up, north, south, west, east; true is air.
        assert!(delta_ring_accepts([
            false, true, false, false, false, false
        ]));
        assert!(
            !delta_ring_accepts([true, true, false, false, false, false]),
            "air below"
        );
        assert!(
            !delta_ring_accepts([false, false, false, false, false, false]),
            "solid above"
        );
        assert!(
            !delta_ring_accepts([false, true, true, false, false, false]),
            "air north"
        );
    }

    #[test]
    fn the_delta_uniforms_are_inclusive() {
        // The jar's bog_delta: size uniform 6..8, rim size uniform 2..4.
        assert_eq!(delta_uniform(6, 8, 0), 6);
        assert_eq!(delta_uniform(6, 8, 2), 8);
        assert_eq!(delta_uniform(2, 4, 1), 3);
        assert_eq!(
            delta_uniform(6, 8, 3),
            6,
            "a wrap stays inside the interval"
        );
    }

    #[test]
    fn the_speleothem_height_is_the_pins_formula() {
        // Golden values computed independently from the pin's `speleothem_height`
        // expression (Python, same constants) - a typo in the port's formula moves
        // one of them.
        for (got, want) in [
            (
                speleothem_height(0.0, 8.0, 1.0, 0.5),
                24.275_470_036_300_575_f64,
            ),
            (
                speleothem_height(2.0, 8.0, 1.0, 0.5),
                12.592_586_551_810_923,
            ),
            (
                speleothem_height(4.0, 8.0, 1.0, 0.5),
                6.257_224_983_601_120_4,
            ),
            (
                speleothem_height(8.0, 8.0, 1.0, 0.5),
                0.001_281_415_331_782_822,
            ),
            (
                speleothem_height(0.0, 3.0, 0.5, 0.4),
                3.386_902_563_985_844_8,
            ),
            (
                speleothem_height(1.5, 3.0, 0.5, 0.4),
                1.173_229_684_425_210_1,
            ),
            (
                speleothem_height(2.0, 3.0, 0.5, 0.4),
                0.675_508_891_897_095_4,
            ),
        ] {
            let tolerance = 1e-9 * want.abs().max(1.0);
            assert!((got - want).abs() < tolerance, "got {got}, want {want}");
        }
        // The bluntness is a floor on the distance: below it every sample is the
        // same shape as at the floor.
        let at_floor = speleothem_height(0.5, 8.0, 1.0, 0.5);
        assert_eq!(speleothem_height(0.0, 8.0, 1.0, 0.5), at_floor);
    }

    #[test]
    fn the_crystal_radius_clamps_the_height_share() {
        // The jar's crystal config: ratio 0.2, column radius uniform 3..8.
        assert_eq!(crystal_radius(20, 0.2, 3, 8), 4);
        assert_eq!(crystal_radius(10, 0.2, 3, 8), 3, "below the minimum");
        assert_eq!(crystal_radius(100, 0.2, 3, 8), 8, "above the maximum");
        assert_eq!(crystal_radius(0, 0.2, 3, 8), 3);
        // The cast truncates toward zero, as Java's (int) does.
        assert_eq!(crystal_radius(19, 0.2, 1, 8), 3);
    }

    #[test]
    fn the_circle_samples_step_six_over_radius() {
        // radius 1: angle 0 gives (1, 0); angle 6 is still below 2π and gives (0, 0)
        // (cos 6 = 0.9603, sin 6 = -0.2794, both truncated to 0).
        assert_eq!(circle_offsets(1), vec![[1, 0], [0, 0]]);
        // radius 2: angles 0, 3 and 6 (the step is 3 and 9 is past 2π).
        assert_eq!(circle_offsets(2), vec![[2, 0], [-1, 0], [1, 0]]);
        for radius in 1..=16 {
            let offsets = circle_offsets(radius);
            assert!(!offsets.is_empty());
            assert_eq!(offsets[0], [radius, 0], "the first sample is on the axis");
            for [x, z] in offsets {
                assert!(
                    x.abs() <= radius && z.abs() <= radius,
                    "({x}, {z}) leaves radius {radius}"
                );
            }
        }
        assert!(circle_offsets(0).is_empty());
    }

    #[test]
    fn the_cluster_bounds_are_the_jars() {
        // min(heightSample, flag ? 5 : 8), attempts flag ? 50 : 15.
        assert_eq!(cluster_bounds(2, true), (2, 50));
        assert_eq!(cluster_bounds(9, true), (5, 50));
        assert_eq!(cluster_bounds(2, false), (2, 15));
        assert_eq!(cluster_bounds(9, false), (8, 15));
    }

    #[test]
    fn the_cluster_column_height_truncates_like_java() {
        assert_eq!(cluster_column_height(5, 0), 5);
        assert_eq!(cluster_column_height(5, 2), 4);
        assert_eq!(cluster_column_height(5, 4), 3);
        assert_eq!(cluster_column_height(1, 3), 0, "3 / 2 is 1");
        assert_eq!(cluster_column_height(0, 1), 0);
    }

    #[test]
    fn the_float_uniform_stays_in_its_half_open_interval() {
        assert_eq!(float_uniform(0.4, 2.0, 0.0), 0.4);
        assert!((float_uniform(0.4, 2.0, 0.5) - 1.2).abs() < 1e-6);
        assert!(float_uniform(0.4, 2.0, 0.999_999) < 2.0);
        assert_eq!(float_uniform(3.0, 3.0, 0.7), 3.0, "a point provider");
    }

    #[test]
    fn the_smog_vent_cone_tapers_from_its_spread() {
        // SmogVentFeature: `j = 7 / 4 + nextInt(2)`, `f = (1 - k / 7) * j`, `l = Mth.ceil(f)`.
        assert_eq!(smog_vent_spread(0), 1);
        assert_eq!(smog_vent_spread(1), 2);
        assert_eq!(smog_vent_reach(0, 2), 2.0);
        assert_eq!(smog_vent_radius(0, 2), 2);
        assert_eq!(smog_vent_radius(3, 2), 2, "4/7 of 2 is 1.14, ceiled");
        assert_eq!(smog_vent_radius(4, 2), 1, "3/7 of 2 is 0.857, ceiled");
        assert_eq!(smog_vent_radius(6, 2), 1, "the top layer keeps one ring");
        for layer in 0..SMOG_VENT_HEIGHT {
            assert_eq!(
                smog_vent_radius(layer, 1),
                1,
                "spread 1 is one wide at every layer"
            );
            assert!(smog_vent_radius(layer, 2) >= 1);
        }
    }

    #[test]
    fn the_smog_vent_disc_is_the_jars_distance_test() {
        // `!(f1 * f1 + f2 * f2 > f * f)` with `f1 = |i| - 0.25`.
        assert!(smog_vent_inside(0, 0, 2.0), "the centre is always kept");
        assert!(smog_vent_inside(2, 0, 2.0), "1.75^2 = 3.0625 is inside 4");
        assert!(smog_vent_inside(1, 1, 2.0), "0.75^2 twice is 1.125");
        assert!(
            !smog_vent_inside(2, 2, 2.0),
            "1.75^2 twice is 6.125, outside"
        );
        assert!(!smog_vent_inside(1, 0, 0.5), "0.75^2 = 0.5625 > 0.25");
        // |i| = 0.75 and |j| = 0.25, so the sum is 0.625: inside 0.8^2, outside 0.79^2.
        assert!(smog_vent_inside(1, 0, 0.8), "0.625 is inside 0.64");
        assert!(!smog_vent_inside(1, 0, 0.79), "0.625 > 0.6241");
    }

    #[test]
    fn the_smog_vent_ring_drops_a_quarter_of_its_cells() {
        // `i1 == -l || i1 == l || j1 == -l || j1 == l` then `!(nextFloat() > 0.75)`.
        assert!(smog_vent_on_ring(-2, 0, 2));
        assert!(smog_vent_on_ring(0, 2, 2));
        assert!(!smog_vent_on_ring(0, 0, 2));
        assert!(smog_vent_keeps(true, true, 0.75), "0.75 is not > 0.75");
        assert!(!smog_vent_keeps(true, true, 0.7501));
        assert!(
            smog_vent_keeps(true, false, 0.99),
            "an inner cell draws nothing"
        );
        assert!(!smog_vent_keeps(false, false, 0.0));
    }

    #[test]
    fn the_smog_vent_floor_walks_rows_in_the_jars_order() {
        // `for l1 in -k1..=k1 { for i2 in -k1..=k1 { if !air { break; } setBlock } }`: the break
        // leaves only the inner loop, so the next row still starts.
        assert_eq!(smog_vent_floor_cells(0, |_| true), Vec::<[i32; 2]>::new());
        assert_eq!(smog_vent_floor_cells(0, |_| false), vec![[0, 0]]);
        let one = smog_vent_floor_cells(1, |_| false);
        assert_eq!(one.len(), 9);
        assert_eq!(one[0], [-1, -1]);
        assert_eq!(one[4], [0, 0]);
        assert_eq!(one[8], [1, 1]);
        // A solid cell at the origin stops its own row after one cell: 3 + 1 + 3.
        assert_eq!(smog_vent_floor_cells(1, |[x, z]| x == 0 && z == 0).len(), 7);
    }

    #[test]
    fn the_ice_pillar_hangs_off_nine_times_in_ten() {
        // IcePillarFeature.placeHangOff: `random.nextInt(10) != 0` places, so 0 is the miss.
        assert!(!ice_pillar_hang_off(0));
        for draw in 1..10 {
            assert!(ice_pillar_hang_off(draw), "{draw}");
        }
    }

    #[test]
    fn the_ice_pillar_pad_is_rarer_away_from_its_centre() {
        // `random.nextInt(10) < 10 - |i| * |j|`.
        for draw in 0..10 {
            assert!(
                ice_pillar_pad_keeps(0, 0, draw),
                "the centre keeps every draw"
            );
        }
        assert!(ice_pillar_pad_keeps(1, 1, 8), "k = 1 keeps 0..=8");
        assert!(!ice_pillar_pad_keeps(1, 1, 9));
        assert!(ice_pillar_pad_keeps(3, 3, 0), "k = 9 keeps only 0");
        assert!(!ice_pillar_pad_keeps(3, 3, 1));
        assert!(ice_pillar_pad_keeps(2, 3, 3), "k = 6 keeps 0..=3");
        assert!(!ice_pillar_pad_keeps(2, 3, 4));
    }

    #[test]
    fn the_ice_pillar_column_fills_down_to_the_first_floor() {
        // `while (level.isEmptyBlock(p)) { setBlock(p); p.move(DOWN); }`: the floor cell is not
        // filled, and the answer is top-down from the origin.
        assert_eq!(
            ice_pillar_column(10, -5, |y| y >= 3),
            (3..=10).rev().collect::<Vec<_>>()
        );
        // `isOutsideBuildHeight` returns early: min_y itself is filled, nothing below it.
        assert_eq!(ice_pillar_column(0, -2, |_| true), vec![0, -1, -2]);
    }

    #[test]
    fn the_ice_pillar_pad_drops_at_most_three_cells() {
        // `l = 3; while (empty(r.below())) { r.move(DOWN); if (--l <= 0) break; }`.
        assert_eq!(
            ice_pillar_pad_y(5, |_| false),
            5,
            "a solid below moves nothing"
        );
        assert_eq!(
            ice_pillar_pad_y(5, |y| y >= 3),
            3,
            "two empty cells, then solid"
        );
        assert_eq!(ice_pillar_pad_y(5, |_| true), 2, "three moves at most");
    }

    #[test]
    fn the_glitterkelp_length_and_age_are_the_jars_draws() {
        // GlitterkelpFeature: `int k = 1 + random.nextInt(10)` and `random.nextInt(4) + 20`.
        assert_eq!(glitterkelp_length(0), 1);
        assert_eq!(glitterkelp_length(9), 10);
        assert_eq!(glitterkelp_length(GLITTERKELP_LENGTH_BOUND - 1), 10);
        assert_eq!(glitterkelp_age(0), 20);
        assert_eq!(glitterkelp_age(3), 23);
        assert_eq!(glitterkelp_age(GLITTERKELP_AGE_SPREAD - 1), 23);
    }

    #[test]
    fn the_glitterkelp_stops_at_the_sea_level() {
        // `int oceanY = 32; if (pos.getY() < oceanY)`.
        assert!(glitterkelp_in_ocean(-64));
        assert!(glitterkelp_in_ocean(GLITTERKELP_OCEAN_Y - 1));
        assert!(!glitterkelp_in_ocean(GLITTERKELP_OCEAN_Y));
        assert!(!glitterkelp_in_ocean(GLITTERKELP_OCEAN_Y + 1));
    }

    #[test]
    fn a_supported_origin_fills_bodies_up_to_the_length() {
        // Water 11..=31 (the sea level is 32), a floor at 10, k = 10: ten bodies, the head last.
        let water = |y: i32| (11..=31).contains(&y);
        let plan = glitterkelp_plan(11, 10, water, true, false);
        assert_eq!(plan.bodies, (11..=20).collect::<Vec<i32>>());
        assert_eq!(plan.head, Some(21));
    }

    #[test]
    fn an_unsupported_origin_grows_nothing() {
        // `canSurvive` fails at the origin and no body was written, so the l = 1 pass
        // refuses the head too.
        let water = |y: i32| (11..=31).contains(&y);
        assert_eq!(
            glitterkelp_plan(11, 10, water, false, false),
            GlitterkelpPlan::default()
        );
    }

    #[test]
    fn the_column_stops_at_the_first_gap_and_heads_the_last_body() {
        // Water only 11..=13: bodies 11 and 12, then the l = 2 pass sees air above 13 and
        // writes the head over the last body (12).
        let water = |y: i32| (11..=13).contains(&y);
        let plan = glitterkelp_plan(11, 10, water, true, false);
        assert_eq!(plan.bodies, vec![11, 12]);
        assert_eq!(plan.head, Some(12));
    }

    #[test]
    fn a_head_is_never_written_over_another_head() {
        // The l = 1 fallback writes the head under the origin, but only when that cell's own
        // support is not already a glitterkelp head.
        let only_origin = |y: i32| y == 11;
        assert_eq!(
            glitterkelp_plan(11, 10, only_origin, true, true),
            GlitterkelpPlan::default()
        );
        let plan = glitterkelp_plan(11, 10, only_origin, true, false);
        assert_eq!(plan.bodies, Vec::<i32>::new());
        assert_eq!(plan.head, Some(11));
    }

    #[test]
    fn a_length_one_column_is_one_body_and_one_head() {
        let plan = glitterkelp_plan(0, 1, |_| true, true, false);
        assert_eq!(plan.bodies, vec![0]);
        assert_eq!(plan.head, Some(1));
    }

    #[test]
    fn the_glitterkelp_never_grows_from_the_sea_level_cell() {
        assert_eq!(
            glitterkelp_plan(32, 5, |_| true, true, false),
            GlitterkelpPlan::default()
        );
        let plan = glitterkelp_plan(31, 5, |_| true, true, false);
        assert_eq!(plan.bodies, (31..=35).collect::<Vec<i32>>());
        assert_eq!(plan.head, Some(36));
    }

    #[test]
    fn a_non_water_origin_grows_nothing() {
        assert_eq!(
            glitterkelp_plan(11, 10, |_| false, true, false),
            GlitterkelpPlan::default()
        );
    }

    #[test]
    fn the_droopvine_offset_is_the_six_draws_difference() {
        // `nextInt(8) - nextInt(8)`, `nextInt(2) - nextInt(7)`, then the z pair.
        assert_eq!(droopvine_offset(7, 0, 1, 0, 7, 0), [7, 1, 7]);
        assert_eq!(droopvine_offset(0, 7, 0, 6, 0, 7), [-7, -6, -7]);
        assert_eq!(droopvine_offset(0, 0, 0, 0, 0, 0), [0, 0, 0]);
        assert_eq!(droopvine_offset(3, 5, 1, 4, 6, 2), [-2, -3, 4]);
    }

    #[test]
    fn the_doubling_then_the_shortening_decide_the_length() {
        // `if (nextInt(6) == 0) length *= 2; if (nextInt(5) == 0) length = 1;`
        assert_eq!(droopvine_length(8, 0, 1), 16);
        assert_eq!(droopvine_length(8, 1, 1), 8);
        assert_eq!(droopvine_length(8, 1, 0), 1);
        // The short draw is applied last, so it wins over the double.
        assert_eq!(droopvine_length(8, 0, 0), 1);
        assert_eq!(droopvine_length(3, 2, 3), 3);
        assert_eq!(droopvine_length(1, 5, 4), 1);
    }

    #[test]
    fn the_head_age_is_seventeen_to_twenty_five() {
        assert_eq!(droopvine_age(0), 17);
        assert_eq!(droopvine_age(DROOPVINE_AGE_SPREAD - 1), 25);
    }

    #[test]
    fn a_column_of_empty_cells_ends_in_a_head_at_the_length() {
        let plan = droopvine_plan(3, |_| true);
        assert_eq!(plan.bodies, vec![0, 1, 2]);
        assert_eq!(plan.head, Some(3));
    }

    #[test]
    fn the_column_heads_over_the_first_floor() {
        // Empty 0 and 1, solid from 2: body at 0, then the head at 1 (its below is not empty).
        let plan = droopvine_plan(8, |i| i <= 1);
        assert_eq!(plan.bodies, vec![0]);
        assert_eq!(plan.head, Some(1));
    }

    #[test]
    fn a_solid_cell_is_skipped_before_the_column_starts() {
        // 0 is solid: the loop moves down, body at 1, head at 2.
        let plan = droopvine_plan(5, |i| (1..=2).contains(&i));
        assert_eq!(plan.bodies, vec![1]);
        assert_eq!(plan.head, Some(2));
    }

    #[test]
    fn a_length_one_droopvine_column_is_one_body_and_one_head() {
        let plan = droopvine_plan(1, |_| true);
        assert_eq!(plan.bodies, vec![0]);
        assert_eq!(plan.head, Some(1));
    }

    #[test]
    fn no_empty_cell_places_nothing() {
        assert_eq!(droopvine_plan(2, |_| false), DroopvinePlan::default());
    }

    #[test]
    fn chest_entry_ids_reads_every_named_entry() {
        let table = r#"{
          "pools": [
            {"entries": [{"type": "minecraft:empty", "weight": 3},
                         {"name": "undergarden:smogstem_planks", "type": "minecraft:item"}],
             "rolls": 1.0},
            {"entries": [{"functions": [{"function": "minecraft:set_count"}],
                          "name": "minecraft:torch", "type": "minecraft:item"}]}
          ]
        }"#;
        assert_eq!(
            chest_entry_ids(table),
            ["undergarden:smogstem_planks", "minecraft:torch"]
        );
        assert!(chest_entry_ids("{}").is_empty());
        assert!(
            chest_entry_ids("{\"name\": }").is_empty(),
            "a cut key ends the scan"
        );
    }

    #[test]
    fn the_carried_mine_chest_tables_declare_the_jars_ids() {
        // The jar's own lists (The_Undergarden-1.21.1-0.9.6.jar, loot_table/chests/depleted_mine),
        // in file order: the empty entries declare no item and are skipped.
        let mound = chest_entry_ids(include_str!(
            "../assets/undergarden/datapack/data/undergarden/loot_table/chests/depleted_mine/mound.json"
        ));
        assert_eq!(mound.len(), 8);
        assert_eq!(mound[0], "undergarden:forgotten_pickaxe");
        assert_eq!(mound[1], "minecraft:torch");
        assert_eq!(mound[2], "undergarden:smogstem_planks");
        assert_eq!(mound[3], "minecraft:coal");
        assert_eq!(mound[4], "undergarden:raw_cloggrum");
        assert_eq!(mound[5], "undergarden:raw_froststeel");
        assert_eq!(mound[6], "undergarden:regalium_crystal");
        assert_eq!(mound[7], "undergarden:utheric_cluster");
        let normal = chest_entry_ids(include_str!(
            "../assets/undergarden/datapack/data/undergarden/loot_table/chests/depleted_mine/normal.json"
        ));
        assert_eq!(normal.len(), 9);
        assert_eq!(normal[0], "undergarden:cloggrum_pickaxe");
        assert_eq!(normal[1], "undergarden:cloggrum_shovel");
        assert_eq!(normal[2], "undergarden:dweller_steak");
        assert_eq!(normal[3], "minecraft:torch");
        assert_eq!(normal[4], "minecraft:stick");
        assert_eq!(normal[5], "undergarden:smogstem_planks");
        assert_eq!(normal[6], "minecraft:coal");
        assert_eq!(normal[7], "undergarden:raw_cloggrum");
        assert_eq!(normal[8], "undergarden:raw_froststeel");
        // The union the e2e accepts: 8 + 9 with five ids in both.
        let mut all: Vec<&str> = mound.iter().chain(&normal).map(String::as_str).collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 12);
        assert!(
            all.contains(&"undergarden:smogstem_planks"),
            "a carried block"
        );
        assert_eq!(MINE_CHEST_TABLES.len(), 2);
    }

    #[test]
    fn recipe_result_reads_the_id_and_the_count_in_the_order() {
        assert_eq!(
            recipe_result(r#"{"result":{"count":4,"id":"undergarden:smogstem_planks"}}"#),
            Some(("undergarden:smogstem_planks".to_owned(), 4))
        );
        // An absent `count` is vanilla's default of one.
        assert_eq!(
            recipe_result(r#"{"result":{"id":"minecraft:stick"}}"#),
            Some(("minecraft:stick".to_owned(), 1))
        );
        // The id is required; a cut key or a non-object result answers none.
        assert_eq!(recipe_result(r#"{"result":{"count":2}}"#), None);
        assert_eq!(recipe_result(r#"{"result": }"#), None);
        assert_eq!(recipe_result(r#"{"result":"minecraft:stick"}"#), None);
        assert_eq!(recipe_result("{}"), None);
    }

    #[test]
    fn the_carried_recipes_make_what_the_table_says() {
        fn pin(recipe: &str, bytes: &str, result: &str, count: u32) {
            assert_eq!(
                recipe_result(bytes),
                Some((result.to_owned(), count)),
                "{recipe}"
            );
        }
        assert_eq!(CARRIED_RECIPES.len(), 6);
        pin(
            "coarse_deepsoil",
            include_str!("../data/undergarden/recipe/coarse_deepsoil.json"),
            "undergarden:coarse_deepsoil",
            4,
        );
        pin(
            "coarse_deepsoil_to_normal",
            include_str!("../data/undergarden/recipe/coarse_deepsoil_to_normal.json"),
            "undergarden:deepsoil",
            1,
        );
        pin(
            "depthrock_pebble_stonecutting",
            include_str!("../data/undergarden/recipe/depthrock_pebble_stonecutting.json"),
            "undergarden:depthrock_pebble",
            9,
        );
        pin(
            "pebbles_to_depthrock",
            include_str!("../data/undergarden/recipe/pebbles_to_depthrock.json"),
            "undergarden:depthrock",
            1,
        );
        pin(
            "smogstem_planks",
            include_str!("../data/undergarden/recipe/smogstem_planks.json"),
            "undergarden:smogstem_planks",
            4,
        );
        pin(
            "smogstem_wood",
            include_str!("../data/undergarden/recipe/smogstem_wood.json"),
            "undergarden:smogstem_wood",
            3,
        );
        // The table itself: the id is the recipe's file name and the pair is what the file says.
        assert_eq!(
            CARRIED_RECIPES[4],
            ("smogstem_planks", "undergarden:smogstem_planks", 4)
        );
    }
}
