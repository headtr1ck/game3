//! All screens outside the field.

use bevy::prelude::*;
use game3_sim::hex::Hex;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::levels::{LEVELS, Level, PER_SECTOR, SECTORS};
use game3_sim::map::{COLS, Cell, ROWS};
use game3_sim::maps;
use game3_sim::strengths::{ADVISED, FEW};

use crate::archive;
use crate::battle::{Battle, Begin, demo_level};
use crate::better;
use crate::board::BIOMES;
use crate::debug::Compare;
use crate::device::Shaders;
use crate::feedback::{self, Topic};
use crate::hud::{self, Hud, wide};
use crate::models::Models;
use crate::save::Progress;
use crate::sound::Sounds;
use crate::station::{Show, Station, Thing};
use crate::story::{self, Voice, Who};
use crate::talk;
use crate::turntable::{Exhibit, Turntable};
use crate::ui::*;
use crate::workshop::{self, Bench};

#[derive(Resource)]
pub struct Nav {
    pub screen: Screen,
    pub sector: usize,
    pub level: usize,
    bench: Bench,
    /// What lies on each of them, and how often somebody was asked for a word.
    chosen: [usize; 3],
    asked: usize,
    detail: Option<Detail>,
    /// The talk that is shown, how far it has got, and where it leads.
    note: usize,
    line: usize,
    after: Screen,
    /// What the archive shows, the level and the form of the tower that is looked at there, and how far its list was
    /// drawn up before.
    shelf: Shelf,
    page: (u8, u8),
    looks: bool,
    kept: Vec2,
    /// Drawn anew when set.
    pub dirty: bool,
    drawn: Option<Screen>,
    /// What is drawn next begins at its top.
    top: bool,
    /// Seconds in which a new look has to prove that it works.
    trial: f32,
}

