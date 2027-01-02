# Changelog

What each version brings to those who play. The newest is at the top; the text of a version is also
that of its release.

## Unreleased

### Fixed

- Feedback and crash reports arrive on GitHub with everything written in them already, in GitHub's app as well. The app
  only showed the list of forms, and all that the game had filled in was lost.

## 0.3.8 - 2027-01-02

### Added

- After a crash, "Report it on GitHub" opens a form in the browser in which your phone, its Android and what is known of
  the crash are filled in already. You still decide whether to post it.
- **Feedback**, in the settings: if something is wrong or you have an idea, it opens such a form as well, with your phone,
  the version of the game and, in the middle of a fight, the level, the wave and your towers.

## 0.3.7 - 2027-01-02

### Added

- Whenever you improve something in the workshop, Reyes, Dr. Nwosu or Tally has something to say about just that step:
  127 new lines, a small story for each tower, each subject of research and each power.
- **Towers in the archive.** Each tower that was found has a sheet with its numbers, as good as you have made it, and
  with Reyes' notes: what was said at each step of mastery can be read again there. Leaf through its levels, forms and
  endings with the arrows, or touch one in its family tree.
- Whatever you look at in the archive, creature or tower, turns in front of you. Draw it with your finger to see it from
  another side. Creatures walk or fly, and towers are at work: they aim, fire and load just as they do on the field.

### Changed

- The boxes at the top of a fight are sorted anew: ember and reactor on the left of the camera, wave and pause on the
  right, so that there is a wide one and a narrow one on each side.

## 0.3.6 - 2027-01-02

### Changed

- **You decide what the bio lab looks into.** There is only one kind of core now, and any core pays for any research. All
  that you have found goes into one drawer, and what you have researched stays. Take it back as often as you like.
- **The Burrower has a fifth less health,** and the waves of level 16 are an eighth weaker from the fifth on.
  (Levels 19 and 37, which the Burrower ends, have slightly stronger waves for that.)
- **A new icon:** a gun and a Titan before the crystals they fight for, in a hexagon. Also in one colour, for themed icons.

### Fixed

- The boxes beside the camera stay clear of the round corners of the screen.
- Whoever leaves the game when a mission is over doesn't find a pause menu over its end any more.

## 0.3.5 - 2027-01-01

### Changed

- **Brood mothers have a fifth less health.** The team that is advised for level 39 has a relay instead of a tesla coil.
- **The rooms of the workshop appear in one piece,** not thing by thing when one comes in for the first time. They are
  prepared behind the menu. Signs and small pictures are there from the start, too.
- Lips move as fast as people speak, no longer as fast as the letters come.
- The FPS counter and the debug overlay have moved to a page of their own, "Advanced", at the very bottom of the
  settings, and what changes the picture to another, "Graphics".
- The settings say what costs speed as it was measured on a phone: glow and shadows the most, smooth edges and full
  resolution only a little.

### Fixed

- Nothing at the top of the screen is covered by the hole of the front camera any more. If the hole is small and in the
  middle, two of the boxes of a fight are on its left and two on its right, and the field has more room.
- Reyes' finger meets the display on the arm, Nwosu's hands no longer go through each other, and the collars of all three
  stay with the body when the head turns.
- The sparks on the way of the creatures run along all of it. They went out at the edge of every hex, which flickered.

## 0.3.4 - 2027-01-01

### Changed

- **Less work for the graphics chip,** which is what a phone waits for in a fight. The field is drawn in one go instead of
  two, and the ground has a material of its own that leaves out what it doesn't need. It looks the same.
- "Compare speed" shows how far it is, and tries the picture without smooth edges, too.
- Smooth edges and full resolution say in the settings that they cost much speed.

### Removed

- The game no longer asks Android for a faster processor. That made the phone warm and the game no faster.

## 0.3.3 - 2027-01-01

### New

- **Compare speed:** with the debug overlay on, the pause of a fight has a button that tries glow, shadows and smaller
  pictures one after the other, for 40 seconds, and tells what each of them costs.

### Changed

- **The game tells Android when its pictures come too late,** so that it may run the processor faster. On a
  Pixel 9 Pro that ran at less than half its speed in a fight. How much this helps isn't known yet.
- The debug overlay measures what the graphics chip takes for the field (it used to say nothing), what the driver waits for,
  and all threads.

## 0.3.2 - 2027-01-01

### New

- The settings can be opened from the pause of a fight.
- **A debug overlay,** to be switched on in the settings. It shows how long each part of the game takes for a picture, to
  find out what slows it down on a phone. The times of the graphics chip come after a restart of the game.

### Changed

- **The lance is weaker:** 120 damage instead of 190, and 240 instead of 380 after two upgrades. Large creatures survive it.
- **Flying leaders are slower, and have less health.** The Queen is slower, too.
- **Skitterers and swarmlings are easier to see.** Their shells are amber and rust red instead of nearly black, and the
  legs and the body of the Skitterer are thicker.
