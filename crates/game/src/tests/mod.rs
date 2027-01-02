//! The whole game, played without a window or a graphics card.
//!
//! Each test is meant to have a process of its own (`cargo nextest run`): the engine keeps some things
//! once for a process, and so does the place of the save file.

mod archive;
mod battle;
mod blasts;
mod briefing;
mod clouds;
mod cores;
mod corpses;
mod deaths;
mod device;
mod dress;
mod ends;
mod feedback;
mod field;
mod fire;
mod game;
mod guns;
mod menus;
mod places;
mod powers;
mod rays;
mod save;
mod script;
mod settings;
mod show;
mod shown;
mod sound;
mod station;
mod story;
mod tubes;
mod workshop;