impl Nav {
    /// Opens the workshop in one of its rooms: the hangar, the bio lab or the bridge.
    pub fn visit(&mut self, room: usize) {
        self.screen = Screen::Workshop;
        self.bench = [Bench::Towers, Bench::Research, Bench::Powers][room.min(2)];
        self.dirty = true;
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Detail {
    Tower(Tower),
    Enemy(Enemy),
}

impl Default for Nav {
    fn default() -> Self {
        Self {
            screen: Screen::Loading,
            sector: 0,
            level: 0,
            bench: Bench::Towers,
            chosen: [0; 3],
            asked: 0,
            detail: None,
            note: 0,
            line: 0,
            after: Screen::Menu,
            shelf: Shelf::Story,
            page: (1, 0),
            looks: false,
            kept: Vec2::ZERO,
            dirty: true,
            drawn: None,
            top: false,
            trial: 0.0,
        }
    }
}

#[derive(Component)]
struct Root;

#[derive(Component)]
struct LoadBar;

/// The title is shown once no shader was missing for so many frames, or after so many seconds anyway.
const STILL: u32 = 6;
const PATIENCE: f32 = 12.0;

pub const LOADOUT: usize = 6;

pub fn sector_colour(sector: usize) -> Color {
    [
        Color::srgb(0.72, 0.58, 1.0),
        Color::srgb(0.50, 0.86, 1.0),
        Color::srgb(0.56, 0.95, 0.42),
        Color::srgb(1.0, 0.55, 0.26),
        Color::srgb(1.0, 0.42, 0.68),
        Color::srgb(0.90, 0.84, 1.0),
        Color::srgb(1.0, 0.80, 0.42),
    ][sector]
}

fn loaded(
    models: Res<Models>,
    mut nav: ResMut<Nav>,
    mut bar: Query<&mut Node, With<LoadBar>>,
    mut commands: Commands,
    begin: Option<Res<Begin>>,
    battle: Option<Res<Battle>>,
    shaders: Res<Shaders>,
    time: Res<Time<Real>>,
    mut ready: Local<(f32, u32)>,
    mut progress: ResMut<Progress>,
) {
    for mut node in &mut bar {
        node.width = percent(100.0 * models.part);
    }
    if !models.done || nav.screen != Screen::Loading {
        return;
    }
    let Some(_) = battle else {
        if begin.is_none() {
            commands.insert_resource(demo(0));
            if !progress.settings.proven {
                progress.settings.trying = true;
                progress.save();
            }
        }
        return;
    };
    // the field is there, but what its shaders aren't ready for isn't drawn yet: it would appear piece by piece
    let (waited, still) = &mut *ready;
    *waited += time.delta_secs();
    *still = if shaders.waiting() == 0 { *still + 1 } else { 0 };
    if *still >= STILL || *waited > PATIENCE {
        nav.screen = Screen::Menu;
        nav.dirty = true;
        if progress.settings.trying {
            nav.trial = 4.0;
        }
    }
}

/// Something to look at behind the menu.
pub(crate) fn demo(n: usize) -> Begin {
    let level = demo_level([6, 23, 12, 33, 44, 52, 64][n % 7]);
    let loadout = ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect();
    Begin { level, loadout, demo: true, endless: false }
}

fn fill_loadout(progress: &mut Progress, level: usize, anew: bool) {
    let have = progress.towers();
    let mut six: Vec<Tower> = if anew { vec![] } else { progress.loadout.iter().copied().filter(|t| have.contains(t)).collect() };
    let advised = ADVISED[level].iter().filter_map(|id| Tower::from_id(id));
    for t in advised.chain(have.iter().copied()) {
        if six.len() < LOADOUT.min(have.len()) && have.contains(&t) && !six.contains(&t) && (anew || six.len() < LOADOUT) {
            six.push(t);
        }
    }
    six.sort_by_key(|t| *t as usize);
    progress.loadout = six;
}

/// To the briefing of a level, by way of what is said before it if that wasn't heard yet.
fn towards(nav: &mut Nav, progress: &Progress) {
    nav.screen = Screen::Briefing;
    if let Some(note) = story::before(nav.level).filter(|n| !progress.heard.contains(n)) {
        (nav.screen, nav.note, nav.line, nav.after) = (Screen::Story, note, 0, Screen::Briefing);
    }
}

fn act(
    mut commands: Commands,
    mut acts: ResMut<Acts>,
    mut nav: ResMut<Nav>,
    mut progress: ResMut<Progress>,
    mut battle: Option<ResMut<Battle>>,
    mut sounds: ResMut<Sounds>,
    keys: Res<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
    time: Res<Time<Real>>,
    (mut voice, mut station): (ResMut<Voice>, ResMut<Station>),
) {
    if nav.trial > 0.0 {
        nav.trial -= time.delta_secs();
        if nav.trial <= 0.0 {
            progress.settings.trying = false;
            progress.settings.proven = true;
            progress.save();
        }
    }
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::BrowserBack]) {
        let back = match nav.screen {
            _ if nav.detail.is_some() => Some(Act::Close),
            Screen::Loading => None,
            Screen::Menu => {
                exit.write(AppExit::Success);
                None
            }
            Screen::Settings => Some(Act::Go(behind_settings(battle.as_deref()))),
            Screen::Graphics | Screen::Advanced | Screen::Feedback => Some(Act::Go(Screen::Settings)),
            Screen::Levels | Screen::Workshop | Screen::Archive => Some(Act::Go(Screen::Menu)),
            Screen::Story => Some(Act::Skip),
            Screen::Briefing => Some(Act::Go(Screen::Levels)),
            Screen::Battle => Some(if battle.as_ref().is_some_and(|b| b.over > 0.0) { Act::Leave } else { Act::Pause }),
        };
        acts.0.extend(back);
    }
    for act in std::mem::take(&mut acts.0) {
        sounds.play("tap");
        nav.dirty = true;
        match act {
            Act::Go(screen) => {
                if (nav.screen, screen) == (Screen::Menu, Screen::Levels) {
                    nav.sector = Level::sector(progress.won().min(LEVELS.len() - 1));
                }
                nav.screen = screen;
                nav.detail = None;
                if screen == Screen::Workshop {
                    nav.enter(&progress, &mut voice);
                }
            }
            Act::Continue => {
                nav.level = progress.won().min(LEVELS.len() - 1);
                nav.sector = Level::sector(nav.level);
                fill_loadout(&mut progress, nav.level, false);
                towards(&mut nav, &progress);
            }
            Act::Sector(n) => nav.sector = n,
            Act::Level(n) if progress.open(n) => {
                nav.level = n;
                fill_loadout(&mut progress, n, false);
                towards(&mut nav, &progress);
            }
            Act::Level(_) => sounds.play("refuse"),
            Act::Pick(t) => {
                if let Some(i) = progress.loadout.iter().position(|x| *x == t) {
                    progress.loadout.remove(i);
                } else if progress.loadout.len() < LOADOUT {
                    progress.loadout.push(t);
                    progress.loadout.sort_by_key(|t| *t as usize);
                } else {
                    sounds.play("refuse");
                }
            }
            Act::Advised => fill_loadout(&mut progress, nav.level, true),
            Act::Start | Act::Endless => {
                if progress.loadout.is_empty() {
                    sounds.play("refuse");
                    continue;
                }
                progress.save();
                let endless = act == Act::Endless;
                commands.insert_resource(Begin { level: nav.level, loadout: progress.loadout.clone(), demo: false, endless });
                nav.screen = Screen::Battle;
            }
            Act::Buy(i) => match progress.perks.price(i) {
                Some(p) if p <= progress.free_cores() => {
                    progress.perks.ranks[i] += 1;
                    progress.save();
                    sounds.play("upgrade");
                    station.cheer = true;
                    voice.say(better::studied(i, progress.perks.ranks[i], progress.won()));
                }
                _ => {
                    sounds.play("refuse");
                    voice.say(talk::too_dear(Bench::Research));
                }
            },
            Act::Refund => {
                let ours = progress.clone();
                match nav.bench {
                    Bench::Research => progress.perks.ranks = default(),
                    Bench::Powers => progress.perks.powers = default(),
                    Bench::Towers => {}
                }
                if progress.perks == ours.perks {
                    sounds.play("refuse");
                    continue;
                }
                progress.save();
                sounds.play("sell");
                voice.say(talk::returned(nav.bench));
            }
            Act::Set(what, by) => {
                let s = &mut progress.settings;
                let step = |v: u8| v.saturating_add_signed(by).min(10);
                match what {
                    Setting::Music => s.music = step(s.music),
                    Setting::Sound => s.sound = step(s.sound),
                    Setting::Glow => s.glow = !s.glow,
                    Setting::Shadows => s.shadows = !s.shadows,
                    Setting::Smooth => s.smooth = !s.smooth,
                    Setting::Fine => s.fine = !s.fine,
                    Setting::Shake => s.shake = !s.shake,
                    Setting::Fps => s.fps = !s.fps,
                    Setting::Debug => s.debug = !s.debug,
                }
                if matches!(what, Setting::Glow | Setting::Shadows | Setting::Smooth | Setting::Fine) {
                    progress.settings.trying = true;
                    nav.trial = 4.0;
                }
                progress.save();
            }
            Act::Bench(b) => {
                nav.bench = b;
                nav.enter(&progress, &mut voice);
            }
            Act::Choose(i) => {
                let b = nav.bench;
                nav.chosen[b as usize] = i.min(b.many() - 1);
                voice.say(b.about(nav.chosen[b as usize], &progress));
            }
            Act::Ask => {
                voice.say(talk::remark(nav.bench, &progress, nav.asked));
                nav.asked += 1;
            }
            Act::Master(t) => {
                let done = progress.master(t);
                progress.save();
                sounds.play(if done { "upgrade" } else { "refuse" });
                station.cheer = done;
                let dear = talk::too_dear(Bench::Towers);
                voice.say(if done { better::mastered(t, progress.perks.mastered(t)) } else { dear });
            }
            Act::Raise(p) => {
                let done = progress.raise(p);
                progress.save();
                sounds.play(if done { "upgrade" } else { "refuse" });
                station.cheer = done;
                let dear = talk::too_dear(Bench::Powers);
                voice.say(if done { better::raised(p, progress.perks.power(p) + 1) } else { dear });
            }
            Act::ShowTower(t) => (nav.detail, nav.page) = (Some(Detail::Tower(t)), (1, 0)),
            Act::ShowEnemy(e) => nav.detail = Some(Detail::Enemy(e)),
            Act::Close => nav.detail = None,
            Act::Call => {
                if let Some(b) = &mut battle {
                    if b.sim.can_call() { b.sim.call_wave() } else { sounds.play("refuse") }
                }
            }
            Act::Speed => {
                if let Some(b) = &mut battle {
                    b.speed = b.speed % 3 + 1;
                }
            }
            Act::Pause => {
                if let Some(b) = &mut battle {
                    b.paused = !b.paused;
                }
            }
            Act::Compare => commands.queue(|world: &mut World| {
                let settings = world.resource::<Progress>().settings.clone();
                world.resource_mut::<Compare>().start(&settings);
            }),
            Act::Tell(topic) => feedback::open(&feedback::address(topic, battle.as_deref())),
            Act::Again => {
                if let Some(b) = &battle {
                    commands.insert_resource(Begin {
                        level: b.level,
                        loadout: b.loadout.clone(),
                        demo: false,
                        endless: b.record.is_some(),
                    });
                }
            }
            Act::Hear | Act::Skip => {
                nav.line += 1;
                if act == Act::Skip || nav.line >= story::NOTES[nav.note].lines.len() {
                    progress.heard.insert(nav.note);
                    progress.save();
                    nav.screen = nav.after;
                }
            }
            Act::Replay(note) => (nav.screen, nav.note, nav.line, nav.after) = (Screen::Story, note, 0, Screen::Archive),
            Act::Shelf(shelf) => {
                nav.shelf = shelf;
                nav.top = true;
            }
            Act::Page(level, form) => nav.page = (level, form),
            Act::Flip(by) => {
                if let Some(Detail::Tower(t)) = nav.detail {
                    nav.page = archive::flip(t, nav.page, by);
                }
            }
            Act::Next if nav.level + 1 == LEVELS.len() => {
                let note = story::before(LEVELS.len()).unwrap_or(0);
                (nav.screen, nav.note, nav.line, nav.after) = (Screen::Story, note, 0, Screen::Menu);
                commands.insert_resource(demo(nav.sector));
            }
            Act::Next => {
                nav.level = (nav.level + 1).min(LEVELS.len() - 1);
                nav.sector = Level::sector(nav.level);
                fill_loadout(&mut progress, nav.level, false);
                towards(&mut nav, &progress);
                commands.insert_resource(demo(nav.sector));
            }
            Act::Leave => {
                nav.sector = Level::sector(nav.level);
                nav.screen = Screen::Levels;
                commands.insert_resource(demo(nav.sector));
            }
        }
    }
}

