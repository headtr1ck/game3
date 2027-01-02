//! Plays from a list of touches and takes pictures, to check the game without a person.
//!
//! `GAME3_SCRIPT="wait 3; shot menu.png; tap 200 600; quit"`: positions are in units of the
//! interface (412 wide). `hex COL ROW` touches a hex, `press`, `move` and `release` are single
//! steps, `put ID COL ROW LEVEL FORM` builds a tower for nothing, `level N` starts a level, `endless N` the same without an end, `bot N` lets the scripted player play for N seconds of the
//! game, `crowd N` sends N creatures that don't die (`crowd N KIND` all of one kind), `parade N` one of each kind every N seconds, `row KIND N SECONDS`
//! N of one kind so far apart, and `giants` the same as alphas, `alpha KIND BREED` an alpha of that sort (more pairs send
//! more of them, one behind the other), `wound PART` leaves all alphas that much of their health and `burn N` sets them on
//! fire for N seconds, `kill HARM COLD` lets the first one die of a harm (its number), `kill ID LEVEL FORM COLD HARM` as if
//! that tower had done it, or `kill lance`, `until COL ROW` waits until one is at a hex, `weak` leaves none of them any
//! health, `strike COL ROW N` the lance's fireball in its Nth shape, `look COL ROW FAR DOWN` looks at a hex
//! from close by (so many degrees down, or as usual), `skip N` lets N seconds of the game go by at once, `fired` waits until a tower fires
//! `room N` opens the workshop in one of its three rooms, `cores N` gives N cores, `shiny KIND` makes one
//! of that kind (its name) shimmer, the nearest to where one looks or the first, or sends one if there is none,
//! and `bursts` for a blast, `nearly N` until one has only N seconds left to its next shot, `hold N` lets nobody move for so long,
//! `fps` prints how fast it runs, and with `GAME3_FAST` how long the graphics chip needs for each step.
//! `count` tells how much there is to draw, `better LEVEL FORM` makes all towers that good. `ember N` leaves so much of it.
//! `GAME3_SIZE=1280x2856` gives the window that size.
//! `GAME3_HOLE="585 50 695 160 150"` pretends that the camera looks through there, and that the corners are so round.

use std::collections::HashMap;

use bevy::animation::AnimationTargetId;
use bevy::diagnostic::DiagnosticsStore;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PrimaryWindow, WindowEvent};
use game3_sim::bot::Bot;
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::{ENEMIES, Enemy, HARMS, Harm, Tower, choice};
use game3_sim::perks::THIRD;
use game3_sim::powers::Power;
use game3_sim::sim::{BREEDS, Breed, Creature, Event, Group, Sim, Wave, Weapon};
use game3_sim::strengths::ADVISED;

use crate::battle::{Battle, Begin};
use crate::board::{height, on_map, world};
use crate::camera::{Near, PITCH};
use crate::debug::Pace;
use crate::effects::Effects;
use crate::menus::Nav;
use crate::save::Progress;
use crate::strike;
use crate::ui::Screen;

#[derive(Resource)]
struct Script {
    lines: std::collections::VecDeque<String>,
    wait: f32,
    frames: u32,
    time: f32,
}

/// Tells how many things the engine has to go through for each picture.
fn count(world: &mut World) {
    let mut drawn: HashMap<AssetId<Mesh>, usize> = HashMap::new();
    let (mut meshes, mut skinned, mut skins) = (0, 0, 0);
    for (mesh, seen, skin) in world.query::<(&Mesh3d, &ViewVisibility, Has<SkinnedMesh>)>().iter(world) {
        meshes += 1;
        skins += usize::from(skin);
        if seen.get() {
            *drawn.entry(mesh.id()).or_default() += 1;
            skinned += usize::from(skin);
        }
    }
    let places = world.query::<&GlobalTransform>().iter(world).count();
    let moved = world.query_filtered::<(), Changed<GlobalTransform>>().iter(world).count();
    let bones = world.query::<&AnimationTargetId>().iter(world).count();
    let nodes = world.query::<&Node>().iter(world).count();
    let all = world.resource::<Assets<Mesh>>();
    let corners = |id: &AssetId<Mesh>| all.get(*id).and_then(|m| m.try_indices().ok().map(|i| (i.len() / 3, m.count_vertices())));
    let mut each: Vec<_> = drawn.iter().map(|(id, n)| (corners(id).unwrap_or_default(), *n)).collect();
    each.sort_by_key(|((t, _), n)| std::cmp::Reverse(t * n));
    let sum = |f: fn(&((usize, usize), usize)) -> usize| each.iter().map(f).sum::<usize>();
    info!("{places} places, {moved} of them new, {bones} bones, {nodes} nodes of the interface");
    info!("{meshes} meshes ({skins} with bones), drawn {} ({skinned}) of {} sorts", sum(|e| e.1), each.len());
    info!("{} triangles and {} corners; the most: {:?}", sum(|e| e.0.0 * e.1), sum(|e| e.0.1 * e.1), &each[..each.len().min(12)]);
}

