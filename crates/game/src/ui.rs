//! What the interface is made of: colours, letters, buttons, and what a touch does to them.

use bevy::prelude::*;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::powers::Power;

use crate::feedback::Topic;
use crate::workshop::Bench;

pub const NIGHT: Color = Color::srgb(0.035, 0.030, 0.075);
pub const PANEL: Color = Color::srgba(0.062, 0.052, 0.125, 0.92);
pub const RAISED: Color = Color::srgba(0.115, 0.100, 0.215, 0.95);
pub const EDGE: Color = Color::srgba(0.42, 0.38, 0.68, 0.45);
pub const INK: Color = Color::srgb(0.92, 0.91, 0.97);
pub const DIM: Color = Color::srgb(0.73, 0.71, 0.85);
pub const FAINT: Color = Color::srgb(0.46, 0.43, 0.61);
pub const OURS: Color = Color::srgb(0.24, 0.84, 1.0);
pub const THEIRS: Color = Color::srgb(1.0, 0.54, 0.20);
pub const BAD: Color = Color::srgb(1.0, 0.32, 0.30);
pub const GOOD: Color = Color::srgb(0.45, 0.95, 0.58);
pub const GOLD: Color = Color::srgb(1.0, 0.82, 0.36);
pub const CINDER: Color = Color::srgb(0.86, 0.66, 1.0);
pub const CORE: Color = Color::srgb(1.0, 0.72, 0.82);

/// The interface is laid out for a screen this wide, and scaled to the real one.
pub const WIDTH: f32 = 412.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    Loading,
    Menu,
    Levels,
    Briefing,
    Workshop,
    Archive,
    Story,
    Settings,
    /// Behind the settings: how the picture looks.
    Graphics,
    /// Also there: what only helps to find mistakes.
    Advanced,
    /// Also there: for those who have something to say.
    Feedback,
    Battle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Music,
    Sound,
    Glow,
    Shadows,
    Smooth,
    Fine,
    Shake,
    Fps,
    Debug,
}

/// What touching something does.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Go(Screen),
    Continue,
    Sector(usize),
    Level(usize),
    Pick(Tower),
    Advised,
    Start,
    Endless,
    Buy(usize),
    /// All that was bought in this room is given back.
    Refund,
    Bench(Bench),
    /// What is to lie on the bench, by its place among all.
    Choose(usize),
    /// Somebody in a room is asked to say something.
    Ask,
    Master(Tower),
    Raise(Power),
    Set(Setting, i8),
    /// The next line of a talk, or its end.
    Hear,
    Skip,
    /// A talk from the archive.
    Replay(usize),
    Shelf(Shelf),
    /// A tower in the archive, at a level and in a form, or the one that comes so many after it.
    Page(u8, u8),
    Flip(i8),
    ShowTower(Tower),
    ShowEnemy(Enemy),
    Close,
    Call,
    Speed,
    Pause,
    /// Measures what each setting of the picture costs, in the fight that waits.
    Compare,
    /// Opens a form in the browser.
    Tell(Topic),
    Again,
    Leave,
    Next,
}

/// What the archive keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shelf {
    #[default]
    Story,
    Creatures,
    Towers,
}

#[derive(Resource, Default)]
pub struct Acts(pub Vec<Act>);

#[derive(Resource)]
pub struct Art {
    pub medium: Handle<Font>,
    pub bold: Handle<Font>,
    assets: AssetServer,
}

impl Art {
    pub fn image(&self, name: &str) -> Handle<Image> {
        self.assets.load(format!("ui/{name}.png"))
    }
    pub fn icon(&self, id: &str) -> Handle<Image> {
        self.assets.load(format!("icons/{id}.png"))
    }
    pub fn text<T: Into<String>>(&self, text: T, size: f32, colour: Color) -> impl Bundle + use<T> {
        letters(text.into(), size, colour, self.medium.clone())
    }
    pub fn strong<T: Into<String>>(&self, text: T, size: f32, colour: Color) -> impl Bundle + use<T> {
        letters(text.into(), size, colour, self.bold.clone())
    }
    pub fn picture(&self, name: &str, size: f32, colour: Color) -> impl Bundle + use<> {
        picture(self.image(name), size, colour)
    }
    pub fn portrait(&self, id: &str, size: f32, colour: Color) -> impl Bundle + use<> {
        picture(self.icon(id), size, colour)
    }
}

fn letters(text: String, size: f32, colour: Color, font: Handle<Font>) -> impl Bundle {
    (Text::new(text), TextFont { font: font.into(), font_size: FontSize::Px(size), ..default() }, TextColor(colour), Pickable::IGNORE)
}

pub fn picture(image: Handle<Image>, size: f32, colour: Color) -> impl Bundle {
    (ImageNode::new(image).with_color(colour), Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() }, Pickable::IGNORE)
}