impl Nav {
    /// Into the room of the bench: what is new lies there, and somebody says hello.
    fn enter(&mut self, progress: &Progress, voice: &mut Voice) {
        if let Some(new) = self.bench.news(progress) {
            self.chosen[self.bench as usize] = new;
        }
        voice.say(talk::greeting(self.bench, progress));
    }
}

/// Which room is to be seen, and what lies there; and whoever speaks in a talk begins to.
fn visit(
    nav: Res<Nav>,
    progress: Res<Progress>,
    (mut station, mut table): (ResMut<Station>, ResMut<Turntable>),
    mut voice: ResMut<Voice>,
    mut last: Local<Option<(usize, usize)>>,
) {
    let line = (nav.screen == Screen::Story).then_some((nav.note, nav.line));
    let said = line.and_then(|(note, line)| story::NOTES[note].lines.get(line));
    if *last != line {
        *last = line;
        if let Some((_, text)) = said {
            voice.say(*text);
        }
    }
    let want = match nav.screen {
        Screen::Workshop => {
            let chosen = nav.chosen[nav.bench as usize];
            Some(Show { who: nav.bench.is().0, near: false, thing: nav.bench.shows(chosen, &progress) })
        }
        Screen::Story => said.map(|(who, _)| {
            let thing = match who {
                Who::Reyes => Some(Thing::Tower(Tower::Pulse, 3, 0)),
                Who::Nwosu => Some(Thing::Dead(Enemy::Crawler)),
                _ => None,
            };
            Show { who: *who, near: true, thing }
        }),
        _ => None,
    };
    if station.show != want {
        station.show = want;
    }
    let want = nav.detail.filter(|_| nav.screen == Screen::Archive).map(|d| match d {
        Detail::Tower(t) => Exhibit::Tower(t, nav.page.0, nav.page.1),
        Detail::Enemy(e) => Exhibit::Creature(e),
    });
    if table.show != want {
        table.show = want;
    }
}

/// So many seconds the music of a boss goes on after the last one is gone: the next may be close behind.
const AFTERWARDS: f32 = 5.0;

fn tune(nav: Res<Nav>, battle: Option<Res<Battle>>, mut sounds: ResMut<Sounds>, time: Res<Time<Real>>, mut since: Local<f32>) {
    *since += time.delta_secs();
    let before = sounds.music;
    sounds.music = match (nav.screen, battle) {
        (Screen::Loading, _) => "",
        (Screen::Battle | Screen::Settings | Screen::Graphics | Screen::Advanced | Screen::Feedback, Some(b)) if b.demo.is_none() => {
            let boss = b.sim.creatures.iter().find(|c| c.boss());
            if let Some(boss) = boss {
                *since = 0.0;
                if boss.kind == game3_sim::kinds::Enemy::Hollow { "finale" } else { "boss_music" }
            } else if *since < AFTERWARDS && matches!(before, "boss_music" | "finale") {
                before
            } else if b.sector() >= game3_sim::levels::DEEP {
                "cold"
            } else if b.sector() % 2 == 0 {
                "field"
            } else {
                "deep"
            }
        }
        _ => "menu",
    };
}

