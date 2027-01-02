use bevy::prelude::*;
use game3_sim::kinds::Tower;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::feedback::{Topic, address};
use crate::ui::{Act, Screen};

fn told(g: &Game, topic: Topic) -> String {
    address(topic, Some(g.get::<Battle>()))
}

#[test]
fn an_issue_knows_the_version_and_nothing_of_the_fight_behind_the_menu() {
    let mut g = Game::new();
    g.tap(Act::Go(Screen::Settings));
    g.find(Act::Go(Screen::Feedback));
    g.tap(Act::Tell(Topic::Problem));
    g.tap(Act::Tell(Topic::Idea));
    let version = format!("%0A%0A%0A%0AVersion%3A%20{}", env!("CARGO_PKG_VERSION"));
    for (topic, asks) in [(Topic::Problem, "What%20happened"), (Topic::Idea, "What%20would%20you%20like")] {
        let all = told(&g, topic);
        assert!(all.contains(&format!("/issues/new?body={asks}")) && all.ends_with(&version), "{all}");
    }
    g.key(KeyCode::Escape);
    assert_eq!(g.screen(), Screen::Settings);
}

#[test]
fn an_issue_opened_in_a_fight_tells_which_one_and_with_what() {
    let mut g = Game::new();
    at_level(&mut g, 23, &[Tower::Flamer, Tower::Pulse]);
    assert!(told(&g, Topic::Idea).ends_with("%0AWhere%3A%20Level%2024%20%28Hot%20Blood%29%2C%20wave%200%3A%20no%20towers%20yet"));
    build_along(&mut g, &[Tower::Pulse, Tower::Pulse, Tower::Flamer], 1, 0);
    let all = told(&g, Topic::Problem);
    assert!(all.ends_with("%3A%202%20Pulse%20Gun%2C%201%20Flamethrower"), "{all}");
    g.tap(Act::Pause);
    g.tap(Act::Go(Screen::Settings));
    g.find(Act::Go(Screen::Feedback));
    g.tap(Act::Tell(Topic::Problem));
    assert_eq!(g.screen(), Screen::Feedback);
}

#[test]
fn an_issue_tells_endless_missions_and_last_steps_by_their_names() {
    let mut g = Game::new();
    at_level(&mut g, 0, &[Tower::Flamer]);
    build_along(&mut g, &[Tower::Flamer], 4, 0);
    assert!(told(&g, Topic::Problem).ends_with("1%20Ring%20of%20Fire"), "{}", told(&g, Topic::Problem));
    enter(&mut g, 0, &[Tower::Flamer], true);
    build_along(&mut g, &[Tower::Flamer], 5, 3);
    let all = told(&g, Topic::Problem);
    assert!(all.contains("%2C%20endless%2C%20wave%200"), "{all}");
    assert!(["Furnace", "Wildfire"].iter().any(|n| all.ends_with(n)), "{all}");
}
