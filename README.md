<img src="docs/icon.png" alt="" width="120" align="right">

# Emberhex TD

[![Check](https://github.com/headtr1ck/emberhex-td/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/headtr1ck/emberhex-td/actions/workflows/check.yml)
[![Release](https://img.shields.io/github/v/release/headtr1ck/emberhex-td?color=ff8a2a)](https://github.com/headtr1ck/emberhex-td/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/headtr1ck/emberhex-td/total?color=ff8a2a)](https://github.com/headtr1ck/emberhex-td/releases)
[![itch.io](https://img.shields.io/badge/itch.io-Emberhex_TD-fa5c5c?logo=itchdotio&logoColor=white)](https://headtrick.itch.io/emberhex-td)
[![Android 12+](https://img.shields.io/badge/Android-12%2B-3ddc84?logo=android&logoColor=white)](#on-the-phone)
[![Bevy 0.20](https://img.shields.io/badge/Bevy-0.20-232326?logo=bevy&logoColor=white)](https://bevy.org)
[![Licence: MIT](https://img.shields.io/github/license/headtr1ck/emberhex-td?color=blue)](LICENSE)

A relaxing tower defense game on hexagons, for Android. No ads, nothing to buy.

Your drill has come down on a world whose creatures carry **ember** in their bodies, the very ore
you came for. They want the reactor; you want the ember. Seventy levels in seven sectors,
thirteen towers with three paths each, and twenty kinds of creatures that crawl, swarm, fly,
heal, burst, burrow or get up again.

![Menu, sectors, a fight, the bloom and the archive](docs/screens.jpg)

- **Canyons and open ground.** In a canyon they keep to the path. On open ground your towers are
  the walls, and the maze is yours to build.
- **The bloom.** Touch a hex and your six towers open round it like petals. The
  first touch on one shows how far it reaches, the part of the way it covers and what it can do; the
  second builds it. Or slide onto it and let go, all in one move. Towers bloom the same way to be
  upgraded, aimed or sold.
- **Six towers a mission,** chosen from those you have, and four powers for when they aren't enough.
  Cinders buy mastery of your towers, stars make powers stronger, and the cores of creatures that
  shimmer buy the research you choose. All of it lasts.
- **No hurry.** One star for holding out, one for a reactor that lost nothing, and one for doing that
  with few towers. No clock, and nothing to be had for haste.
- **A story,** told in short talks before some of the levels, and an archive to read more.

## On the phone

[<img src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" alt="Get it on Obtainium" height="80" align="middle">](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/headtr1ck/emberhex-td)
[<img src="https://static.itch.io/images/badge-color.svg" alt="Available on itch.io" height="54" align="middle">](https://headtrick.itch.io/emberhex-td)

Add this repository's address in [Obtainium](https://github.com/ImranR98/Obtainium), or download
the APK from [itch.io](https://headtrick.itch.io/emberhex-td) or the
[latest release](../../releases/latest); it is the same file everywhere. It needs Android 12 or later on a 64-bit
ARM phone. What each version brings is in the [changelog](CHANGELOG.md).

## On the desktop

```sh
cargo run --release -p game3
```

The mouse is the finger. `crates/sim` holds the rules without a screen, `crates/game` everything
you see, `tools` the scripts that make the models, sounds and pictures. More in the
[design document](docs/design.md) and in [what the game expects of a model](docs/models.md).

```sh
cargo test --release                                             # also proves that every level can be won
cargo run --release -p game3-sim --example balance               # how hard each level is, and for whom
cargo run --release -p game3-sim --example play 7 game=my.txt    # play a level in words, for people and agents
cargo run --release -p game3-sim --example arena towers          # how much each tower holds for its price
cargo run --release -p game3-sim --example income                # what there is to earn, and what all costs
GAME3_SCRIPT="wait 3; shot menu.png; quit" cargo run --release   # pictures without a hand, see script.rs
```

### A new version

What changes for players goes under "Unreleased" in the [changelog](CHANGELOG.md) along with the change
itself. When it is worth playing:

```sh
tools/release.py 0.2.0          # makes a version of it; commit and push that
gh workflow run android.yml     # waits for the checks, builds, starts it on an emulator, releases it
```

## License

[MIT](LICENSE). The font is [Chakra Petch](https://github.com/m4rc1e/Chakra-Petch), under the
[SIL Open Font License](assets/fonts/OFL.txt). Many sounds are made from
[CC0 recordings](tools/samples/CREDITS.md) by Kenney, rubberduck and qubodup.
Most of the music was made with Google's Gemini.