fn draw(
    mut commands: Commands,
    mut nav: ResMut<Nav>,
    progress: Res<Progress>,
    roots: Query<Entity, Or<(With<Root>, With<Hud>)>>,
    lists: Query<&ScrollPosition, With<Scrolls>>,
    art: Res<Art>,
    voice: Res<Voice>,
    (battle, notch): (Option<Res<Battle>>, Res<Notch>),
) {
    if !nav.dirty {
        return;
    }
    nav.dirty = false;
    let same = nav.drawn == Some(nav.screen);
    if same && nav.screen == Screen::Battle {
        return;
    }
    // (a list is where it was after somebody was looked at)
    let here = lists.iter().next().map_or(Vec2::ZERO, |s| s.0);
    let looks = nav.screen == Screen::Archive && nav.detail.is_some();
    let at = match (std::mem::replace(&mut nav.looks, looks), looks) {
        _ if std::mem::take(&mut nav.top) || !same => Vec2::ZERO,
        (false, true) => {
            nav.kept = here;
            Vec2::ZERO
        }
        (true, false) => nav.kept,
        _ => here,
    };
    nav.drawn = Some(nav.screen);
    roots.iter().for_each(|e| commands.entity(e).try_despawn());
    if nav.screen == Screen::Battle {
        hud::spawn(&mut commands, &art, &notch, &progress.equipped().powers);
        return;
    }
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        ..column(0.0)
    };
    let veil = match nav.screen {
        Screen::Menu => Color::srgba(0.02, 0.015, 0.05, 0.18),
        Screen::Loading => NIGHT,
        // there is a room to look at
        Screen::Workshop | Screen::Story => Color::NONE,
        Screen::Archive if looks => Color::NONE,
        _ => Color::srgba(0.025, 0.02, 0.06, 0.93),
    };
    commands.spawn((Root, whole, BackgroundColor(veil))).with_children(|root| {
        if matches!(nav.screen, Screen::Workshop | Screen::Story) {
            // so that one can read what stands before the room
            let top = Node { position_type: PositionType::Absolute, width: percent(100), height: px(150), ..default() };
            let dark = [(0.0, 0.92), (62.0, 0.78), (100.0, 0.0)].map(|(at, a)| ColorStop::percent(NIGHT.with_alpha(a), at));
            root.spawn((top, BackgroundGradient::from(LinearGradient::to_bottom(dark.to_vec())), Pickable::IGNORE));
        }
        let page = Node {
            width: percent(100),
            max_width: px(470),
            height: percent(100),
            padding: UiRect { bottom: px(26), left: px(16), right: px(16), ..default() },
            ..column(12.0)
        };
        root.spawn((Below::Menu(46.0), page, Pickable::IGNORE)).with_children(|p| match nav.screen {
            Screen::Loading => loading(p, &art),
            Screen::Menu => menu(p, &art, &progress),
            Screen::Levels => levels(p, &art, &progress, &nav),
            Screen::Briefing => briefing(p, &art, &progress, &nav, at),
            Screen::Workshop => workshop::draw(p, &art, &progress, nav.bench, nav.chosen[nav.bench as usize], &voice),
            Screen::Archive => match nav.detail {
                Some(Detail::Tower(t)) => archive::tower(p, &art, &progress, t, nav.page, at),
                Some(Detail::Enemy(e)) => archive::creature(p, &art, &progress, e, at),
                None => archive::shelves(p, &art, &progress, nav.shelf, at),
            },
            Screen::Story => story::draw(p, &art, &voice, nav.note, nav.line),
            Screen::Graphics => graphics(p, &art, &progress, at),
            Screen::Advanced => advanced(p, &art, &progress, at),
            Screen::Feedback => tell(p, &art, at),
            Screen::Settings => settings(p, &art, &progress, at, behind_settings(battle.as_deref())),
            Screen::Battle => {}
        });
        if let Some(d) = nav.detail.filter(|_| !looks) {
            detail(root, &art, &progress, d);
        }
    });
}

pub fn title(p: &mut ChildSpawnerCommands, art: &Art, back: Screen, text: &str, purse: Option<(Coin, String)>) {
    header(p, art, Act::Go(back), text, purse);
}

/// What a page is called, and the way back from it.
pub fn header(p: &mut ChildSpawnerCommands, art: &Art, back: Act, text: &str, purse: Option<(Coin, String)>) {
    p.spawn((Node { height: px(48), ..row(12.0) }, Pickable::IGNORE)).with_children(|r| {
        r.spawn(button(back, Kind::Plain, middle(Node { width: px(48), height: px(44), ..default() }))).with_children(|b| {
            b.spawn(art.picture("back", 24.0, INK));
        });
        r.spawn((art.strong(text, 24.0, INK), Node { flex_grow: 1.0, ..default() }));
        if let Some((coin, text)) = purse {
            r.spawn((row(4.0), Pickable::IGNORE)).with_children(|r| {
                r.spawn(coin.picture(art, 23.0, true));
                r.spawn(art.strong(text, 18.0, coin.ink));
            });
        }
    });
}

pub fn tabs<const N: usize>(p: &mut ChildSpawnerCommands, art: &Art, all: [(Act, &str, bool); N]) {
    p.spawn((row(6.0), Pickable::IGNORE)).with_children(|r| {
        for (act, text, here) in all {
            let node = Node { height: px(46), flex_grow: 1.0, flex_basis: px(0), ..default() };
            r.spawn(button(act, if here { Kind::Main } else { Kind::Plain }, middle(node))).with_children(|b| {
                b.spawn(art.strong(text, 15.0, if here { INK } else { DIM }));
            });
        }
    });
}