/// Something to pay with: its picture, and the colour of its numbers.
pub struct Coin {
    icon: String,
    tint: Color,
    pub ink: Color,
}

impl Coin {
    pub fn star() -> Self {
        Self { icon: "star".into(), tint: GOLD, ink: GOLD }
    }
    pub fn cinder() -> Self {
        Self { icon: "cinder".into(), tint: CINDER, ink: CINDER }
    }
    pub fn core() -> Self {
        Self { icon: "core".into(), tint: Color::WHITE, ink: CORE }
    }
    pub fn picture(&self, art: &Art, size: f32, can: bool) -> impl Bundle + use<> {
        art.picture(&self.icon, size, if can { self.tint } else { self.tint.with_alpha(0.35) })
    }
}

/// Cut on two corners, like a plate of armour.
pub fn cut(size: f32) -> BorderRadius {
    BorderRadius::new(px(size), px(3), px(size), px(3))
}

pub fn row(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(gap), ..default() }
}

pub fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

pub fn panel(node: Node) -> impl Bundle {
    (Node { border: UiRect::all(px(1)), border_radius: cut(14.0), ..node }, BackgroundColor(PANEL), BorderColor::all(EDGE))
}

/// One that covers what is behind it.
pub fn solid(node: Node) -> impl Bundle {
    (Node { border: UiRect::all(px(1)), border_radius: cut(14.0), ..node }, BackgroundColor(PANEL.with_alpha(1.0)), BorderColor::all(EDGE))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Main,
    Plain,
    Off,
}

/// Something to touch.
pub fn button(act: Act, kind: Kind, node: Node) -> impl Bundle {
    let (back, edge) = match kind {
        Kind::Main => (Color::srgba(0.05, 0.36, 0.50, 0.96), OURS),
        Kind::Plain => (RAISED, EDGE),
        Kind::Off => (Color::srgba(0.07, 0.06, 0.12, 0.85), Color::srgba(0.3, 0.27, 0.45, 0.25)),
    };
    (
        act,
        Back(back),
        Node { border: UiRect::all(px(if kind == Kind::Main { 2.0 } else { 1.0 })), border_radius: cut(12.0), ..node },
        BackgroundColor(back),
        BorderColor::all(edge),
    )
}

pub fn middle(node: Node) -> Node {
    Node { align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..node }
}

/// A button's own colour, to go back to.
#[derive(Component)]
pub struct Back(pub Color);

/// Can be drawn up and down with a finger.
#[derive(Component)]
pub struct Scrolls;

/// Fingers on this don't reach the field.
#[derive(Component)]
pub struct Blocks;

/// How far the finger has moved since it came down: a drag isn't a tap.
#[derive(Resource, Default)]
struct Moved {
    far: f32,
    lit: Option<Entity>,
}

fn start(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Art {
        medium: assets.load("fonts/ChakraPetch-Medium.ttf"),
        bold: assets.load("fonts/ChakraPetch-Bold.ttf"),
        assets: assets.clone(),
    });
}

fn scale(window: Single<&Window>, mut scale: ResMut<UiScale>) {
    let want = (window.width() / WIDTH).min(window.height() / 780.0).max(0.2);
    if (scale.0 - want).abs() > 0.001 {
        scale.0 = want;
    }
}

/// What the hole of the camera leaves of the top of the screen.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Notch {
    /// So much lower than usual everything at the top of a menu is, so that the hole covers none of it.
    pub menu: f32,
    /// And in a fight: higher than usual (less than 0) where the hole is so narrow that the boxes fit beside it.
    pub field: f32,
    /// From where to where nothing is to be then, from the left.
    pub gap: Option<(f32, f32)>,
    /// So much further from the sides the boxes beside it are, for the round corners of the screen.
    pub aside: f32,
}

/// What is at the top of the screen, so far from its edge: by its own place, or by the space it leaves.
#[derive(Component, Clone, Copy)]
pub enum Below {
    Top(f32),
    /// The first thing in a fight, and in a menu.
    Field(f32),
    Menu(f32),
}

/// The highest of it begins here, and so far it stays away from the hole.
const HIGHEST: f32 = 44.0;
const CLEAR: f32 = 5.0;
/// The boxes of a fight: how high they are, how far from the side, and how much room two of them need beside the hole.
pub const BOX: f32 = 46.0;
pub const SIDE: f32 = 10.0;
const PAIR: f32 = 158.0;
/// How round the corners of a box are, and how far they move away from the sides at most.
const ROUND: f32 = 12.0;
const ASIDE: f32 = 8.0;
/// What Android tells of the corners of the screen is the circle that comes closest to them. In truth they are rounder.
const ROUNDER: f32 = 1.25;

