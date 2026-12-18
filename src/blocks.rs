//! The block Parts this slice's vanilla templates cannot express, with every decision in
//! [`crate::runtime`].
//!
//! Two blocks of the patch family need code beyond their template:
//!
//! | block | template | what the template cannot do |
//! |---|---|---|
//! | `undergarden:ditchbulb_plant` | `minecraft:short_grass` | grow `age` 0 → 1 on a random tick |
//! | `undergarden:depthrock_pebbles` | `minecraft:stone` | break when nothing holds it up |
//!
//! The five mushrooms need no part: their template is vanilla's own `MushroomBlock`, the jar's
//! class. Their random ticks are switched off in the declaration (`random_ticks: false`),
//! because the mod's huge-mushroom features are not carried and vanilla's huge brown mushroom
//! would be the wrong content; the mod's own growth is a recorded gap.
//!
//! A part is only ever asked for the block it is attached to (`block_value(state)`), so no hook
//! re-checks the id.

use crate::runtime;
use mod_api::{
    BlockPart, CanSurviveEvent, Direction, Flow, LevelHost, LevelTicksHost, LevelWriteHost,
    MayPlaceOnEvent, MayPlaceOnV2Event, RandomSource, RandomTickEvent, UpdateShapeEvent,
    WorldgenHost,
};

/// The `age` state property of the ditchbulb plant, shared with the declaration.
const AGE: &str = "age";

/// The block-update flags of `Level.setBlock(pos, state, UPDATE_ALL)`.
const UPDATE_ALL: i32 = 3;

/// Whether `state` is something a plant cannot stand on: air or a fluid.
///
/// The pin's `LevelHost` exposes no face-sturdiness query, so this is the approximation the
/// notes record: a floor that is neither air nor a fluid counts as support.
fn is_open(level: &dyn LevelHost, state: mod_api::BlockState) -> Option<bool> {
    let id = level.state_block(state)?;
    Some(matches!(
        id,
        "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:water"
            | "minecraft:lava"
    ))
}

/// Whether a floor state counts as support, `false` for an unreadable one.
fn supported(level: &dyn LevelHost, floor: mod_api::BlockState) -> bool {
    !is_open(level, floor).unwrap_or(false)
}

/// The ditchbulb: grows on random ticks and stands on any non-open floor.
pub struct DitchbulbPart;

#[mod_api::horizon_part]
impl BlockPart for DitchbulbPart {
    /// One random tick: grow with the jar's one-in-ten chance, and take the tick either way
    /// (the template's own tick must not run).
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        if level.state_property(event.state, AGE) != Some(runtime::ditchbulb_ungrown_age()) {
            return Flow::Cancel;
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let draw = level.with_random(|random| {
            random
                .next_int_bound(runtime::DITCHBULB_GROW_CHANCE as i32)
                .ok()
        });
        if let Some(Some(roll)) = draw
            && runtime::ditchbulb_grows(roll as u32)
        {
            level.set_block_property(pos, AGE, runtime::ditchbulb_grown_age(), UPDATE_ALL);
        }
        Flow::Cancel
    }

    /// The floor rule: a plant stands on anything that is not air or a fluid.
    fn may_place_on(&self, level: &dyn LevelHost, event: &mut MayPlaceOnEvent) -> Option<bool> {
        Some(supported(level, event.ground))
    }

    /// World generation's floor rule. The worldgen host can read no block id from a state, and
    /// the jar's own placed predicate already bounds the floor of every carried patch, so the
    /// feature's predicate is the gate there (recorded in the notes).
    fn may_place_on_v2(
        &self,
        _context: &dyn WorldgenHost,
        _event: &mut MayPlaceOnV2Event,
    ) -> Option<bool> {
        Some(true)
    }

    /// Still supported after a neighbour changes, or gone as vanilla's `updateShape` does.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<mod_api::BlockState> {
        if event.direction != Direction::Down {
            return None;
        }
        let below = [event.pos.x, event.pos.y - 1, event.pos.z];
        if supported(level, level.block_state(below)?) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }
}

/// The pebbles: a full-cube template that must still lose its block when unsupported.
pub struct PebblesPart;

#[mod_api::horizon_part]
impl BlockPart for PebblesPart {
    /// Stands only where the floor is not open.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let below = [event.pos.x, event.pos.y - 1, event.pos.z];
        Some(supported(level, level.block_state(below)?))
    }
}

/// Attach every part of this slice to its block.
pub fn register(r: &mut dyn mod_api::Registrar) {
    let ditchbulb = r.block_key("undergarden:ditchbulb_plant");
    r.block_part(ditchbulb, DitchbulbPart);
    let pebbles = r.block_key("undergarden:depthrock_pebbles");
    r.block_part(pebbles, PebblesPart);
}