pub fn list<'a>(p: &'a mut ChildSpawnerCommands, at: Vec2, gap: f32) -> EntityCommands<'a> {
    let node = Node { overflow: Overflow::scroll_y(), flex_grow: 1.0, flex_basis: px(0), min_height: px(0), ..column(gap) };
    p.spawn((node, Scrolls, ScrollPosition(at)))
}

pub fn fixed(node: Node) -> Node {
    Node { flex_shrink: 0.0, ..node }
}

/// The name of the game in large letters, the kind of game beside it in the colour of ember.
fn name(p: &mut ChildSpawnerCommands, art: &Art, size: f32) {
    let shadow = || TextShadow { offset: Vec2::new(0.0, 4.0), color: Color::srgba(0.0, 0.0, 0.0, 0.7) };
    p.spawn((Node { align_items: AlignItems::FlexEnd, ..row(8.0) }, Pickable::IGNORE)).with_children(|r| {
        let (word, kind) = crate::NAME.split_once(' ').unwrap_or((crate::NAME, ""));
        r.spawn((art.strong(word.to_uppercase(), size, INK), shadow()));
        // a smaller letter stands higher in its line: this puts both on the same ground
        let ground = Node { margin: UiRect::bottom(px(size * 0.1)), ..default() };
        r.spawn((art.strong(kind, size * 0.6, THEIRS), shadow(), ground));
    });
}

fn loading(p: &mut ChildSpawnerCommands, art: &Art) {
    p.spawn((middle(Node { flex_grow: 1.0, ..column(22.0) }), Pickable::IGNORE)).with_children(|c| {
        name(c, art, 46.0);
        c.spawn((Node { width: px(220), height: px(6), ..default() }, BackgroundColor(RAISED))).with_children(|b| {
            b.spawn((LoadBar, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(OURS)));
        });
    });
}

fn menu(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress) {
    p.spawn((Node { align_items: AlignItems::Center, margin: UiRect::top(px(34)), ..column(0.0) }, Pickable::IGNORE)).with_children(|t| {
        name(t, art, 55.0);
        t.spawn((
            art.text("They carry the ember. We need it.", 17.0, THEIRS),
            TextShadow { offset: Vec2::new(0.0, 2.0), color: Color::BLACK },
        ));
    });
    p.spawn((Node { flex_grow: 1.0, ..default() }, Pickable::IGNORE));
    let won = progress.won();
    let next = won.min(LEVELS.len() - 1);
    p.spawn(button(Act::Continue, Kind::Main, middle(Node { height: px(76), ..column(1.0) }))).with_children(|b| {
        b.spawn(art.strong(if won == 0 { "BEGIN" } else { "CONTINUE" }, 25.0, INK));
        b.spawn(art.text(format!("Level {}: {}", next + 1, LEVELS[next].name), 15.0, OURS));
    });
    p.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
        for (screen, icon, text, news) in [
            (Screen::Levels, "map", "Sectors", false),
            (Screen::Workshop, "wrench", "Workshop", progress.can_buy()),
            (Screen::Archive, "book", "Archive", false),
            (Screen::Settings, "gear", "Settings", false),
        ] {
            let node = Node { height: px(84), flex_grow: 1.0, flex_basis: px(0), ..column(5.0) };
            r.spawn(button(Act::Go(screen), Kind::Plain, middle(node))).with_children(|b| {
                b.spawn(art.picture(icon, 32.0, OURS));
                b.spawn(art.strong(text, 14.0, INK));
                if news {
                    let dot = Node {
                        position_type: PositionType::Absolute,
                        right: px(9),
                        top: px(9),
                        width: px(11),
                        height: px(11),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    };
                    b.spawn((dot, BackgroundColor(GOLD), Pickable::IGNORE));
                }
            });
        }
    });
}

