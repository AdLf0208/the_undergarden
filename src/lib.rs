//! The Undergarden — the one `impl Hooks` at the crate root.
//!
//! | Moment | What the port does |
//! |---|---|
//! | [`Mod::register`] | registers the level `undergarden:undergarden` with the jar's dimension type and its carried noise settings, over a `Points` biome source holding eighteen rows of the jar's multi-noise table |
//! | [`Mod::register_commands`] | declares `/undergarden status` and `/undergarden climate` |
//! | [`Mod::run_mod_command`] | answers them from [`runtime`] |
//!
//! Every number lives in [`runtime`], which has no `mod_api` type and is proved by `cargo test`;
//! [`support`] is the thin glue that hands the game the values and prints the readout.
pub mod blocks;
pub mod features;
pub mod runtime;
pub mod support;

use mod_api::{
    self, AddPackFindersEvent, Flow, Hooks, HostSide, Identifier, PackPosition, PackRegistration,
    PackType, RegisterCommandsEvent, Registrar, RegistrationContext, RunModCommandEvent,
    ServerHost, Text,
};

/// The pack's location inside this package: `assets/undergarden/datapack/` is a `pack.mcmeta`
/// and a `data/` tree (`tools/carry.py::PACK_ROOT`).
const PACK_LOCATION: &str = "undergarden:assets/undergarden/datapack";

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Once, at startup: the level and the climate table this slice carries.
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        support::register(r, cx);
    }

    /// Offer the carried world data as a server data pack.
    ///
    /// A native mod's package `data/` is not read as a pack, so the level's noise settings, the
    /// carried biomes, the surface rule, the features, the structure and the loot tables would be
    /// missing when the dimension opens. `data/undergarden/datapack/` is a real pack
    /// (`pack.mcmeta` + `data/`), registered always-active and hidden so it loads in every world
    /// without asking the player to enable it. The `horizon/` registry declarations stay in the
    /// package's own `data/` tree.
    fn add_pack_finders(&self, _host: HostSide, event: &mut AddPackFindersEvent<'_>) {
        if event.packs.pack_type() != PackType::ServerData {
            return;
        }
        // The id is a constant of this crate; a refusal would be a build-time mistake, and the
        // engine reports it (`PackFinderError`) rather than the mod acting on it.
        let Ok(location) = Identifier::parse(PACK_LOCATION) else {
            return;
        };
        let mut pack = PackRegistration::new(
            location,
            PackType::ServerData,
            Text::literal("The Undergarden data"),
        );
        pack.always_active = true;
        pack.hidden = true;
        pack.position = PackPosition::Bottom;
        let _ = event.packs.add_pack_finders(pack);
    }

    /// Declare `/undergarden …` in the server's command tree.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::declare_commands(event.commands);
    }

    /// Answer `/undergarden status|climate …` and take the command.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::run_command(host, event)
    }
}
