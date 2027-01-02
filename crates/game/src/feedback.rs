//! What players have to say: a button begins an issue on GitHub, with all in it that the game knows itself. (After a
//! crash that is done before the game begins, see `IssueLink.java`.)

use game3_sim::kinds::{TOP, Tower, path};
use game3_sim::levels::LEVELS;

use crate::battle::Battle;

const NEW: &str = "https://github.com/headtr1ck/emberhex-td/issues/new";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Problem,
    Idea,
}

/// A new issue with a question and all that the game knows. It has to end with the words: `PlayActivity` adds the phone
/// and its Android to them. (Fields of a form would be lost where GitHub's own app opens the link.)
pub fn address(topic: Topic, battle: Option<&Battle>) -> String {
    let question = match topic {
        Topic::Problem => "What happened, and what did you expect instead?",
        Topic::Idea => "What would you like, and what would be better then?",
    };
    let mut words = format!("{question}\n\n\n\nVersion: {}", env!("CARGO_PKG_VERSION"));
    if let Some(b) = battle.filter(|b| b.demo.is_none()) {
        words += &format!("\nWhere: {}", place(b));
    }
    format!("{NEW}?body={}", escaped(&words))
}

/// Which fight it is, how far it has come, and with what.
fn place(b: &Battle) -> String {
    let endless = if b.record.is_some() { ", endless" } else { "" };
    let mut towers: Vec<(&str, usize)> = Vec::new();
    for t in &b.sim.towers {
        let name = name(t.kind, t.level, t.form);
        match towers.iter_mut().find(|n| n.0 == name) {
            Some(n) => n.1 += 1,
            None => towers.push((name, 1)),
        }
    }
    let towers: Vec<String> = towers.iter().map(|(name, n)| format!("{n} {name}")).collect();
    let with = if towers.is_empty() { "no towers yet".into() } else { towers.join(", ") };
    format!("Level {} ({}){endless}, wave {}: {with}", b.level + 1, LEVELS[b.level].name, b.sim.wave)
}

fn name(kind: Tower, level: u8, form: u8) -> &'static str {
    match (level, kind.ending(level, form)) {
        (_, Some(e)) => e.told().0,
        (TOP.., None) => kind.spec().forms[path(form) as usize].0,
        _ => kind.spec().name,
    }
}

/// As it may stand in an address.
fn escaped(words: &str) -> String {
    let as_it_is = |b: u8| b.is_ascii_alphanumeric() || b"-_.~".contains(&b);
    words.bytes().map(|b| if as_it_is(b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Opens it in the browser, or in GitHub's app. `PlayActivity` adds the phone and its Android.
#[cfg(target_os = "android")]
pub fn open(address: &str) {
    use jni::objects::{JObject, JValue};
    use jni::{JavaVM, jni_sig, jni_str};

    let Some(app) = bevy::android::ANDROID_APP.get() else { return };
    // SAFETY: both pointers come from the activity the game runs in, and are good as long as `app` is.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let done = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { env.as_cast_raw::<JObject>(&activity)? };
        let address = env.new_string(address)?;
        env.call_method(&activity, jni_str!("openForm"), jni_sig!("(Ljava/lang/String;)V"), &[JValue::Object(&address)])?;
        Ok(())
    });
    if let Err(e) = done {
        bevy::log::warn!("the issue can't be opened: {e}");
    }
}

#[cfg(not(target_os = "android"))]
pub fn open(address: &str) {
    let browser = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    // (no test should open one)
    if !cfg!(test)
        && let Err(e) = std::process::Command::new(browser).arg(address).spawn()
    {
        bevy::log::warn!("no browser for {address}: {e}");
    }
}