fn levels(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, nav: &Nav) {
    title(p, art, Screen::Menu, "SECTORS", Some((Coin::star(), format!("{}/{}", progress.all_stars(), LEVELS.len() * 3))));
    p.spawn((row(6.0), Pickable::IGNORE)).with_children(|r| {
        for s in 0..SECTORS.len() {
            let open = progress.open(s * PER_SECTOR);
            let here = s == nav.sector;
            let colour = if open { sector_colour(s) } else { FAINT };
            let node = Node { height: px(46), flex_grow: 1.0, flex_basis: px(0), ..default() };
            r.spawn((button(Act::Sector(s), if here { Kind::Main } else { Kind::Plain }, middle(node)),))
                .insert(BorderColor::all(if here { colour } else { EDGE }))
                .with_children(|b| {
                    if open {
                        b.spawn(art.strong(["I", "II", "III", "IV", "V", "VI", "VII"][s], 19.0, colour));
                    } else {
                        b.spawn(art.picture("lock", 18.0, FAINT));
                    }
                });
        }
    });
    let (name, about) = SECTORS[nav.sector];
    let colour = sector_colour(nav.sector);
    let first = nav.sector * PER_SECTOR;
    p.spawn((column(0.0), Pickable::IGNORE)).with_children(|c| {
        c.spawn(art.strong(name, 27.0, colour));
        if progress.open(first) {
            c.spawn(art.text(about, 16.0, DIM));
        } else {
            c.spawn(art.text(format!("Opens when level {first} is won"), 16.0, GOLD));
        }
    });
    // a trail of hexes, from the bottom up
    p.spawn((middle(Node { flex_grow: 1.0, ..default() }), Pickable::IGNORE)).with_children(|m| {
        let (w, h) = (360.0, 560.0);
        m.spawn((Node { width: px(w), height: px(h), ..default() }, Pickable::IGNORE)).with_children(|field| {
            const SPOTS: [(f32, f32); 10] =
                [(0.0, 5.0), (1.0, 5.0), (2.0, 5.0), (2.5, 4.0), (1.5, 4.0), (0.5, 3.0), (1.5, 2.6), (2.5, 2.0), (1.5, 1.2), (0.5, 0.6)];
            let place = |i: usize| {
                let (x, y) = SPOTS[i];
                Vec2::new(56.0 + x * 98.0, 48.0 + y * 91.0)
            };
            for i in 0..PER_SECTOR - 1 {
                let (a, b) = (place(i), place(i + 1));
                let open = progress.open(nav.sector * PER_SECTOR + i + 1);
                for k in 1..8 {
                    let at = a.lerp(b, k as f32 / 8.0);
                    let node = Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - 2.5),
                        top: px(at.y - 2.5),
                        width: px(5),
                        height: px(5),
                        ..default()
                    };
                    field.spawn((
                        node,
                        BackgroundColor(if open { colour.with_alpha(0.8) } else { FAINT.with_alpha(0.5) }),
                        Pickable::IGNORE,
                    ));
                }
            }
            for i in 0..PER_SECTOR {
                let level = nav.sector * PER_SECTOR + i;
                let (open, stars) = (progress.open(level), progress.stars(level));
                let next = level == progress.won();
                let at = place(i);
                let size = if i == 9 { 118.0 } else { 100.0 };
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x - size / 2.0),
                    top: px(at.y - size / 2.0),
                    width: px(size),
                    height: px(size),
                    ..column(0.0)
                };
                field.spawn((Act::Level(level), middle(node))).with_children(|b| {
                    let whole = || Node { position_type: PositionType::Absolute, width: px(size), height: px(size), ..default() };
                    let fill = if next {
                        NIGHT.mix(&colour, 0.45)
                    } else if open {
                        NIGHT.mix(&colour, 0.16)
                    } else {
                        NIGHT
                    };
                    let line = if next {
                        INK
                    } else if open {
                        colour
                    } else {
                        FAINT.with_alpha(0.6)
                    };
                    b.spawn((ImageNode::new(art.image("hex")).with_color(fill), whole(), Pickable::IGNORE));
                    let mut edge = b.spawn((ImageNode::new(art.image("hex_line")).with_color(line), whole(), Pickable::IGNORE));
                    if next {
                        edge.insert((Beckons, UiTransform::default()));
                    }
                    if next {
                        b.spawn(art.strong((level + 1).to_string(), 25.0, INK));
                        b.spawn(art.strong("NEXT", 13.0, INK));
                    } else if open {
                        b.spawn(art.strong((level + 1).to_string(), 25.0, INK));
                        b.spawn((row(1.0), Pickable::IGNORE)).with_children(|r| {
                            for s in 0..3 {
                                r.spawn(art.picture("star", 14.0, if s < stars { GOLD } else { FAINT.with_alpha(0.6) }));
                            }
                        });
                    } else {
                        b.spawn(art.picture("lock", 24.0, FAINT));
                    }
                    if i == 9 {
                        b.spawn(art.strong("BOSS", 12.0, if open { BAD } else { FAINT }));
                    }
                });
            }
        });
    });
}

/// The level to play next draws the eye.
#[derive(Component)]
struct Beckons;

fn beckon(mut edges: Query<&mut UiTransform, With<Beckons>>, time: Res<Time<Real>>) {
    for mut form in &mut edges {
        form.scale = Vec2::splat(1.05 + 0.05 * (time.elapsed_secs() * 4.0).sin());
    }
}

fn briefing(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, nav: &Nav, at: Vec2) {
    let level = &LEVELS[nav.level];
    title(p, art, Screen::Levels, &format!("LEVEL {}", nav.level + 1), None);
    list(p, at, 12.0).with_children(|p| {
        p.spawn((fixed(Node { align_items: AlignItems::FlexStart, ..row(14.0) }), Pickable::IGNORE)).with_children(|r| {
            r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(6.0) }, Pickable::IGNORE)).with_children(|c| {
                c.spawn(art.strong(level.name, 26.0, sector_colour(Level::sector(nav.level))));
                c.spawn(art.text(level.briefing, 16.0, INK));
                let asked = ["Survive".to_string(), "Lose nothing".into(), format!("With {} towers at most", FEW[nav.level])];
                for (s, what) in asked.into_iter().enumerate() {
                    let done = s < usize::from(progress.stars(nav.level));
                    c.spawn((row(6.0), Pickable::IGNORE)).with_children(|r| {
                        r.spawn(art.picture("star", 18.0, if done { GOLD } else { FAINT.with_alpha(0.6) }));
                        r.spawn(art.text(what, 14.0, if done { GOLD } else { INK }));
                    });
                }
                let open = maps::load(level.map).is_open();
                c.spawn(art.text(format!("{}, {} waves", level.map_name(), level.waves), 14.0, DIM));
                c.spawn(art.text(if open { "Open ground: your towers are walls" } else { "Canyon: they keep to the path" }, 14.0, DIM));
            });
            map(r, art, level.map, Level::sector(nav.level));
        });
        p.spawn(art.strong("WHO IS COMING", 15.0, DIM));
        p.spawn((fixed(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(8), ..row(8.0) }), Pickable::IGNORE)).with_children(|r| {
            for e in level.enemies() {
                let edge = if e.spec().boss { BAD } else { EDGE };
                r.spawn(button(Act::ShowEnemy(e), Kind::Plain, middle(Node { width: px(88), height: px(88), ..column(0.0) })))
                    .insert(BorderColor::all(edge))
                    .with_children(|b| {
                        b.spawn(art.portrait(e.spec().id, 62.0, Color::WHITE));
                        b.spawn((art.text(e.spec().name, 12.0, INK), TextLayout::justify(Justify::Center)));
                    });
            }
        });
        let have = progress.towers();
        let few = have.len() <= LOADOUT;
        p.spawn((fixed(Node { justify_content: JustifyContent::SpaceBetween, ..row(8.0) }), Pickable::IGNORE)).with_children(|r| {
            r.spawn(art.strong(format!("YOUR TOWERS  {}/{}", progress.loadout.len(), LOADOUT.min(have.len())), 15.0, DIM));
            if !few {
                r.spawn(button(Act::Advised, Kind::Plain, Node { height: px(36), padding: UiRect::horizontal(px(14)), ..row(0.0) }))
                    .with_children(|b| {
                        b.spawn(art.strong("Advise me", 15.0, OURS));
                    });
            }
        });
        p.spawn((fixed(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(8), ..row(8.0) }), Pickable::IGNORE)).with_children(|r| {
            for t in &have {
                let taken = progress.loadout.contains(t);
                let node = Node { width: px(88), height: px(92), ..column(0.0) };
                r.spawn(button(Act::Pick(*t), if taken { Kind::Main } else { Kind::Plain }, middle(node))).with_children(|b| {
                    b.spawn(art.portrait(t.spec().id, 60.0, if taken { Color::WHITE } else { Color::srgba(0.75, 0.75, 0.82, 0.85) }));
                    b.spawn((art.text(t.spec().name, 12.0, if taken { INK } else { DIM }), TextLayout::justify(Justify::Center)));
                });
            }
        });
    });
    let ready = |kind| if progress.loadout.is_empty() { Kind::Off } else { kind };
    if progress.stars(nav.level) == 0 {
        wide(p, art, Act::Start, ready(Kind::Main), "DEFEND");
        return;
    }
    p.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
        let half = || middle(Node { height: px(58), flex_grow: 1.0, flex_basis: px(0), ..column(0.0) });
        r.spawn(button(Act::Endless, ready(Kind::Plain), half())).with_children(|b| {
            b.spawn(art.strong("ENDLESS", 19.0, INK));
            let held = progress.held(nav.level);
            b.spawn(art.text(if held > 0 { format!("Best: {held} waves") } else { "How long can you hold?".into() }, 13.0, GOLD));
        });
        r.spawn(button(Act::Start, ready(Kind::Main), half())).with_children(|b| {
            b.spawn(art.strong("DEFEND", 19.0, INK));
        });
    });
}