- **A tenth less work for the processor:** the engine no longer goes through parts of towers that one doesn't see.
- Shots hit creatures here and there on their bodies, no longer all in one point.
- Behind the title a lance falls once in a while, no longer every second.

### Fixed

- **The ground is there when the title appears.** Before, creatures and towers were to be seen first, over nothing.
- **The archive keeps to those you have met.** A creature or a sort of alpha counts as met once it has come out of a hive
  in one of your fights, no longer as soon as its level is open. Touching the others doesn't tell who they are any more.
  The bio lab goes by the same rule.
- **New rockets come out of their launcher.** They used to appear in the air behind it. Now the first three levels, the
  Warhead and the Headhunter have a breech at the back, and the next rocket slides out of it.

## 0.3.1 - 2027-01-01

### Changed

- **From level 6 on it takes strategy to lose nothing.** All levels are tuned anew, with many thousands of simulated
  battles. A good team in good places still gets through without a loss. Just any towers anywhere no longer do.
- **The advised towers win a level, but hardly without a loss.** To find the better team is up to you.
- The third star asks for as few towers as it can be done with.
- **Towers are closer to each other.** Stronger: Bullet Storm, Ricochet, Hydra, Powder Keg, Bunker Buster, Cataclysm,
  Siege Shell, Cluster, Trident, Gatling, Breaker, Focus, Reclaimer, all tesla coils, heavy and shock mines and drones.
  Weaker: Hellfire, Eruption, Magma Shell, Nerve Gas, Cryo Mines, Blizzard, Dragon, Twin Walls, Blue Flame and Warhead.
- **Relays add less,** and a second one beside the same tower adds only half. They were in every good team.
- **Creatures are closer to each other, too.** Mantas, siphons, geodes, wraiths, magmites and brood mothers are easier to
  bring down or come in smaller numbers, and bring more ember each. Swarmlings are a little tougher, and there are more.

## 0.3.0 - 2027-01-01

### New

- **The workshop is a place now, with people in it.** In the tech lab Reyes, the ship's engineer, works on the tower
  you choose, which stands there as good as you have made it. In the bio lab Dr. Nwosu has one of the dead on her table
  for each subject of research. On the bridge, high over the canyons, Tally shows your powers as light. All of them
  have something to say about what you choose, tell what is new, and say more when you touch them.
- **Now and then one of them shimmers.** In a shell like mother-of-pearl, and twice as tough, it carries a core. Bring it
  down, and the core rises, opens in light and flies to you: a jewel cut like its creature. If it gets away, there will be
  others, and a kind that gave you none for long comes the sooner.
- **Each room of the workshop has a currency of its own.** Cinders are for towers alone. Stars make your powers stronger
  and can be taken back. Research takes cores of the creature it is about; one playthrough brings nearly half of them,
  endless missions and levels played again the rest. (Research bought with stars before is undone once, and its stars
  are yours again. Powers keep their steps if your stars are enough for them, and start anew if not.)
- **You see who talks to you.** In the talks between the levels Captain Varga, Reyes, Dr. Nwosu and Tally are there in
  person, and their lips move. Tally has a face at last: an abacus of light.
- **Every tower fires in its own way**, and so does every path and every ending. The laser starts ruby and turns
  white-gold, the Prism splits into three colours, lightning jumps in high bounds or strikes out of the air, the Hydra's
  serpents wind round to whoever they bite, the Dragon breathes, frost grows over the ground, mines are launched in a
  high arc, and a Firestorm draws ribbons of gold.
- **Each weapon has a death of its own.** The laser cuts them in two, frozen ones break like glass, flyers spiral down in
  smoke, drones shoot off a leg at a time, and a Bunker Buster leaves them stuck in the ground head first. Of a
  Cataclysm only the shadow is left.
- **Bosses break piece by piece**, and what is left of them stays on the field for long.
- **Lava flows.** It runs together, a dark crust closes over it, and it cools.
- **The lance from the sky never hits twice the same way.**
- **New music** for the menu, the deep, the ice and the bosses.

### Changed

- **The next wave waits for you.** It comes 15 seconds after hardly anybody is left of the last one, and never
  while an alpha or a boss is still there. Whoever wants it sooner can call it as soon as all are out.
- **Towers take aim.** Barrels follow their target up and down too, and each shot leaves the right barrel along it.
  Towers with several barrels turn each of them to a target of its own.
- Creatures walk out of their caves and hives onto the first hex, and nothing hits them while they are inside.
- Choices between paths are closer: Gatling, Ricochet, Hornets, Ring of Fire, Storm, Far Sight, Long Winter and
  Plague are stronger, Hellfire, Eruption, Wall of Fire and Nerve Gas weaker.
- Siphons, mantas, geodes and brood mothers are less harsh, plated alphas a little faster. All levels are tuned anew.
- The archive says that armour grows with the waves.
- One sees more of the battle behind the menu.

### Fixed

- Shots, beams and flames no longer start beside the barrel or behind it.
- Lava no longer climbs onto the raised hexes.
- A boss that dies soon is no longer announced across its own death.
- Towers that are not found yet can't be opened in the workshop any more.