/// A creature dies as if a tower had done it, or by a harm that has a number, or by the lance.
fn killed(sim: &mut Sim, i: usize, who: &str, [level, form, cold]: [f32; 3], harm: Option<&str>) {
    let at = sim.creatures[i].at;
    let c = &mut sim.creatures[i];
    c.health = 0.0;
    if let Some(harm) = who.parse().ok().and_then(|n: usize| HARMS.get(n)) {
        (c.last, c.by, c.brittle_time) = (*harm, None, level);
        return;
    }
    c.brittle_time = cold;
    let Some(kind) = Tower::from_id(who) else {
        (c.last, c.by) = (Harm::Blast, None);
        sim.events.push(Event::Struck { at, radius: 1.0 });
        return;
    };
    let by = sim.towers.iter().find(|t| t.kind == kind).map(|t| (t.id, t.at));
    let (tower, from) = by.unwrap_or((0, at + Pos::new(-1.6, 0.4)));
    let by = Weapon { id: tower, kind, level: level as u8, form: form as u8 };
    let usual = if kind == Tower::Dronepad { Harm::Shot } else { kind.spec().harm };
    c.last = harm.and_then(|h| h.parse().ok()).and_then(|n: usize| HARMS.get(n)).copied().unwrap_or(usual);
    c.by = Some(by);
    // what is seen of the shot
    match (kind, c.last) {
        (Tower::Railgun, _) => sim.events.push(Event::Ray { tower, to: from + (at - from).unit() * 5.0 }),
        (Tower::Tesla, _) => sim.events.push(Event::Arc { tower, points: vec![from, at] }),
        (Tower::Pulse, Harm::Shot) => sim.events.push(Event::Fired { tower, at }),
        (_, Harm::Blast) => {
            let stats = kind.stats(by.level, by.form);
            let high = sim.creatures[i].spec().flies;
            sim.events.push(Event::Burst { at, high, radius: stats.radius, harm: Harm::Blast, by: by.ending() });
            if kind == Tower::Flak {
                sim.events.push(Event::Fired { tower, at });
            }
        }
        _ => {}
    }
}