/// The map in small.
fn map(p: &mut ChildSpawnerCommands, art: &Art, which: usize, sector: usize) {
    let map = maps::load(which);
    let biome = &BIOMES[sector];
    let size = 13.0;
    let c = |v: Vec3, more: f32| Color::linear_rgb(v.x * more, v.y * more, v.z * more);
    let (w, h) = ((COLS as f32 + 0.5) * size, (ROWS as f32 - 1.0) * size * 0.866 + size);
    let small = |m: &mut ChildSpawnerCommands| {
        for row in 0..ROWS {
            for col in 0..COLS {
                let hex = Hex::new(col, row);
                let colour = match map.cell(hex) {
                    Some(Cell::Ground) => c(biome.ground, 3.4),
                    Some(Cell::Path) => THEIRS.with_alpha(0.55),
                    Some(Cell::Plateau) => c(biome.plateau, 3.6),
                    Some(Cell::Rock) | None => c(biome.rock, 1.0),
                    Some(Cell::Crystal) => Color::LinearRgba(biome.crystal),
                    Some(Cell::Entrance) => BAD,
                    Some(Cell::Reactor) => OURS,
                };
                let at = hex.centre();
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x * size),
                    top: px(at.y * size),
                    width: px(size - 1.5),
                    height: px(size - 1.5),
                    border_radius: BorderRadius::all(px(4.5)),
                    ..default()
                };
                m.spawn((node, BackgroundColor(colour), Pickable::IGNORE));
            }
        }
    };
    p.spawn((Node { flex_shrink: 0.0, ..column(5.0) }, Pickable::IGNORE)).with_children(|p| {
        p.spawn((Node { width: px(w), height: px(h), ..default() }, Pickable::IGNORE)).with_children(small);
        p.spawn((Node { justify_content: JustifyContent::Center, ..row(5.0) }, Pickable::IGNORE)).with_children(|r| {
            let path = [(BAD, "they"), (THEIRS.with_alpha(0.55), "path"), (OURS, "you")];
            for (colour, name) in path.into_iter().filter(|p| p.1 != "path" || !map.is_open()) {
                let dot = Node { width: px(10), height: px(10), border_radius: BorderRadius::all(px(4)), ..default() };
                r.spawn((dot, BackgroundColor(colour), Pickable::IGNORE));
                r.spawn(art.text(name, 12.0, DIM));
            }
        });
    });
}

fn detail(root: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, what: Detail) {
    let whole = || Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    // what closes it lies behind it, not round it: else a button on it would close it too
    root.spawn((middle(whole()), Pickable::IGNORE, GlobalZIndex(10))).with_children(|r| {
        r.spawn((Act::Close, whole(), BackgroundColor(Color::srgba(0.01, 0.008, 0.03, 0.75))));
        r.spawn(solid(Node { width: px(366), padding: UiRect::all(px(16)), ..column(8.0) })).with_children(|p| {
            match what {
                Detail::Tower(t) => workshop::tower(p, art, progress, t),
                Detail::Enemy(e) => {
                    let s = e.spec();
                    p.spawn((row(12.0), Pickable::IGNORE)).with_children(|r| {
                        r.spawn(art.portrait(s.id, 116.0, Color::WHITE));
                        r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(4.0) }, Pickable::IGNORE)).with_children(|c| {
                            c.spawn(art.strong(s.name, 22.0, INK));
                            c.spawn(art.text(s.about, 15.0, DIM));
                        });
                    });
                    archive::known(p, art, progress, e);
                }
            }
            wide(p, art, Act::Close, Kind::Plain, "CLOSE");
        });
    });
}

/// Where one goes back to from the settings: to the fight that waits, if they were opened in its pause.
fn behind_settings(battle: Option<&Battle>) -> Screen {
    if battle.is_some_and(|b| b.demo.is_none()) { Screen::Battle } else { Screen::Menu }
}

