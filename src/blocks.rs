//! The block Parts this slice's vanilla templates cannot express, with every decision in
//! [`crate::runtime`].
//!
//! Five blocks of the patch family need code beyond their template:
//!
//! | block | template | what the template cannot do |
//! |---|---|---|
//! | `undergarden:ditchbulb_plant` | `minecraft:short_grass` | grow `age` 0 → 1 on a random tick |
//! | `undergarden:depthrock_pebbles` | `minecraft:stone` | break when nothing holds it up |
//! | `undergarden:underbean_bush` | `minecraft:short_grass` | grow `age` 0 → 3 on random ticks and bonemeal |
//! | `undergarden:shimmerweed` | `minecraft:short_grass` | bonemeal grows the tall shimmerweed |
//! | `undergarden:gloomgourd` | `minecraft:pumpkin` | refuse the shears carve (the jar's carved gourd and seeds are not carried) |
//!
//! The mushrooms need no part: their template is vanilla's own `MushroomBlock`, the jar's
//! class. Their random ticks are switched off in the declaration (`random_ticks: false`): the
//! pin's mushroom random tick is vanilla's *spread*, and growth runs through the
//! `block_grow_feature` hook in `lib.rs` instead - the indigo and the puff mushroom are
//! redirected to the mod's huge mushrooms (`crate::runtime::grown_feature`), while the other
//! three keep the template's feature because their huge features are not carried. The spread
//! is a recorded gap.
//!
//! A part is only ever asked for the block it is attached to (`block_value(state)`), so no hook
//! re-checks the id.

use crate::runtime;
use mod_api::{
    BlockPart, BlockUpdateFlags, CanSurviveEvent, Direction, Flow, InteractionResult,
    IsBonemealSuccessEvent, IsValidBonemealTargetEvent, ItemKey, LevelHost, LevelRandomHost,
    LevelSide, LevelTicksHost, LevelWriteHost, MayPlaceOnEvent, MayPlaceOnV2Event,
    PerformBonemealEvent, RandomSource, RandomTickEvent, ServerHost, UpdateShapeEvent,
    UseItemOnEvent, WorldgenHost,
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

/// The underbean bush's `age` property, shared with the declaration.
const UNDERBEAN_AGE: &str = "age";

/// The `age` of a bush state, `0` for an unreadable one.
fn underbean_age<L: LevelHost + ?Sized>(level: &L, state: mod_api::BlockState) -> u8 {
    level
        .state_property(state, UNDERBEAN_AGE)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

/// Write the next `age`, capped at [`runtime::UNDERBEAN_MAX_AGE`].
fn grow_underbean(level: &mut dyn LevelWriteHost, pos: [i32; 3], age: u8) {
    let next = runtime::underbean_next_age(age).to_string();
    level.set_block_property(pos, UNDERBEAN_AGE, &next, UPDATE_ALL);
}

/// The underbean bush: its `age` grows on random ticks and by bonemeal (the jar's
/// `UnderbeanBushBlock`). Its right-click harvest is a recorded gap: the jar's own drop is not
/// carried, and the template's harvest must not run (it would give the wrong item).
pub struct UnderbeanPart;

#[mod_api::horizon_part]
impl BlockPart for UnderbeanPart {
    /// One random tick: grow with the jar's one-in-five chance, and take the tick either way.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let age = underbean_age(level, event.state);
        if age >= runtime::UNDERBEAN_MAX_AGE {
            return Flow::Cancel;
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let draw = level.with_random(|random| {
            random
                .next_int_bound(runtime::UNDERBEAN_GROW_CHANCE as i32)
                .ok()
        });
        if let Some(Some(roll)) = draw
            && runtime::underbean_grows(roll as u32)
        {
            grow_underbean(level, pos, age);
        }
        Flow::Cancel
    }

    /// The jar allows the meal while the bush is immature.
    fn is_valid_bonemeal_target(
        &self,
        level: LevelSide,
        event: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        let host: &dyn LevelHost = match level {
            LevelSide::Server(host) => host,
            LevelSide::Client(host) => host,
        };
        Some(underbean_age(host, event.state) < runtime::UNDERBEAN_MAX_AGE)
    }

    /// The jar's `isBonemealSuccess` is `true`.
    fn is_bonemeal_success(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut IsBonemealSuccessEvent,
    ) {
        event.success = true;
    }

    /// One growth step, capped at three.
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let age = underbean_age(level, event.state);
        grow_underbean(level, pos, age);
    }
}

/// The shimmerweed: its bonemeal grows the tall shimmerweed (the jar's `ShimmerweedBlock`).
pub struct ShimmerweedPart;

#[mod_api::horizon_part]
impl BlockPart for ShimmerweedPart {
    /// The jar allows the meal on every shimmerweed.
    fn is_valid_bonemeal_target(
        &self,
        _level: LevelSide,
        _event: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        Some(true)
    }

    /// The jar's `isBonemealSuccess` is `true`; the growth guard is in `perform_bonemeal`.
    fn is_bonemeal_success(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut IsBonemealSuccessEvent,
    ) {
        event.success = true;
    }

    /// Place the double plant when the cell above is free and the lower half is supported.
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let above = [pos[0], pos[1] + 1, pos[2]];
        let above_empty = level.block_state(above).is_none_or(|state| {
            matches!(
                level.state_block(state),
                Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
            )
        });
        let lower_supported = level
            .block_state([pos[0], pos[1] - 1, pos[2]])
            .is_some_and(|floor| supported(&*level, floor));
        if !runtime::shimmerweed_grows(above_empty, lower_supported) {
            return;
        }
        let Some(base) = level.block_state_id(runtime::TALL_SHIMMERWEED) else {
            return;
        };
        let Some(lower) = level.state_with_property(base, runtime::TALL_HALF, runtime::TALL_LOWER)
        else {
            return;
        };
        let Some(upper) = level.state_with_property(base, runtime::TALL_HALF, runtime::TALL_UPPER)
        else {
            return;
        };
        level.set_block(pos, lower, BlockUpdateFlags::CLIENTS);
        level.set_block(above, upper, BlockUpdateFlags::CLIENTS);
    }
}

