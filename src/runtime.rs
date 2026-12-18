//! The port's pure logic: the climate table, the depth bands, the surfaces and the readout.
//!
//! No `mod_api` type appears here, so `cargo test` proves every number without the game. The
//! numbers are the jar's own: the five rows of `data/undergarden/dimension/undergarden.json`'s
//! `biome_source.biomes` this slice carries, verbatim, and the three depth bands its
//! `noise_settings` router hands to vanilla's climate sampler.

/// The ten biomes this slice carries, one per distinct id, in the order the table first names
/// them (the jar's row order). [`POINTS`] keeps every row, including a biome's several rows.
pub const BIOMES: [&str; 10] = [
    "undergarden:forgotten_field",
    "undergarden:ancient_sea",
    "undergarden:indigo_mushroom_bog",
    "undergarden:dead_sea",
    "undergarden:blood_mushroom_bog",
    "undergarden:barren_abyss",
    "undergarden:smog_spires",
    "undergarden:dense_forest",
    "undergarden:smogstem_forest",
    "undergarden:depths",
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
/// (vanilla keeps the earlier row when two fitnesses are equal). The rows are the jar's 0, 1, 4,
/// 7, 8, 9, 12, 13, 14, 15, 18, 20 and 26: the origin column the first slice carried, the indigo
/// mushroom bog, the blood mushroom bog, the smog spires, and every row of `dead_sea` and
/// `barren_abyss`.
pub const POINTS: [Point; 13] = [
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
        biome: "undergarden:depths",
        temperature: (0.0, 0.0),
        humidity: (0.0, 0.0),
        continentalness: (0.0, 0.0),
        erosion: (0.0, 0.0),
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
            // The icy pair of branches: shiverstone whatever the surface rule put there.
            "undergarden:frostfields"
            | "undergarden:icy_sea"
            | "undergarden:frosty_smogstem_forest" => Some("undergarden:shiverstone"),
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
#[must_use]
pub fn smog_vent_inside(dx: i32, dz: i32, reach: f32) -> bool {
    if dx == 0 && dz == 0 {
        return true;
    }
    let x = dx.abs() as f32 - 0.25;
    let z = dz.abs() as f32 - 0.25;
    !(x * x + z * z > reach * reach)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_carries_the_jars_rows_exactly() {
        // (jar row, biome, continentalness, erosion, humidity, temperature, weirdness, depth)
        type JarRow = (usize, &'static str, f32, f32, f32, f32, (f32, f32), f32);
        let jar: [JarRow; 13] = [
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
                26,
                "undergarden:depths",
                0.0,
                0.0,
                0.0,
                0.0,
                (0.0, 0.0),
                -2.0,
            ),
        ];
        assert_eq!(POINTS.len(), jar.len(), "one carried row per table entry");
        for (
            point,
            (row, biome, continentalness, erosion, humidity, temperature, weirdness, depth),
        ) in POINTS.iter().zip(jar)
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
        assert_eq!(
            biome_at(&sample(1.0, 0.0, 0.0, 0.0, 1.0, 0.0)),
            "undergarden:smogstem_forest"
        );
        // A cell in the far corner of the climate space: dense_forest sits 21.825 away,
        // smogstem_forest 22.37, so the corner answers the nearer one even though neither
        // covers it.
        assert_eq!(
            biome_at(&sample(-2.0, 2.0, 2.0, 2.0, 2.0, 2.0)),
            "undergarden:dense_forest"
        );
        assert_eq!(
            biome_at(&sample(0.0, 0.0, 2.0, 2.0, 0.0, -2.0)),
            "undergarden:depths"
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
            lines.iter().any(|line| line.contains("biomes=10")),
            "{joined}"
        );
        assert!(
            lines.iter().any(|line| line.contains("points=13")),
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
            "undergarden: cell(-0.20, 0.85, 0.00, 0.00, -0.65, 0.00)=undergarden:indigo_mushroom_bog",
            "undergarden: cell(-0.40, 0.80, 0.00, 0.00, -0.60, -1.00)=undergarden:dead_sea",
            "undergarden: cell(-0.65, 0.85, 0.00, 0.00, -0.60, 0.00)=undergarden:blood_mushroom_bog",
            "undergarden: cell(-0.65, 0.85, 0.00, 0.00, -0.60, -1.00)=undergarden:dead_sea",
            "undergarden: cell(-0.15, 0.00, -0.20, 0.00, -0.90, 0.00)=undergarden:barren_abyss",
            "undergarden: cell(-0.15, 0.00, -0.20, 0.00, -0.90, -1.00)=undergarden:dead_sea",
            "undergarden: cell(-0.20, 0.00, 0.00, 0.00, -0.91, 0.00)=undergarden:smog_spires",
            "undergarden: cell(-0.20, 0.00, 0.00, 0.00, -0.91, -1.00)=undergarden:dead_sea",
            "undergarden: cell(-0.15, 0.00, 0.00, 0.00, 0.45, 0.00)=undergarden:dense_forest",
            "undergarden: cell(0.10, 0.00, 0.00, 0.00, 0.60, 0.00)=undergarden:smogstem_forest",
            "undergarden: cell(0.00, 0.00, 0.00, 0.00, 0.00, -2.00)=undergarden:depths",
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
        assert!(
            smog_vent_inside(1, 0, 0.75),
            "exactly on the radius is kept"
        );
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
}