/// One setting that is on or off.
fn switch(l: &mut ChildSpawnerCommands, art: &Art, what: Setting, (name, about): (&str, &str), on: bool) {
    l.spawn(button(Act::Set(what, 0), Kind::Plain, fixed(Node { height: px(66), padding: UiRect::horizontal(px(14)), ..row(8.0) })))
        .with_children(|r| {
            r.spawn((Node { flex_grow: 1.0, ..column(0.0) }, Pickable::IGNORE)).with_children(|c| {
                c.spawn(art.strong(name, 18.0, INK));
                c.spawn(art.text(about, 13.0, DIM));
            });
            // a switch, its knob to the right when it is on
            let side = if on { JustifyContent::FlexEnd } else { JustifyContent::FlexStart };
            let rail = Node {
                width: px(54),
                height: px(30),
                padding: UiRect::all(px(3)),
                border: UiRect::all(px(1)),
                border_radius: cut(9.0),
                justify_content: side,
                ..default()
            };
            let (back, edge) = if on { (Color::srgba(0.05, 0.36, 0.50, 0.96), OURS) } else { (NIGHT, FAINT) };
            r.spawn((rail, BackgroundColor(back), BorderColor::all(edge), Pickable::IGNORE)).with_children(|r| {
                let knob = Node { width: px(22), height: px(22), border_radius: cut(7.0), ..default() };
                r.spawn((knob, BackgroundColor(if on { INK } else { FAINT }), Pickable::IGNORE));
            });
        });
}

fn settings(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, at: Vec2, back: Screen) {
    title(p, art, back, "SETTINGS", None);
    let s = &progress.settings;
    list(p, at, 10.0).with_children(|l| {
        for (what, name, value) in [(Setting::Music, "Music", s.music), (Setting::Sound, "Sounds", s.sound)] {
            l.spawn((panel(fixed(Node { height: px(66), padding: UiRect::horizontal(px(14)), ..row(8.0) })), Pickable::IGNORE))
                .with_children(|r| {
                    r.spawn((art.strong(name, 18.0, INK), Node { flex_grow: 1.0, ..default() }));
                    for (by, text) in [(-1, "-"), (1, "+")] {
                        if by == 1 {
                            r.spawn((row(3.0), Pickable::IGNORE)).with_children(|r| {
                                for k in 0..10u8 {
                                    let bar = Node { width: px(7), height: px(10.0 + f32::from(k) * 1.6), ..default() };
                                    let lit = i32::from(k) < i32::from(value);
                                    r.spawn((bar, BackgroundColor(if lit { OURS } else { FAINT.with_alpha(0.4) }), Pickable::IGNORE));
                                }
                            });
                        }
                        r.spawn(button(Act::Set(what, by), Kind::Plain, middle(Node { width: px(54), height: px(48), ..default() })))
                            .with_children(|b| {
                                b.spawn(art.strong(text, 24.0, INK));
                            });
                    }
                });
        }
        switch(l, art, Setting::Shake, ("Shaking", "The view shakes with heavy blows"), s.shake);
        wide(l, art, Act::Go(Screen::Graphics), Kind::Plain, "GRAPHICS");
        wide(l, art, Act::Go(Screen::Feedback), Kind::Plain, "FEEDBACK");
        let build = option_env!("GAME3_BUILD").unwrap_or("local");
        l.spawn(art.text(
            format!("{} {}, build {build}. Free and open source under the MIT license: github.com/headtr1ck/emberhex-td", crate::NAME, env!("CARGO_PKG_VERSION")),
            13.0,
            DIM,
        ));
        l.spawn(art.text(
            "Made with Bevy and Blender. Letters: Chakra Petch by Cadson Demak, SIL Open Font License. Sounds made with recordings by Kenney, rubberduck and qubodup.", 13.0, DIM));
        wide(l, art, Act::Go(Screen::Advanced), Kind::Plain, "ADVANCED");
    });
}

fn graphics(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, at: Vec2) {
    title(p, art, Screen::Settings, "GRAPHICS", None);
    let s = &progress.settings;
    list(p, at, 10.0).with_children(|l| {
        for (what, name, about, on) in [
            (Setting::Glow, "Glow", "Light around bright things, costs some speed", s.glow),
            (Setting::Shadows, "Shadows", "Costs some speed", s.shadows),
            (Setting::Smooth, "Smooth edges", "Costs a little speed", s.smooth),
            (Setting::Fine, "Full resolution", "Sharper picture, costs a little speed", s.fine),
        ] {
            switch(l, art, what, (name, about), on);
        }
    });
}

fn advanced(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, at: Vec2) {
    title(p, art, Screen::Settings, "ADVANCED", None);
    list(p, at, 10.0).with_children(|l| {
        switch(l, art, Setting::Fps, ("FPS counter", "Shows how fast the game runs, in the corner"), progress.settings.fps);
        switch(l, art, Setting::Debug, ("Debug overlay", "How long each part of a picture takes"), progress.settings.debug);
        let about = "The overlay helps to find out why the game is slow, and costs a little speed itself. The times of the graphics chip come after a \
                     restart of the game. While it is on, the pause of a fight has a button that measures what each setting costs.";
        l.spawn(art.text(about, 13.0, DIM));
    });
}

fn tell(p: &mut ChildSpawnerCommands, art: &Art, at: Vec2) {
    title(p, art, Screen::Settings, "FEEDBACK", None);
    list(p, at, 10.0).with_children(|l| {
        wide(l, art, Act::Tell(Topic::Problem), Kind::Plain, "SOMETHING IS WRONG");
        wide(l, art, Act::Tell(Topic::Idea), Kind::Plain, "I HAVE AN IDEA");
        let about = "Opens GitHub, in your browser or its app. Your phone, the version of the game and the fight you are in are written there already. \
                     Nothing is posted before you do it there. It takes an account, and everybody can read it.";
        l.spawn(art.text(about, 13.0, DIM));
    });
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Nav>().add_systems(Update, ((loaded, act, visit, tune, draw).chain().before(crate::battle::Advance), beckon));
}