/// The hole of the camera: its left, upper, right and lower edge, and how round the corners of the screen are, all in
/// pixels of the screen. `PlayActivity.java` asks Android for it before the game begins.
fn hole() -> Option<[f32; 5]> {
    let told = std::env::var("GAME3_HOLE").ok()?;
    told.split_whitespace().map(|n| n.parse().ok()).collect::<Option<Vec<f32>>>()?.try_into().ok()
}

impl Notch {
    /// All in units of the interface, on a screen so wide.
    fn of([left, top, right, bottom, corner]: [f32; 5], wide: f32) -> Self {
        let below = (bottom + CLEAR - HIGHEST).max(0.0);
        let (from, to) = (left - CLEAR, right + CLEAR);
        if from - SIDE < PAIR || wide - to - SIDE < PAIR {
            return Self { menu: below, field: below, gap: None, aside: 0.0 };
        }
        // beside the hole, but so far from the sides and so low that the round corner of the screen takes nothing off a box
        let r = corner * ROUNDER - ROUND;
        let aside = (from.min(wide - to) - SIDE - PAIR).min(ASIDE).min((r - SIDE).max(0.0));
        let over = r - SIDE - aside;
        let round = if over > 0.0 { r - (r * r - over * over).max(0.0).sqrt() + 2.0 } else { 0.0 };
        let at = round.max((top + bottom - BOX) / 2.0).max(4.0);
        Self { menu: below, field: at.min(HIGHEST + below) - HIGHEST, gap: Some((from, to)), aside }
    }
}

fn notch(window: Single<&Window>, scale: Res<UiScale>, mut notch: ResMut<Notch>, mut told: Local<Option<Option<[f32; 5]>>>) {
    let Some(hole) = *told.get_or_insert_with(hole) else { return };
    let one = window.scale_factor() * scale.0;
    notch.set_if_neq(Notch::of(hole.map(|n| n / one), window.width() / scale.0));
}

fn hang(notch: Res<Notch>, mut all: Query<(Ref<Below>, &mut Node)>) {
    for (below, mut node) in &mut all {
        if notch.is_changed() || below.is_added() {
            match *below {
                Below::Top(at) => node.top = px(at + notch.field),
                Below::Field(at) => node.padding.top = px(at + notch.field),
                Below::Menu(at) => node.padding.top = px(at + notch.menu),
            }
        }
    }
}

/// What is touched lights up until the finger is gone.
fn down(press: On<PointerPress>, mut moved: ResMut<Moved>, mut buttons: Query<(&Back, &mut BackgroundColor)>) {
    if press.entity == press.original_event_target() {
        moved.far = 0.0;
    }
    if let Ok((back, mut colour)) = buttons.get_mut(press.entity) {
        colour.0 = back.0.mix(&Color::WHITE, 0.28);
        moved.lit = Some(press.entity);
    }
}

fn up(
    mut moved: ResMut<Moved>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut buttons: Query<(&Back, &mut BackgroundColor)>,
) {
    let Some(e) = moved.lit else { return };
    if touches.iter().next().is_none() && !mouse.pressed(MouseButton::Left) || moved.far > 14.0 {
        moved.lit = None;
        if let Ok((back, mut colour)) = buttons.get_mut(e) {
            colour.0 = back.0;
        }
    }
}

fn click(click: On<PointerClick>, acts: Query<&Act>, moved: Res<Moved>, mut out: ResMut<Acts>) {
    if let Ok(act) = acts.get(click.entity)
        && moved.far < 14.0
    {
        out.0.push(*act);
    }
}

fn drag(
    drag: On<PointerDrag>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode), With<Scrolls>>,
    mut moved: ResMut<Moved>,
    scale: Res<UiScale>,
) {
    if drag.entity == drag.original_event_target() {
        moved.far += drag.delta.length() / scale.0;
    }
    if let Ok((mut at, node)) = lists.get_mut(drag.entity) {
        slide(&mut at, node, -drag.delta.y / scale.0);
    }
}

fn wheel(scroll: On<PointerScroll>, mut lists: Query<(&mut ScrollPosition, &ComputedNode), With<Scrolls>>) {
    if let Ok((mut at, node)) = lists.get_mut(scroll.entity) {
        slide(&mut at, node, -scroll.y * 40.0);
    }
}

fn slide(at: &mut ScrollPosition, node: &ComputedNode, by: f32) {
    let most = ((node.content_size().y - node.size().y) * node.inverse_scale_factor()).max(0.0);
    at.0.y = (at.0.y + by).clamp(0.0, most);
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Acts>()
        .init_resource::<Moved>()
        .add_systems(PreStartup, start)
        .init_resource::<Notch>()
        .add_systems(PreUpdate, (scale, notch).chain())
        .add_systems(PostUpdate, hang.before(bevy::ui::UiSystems::Layout))
        .add_systems(Update, up)
        .add_observer(down)
        .add_observer(click)
        .add_observer(drag)
        .add_observer(wheel);
}