/// The gloomgourd: its shears carve is refused.
///
/// The jar's `GloomgourdBlock` (a `PumpkinBlock`) carves into `undergarden:carved_gloomgourd`
/// and pops four `gloomgourd_seeds`; neither is carried. The pumpkin template's own carve would
/// make vanilla's `minecraft:carved_pumpkin` and `minecraft:pumpkin_seeds` instead, so the part
/// answers the shears click first with `Pass` (the item still gets its turn).
pub struct GloomgourdPart {
    /// The shears' key, resolved once at registration.
    shears: ItemKey,
}

#[mod_api::horizon_part]
impl BlockPart for GloomgourdPart {
    fn use_item_on(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        runtime::gloomgourd_refuses_carve(held.item() == self.shears)
            .then_some(InteractionResult::Pass)
    }
}

/// Attach every part of this slice to its block.
pub fn register(r: &mut dyn mod_api::Registrar) {
    let ditchbulb = r.block_key("undergarden:ditchbulb_plant");
    r.block_part(ditchbulb, DitchbulbPart);
    let pebbles = r.block_key("undergarden:depthrock_pebbles");
    r.block_part(pebbles, PebblesPart);
    let underbean = r.block_key("undergarden:underbean_bush");
    r.block_part(underbean, UnderbeanPart);
    let shimmerweed = r.block_key("undergarden:shimmerweed");
    r.block_part(shimmerweed, ShimmerweedPart);
    let gloomgourd = r.block_key("undergarden:gloomgourd");
    let shears = r.item_key(runtime::SHEARS);
    r.block_part(gloomgourd, GloomgourdPart { shears });
}