fn play(
    mut script: ResMut<Script>,
    mut commands: Commands,
    window: Single<Entity, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    battle: Option<ResMut<Battle>>,
    mut nav: ResMut<Nav>,
    mut progress: ResMut<Progress>,
    mut touches: MessageWriter<TouchInput>,
    mut events: MessageWriter<WindowEvent>,
    mut exit: MessageWriter<AppExit>,
    time: Res<Time<Real>>,
    mut pace: ResMut<Time<Virtual>>,
    spans: Res<DiagnosticsStore>,
    near: Option<Res<Near>>,
    mut fx: ResMut<Effects>,
) {
    script.frames += 1;
    script.time += time.delta_secs();
    if script.wait > 0.0 {
        script.wait -= time.delta_secs();
        return;
    }
    if nav.screen == Screen::Loading {
        return;
    }
    let Some(line) = script.lines.pop_front() else { return };
    let words: Vec<&str> = line.split_whitespace().collect();
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.0);
    let mut touch = |phase, at: Vec2| {
        let t = TouchInput { phase, position: at * scale.0, window: *window, force: None, id: 1 };
        touches.write(t);
        events.write(WindowEvent::TouchInput(t));
    };
    let at = Vec2::new(number(1), number(2));
    match words.first().copied().unwrap_or("") {
        "wait" => script.wait = number(1),
        "press" => touch(TouchPhase::Started, at),
        "move" => touch(TouchPhase::Moved, at),
        "release" => touch(TouchPhase::Ended, at),
        "tap" => {
            touch(TouchPhase::Started, at);
            script.lines.push_front(format!("release {} {}", at.x, at.y));
            script.wait = 0.08;
        }
        "hex" => {
            let hex = Hex::new(number(1) as i32, number(2) as i32);
            let up = battle.map_or(0.0, |b| height(b.sim.setup.map.cell(hex)));
            let (camera, eye) = *camera;
            if let Ok(p) = camera.world_to_viewport(eye, world(hex.centre(), up)) {
                let p = p / scale.0;
                script.lines.push_front(format!("tap {} {}", p.x, p.y));
            }
        }
        "level" | "endless" => {
            let level = number(1) as usize - 1;
            let loadout: Vec<Tower> = ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect();
            nav.level = level;
            nav.screen = Screen::Battle;
            nav.dirty = true;
            commands.insert_resource(Begin { level, loadout, demo: false, endless: words[0] == "endless" });
        }
        "won" => {
            progress.stars = vec![3; number(1) as usize];
            nav.dirty = true;
        }
        "room" => nav.visit(number(1) as usize),
        "cinders" => {
            progress.cinders = number(1) as u32;
            nav.dirty = true;
        }
        "cores" => {
            progress.cores.found = default();
            progress.cores.found[0] = number(1) as u32;
            nav.dirty = true;
        }
        "shiny" => {
            if let Some(mut b) = battle
                && let Some(kind) = ENEMIES.into_iter().find(|e| e.spec().id == words[1])
            {
                let near = near.map(|n| on_map(n.0));
                let far = |c: &Creature| near.map_or(c.left, |n| c.at.distance(n));
                let all = b.sim.creatures.iter_mut().filter(|c| c.kind == kind && c.alpha == 1.0 && !c.core);
                if let Some(c) = all.min_by(|a, b| far(a).total_cmp(&far(b))) {
                    c.carry();
                    b.sim.events.push(Event::Shines(kind));
                } else {
                    let group = Group { enemy: kind, count: 1, gap: 1.0, start: 0.0, entrance: 0, alpha: 1.0, breed: Breed::Leader };
                    let now = b.sim.wave;
                    b.sim.setup.waves.truncate(now);
                    b.sim.setup.waves.push(Wave(vec![group]));
                    b.sim.setup.carriers = vec![(now, kind)];
                    // (as soon as all others are there)
                    if b.sim.can_call() { b.sim.call_wave() } else { script.lines.push_front(line.clone()) }
                }
            }
        }
        "skip" => {
            // so many seconds of the game go by at once
            if let Some(mut b) = battle {
                (0..(number(1) * 30.0) as u32).for_each(|_| b.sim.step());
                b.sim.events.clear();
            }
        }
        "charged" => {
            if let Some(mut b) = battle {
                b.sim.charge = [0.0; 4];
            }
        }
        "bot" => {
            if let Some(mut b) = battle {
                let mut bot = Bot::new(&b.loadout);
                while bot.act(&mut b.sim) {}
                b.sim.call_wave();
                for n in 0..(number(1) * 30.0) as u32 {
                    b.sim.step();
                    if n % 20 == 0 {
                        bot.act(&mut b.sim);
                    }
                }
                b.sim.events.clear();
            }
        }
        "put" => {
            // tower, column, row, level, form
            if let Some(mut b) = battle
                && let Some(kind) = Tower::from_id(words[1])
            {
                b.sim.ember += 3000;
                // (or the third path would be closed)
                let known = &mut b.sim.setup.perks.mastery[kind as usize];
                *known = (*known).max(THIRD);
                if let Ok(id) = b.sim.build(kind, Hex::new(number(2) as i32, number(3) as i32)) {
                    for level in 2..=number(4) as u8 {
                        let _ = b.sim.better(id, choice(level, number(5) as u8));
                    }
                }
            }
        }
        "give" => {
            if let Some(mut b) = battle {
                b.sim.ember += number(1) as u32;
            }
        }
        "kill" => {
            // whoever is furthest dies, or whoever is nearest to where one looks: of which harm, and whether of cold;
            // or by which tower, with its level and form, whether of cold, and of a harm that isn't its usual one
            if let Some(mut b) = battle {
                let near = near.map(|n| on_map(n.0));
                let far = |c: &Creature| near.map_or(c.left, |n| c.at.distance(n));
                let there = b.sim.creatures.iter().enumerate().filter(|(_, c)| c.health > 0.0);
                let first = there.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|c| c.0);
                if let Some(i) = first {
                    killed(&mut b.sim, i, words[1], [number(2), number(3), number(4)], words.get(5).copied());
                    // (at once, or in slow motion the shot would be over before anybody dies of it)
                    b.part = 1.0;
                }
            }
        }
        "until" => {
            // somebody is at that hex, on the ground or above it
            let hex = Hex::new(number(1) as i32, number(2) as i32);
            if battle.is_some_and(|b| !b.sim.creatures.iter().any(|c| c.at.distance(hex.centre()) < 0.3)) {
                script.lines.push_front(line.clone());
            }
        }
        "weak" => {
            // nobody has any health left to speak of
            if let Some(mut b) = battle {
                b.sim.creatures.iter_mut().for_each(|c| c.health = c.health.min(0.01));
            }
        }
        "row" | "giants" => {
            // so many of one kind (its number), so many seconds apart, and perhaps more kinds
            if let Some(mut b) = battle {
                let kinds = (0..).map(|i| 3 * i + 1).take_while(|i| words.get(*i).is_some());
                let group = |i| Group {
                    enemy: ENEMIES[number(i) as usize],
                    count: number(i + 1) as u32,
                    gap: number(i + 2),
                    start: 0.0,
                    entrance: 0,
                    alpha: if words[0] == "giants" { 4.0 } else { 1.0 },
                    breed: Breed::Leader,
                };
                b.sim.setup.waves = vec![Wave(kinds.map(group).collect())];
                b.sim.call_wave();
            }
        }
        "parade" => {
            // one of each kind, one after the other
            if let Some(mut b) = battle {
                let group = |(i, enemy): (usize, Enemy)| Group {
                    enemy,
                    count: 1,
                    gap: 1.0,
                    start: i as f32 * number(1),
                    entrance: 0,
                    alpha: 1.0,
                    breed: Breed::Leader,
                };
                b.sim.setup.waves = vec![Wave(ENEMIES.into_iter().rev().enumerate().map(group).collect())];
                b.sim.call_wave();
            }
        }
        "alpha" => {
            // kinds and breeds by their names, and none of them dies
            if let Some(mut b) = battle {
                let named = |w: &[&str; 2]| {
                    let enemy = ENEMIES.into_iter().find(|e| e.spec().id == w[0])?;
                    Some((enemy, BREEDS.into_iter().find(|b| crate::dress::word(*b) == w[1])?))
                };
                let who = words[1..].as_chunks::<2>().0.iter().filter_map(named).enumerate();
                let group =
                    |(i, (enemy, breed))| Group { enemy, count: 1, gap: 1.0, start: i as f32 * 2.6, entrance: 0, alpha: 8.0, breed };
                b.sim.setup.waves = vec![Wave(who.map(group).collect())];
                b.sim.setup.strength = 1e4;
                b.sim.call_wave();
            }
        }
        "wound" | "burn" => {
            if let Some(mut b) = battle {
                for c in b.sim.creatures.iter_mut().filter(|c| c.alpha > 1.0) {
                    if words[0] == "burn" { c.burn_time = number(1) } else { c.health = c.most * number(1) }
                }
            }
        }
        "hold" => {
            if let Some(mut b) = battle {
                b.sim.creatures.iter_mut().for_each(|c| c.stun = number(1));
            }
        }
        "crowd" => {
            // so many of all kinds at once, and none of them dies
            if let Some(mut b) = battle {
                let kinds = [Enemy::Crawler, Enemy::Skitterer, Enemy::Swarmling, Enemy::Shellback, Enemy::Spore, Enemy::Mender];
                let only = words.get(2).map(|_| ENEMIES[number(2) as usize]);
                let kinds = only.map_or(kinds.to_vec(), |k| vec![k]);
                let count = number(1) as u32 / kinds.len() as u32;
                let group = |enemy| Group {
                    enemy,
                    count,
                    gap: if only.is_some() { 0.5 } else { 12.0 / count as f32 },
                    start: 0.0,
                    entrance: 0,
                    alpha: 1.0,
                    breed: Breed::Leader,
                };
                b.sim.setup.waves = vec![Wave(kinds.into_iter().map(group).collect())];
                b.sim.setup.strength = 1e6;
                (b.sim.integrity, b.sim.most_integrity) = (1_000_000, 1_000_000);
                b.sim.call_wave();
            }
        }
        "shot" => {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(String::from(words[1])));
            // (to film something: the next one sooner)
            script.wait = if words.len() > 2 { number(2) } else { 0.4 };
        }
        "look" => {
            let down = if words.len() > 4 { number(4) } else { PITCH };
            commands.insert_resource(Near(world(Hex::new(number(1) as i32, number(2) as i32).centre(), 0.0), number(3), down));
        }
        "strike" => {
            let ground = world(Hex::new(number(1) as i32, number(2) as i32).centre(), 0.05);
            strike::strike(&mut fx, ground, Power::Lance.radius(1), strike::FORMS[number(3) as usize % strike::FORMS.len()]);
        }
        // to take pictures of one shot from its beginning
        "fired" | "bursts" => {
            let fires = |e: &Event| matches!(e, Event::Fired { .. } | Event::Ray { .. } | Event::Arc { .. });
            let is = |e: &Event| if words[0] == "fired" { fires(e) } else { matches!(e, Event::Burst { .. }) };
            let drones = |b: &Battle| words[0] == "fired" && b.sim.drones.iter().any(|d| d.shot);
            if !battle.is_some_and(|b| b.events.iter().any(is) || drones(&b)) {
                script.lines.push_front(line);
            }
        }
        // and from before it: so many seconds are left until a tower fires at somebody
        "nearly" => {
            if !battle.is_some_and(|b| b.sim.towers.iter().any(|t| b.sim.sees(t) && t.waits() <= number(1))) {
                script.lines.push_front(line);
            }
        }
        // the game runs so much slower: the script itself doesn't
        "slow" => pace.set_relative_speed(number(1)),
        "fps" => {
            info!("{:.0} frames a second, {} creatures", script.frames as f32 / script.time, battle.map_or(0, |b| b.sim.creatures.len()));
            // and what the graphics chip needed for each step of the picture
            for part in spans.iter().filter(|d| d.path().as_str().ends_with("elapsed_gpu")) {
                info!("{:7.3} ms {}", part.average().unwrap_or_default(), part.path());
            }
            commands.queue(|world: &mut World| {
                let p = world.resource::<Pace>();
                info!("{:.2} ms of the processor for the game and {:.2} for the drawing", p.game, p.drawing);
            });
            (script.frames, script.time) = (0, 0.0);
        }
        "count" => commands.queue(count),
        "ember" => {
            if let Some(mut b) = battle {
                b.sim.ember = number(1) as _;
            }
        }
        "better" => {
            // all towers, as if they had been upgraded
            if let Some(mut b) = battle {
                b.sim.towers.iter_mut().for_each(|t| (t.level, t.form) = (number(1) as u8, number(2) as u8));
            }
        }
        "quit" => {
            exit.write(AppExit::Success);
        }
        other => warn!("what is {other}?"),
    }
}

pub fn plugin(app: &mut App) {
    if let Ok(text) = std::env::var("GAME3_SCRIPT") {
        let lines = text.split(';').map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        app.insert_resource(Script { lines, wait: 0.0, frames: 0, time: 0.0 }).add_systems(First, play);
        if std::env::var_os("GAME3_FAST").is_some() {
            app.add_plugins(RenderDiagnosticsPlugin);
        }
    }
}