## 0.2.0 - 2026-12-31

### New

- **One more step for the first four towers.** Pulse gun, mortar, flamethrower and rockets end each of
  their paths in one of two ways: twenty endings, each with a look, an effect and a trick of its own.
- **The fallen stay on the field.** Creatures are thrown by what kills them, tumble and go limp.
  Where they come to rest, down a step or a shaft, only an empty shell is left of them: grey, frozen or
  molten. It slowly crumbles and fades into the ground, and is gone when the next wave comes.
- **Rockets fly out of their tubes.** The one you see in the launcher is the one that is fired, whether hornet,
  fat bomb or red lance, and the next one slides in behind it in time for the next shot. The bombs of the
  mortar do the same.
- **Six new maps in the first three sectors,** and neighbouring levels no longer look the same.
- **Five sorts of alphas:** large ones, slow ones under thick plates, slow ones that fly, some whose
  young come out when they are wounded, and some whose wounds close unless they burn. From the seventh
  level on, up to three of them lead the waves.
  One sees which it is: a crown and a burning mane, plates of iron that shots glance off, bladders of
  gas and wide sails, sacs in which something moves, or new leaves and veins of green light that go
  dark in fire. The next wave shows them as they are, and the archive tells of those you have met.

### Changed

- Alphas and bosses take less from the reactor when they get through, and are no longer a wall at the
  end of a level.
- Health bars lie over fire and light.
- Much faster in a fight: a third of the work for the processor, and the field is drawn in fewer pixels
  on large screens. "Full resolution" in the settings brings them all back.
- **Much harder from the fifth wave on.** The first three levels stay gentle.
- **Calmer waves.** The horn is kept for the first wave of a level and for the last. In between two soft
  notes are enough, and where a leader comes only its own roar is heard.
- **Creatures have bodies.** They step aside for each other, overtake where there is room, climb over
  slower ones where there is none, and keep off walls and towers. They are a little smaller for it, and
  giants fit into their canyon.
- **Where they come two ways, the ways wind round each other.** One tower between them can guard both a
  little, or stand in a bend and guard one of them well. Frozen Fork, Two Rivers, Sunken Field and The Wheel
  are drawn anew.

### Fixed

- Creatures come out of the mouth of their cave, and no longer out of the ground a hex further on.

## 0.1.9 - 2026-12-31

### New

- **See before you build.** The first touch on a tower shows its reach, the part of the way it covers
  and what it can do. The second touch builds it. Sliding onto it still builds in one move.
- **Longer levels, 5 to 16 minutes.** Waves grow through a level. From the fifth on they bring armour
  and helpers, and they are led by alphas and bosses.
- **Stars that ask for skill.** One for holding out, one for a reactor that lost nothing, and one for
  doing that with few towers. The next wave comes by itself, and there is nothing to gain by haste.
- **Caves.** They climb out of deep openings, three hexes wide. The reactor is as large, stands in the
  middle of some levels, and is attacked from whichever side is nearest.
- **Every step and form of a tower looks different,** and each final form has a portrait of its own.
- **Real flames.** The flamethrower becomes a Ring of Fire on all sides, or lays a Wall of Fire.
- The cryo tower chooses between a short deep freeze and a long winter over the whole map.
- A new icon, and a horn when a wave begins.

### Changed

- Rockets come earlier, the cryo tower later.
- The Gatling and the last step of the railgun no longer win a level alone. Laser Focus, the Reclaimer
  and Long Winter are stronger.
- Later waves leave less ember, so there is something to decide to the end.
- Aegis stops only half of what a real boss does to the reactor.
- The first ten levels forgive more.

### Fixed

- Caves at the edge of the screen are seen whole, and nothing lies under the buttons any more.
- The petals no longer cover the values of a tower.

## 0.1.7 - 2026-12-31

### New

- The game has its name: Emberhex TD.
- Twenty more levels in two new sectors, with seven hollow creatures.
- A story in short talks, and an archive to read more.
- Four powers, mastery of towers, and a third final form for each.
- Endless missions: any level that was won can be held for as long as it goes.
- Creatures die by what kills them: burnt, frozen, shocked, melted or blown away.
- New sounds, and six new pieces of music.

### Fixed

- The game no longer closes itself after some seconds on phones with a Mali graphics chip, such as the
  Pixel 9 Pro.

## 0.1.6 - 2026-12-31

- A counter of frames per second, to be turned on in the settings.
- After a crash the next start tells what happened.

## 0.1.5 - 2026-12-31

- Arrows over towers that a relay makes stronger, and beams that no rock cuts off.
- Mines, drones and flak are easier to tell apart.

## 0.1.4 - 2026-12-31

- Richer light and fire.
- Petals make way for the view of the field.
- Fixed: a mission begun from the menu has its reactor and nests again.

## 0.1.3 - 2026-12-31

- The first version to play: fifty levels, thirteen towers and thirteen creatures.
