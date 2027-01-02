//! The game as you see, hear and touch it. The rules are in `game3-sim`.

// what a system needs, it gets as arguments: that makes them many
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod aim;
mod archive;
mod battle;
mod better;
mod bloom;
mod board;
mod breech;
mod camera;
mod canvas;
mod cores;
mod corpses;
mod deaths;
mod debug;
mod device;
mod dress;
mod effects;
mod feedback;
mod fire;
mod fps;
mod hologram;
mod hud;
mod lying;
mod menus;
mod models;
mod onepass;
mod pearl;
mod powers;
mod ragdoll;
mod save;
mod script;
mod shells;
mod sound;
mod station;
mod story;
mod strike;
mod talk;
#[cfg(test)]
mod tests;
mod turntable;
mod ui;
mod view;
mod workshop;

use std::time::Duration;

use bevy::app::PluginGroupBuilder;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::window::{PresentMode, WindowMode};
use bevy::winit::{UpdateMode, WinitSettings};

pub const NAME: &str = "Emberhex TD";

#[bevy_main]
pub fn main() {
    device::watch(run);
}

fn run() -> AppExit {
    app(DefaultPlugins.build()).run()
}

/// The shape of a phone held upright, when run on the desktop, or what is asked for to measure.
fn size() -> (u32, u32) {
    let asked = std::env::var("GAME3_SIZE").ok();
    asked.and_then(|s| s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))).unwrap_or((412, 915))
}

/// The game, on top of the engine's plugins.
fn app(engine: PluginGroupBuilder) -> App {
    let window = Window {
        title: NAME.into(),
        resolution: size().into(),
        mode: if cfg!(target_os = "android") { WindowMode::BorderlessFullscreen(MonitorSelection::Primary) } else { WindowMode::Windowed },
        // for measuring: as many frames as it can make
        present_mode: if std::env::var_os("GAME3_FAST").is_some() { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
        ..default()
    };
    let assets = AssetPlugin {
        // `cargo run` looks beside the crate, but the assets lie at the top of the repository
        file_path: if cfg!(target_os = "android") { "assets".into() } else { concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets").into() },
        ..default()
    };
    let mut app = App::new();
    let mut progress = save::Progress::load();
    if progress.settings.debug {
        // it asks the graphics chip for times, which no driver is sure to survive
        progress.settings.trying = true;
        progress.save();
    }
    app.insert_resource(progress.clone())
        .add_plugins(
            engine
                .set(WindowPlugin { primary_window: Some(window), ..default() })
                .set(assets)
                .set(device::log())
                .set(device::threads())
                .add_after::<RenderPlugin>(device::PlainMeshes),
        )
        // As fast as the screen allows while playing, next to nothing in the background.
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: if std::env::var_os("GAME3_SCRIPT").is_some() {
                UpdateMode::Continuous
            } else {
                UpdateMode::reactive_low_power(Duration::from_secs(1))
            },
        })
        .insert_resource(ClearColor(ui::NIGHT))
        .add_plugins((
            device::shaders,
            canvas::plugin,
            effects::plugin,
            models::plugin,
            sound::plugin,
            camera::plugin,
            script::plugin,
            cores::plugin,
        ))
        .add_plugins((
            ui::plugin,
            fps::plugin,
            menus::plugin,
            hologram::plugin,
            pearl::plugin,
            (station::plugin, turntable::plugin),
            story::plugin,
            battle::plugin,
            view::plugin,
            corpses::plugin,
            shells::plugin,
            dress::plugin,
            bloom::plugin,
            hud::plugin,
            powers::plugin,
        ))
        // (after the scripts, which may want the same of the engine)
        .add_plugins((debug::plugin, board::plugin, onepass::plugin));
    device::one_after_the_other(&mut app);
    app
}
