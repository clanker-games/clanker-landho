# Land Ho!

What the owner wants the game to be, taken on 2026-12-16 from the owner's own design folder for it, which was written as a pitch for a team on Unreal Engine 5. The pitch, its studio, its schedule and its technical plan (UE5, Blueprints, SpacetimeDB with physics run apart on each client) are not part of this: the game is built here, on Clanker Engine, by its rules. Where the two differ, "On this engine" below says how, and "Open decisions" what the owner has still to choose.

## The game

Two to six players crew the deck of an aircraft carrier. Planes come in to land, and the crew stops each one before it runs out of deck, with ropes, chains, rubber bands, plunger guns, anchors, parachutes, grenades, fans and their own bodies. Physics does the rest.

Round one is a biplane that one player stops with one rope. Round ten is a 747 that drags the whole crew down the deck. It is a careful, professional job that honest physics keeps ruining, and that is the whole of its humor: nothing is scripted to be funny.

The rule behind every mechanic: **everything acts on everything else through physics.** Depth comes from combinations, not from rules, and every way to fail is funny.

Its tone is light and friendly. Chunky low-poly cartoon bodies in bright colors, because a stylized body makes real physics funnier.

## A round

1. **Prep.** A short time after the helicopter's drop: the crew places fans, stretches a rubber band trap, drags an anchor into place and argues.
2. **Approach.** The plane shows on the horizon and the helicopter's pilot calls it, deadpan: "Incoming: regional turboprop. Routine. ...Correction. It appears to be on fire."
3. **The catch.** Thirty seconds in which it works or does not.
4. **Results.** The catch is paid by how little damage the plane took, so there are degrees of success, not win or lose. The helicopter comes back with the shop.

## The crew

A player is a little wobbly and physical at all times, never a figure on rails. When the pull of a line on a player passes a threshold the player goes limp and is dragged. That moment, being overwhelmed by the plane, is the game's punchline, and it must feel earned and never arbitrary.

## The tools

**The plunger gun** is the signature tool, one gun with four uses from two clicks:

- Left click alone: the plunger sticks and stays tied to the gun. The player is part of the system. Reeling in makes it a grapple.
- Left click the deck and reel: the player is a human anchor.
- Left click an anchor or the deck, then right click the plane: the line leaves the player and ties the two together. Drag is on the plane and the hands are free.
- Left click a teammate, then right click the plane: a friend is now braking equipment.

A new player uses it as a sticky rope. A practiced crew chains shots during the approach into a system of drag.

**Materials.** Every line, the gun's, a mounted harpoon's, a weight's, is of one of three:

| Material | Feel | Strength | How it fails |
|---|---|---|---|
| Rope | Forgiving, a little stretch | Medium | Frays, with warning |
| Chain | Rigid, its force at once and violent | High, until it is not | Snaps clean and launches whoever held it |
| Rubber band | Stretches a long way, then yanks | Varies | Recoils into someone, or stretches until it throws its load |

Chain is hardly moved by fans.

**Anchors**, from a novelty one to one that two players must drag together. With chain, a hard stop if it catches, which snaps if the plane is too much. With a rubber band, a slingshot trap built across the deck in prep. With rope, a bola thrown at the landing gear. The question turns from "stop the plane" to "build a thing that spreads the force".

**Parachutes.** Stuck to a plane, or to a player stuck to it, and opened: a wall of drag, and several at once add up. Opened after being thrown off the deck, it saves the player. One use each early on; later it can be packed again, which costs a player time standing still. On a rubber band it snaps back; on chain it may snap the chain; in a fan's beam it hangs in place as an anchor.

**Pulse grenades.** Cheap. Set off at the right moment it pushes the plane back; at the wrong one it bounces the crew into the sea. The remote detonator is the upgrade that takes away exactly the frustration the plain one makes.

**Fans.** A steady force on everything in a cone: planes, players, loose anchors, open parachutes. Down the deck it slows a plane, sideways it brings one back to the center line, upward it is a jump pad, toward the edge it is a trap. A perfect corridor of fans is one nobody can walk against.

**Velcro armor and mats.** A mat catches anyone, the teammate running across it too, and a plane that clips one spins. Two players in armor who collide are one unit until they work it out.

**Springy boots.** Fast across the deck, with terrible control.

**Hooks on the planes.** Early planes carry a landing hook that takes a rope easily, which is the tutorial. Later ones have none, or a damaged one that takes it some of the time.

## A run

Ten rounds on one ship, each plane more than the last:

1. Biplane: one player, one rope.
2. Prop trainer: two players must work together.
3. Prop fighter: the first real speed.
4. Regional turboprop, on fire.
5. Jet fighter: fast and light, hard on a late reaction.
6. Cargo plane: the first wall of mass. Chains and anchors start to matter.
7. Flying boat: wide and awkward, clips everything on the deck.
8. Bomber: the whole crew is the brake.
9. Space shuttle: no hook.
10. A 747.

Money from each round buys personal gear and the ship's upgrades. Beating a run unlocks the next ship. Hats and the like are style only.

## Ships

Each ship is another puzzle of space with a mechanic of its own and its own count of slots, not a harder setting.

| Ship | The puzzle | Its own mechanic |
|---|---|---|
| Carrier | The standard deck | The first ship |
| Patrol boat | A tiny deck, one mast as the only fixed point | The fewest slots |
| Tanker | A long deck and very heavy planes | A crane a player works, and cargo that swings |
| Damaged carrier | A runway at an angle, lines that cross | Planes come in off the axis |
| Cruise ship | Deck chairs, pools and tourists in the way | Every obstacle is also a prop |
| Submarine | Half under water, a slippery deck | Waves wash the crew off, hatches open |

A crew fits a ship before a run by filling its few slots, and where a thing is placed matters: a mounted harpoon (at the bow it catches early with no room to stop, at the stern it has room and less time to aim), a crane, a winch post that lines are led through, a foam cannon that slows planes and makes the deck slippery, a net launcher across the whole deck that two must work, and a ramp that jolts the landing gear. No build is ever complete.

## What the owner set aside

- A control tower, one player above the deck with flaps and hazards: after the first version.
- Any mode of players against players.
- More than a starter set of hats.

## What the owner left open

- The threshold of pull at which a player goes limp: for play to find.
- Whether the plane's damage shows during the catch, and as a number or as wear.
- Whether a player may join during a round or only between rounds.
- Whether a line's material is chosen with the loadout or changed during a round.

## The first question

The owner's own order of work, which holds here: before anything else, a box for a plane moving down a deck, one player, and a way to tie the two together. If being dragged is funny, the game is real, and the rest is content. If it is not, nothing after it matters.

## On this engine

What the engine gives and lacks for this game, as of its commit of 2026-12-16. The engine's docs/guide.md, "Scenes" and "Bodies in 3D", and docs/physics.md have the whole of it.

- **The picture** is a scene of boxes and low-poly solids with one flat color a face, shaded by the palette's ramps, on a 640×360 canvas. That is the look the owner asked for. A figure is rigid parts turned together; nothing bends, and there is no line in 3D, so a rope is drawn as thin boxes along its path.
- **Every player sees the same physics.** A match is a rollback match from player to player: every window steps the same world from the same inputs, to the bit, on the desktop and in a browser. The pitch planned for each client to run its own ragdolls and to live with the difference. Here there is none, and no server of the game's own.
- **That costs a budget.** After a late input a window steps up to twelve times in one frame, and the world is copied at each step. The owner asked on 2026-12-16 whether the engine could allow more, and on "build both" the engine's A167 was built: a world is now copied in a quarter of the time. Measured that day with the engine's own physics, on the owner's machine, native, in release, `cargo run -q --release -p physics --features 3d --example copy-time` there: 86 moving bodies, six figures, twenty crates and twenty short chains, cost 0.16 ms a step with its copy; 266 bodies, the chains twelve links each, cost 0.74 ms, where they cost 1.25 ms before, so twelve steps made again are 8.9 ms of a frame's 16.7; and 1,006 bodies cost 2.7 ms, which is too many. So ragdolls for six fit easily, and twenty lines of twelve links fit on a desktop with room. A browser is slower and has not been measured. The agent's first figure here, "tens, not hundreds", was a guess and too low.
- **What only decorates costs almost nothing** (the engine's A171, built on 2026-12-16 on the owner's "i agree we should have "decorate" physics option. each game can decide when to use it, but it should be built in"). A second physics world in an `engine::Decor` is drawn and never read: it is not in the state, so it is not copied and not stepped again, and costs one step a frame shown whatever the match does. A rope's sag, a flag, the limbs of a crew member lying limp can live there. What lives there cannot pull, trip or stop anything, and is not the same in every window: two players see the same rope pull the same plane, and not the same curve of its sag.
- **A little input delay buys room** (the engine's A172, from the owner's "for co-op a couple extra ms for rollback would not be a problem"): `const ROLLBACK_DELAY: u32` on the game, none unless it is set. With 2 or 3 frames, a twentieth of a second, the others' inputs mostly arrive before they are needed and far fewer steps are made again. Whether this game sets it, and to what, is the owner's, after a match has been played; how much it saves has not been measured.
- **Bodies** are rapier's in 3D: boxes, balls, capsules, cylinders, hulls, fixed meshes, bodies the game moves, hits, what touches what, and rays. A body is pushed and twisted by impulses, at its center or at a place on it, or by a force that lasts a step, and a dynamic body can be put somewhere at once.
- **Lines are joints** (the engine's A168, built on 2026-12-16 on the owner's "build both"): a rope, which holds two bodies no further apart than a length and is slack under it; a spring, a rest length with a stiffness and a damping, which is a rubber band that also pushes; a ball joint, a link of a chain or a shoulder; and a weld, two bodies as one piece until it is cut. Each is between two bodies or a body and the world, can be cut while the game runs, and says where its two ends are, to draw it.
- **A joint's pull is read**, as a force: a crew member hanging still on a rope reads their own weight. Two things bound it, both found in the build. It is right for a load that lasts, a plane being held, a tug of war, a drag, and it mostly misses a jolt, a line snapping taut, which is over within one step: so "the pull passed what they can hold" is a pull that lasts a few frames, and a yank is read from how a body's speed changed. And it is read against forces, not impulses: a crew member who pulls on a line must be walked by `force`, or the line reads nothing.
- **A body can be held upright** and let go: a capsule that turns about its own height alone, whatever pushes it, until the game lets it go and it tips and lies as the physics has it; then put back on its feet and held again. The engine's line toy, `cargo play line-toy` there, is that figure on a rope to a sled and to a cart that drags it limp, with the pull on the screen: the first milestone's rope and going limp, in small.
- **The mouse** turns the view (the engine's A166, built on 2026-12-16 for this game): a game that sets `Game::LOOK` has its window hold the mouse, and each step's input says how far it moved, with the three buttons and no pointer. A gamepad's right stick does the same. There is no look by touch, so a phone cannot play this yet. The engine's look toy, `cargo play look-toy` there, is the camera and the walk to start from.
- **Two to six players** fit: a match has up to eight seats. A match of more than two players over a real network has not been tried yet, on any game.
- **A player who joins a running match** is something the engine has, by a rule the game names, between friends or by invite.

## Decisions

The owner answered 3 to 9 on 2026-12-16: "4-9 is good. i would say for 1 and 2 im open. 3 i think we will want mouse look so build that."

Decided:

1. **How a line is made.** The owner's answer of 2026-12-16: "Line: one rope joint that carries the pull, with its sag drawn as decoration. A chain of real links that trips people comes after." One rope joint between two points is in the state and pulls the same in every window; its sag is a chain of links in an `engine::Decor`, drawn and never read, which lies on the deck and hangs but trips no one. A chain of links in the state, which drapes, snags, trips people and is blown by fans, is tried after the first milestone, with a joint under it to carry the pull, and with a browser's speed and a light chain's stretch under a heavy plane measured then.
2. **How a player's body is made.** The owner's answer of 2026-12-16: "Body: a capsule held upright, let go when limp. A decorated ragdoll over it comes after." One capsule, held upright while the player stands and let go to tumble when the player goes limp. After the first milestone, a ragdoll in the decoration is drawn in the capsule's place while it lies limp, following it; what lines pull on and others trip over is still the capsule. A ragdoll in the state only if limbs must catch on things.
3. **The camera and the aim.** A camera behind the player's shoulder that the mouse turns and tilts, for each seat, and the aim is the middle of the picture: the plunger gun fires along it, left click and right click as the tools say. The agent had chosen a high fixed camera with a pointer, since the engine had no mouse look; the owner chose mouse look and it was built. What follows from it: a tool is picked with the keys or the wheel, not by pointing, the shop is worked with the keys or in the engine's own menus, and the plane must read from deck height, coming in over the stern at the player.
4. **The plane.** A rigid body with its real mass, free to yaw, tip and slide when it is caught off its center. A plane that swings round on one rope is the game. Its landing speed and the gravity are not real: the owner's answer of 2026-12-16 kept them where one player can stop a plane, feel over realism ("The first milestone, as built" has the numbers).
5. **What damage is.** The sum of two things: each impact above a speed, and each moment a line's pull on the plane is above what its airframe takes. So a chain's yank costs and a long gentle stop pays. A plane off the end of the deck is lost and pays nothing.
6. **What ends a run.** Three lost planes end the run; a lost plane is not flown again.
7. **How few players.** One to six, the planes scaled to the crew, so the owner can try every change alone.
8. **Joining.** Between rounds, by friends.
9. **The first milestone.** The owner's own: one deck, one box of a plane, one player, a rope tied by walking up and pressing a button, going limp, a payout. No gun, no shop, no second player on a network, until the owner has laughed or not.

What the engine's pull says of decision 5: "each moment a line's pull is above what its airframe takes" is a load that lasts, which a joint reads right. A chain's yank is a jolt, which a joint mostly does not read, so the yank's cost comes from the plane's change of speed in a step, which is the impact half of the sum.

Decisions 1 and 2 did not wait on the engine: A167, A168, A171 and A172 are built there, as of its commit fe9a48c of 2026-12-16, which origin has. The owner pinned this repository at the engine's 435d268 on 2026-12-16, which was not yet pushed that day, so CI cannot check it out until the engine is pushed.

## The first milestone, as built

Built on 2026-12-16 on the owner's "build the first milestone like your suggestion", with decisions 1 and 2 as answered above, against the engine at fe9a48c.

- **The deck** is 75 m by 20 m, 1,200 by 320 units, with paint down its middle and along its sides, an island on the starboard side that a plane can hit, a hull under it and the sea round it. A body below the deck's edge is in the sea.
- **A round** is a prep of two seconds, the plane's approach, flown by the game down a straight line from 520 units behind the stern and 96 above it to its touchdown, a catch of at most thirty seconds, and the result shown for four. The pilot's line is "INCOMING: BIPLANE. ROUTINE."
- **The plane** is one box, 6 m long, drawn with a fin, a propeller and its hook, a body the game moves on its approach and a body the physics moves from its touchdown, free to yaw, tip and slide.
- **The player** is a capsule held upright, walked by a force toward the speed the arrows ask, the way the view faces. `a` ties the rope from the player to the plane's hook when the hook is within 56 units, and lets go when tied. The rope is one rope joint of 4 m; the rope drawn is twelve links in a decoration.
- **Going limp** has three causes. The rope's pull past 1.75 of the player's weight for six frames, the threshold the engine's line toy used. A yank: the tied player's speed changing by more than 90 units a second in one step, which is the rope snapping taut and which a joint's pull mostly does not read, so it was added in the build when a player who stood still on the rope was found to slide along upright and never fall. And a hit by the plane at 80 units a second or more. A limp player lies for a second and a half and stands where they lie.
- **Damage and pay** are decision 5: each step's change of the plane's speed past 60 units a second costs, and so does the rope's pull on the plane past its own weight, which one player cannot reach. A plane still on the deck for three quarters of a second is caught and pays $1,000 less its damage; off the deck it is lost and pays nothing, and three lost end the run, which starts again with nothing.

What a catch does, from the tests and runs of the build: untouched, the plane rolls off the bow and is lost. A player who stands where they start and ties on as the hook passes, at frame 431, is yanked limp 28 frames later, dragged about 180 units, stands, and the plane stops with its nose 190 units short of the bow, with 1% damage, paying $990. Tied 380 units further up the deck, the plane drags the player off the bow and both go in the sea. A player who walks toward the stern while tied out-pulls the plane's rolling and tows it backward at a walk, since the plane on its wheels is light to pull; nothing stops that but letting go, and it is left as the physics has it for the owner to judge.

Where it is not what decision 4 says. The plane's mass is ten players, near a real biplane's, but its landing speed is 12.5 m/s, half a real biplane's, and gravity is 2.5 times Earth's, as in the engine's toys, so that one player's drag stops it on a 75 m deck: at real speed and gravity no person stops a biplane on any deck. Each is a line of `tuning.toml`, and so are the frictions, the thresholds and the camera.

The owner's answers of 2026-12-16, after playing it:

- **Being dragged is funny.** "Yes, go on": the first question is answered, and decision 1's chain of links in the state and decision 2's ragdoll in the decoration are next.
- **The tie window** is made longer by a longer reach, with the hint shown as the hook comes near.
- **A tied player cannot out-pull the plane.** They can lean on the rope and slow it, but not tow it backward.
- **Landing speed and gravity stay as built.** Feel over realism: decision 4 is amended to say so.
- The limp threshold and the yank are still for play to find.

Checked: `cargo test` and `cargo lint`; `cargo sim fuzz` over 200 runs with every frame checked; `cargo sim check` and `cargo ship check-wasm` on a full catch, 831 frames, the wasm32 build matching the native one in state and picture at every frame; and a contact sheet of a catch looked at by the agent. The owner played it in the window on 2026-12-16: tying with Space and Z works once standing within reach of the hook, which the owner first missed; the plane knocks the player over; a plane stopped pays, and one off the deck falls and pays nothing. Not yet said: whether being dragged is funny, which is the first question.

## After the first milestone, as built

Built on 2026-12-16 on the owner's "Yes, go on" and their answers to the tuning questions, against the engine at 435d268.

- **The tie window.** The reach is 96 units, up from 56, so a player standing where they start has the hook in reach for 61 frames, about a second, where it was about 0.4 s. The rope is as long as `line_length` or the distance it was tied across, the longer, so a tie at the edge of reach is not taut at once. From 260 units, while the plane comes in and rolls, the hint bar says "get by the hook to tie": 85 frames before the tie is possible.
- **Leaning, not towing.** A tied player who walks away from the hook pulls along the rope only while the plane rolls away from them faster than `lean_speed`, 10 units a second. They slow it; once it is still or coming back, the part of their walk along the rope is taken away, and they lean. Walking away from a caught plane for three seconds moved it less than 8 units, where it was towed 143.
- **The chain** (decision 1). Over the rope joint, which still carries the pull and is what the limp threshold reads, is a chain of twelve links in the state, boxes 2 units thick on ball joints, the first to the player and the last to the hook. It is 1.1 times the rope's length, so the rope and not the chain goes taut. It is laid at the tie as a level V bowed out sideways, each link moving as the line between player and plane moves there, so a tie does not jerk it. Letting go, or falling in the sea, leaves it trailing from the plane until the next tie or the round's end. A link that hits a standing player at 150 units a second or more trips them limp, as a whip of a chain that drapes and snags would.
- **What the chain did that was not planned.** With a link's friction at 0.6 the plane rolled onto the links hanging from its hook and rode on them, and their friction braked it from 169 to 134 units a second before the rope went taut, so the yank was too soft to throw the player and the plane stopped beside a player who stood. A link's friction is 0 now, `link_friction` in `tuning.toml`, and the catch is as before: yanked limp 28 frames after the tie and caught with no damage.
- **The chain's stretch under a heavy plane**, measured as the gap at each ball joint. Through a catch it stays under 3 units. Tied far up the deck and dragged off the bow, the plane rolls over links of its own chain and parts a joint by 4 units for a step, never by a link's length, 5.9. A player stood up is put on their feet at once, which parts the first joint for a step until the chain catches up.
- **The ragdoll** (decision 2). The player is drawn as six boxes, a vest, a helmet, two arms and two legs. Lying limp, they are a ragdoll in an `engine::Decor`: the vest follows the capsule, the helmet nods and the legs swing on hinges with limits, and the arms hang free on ball joints, landing on the deck and the island. It is laid afresh at each limp. Nothing reads it; what lines pull and the plane hits is the capsule. A state restored mid-limp draws the figure stiff as the capsule lies until its next step lays a ragdoll.
- **Cost.** The state has 16 bodies and 14 joints while tied, where it had 4 and 1: far inside the budget measured on the owner's machine. A browser's speed has still not been measured.

Checked: `cargo test` and `cargo lint`; `cargo sim check` and `cargo ship check-wasm` on a full catch, 831 frames; `cargo sim fuzz` over 200 runs, with no violation, the player tripped by the chain in two of them; and a contact sheet of the drag looked at by the agent. Not yet played by the owner.

## The plunger gun, its first two uses, as built

Built on 2026-12-16 on the owner's "lets add the plunger and a reticle so i can practice locking it to something maybe". It is the first two of the four uses in "The tools": the plunger stuck with its line tied to the player, and reeling in. The other two, a right click that ties the line across from the player to a second thing, are not built, and right click is kept free for them.

- **The reticle** is a cross in the middle of the picture, where decision 3 aims. It is pale when nothing is in range, and light with four corners round it and the name of what it looks at, DECK, ISLAND, PLANE or CHAIN, when a ray from the camera meets a body within 480 units. A plunger out is looked through. It is not drawn while limp.
- **A click** shoots a plunger, a small ball, from the player's chest to land on the place the reticle locks on, or at the end of its range: aimed above it by what gravity takes in the flight, so it lands where the reticle looked. It flies at 900 units a second, and each step a ray ahead of it finds what it meets, so it sticks there and does not skid on. It is welded to that body, and a rope line of the distance and 4 units more runs from the player to that place on the body. The line is tied to the body and not to the plunger: a line to a light plunger welded to the deck moved the player at 2 units a second against a pull of hundreds of their weights, the solver bending the light body between the two. A shot that meets nothing in a second, or falls in the sea, is back in the gun.
- **A held click** reels the player in: a force along the line toward 80 units a second, no more than twice their weight, slower over the last stretch so they do not swing past, and the same force the other way on a body that moves; the line takes in the slack. To a fixed thing it is a grapple, to the plane a tug of war. **`b`** drops the plunger, and it drops by itself when what it stuck to is gone.
- **Its line pulls like the rope.** The limp threshold reads the more of the rope's and the line's pull, a tied or stuck player is yanked limp alike, and a line on the plane costs strain as the rope does. A plunger shot into the side of the rolling plane as it passes catches it, about $970 in the runs tried, and drags the player down the deck on their boots: the line swings taut as the plane passes, so it yanks less than the rope tied at the hook, and the player has not gone limp in those runs. Whether that is right is the owner's to say in play.
- The mouse buttons have no gamepad buttons yet: a player on a pad cannot shoot. (Built since: "The tie across, the pad and the crew, as built".)

Checked: `cargo test` and `cargo lint`; `cargo sim check` and `cargo ship check-wasm` on a run that shoots the plane and reels, 841 frames; `cargo sim fuzz` over 200 runs with no violation, the plunger shot in 198 and stuck in 182; and frames of a shot, a reel and a catch by the plunger looked at by the agent. Not yet played by the owner.

## The scene's light, as built

Built on 2026-12-17 on the owner's "Light Land Ho!", with the engine's shadows (A170) and its light for a scene with no patterns (A175), which the pin now has: the engine's 56a0c10, where it was 435d268.

- **A sun off the starboard bow**, `LIGHT` in `src/lib.rs`, the way to it (0.5, 0.7, 1.1). It is behind a player who faces the stern, so a plane coming in is lit on the side they see, and it is on the island's side, so the island's shadow lies across the deck, some 95 units long, and its wall toward the deck is in shade.
- **Soft light**: a face is lit by a place between two colors of its ramp, so each face of the plane as it tips, of a ragdoll and of a link has a shade of its own. The deck's top is a little over one step up from its steel, where it was two and the ramp's last color.
- **Warm and cool**: a face toward the sun is mixed toward a warm color, one turned from it, or in shadow, toward a cool blue.
- **Shadows** of the plane, the player, the ragdoll, the chain, the plunger and its line, the island and the ship; the sea casts none. They are worked out within `shadow_reach`, 360 units, each way of where the camera looks, on a picture of 512 a side, so an edge is in steps of 1.4 units; a longer reach has coarser steps, and past it nothing is in shadow.
- **A sky** from a deep blue overhead to a pale horizon, and **a haze** of the horizon's color from `haze_from`, 300 units, to `haze_full`, 3,000, so the sea fades into the sky where it showed its far edge as a line.
- **The island is drawn in the deck's steel**, where it was the hull's darker color. That color is one from the dark end of the steel ramp, so in shade it had nowhere to go and the island was a black block. The palette holds 31 of its 32 colors, so the hull cannot have a ramp of its own; the hull itself, under the deck, is as it was.

Not built: **baked light** (the engine's A176), which the agent had suggested for the deck and the island. Only a mesh takes it, and the deck and the island are boxes, so the deck would become some 2,000 triangles for one thing: a darker band, at most 40 units wide, on the deck at the island's foot, most of it inside the island's own shadow. On a flat deck, where every triangle has the same light, a value a triangle would also show the triangles. It is worth building when the deck has things that hide the sky: an island with an overhang, a gun tub, crates, a hangar's mouth.

What it costs: a frame of a round took 0.54 ms to draw before and takes 4.43 ms now, the median over the 831 frames of a tie and a drag at 640×360 in a release build on this machine, most of it the shadows. A browser is slower than that.

Checked: `cargo test`, with three tests of the picture in `tests/world.rs`, the sky and the haze by their pixels and the shadows on the deck by `seen`, and `cargo lint`; `cargo ship check-wasm` on the tie and the drag, 831 frames, state and picture as the native build's; and stills of the start, the plane on the deck, a drag and the island looked at by the agent. Not yet seen by the owner in a window: whether a shadow's edge crawls as the view turns, whether the chain's thin shadow flickers, and whether the figure standing in the island's shadow is too dull.

## The tie across, the pad and the crew, as built

Built on 2026-12-17 on the owner's word to work on three things: the gun on a gamepad, the gun's other two uses, and a second player. The engine is the same, at 56a0c10, which has A180.

- **The gun's clicks are actions** (the engine's A180, which did A173 another way). `fire`, on the left click and a pad's right trigger, shoots and reels; `tie`, on the right click and the left trigger, ties across. The game reads `input.held(FIRE)`, never the mouse's buttons, so a player may bind them elsewhere in the menu's `Controls`, and scripts hold them by name, `fire:30`. The hint bar names them as the device in hand has them, `LMB shoot` or `RT  shoot`, and its note of how to walk says "walk, look about", where it said "arrows walk, mouse looks", which is wrong on a pad.
- **The tie across**, the gun's third and fourth uses. With the plunger stuck, a fresh `tie` shoots the line's other end where the reticle looks, as the plunger flies. Where it meets a body that is not what the plunger is stuck to, the line leaves the player: a rope joint from where the plunger stuck to where the end did, the distance and 4 units more, and the gun has a plunger again. One that meets nothing in a second, or meets what the plunger is stuck to, comes back and the plunger stays stuck. A tie is the crew's, not a player's, and stays until the round's end or until a body it is on is gone; there may be eight at once, and a ninth cuts the oldest. Each is drawn as a line with a dark cup at each end. Its pull on the plane costs strain as any line's does, and on a player it counts toward their going limp as their own rope does.
- **What the tie across did.** Stuck in the deck by the player's feet and tied to the plane as it rolls past, the deck holds the plane, which swings round on the line and stops: caught in each of three aims tried, with 24% to 47% damage, since a rope to the fixed deck stops it at once, the chain's "force at once" of "The tools". Whether that is too dear is the owner's.
- **Found by fuzz and fixed**: a plunger stuck to the plane as it came in lost its weld at touchdown, when the plane is made again as a body the physics moves. The plane's joints are now made again with it, so a plunger or a tie on the incoming plane holds on.
- **The crew** (decision 7). `PLAYERS = 6`, a rollback match through the engine's hub, with `play`'s `direct` feature. Everything of a player is a `Member` of the state, by seat, and each seat's bodies and joints have ids of their own. A seat no one plays has no body. Every line is read the same way: what pulls a player is the most of the ropes on their body, whoever's they are, and what strains the plane is the sum of the ropes on it. So "left click a teammate, then right click the plane" needed nothing of its own: seat 1 shot seat 0, tied across to the plane, and the plane yanked seat 0 limp. Any chain trips anyone, and a player who falls in the sea comes back with every other line on them let go.
- **Joining** (decision 8). A friend of a player in a match may join it running (`JOIN_RUNNING = Friends`, the engine's A142), and comes on the deck at the next round's prep: until then their screen is the deck from where they will stand and says "YOU JOIN AT THE NEXT ROUND." A player who leaves takes their body, rope, chain, plunger and every line on them.
- **The plane is scaled to the crew**: its mass is `plane_mass` players for each player on the deck at touchdown. Nothing else of it changes with the crew yet: its speed, its value and the threshold of a player going limp are as for one.
- **Each seat sees from behind their own shoulder**, with their own reticle, hints and pull; the run, the banner and the plane are everyone's, and the HUD says `CREW N` for more than one.
- **What a match costs**, measured by `tests/rollback.rs` in release on this machine, natively, every client turning its view every frame so every guess is wrong, over a link 2 to 6 frames late losing a tenth of the packets, 900 frames: two players stepped 2.0 frames again a display frame, at most 8, a mean of 0.22 ms a display frame and at most 1.5 ms; six stepped 4.7 again, at most 9, a mean of 0.44 ms and at most 13 ms, most of a frame's 16.7. So six fit on a desktop with little room at the worst moment, and a browser, slower, has not been measured. `ROLLBACK_DELAY` (the engine's A172) is the setting that makes those worst moments rarer; it is none, the owner's to set after a match has been played.
- **Not built**: anything that scales with the crew but the plane's mass; a player's name or color on their figure, so every crew member is drawn alike; sounds, which came later ("The sounds, as built").
- **The browser's build** of a rollback game builds `ring`, which needs clang. This machine has none, so `cargo ship check-wasm` does not build here until LLVM is installed (`winget install LLVM.LLVM`); CI's Ubuntu has it.

Checked: `cargo test` and `cargo lint`, with `tests/crew.rs` and `tests/rollback.rs` new; `cargo sim fuzz` over 200 runs of six seats with no violation, a tie across in 52 of them; `cargo sim check` on a crew of two, one tied to the hook and the other tying the deck to the plane, 840 frames, caught with 4% damage; and frames of a tie across and of the second seat's view looked at by the agent. Not checked: `cargo ship check-wasm`, for want of clang, and a match of two windows through the hub. Not yet played by the owner.

## The models, as built

Built on 2026-12-17 on the owner's "can you do a pass on the assets? a couple of planes, some assets for upcoming work, ect. maybe a helicopter to drop off supplies you buy". The engine is the same, at 56a0c10. Until now the game had no art but its palette: the plane was a red box with three smaller boxes on it.

- **Twenty-five solids** in four mesh files, each low-poly with one color a part, shaded by the scene's light, in the six ramps the palette has: it still holds 31 colors of 32. **The planes** of rounds 1 to 3: a red biplane, a yellow prop trainer with a long canopy and a red fin, and a navy prop fighter with a yellow nose ring and wing tips, each with wheels and a landing hook under its tail, and a propeller of two blades and one of three that turn. **The supply helicopter**, orange with a glass nose, skids, a rotor of three blades, a tail rotor and a hook under its belly; **a crate** it slings; **a parachute** open and one packed. **The tools**: the plunger, a red cup on a wooden handle; an anchor, drawn at any size; a fan in a yellow shroud with blades that turn; a pulse grenade. **The ship**: the island, with a bridge, two bands of windows, a raked funnel, a mast and a radar that turns; a winch post; a mounted harpoon on a pedestal; a ramp.
- **They are written from code.** `examples/models` builds each solid from boxes, beams and skins over rings, `cargo run -q --example models` writes the files, and a test fails when a file is not what that gives, so a model is changed by a number in Rust and never by a corner in a file. `src/models.rs` has what the game needs of them: each plane's box, hook and propeller, and where a rotor, a sling or a radar sits.
- **In the round now**: the biplane in the box's place, its propeller turning while it flies or rolls and still once it is stopped; the plunger and each end of a line tied across, a cup that faces the way it flies and along its line once stuck; and the island. Nothing of the state changed: the plane is the same box to the physics, 96 by 24 by 24, and a catch and a tie across end in the same state as before, to the bit.
- **Not in a round**: the trainer and the fighter, which wait for a run of more than one kind of plane; the helicopter, the crate and the parachutes, which wait for the shop; and the anchor, the fan, the grenade, the winch post, the harpoon and the ramp, which wait for their tools. Each plane's box and hook are in `src/models.rs` for the round that flies it.
- **The hangar** is where they are looked at: `start = "hangar"` in `tuning.toml`, or `--set start=hangar`, is the deck with every solid stood on it, the helicopter hovering with a crate on its sling, and no plane. It is drawn only, so the player walks through all of it.
- **A shadow costs by the faces of the thing that casts it** (the engine's rule 48 tries every face of a thing at a pixel its shadow picture names it for). The biplane, some 400 faces, cast its own shadow at first, and as it rolled past the camera a frame took up to 34 ms to draw, where the box took 6. So a plane as drawn casts none, and a solid of 40 faces or fewer inside it, `biplane_shadow`, a body of four sides and a sheet through each wing, the tailplane and the fin, casts for it and still shades the plane's own body under its wings. Measured by `tests/models.rs` in release on this machine, natively, over the 831 frames of a tie and a drag at 640×360: a median of 5.0 ms a frame and at most 9.3, where the box was 4.6 and 6.0. The island, 156 faces and far from the camera, costs 0.3 ms as a solid. The hangar, with everything in it, is 9.9 ms.

What is not right yet, each the owner's to say:

- ~~**The wings hit nothing.**~~ Answered by the owner on 2026-12-17, "make the wings solid so they knock players over": "The wings, as built" below.
- **A wing passes through the camera.** The camera stands 16 to the side of a player's head and 34 above the deck, the upper wing is 29 above it, and for about half a second as the plane rolls past the first seat's start the wing fills the bottom of the picture.
- **A line tied across ends in a plunger that lies along the line**, not one stuck square into what it holds: the game does not keep which way the surface faces.
- **The mast, the funnel and the bridge stand on the island's box and are no bodies**: a plunger shot at them flies through.

Checked: `cargo test`, with `tests/models.rs` new, and `cargo lint`; `cargo sim check` on a tie and a drag, 831 frames, and on the hangar with a plunger shot and tied across in it; `cargo sim fuzz` over 200 runs of a round and 40 of the hangar with no violation; and every solid looked at by the agent alone from above, the front and the side, and in frames of the hangar, a catch and a tie across. Not checked: `cargo ship check-wasm`, for want of clang on this machine. Not yet seen by the owner.

## The walk, as built

Built on 2026-12-17 on the owner's "can we add walking animation to the character?", against the engine at the commit `Cargo.toml` pins.

- **The standing figure walks** as its capsule moves over the deck, whatever moves it: the legs stride about the hips, the left arm swings against the left leg (each arm against its side's leg until the right took the gun, below), the whole of it leans about its soles the way it goes, and it hops as its legs pass. Going sideways the legs part and close and the arms lift a little, and never cross. Nothing bends: each part is still one box, turned.
- **It is a decoration**, a `Gait` in an `engine::Decor` beside the ragdoll: where the legs are in their cycle and the pace, eased. The legs turn by the ground covered, a cycle each `stride`, 26 units, so a walk at 70 units a second is 2.7 cycles a second, a scurry, and a standing player a line drags has legs that whirr. The feet slide: legs of 5 units would need a cycle each 13 units to plant. The state never reads it, the camera does not hop, and a state restored starts it from still.
- **The numbers** are `stride`, `leg_swing`, `arm_swing`, `walk_lean` and `walk_hop` in `tuning.toml`.
- **Not built**: the ragdoll is still laid from the figure standing still, not from the stride it was in, but for the gun's arm.

Checked: `cargo test` and `cargo lint`, and contact sheets of a walk seen from the side and of a step to the side, looked at by the agent. Not yet played by the owner.

## The figure, as built

Built on 2026-12-17 on the owner's "Do the pass", after the agent's four suggestions: a face, longer legs with boots, hands and the gun in them, and a helmet color a seat.

- **Still boxes, and the capsule as it was.** The six parts are the ragdoll's six bodies as before, in new sizes: legs of 7 units where they were 5, a vest of 7 where it was 9, the helmet 5. Each part has trim, smaller boxes that ride on it and are drawn only, `TRIM` in `src/ragdoll.rs`: hips under the vest, goggles, a face and a muff over each ear on the helmet, a glove on each hand, a boot on each foot with its toe ahead, and the gun's barrel through the right glove. Lying limp, the trim rides on the ragdoll's limbs, the gun on its arm.
- **The gun** is in the right hand, held out the way the player looks, up and down with the view, so a crew sees where each of them aims. The plunger is drawn in its barrel while the player holds it and not once it is shot. The right arm no longer swings in a walk; the left does. The shot still leaves from the chest, `World::muzzle`, as the state has it, about 8 units from the barrel drawn: nothing of the game changed.
- **A helmet color a seat**, `HELMETS`: the paint's yellow, red, the sea's blue, the rope's tan, steel and the vest's orange, the middle of a ramp each, so the palette has no new color. The first seat's is the yellow it was. The trousers are the sea's ramp one step down, where the legs were the darkest steel, so the boots and gloves in that steel show against them; the face is the lightest of the vest's ramp.
- **The stride** is nearer planted with the longer legs: at a swing of 0.7 radians a cycle would plant at 18 units, and `stride` is 26.
- **Not built**: a name over a figure; anything that tells a player which color is theirs but seeing it; a vest's color by seat or by job, as a carrier's crew has.

Checked: `cargo test` and `cargo lint`, and shots of the figure from the front, the side, the player's own camera with a crew of six, and yanked limp, looked at by the agent. Not yet played by the owner.

## The wings, as built

Built on 2026-12-17 on the owner's "make the wings solid so they knock players over". The engine is the same, at 56a0c10.

- **The wings are a body of their own**, `WINGS`, welded to the plane's box by the joint `WING_WELD`, since a body in the engine is one shape. It is the convex hull of the corners of each wing's cuts as `examples/models` lofts them (`PlaneModel::wings` in `src/models.rs`): on the biplane, from tip to tip of both wings with the bay between them filled, its lowest at 6 above the deck. It comes in with the box on the approach, as a body the game moves, and is made anew with it at touchdown.
- **They weigh a share of the plane**: `wing_density` in `tuning.toml`, 0.5 of the box's density, and the box takes the rest, so the plane weighs what it did. The plane's mass for its strain is the two together. A wing tip that scrapes the deck as the plane tips has a friction of 0.5.
- **A wing knocks a player flat** as the box does, at `knock_speed` or faster. A player who stands 9 units clear of the box's side is knocked by the lower wing, where before nothing touched them; the start spot, 44 from the middle line, is still clear by about a unit.
- **A plunger or a tie across that meets a wing holds the box**: the reticle names it PLANE, and the weld or the line is made to the box at the place it met, so a line on a wing pulls on the plane and costs strain as one on its body does.

What it changed, in the runs tried with `start = "round"`: a tie across from the deck by the first seat's feet, the script of AGENTS.md, is caught with 9% damage, $914, where it was 19%, $808, and the plane's swing no longer knocks that player down. `cargo sim run --set start=round --input "wait:430 a wait:400"` loses the plane at frame 794 as it lost it at 792 before; the round's own tests, which tie when the hook is in reach, catch it as before.

Checked: `cargo test`, with a wing's knock in `tests/round.rs`, a plunger in a wing in `tests/plunger.rs` and each plane's wings inside it in `tests/models.rs`, and `cargo lint`; and frames of a player walked under the lower wing and knocked, looked at by the agent. Not yet played by the owner.

## The button and the rescue, as built

Built on 2026-12-17 on the owner's "if you fall into the sea, add a helicopter that flys in and picks you up and puts you back on the boat. this will also require not auto teleporting someone back if they fall in. also, dont have a game auto start. put a button by the ship "tower"". The engine is the same, at the commit `Cargo.toml` pins.

- **No run starts by itself.** `start = "deck"` in `tuning.toml`, the game as it ships, opens in a phase of its own, `Waiting`: the crew on the deck, no plane coming, the banner "PRESS THE BUTTON BY THE ISLAND". **The button** is a dark post with a red cap on a yellow square, `BUTTON`, a fixed body at (730, 90), on the deck's side of the island and clear of the plane's path, so a player bumps into it and a plunger sticks to it. A player on their feet within `button_reach`, 30 units, presses it with `a`, and the hint says so; the round's prep then counts down as it did from frame 0, and the cap is down while the run goes. A run that ends, its third plane lost, waits at the button again. A player joins in `Waiting` as in a prep. It is the run that waits, not each round: the rounds after the first come on by themselves as before, which is the owner's to change.
- **`start = "round"`** is the run started at once, as it was: tests and scripts that time a round from frame 0 use it, `Tuning::at_once()` in a test and `--set start=round` with `cargo sim`.
- **A player in the sea is no longer put back at once.** Below the deck's edge they let go of every line, go limp and stay limp, and the sea holds them up: a lift that grows with their depth under its top, damped, so they float half under, and a current that carries them out until they are `sea_clear`, 120 units, from the ship's side, so nothing is lowered onto the hull. The camera stays above the water.
- **The helicopter** is each seat's own, drawn from the `heli` solid of "The models, as built", its rotors turning, and casting no shadow of its 296 triangles: a box inside its cabin casts one for it. What is a body is only its hook, a ball the game flies, `heli_id(seat)`, and the winch line is a rope from the hook to the player, `winch_id(seat)`, so the player swings under it as the physics has them and their ragdoll flops. It comes in from `heli_from`, 700 units out to sea from the side they fell off, at `heli_speed`, 260 units a second, to hover 100 over the sea above them; winches them in to 24 units at 60 a second; climbs to 200 above the deck, over the island; carries them to their seat's start; comes down to 100 over it; and pays out the line once their swing has settled under it, until it goes slack on the deck. It lets go, and they lie `rescue_lie`, 45 frames, and stand. It flies back the way it came and is gone; one who falls in again on its way out is fetched by it turning back.
- **The air damps their swing** against the hook, and the winch lets them down only once they hang still under it: without that they swung on the line like a pendulum and were set down 85 units off their mark.
- **What it takes**: walked off the starboard side at frame 146, the player was winched up at 307, set down at 591 and on their feet at 636, about eight seconds out of the game. A plunger or a line on them while they are fetched is let go, and the helicopter's hook takes neither, so nothing pulls the game's flown hook against the deck.
- **Not built**: one helicopter for the crew that fetches each in turn; the supply helicopter of "A round", which this one is not yet; a rescue that costs the run anything.

Checked: `cargo test`, with `tests/button.rs` and `tests/rescue.rs` new and every test that times a round on `Tuning::at_once()`, and `cargo lint`; `cargo sim fuzz` over 150 runs of 1,500 frames as the game ships, with no violation, 144 of them in the sea and 122 rescued within the run, and 22 that pressed the button by chance, and over 150 of 1,200 frames with `start = "round"`, with none; and a contact sheet of a fall, the wait in the sea, the winch, the carry and the set down, looked at by the agent. Not yet played by the owner.

## The sounds, as built

Built 2026-12-17, on the owner's "can we add sounds for the game". The game had none. They were made by their numbers, the lines `cargo sim sound` prints, and no one has heard them: what the owner says of each, in the owner's words, goes here, and the sounds are changed by it.

- **The sounds are `assets/sounds.toml`**, 30 of them, each of layers or a preset named for a thing (the engine's A112 and A161), none of sfxr's and none a recording. 24 are an event's and six are voices, the sounds that last. A thing that happens over and over, a shot, a splash, a blow, has `vary`; a signal is the same every time.
- **What each event plays** is `sound::of` in `src/sound.rs`. The signals: the ship's bell struck twice as a plane shows (`incoming`), two notes on a wooden bar as one is caught and pays (`paid`), the ship's horn as a run ends (`run_over`), a hand bell for a player who comes on the deck (`joined`), and the button's knock (`button`). The gun: its pop (`shot`, for the tie across too), the cup's slap (`stick`), its pop coming off (`unstick`), a miss whipped back (`reel_back`), and the line thrumming taut across (`tie_across`). The rope and the crew: `tie`, `let_go`, a yank off the feet (`yank`), the plane's knock and a pulse's (`knocked`), a chain's trip (`tripped`), the helicopter's hook (`clip`, and a grenade picked up) and boots set down (`set_down`). The plane and the sea: `touchdown`, a player or a crate in the sea (`splash`), and the plane lost (`plane_lost`). The shop and what it brings: `bought`, the crate opening (`crate_open`), a grenade thrown (`throw`) and going off (`pulse`). A player who leaves or stands up plays nothing, and the supply helicopter coming is heard by its rotor.
- **Every seat hears an event alike**, in the middle at its own level, but for what only its own player need hear: a plunger that missed or came off, a grenade picked up (`sound_seat`). An event's sound has no place. The engine places one by its x and y in the world and turns it to a side by x alone (A113), and this game's camera turns, so its left and right are not the world's: `sound_at` and `ear` are not written, and a teammate's shot across the deck is as loud as one's own.
- **The voices are named from the state on every frame** (`Game::voices`, `sound::voices`), and nothing of them is state: the sea, always, at 0.6 of its level on the deck and all of it to a player afloat; the plane's engine, at its full level and pitch on the approach, then by the plane's speed, so it dies as the plane is stopped and a caught plane stands silent, as its propeller stands still; a rotor for each seat's rescue helicopter and for the supply helicopter; the scrape of a limp player sliding on the ship, by their speed; a player's steps, at a pace by how fast they go, from 0.6 of a walk's to twice it, so a player reeled in on their feet scurries; and the gun's reel while a held `fire` winds a stuck plunger's line in.
- **A voice has a place, which the game works out itself**, `sound::heard`: its level falls with the distance from the seat's head, by the engine's own curve for a placed sound, to nothing at the voice's reach (the engine 1600 units, a rotor 1400, a scrape 500, steps 400, a reel 300), and it is turned to a side by the share of the way to it that lies to the right of where the view faces, 0.8 at most. So the engine comes up from astern, on the right of a player who starts on the starboard side facing the stern, and swaps sides when they turn round. The tests hold a voice's side against the picture: it is the side the thing is drawn on.
- **How loud**, by each sound's `loud`: the signals near -27 dB, the gun and the blows near -31, the small things near -33, and no sound's peak past 0.76, so several at once stay under full scale. The loops, by their level a second: the rotor -18 dB, the engine -19.5, the scrape -25, the steps -26.6, the reel -28 and the sea -33. Mixed as the window plays them, a round with a tie, a drag and a catch peaks at 0.86, a fall overboard and its rescue at 0.86, and the gun shot, stuck, reeled and dropped at 0.76, none of them clipped.
- **To hear them**: `cargo sim sound` writes each as `out/sound/NAME.wav`, and `NAME_vary.wav` for one that varies, four in a row. `cargo sim run --set start=round --input "wait:430 a wait:400 | away:831 | away:831 | away:831 | away:831 | away:831" --mix` writes a round's sounds mixed as `out/sim/mix.wav`. While `cargo play` runs, `sounds.toml` saved again is read at once, so a sound's `energy` is turned up or down by ear there.
- **Not built**: music; a place for an event's sound, which wants the engine to place a sound for a camera that turns; steps in time with the stride as drawn, which is a decoration the state does not have, so the steps are a loop by the player's speed; a lit grenade's fuse, a rope's creak under strain, the wind of a plunger in flight, a plane that sounds its damage; and the voices' reaches and levels in `tuning.toml`, which are constants of `src/sound.rs`. The engine's guide says an engine is a recording and its library has none: this one is a hum, the harmonics of twenty firings a second under the propeller's wash.

Checked: `cargo test`, with `tests/sound.rs` new, eleven tests that run scripts with every step checked as `sim` checks it, each event's sound and each voice's name and numbers among it; `cargo sim fuzz` over 100 runs of 600 frames with no violation, which played 19 of the 30 sounds, the rest being those of a plane on the deck, the rope tied to it, the shop and its grenades, which random input on a deck that waits at the button did not reach; and the three mixes above.

## The shop, as built

Built on 2026-12-17 on the owner's "could we add the shop? maybe near the start button there is a computer that opens the UI for the shop? it flys in and dropped off via the helicopter maybe?". The agent asked three things and the owner chose: what it sells, "Anchors and grenades"; when the crew shops, "Wait at the button each round"; and what the helicopter does, "What you bought", the computer staying by the button and a crate flown in. The engine is the same, at the commit `Cargo.toml` pins.

- **The deck waits at the button before every round**, which "The button and the rescue, as built" left as the owner's to change: a plane caught or lost, the results shown, and the phase is `Waiting` again, its banner "ROUND 2 NEXT: SHOP OR PRESS THE BUTTON". The crew shops, drags what it bought into place and presses the button, and the prep counts down as before. `start = "round"` still runs each round on by itself, for the tests and scripts that time one.
- **The computer** is a dark post with a lit screen, `COMPUTER`, a fixed body at (766, 92), on the bow side of the button and 36 units from it. It was first put on the stern side, at (694, 92), where it stood in the straight walk from the crew's start to the button. A player on their feet within `shop_reach`, 30 units, opens its list with `a`, and where the button is in reach too, `a` works the nearer of the two. The reticle names it SHOP.
- **The list** is a panel over the picture, the seat's own: the run's money, a row for each thing with its price, a line about the row chosen, and why the shop will not sell it, "NOT ENOUGH MONEY." or "NO ROOM ON THE DECK FOR MORE.". `up` and `down` choose, `a` buys, `b` closes, and the player stands still while it is open; the hint bar says so. It is drawn by the game, not the engine's menus, since each seat has its own and the match goes on behind it. It shuts when the player goes limp or walks out of reach, and for everyone when a teammate presses the button: the shop sells only while the deck waits.
- **The money is the run's**, one purse for the crew, as the pay always was. A run starts with `start_money`, 0, so the first plane is caught bare-handed and the first thing is bought with its pay. A run that ends takes the money back to `start_money` and takes everything bought with it: the things on the deck, the orders, the crate in the air and the grenades in pockets.
- **What it sells**, each a row of `Item`: an anchor at 300, a heavy anchor at 800 and a pulse grenade at 150. A plane caught clean pays about 1,000, so one good catch buys three anchors or six grenades. The prices are the agent's guesses and the owner's to set.
- **The supply helicopter** is the `heli` solid the rescue flies, with a crate on a line 40 units under its hook: `SUPPLY`, a ball the game flies, `CRATE`, a box the physics swings, and `SLING`, the rope between. The first thing bought sends it: it comes in from 700 units off the starboard side at the rescue's speed and height, hovers over the yellow square at (640, 104) until the crate hangs still, lowers it, lets go when the line has been slack for half a second, and flies back. The crate opens `supply_open`, 30 frames, later: one thing stands where it stood, several in a ring of 26 units round it. Bought at frame 251, a crate opened at 695, 7.4 seconds. Things bought while it is on its way in ride in the same crate, six at most; things bought later are its next trip. A crate knocked into the sea is lost, with what was in it.
- **An anchor** is the `anchor` solid of "The models, as built" at 0.8 of its size, and the heavy one at 1.5, each a body the shape of the solid: a hull of 24 points, which a test holds against the solid's own bounds. They weigh `anchor_mass`, 1.5 players, and `heavy_anchor_mass`, 4, with a friction of 1.5 on the deck. Nothing about an anchor is special to the gun: a plunger sticks to it as to anything, and a tie across from it to the plane is the tool the pitch names, "the line leaves the player and ties the two together". A plane, a crate or an anchor knocks a player flat as a plane did.
- **What an anchor does to a biplane**, one player, the line tied across at touchdown: the light anchor was dragged 150 units and the plane was caught with 0.16% damage, paid 998; the heavy one was dragged 32 units, the plane caught with 10.7% damage, paid 893. So for this plane the cheap anchor is the better buy, and the heavy one is a hard stop that costs: that is decision 5 working, and whether the prices should say the same is the owner's.
- **A pulse grenade** is the `grenade` solid, a ball of 3.6 units that lies where the crate left it. A player on their feet who comes within `pickup_reach`, 14 units, pockets it, and the count is at the top right, GRENADES 2. `throw`, a new action on G and a pad's right bumper, last in `ACTIONS` so the others keep their places, throws one the way the view faces at `grenade_speed`, 220 units a second, and a little up, with the player's own speed added; it lands about 105 units off and rolls to about 167. Its light blinks, and `grenade_fuse`, 150 frames, after the throw it goes off.
- **The pulse** pushes every body the physics moves within `pulse_reach`, 140 units, straight away from it: a thing as heavy as one player gets `pulse_push`, 700 units a second, at its middle, a heavier thing less by its mass, a lighter thing no more than `pulse_fling`, 450, and all of it falling to nothing at the reach. A player pushed faster than a knock's speed goes limp. So the pitch's "set off at the right moment it pushes the plane back; at the wrong one it bounces the crew into the sea" is the same push on both. One going off 62 units from a light anchor threw the anchor 160 units. A flash and a ring of sparks are drawn for 14 frames.
- **The most the deck holds** is 24 things, `GOODS`, counting what lies on it, what is on order, what is in the crate and the grenades in pockets, so the bodies of a long run stay within what a rollback step can copy. The shop says when it is full.
- **What it costs to draw**, in release on the owner's machine, by `tests/models.rs`'s measure, which varies by a millisecond between runs: the bare deck 6.7 to 8.1 ms a frame, two anchors and two grenades 8.7 ms, the same seen close 9.1 ms, and a delivery watched 8.7 ms at most. An anchor's 100 faces cast no shadow; three bars inside it cast one for it.
- **Found on the way**: a plunger stuck to something at the player's feet, its line shorter than `reel_min`, made the reel ask for a length between a least above its most, and the game stopped. An anchor at the feet is where the fuzz found it; the deck at the feet could have done it before. The reel now takes the lesser.
- **Not built**: anything else the pitch sells, the parachutes, fans, mats, boots and the three materials of a line; the ship's upgrades and gear that is one player's own; a remote detonator; a grenade cooked in the hand or picked up lit; an anchor carried, since one is moved by shoving it, by a plunger's reel or by a pulse, and the heavy one hardly by one player, as the pitch has it; a second supply helicopter, so orders wait their turn; the pilot's calls; a price that grows by the round; and money or goods kept from run to run.

- **A joint to a body the game moves is cut before the physics steps.** `cargo sim check` failed its restore check on a delivery, at the frame the sling was let go: a state saved at that frame, read back and stepped once had another hash than the run's. Only the bytes of rapier's own world differed, never a body's place, turn or speed, and the frames that fail are those that end with a joint to a `Moving` body cut or a body with such a joint removed after `physics.step()`: the cut is still to be taken in by the next step, and a saved state does not hold that. A cut between two bodies the physics moves, the rope let go, does not fail. So the sling is cut, and a slung crate lost to the sea or to a run that ended is taken away, at the top of the next step, before the physics steps (`Haul::LetGo`, `Supply::scrap`), and a delivery and a lost crate now restore at every frame, which two tests hold.
- **The same check fails in what was built before the shop, and is not fixed here.** `cargo sim check --set start=round --input "wait:430 a wait:400"` fails at frame 276, the touchdown, where the plane as a `Moving` body is removed with its welds and made anew; it fails the same on the last commit before the shop, a8bf32d, built apart to see. A rescue fails for the 79 frames its winch reels in and five more as it lets go. Restored at the touchdown and run on beside the straight run, no body differed at any frame, and the hashes were one again when the plane was gone, 481 frames later. What it could touch is a player who joins a running match on such a frame, if their window starts from saved bytes, which the agent has not read the engine to see: its hashes would differ from the others' though its picture would not. A rollback's own copies are not through bytes and are not touched; `tests/rollback.rs` passes. The owner chose to mend it in the engine, "should we start a new session in the engine to fix it?", and it was, on 2026-12-18, as the engine's A184: rapier queues a link or unlink of its islands for the next step whenever a joint is made or cut, between any two bodies, and does not write the queue, so a `Physics3` now writes the world as it was before the first such change after a step and the changes since, which a restore makes again. With the game unchanged the touchdown's run, a rescue and a delivery pass `cargo sim check`, and the touchdown's run ends on the hash it had. The fix is in the engine's working tree, not yet committed there, so the commit `Cargo.toml` pins does not have it until the engine is committed and `cargo ship pin` is run here. The sling's cut before the step is no longer needed for a restore and was left as it is.

Checked: `cargo test`, with `tests/shop.rs` new, fifteen tests, and the anchor's body against its solid in `tests/models.rs`, and `cargo lint`; `cargo sim fuzz` over 150 runs of 1,500 frames from a deck stocked with two anchors and four grenades with a plane coming, with no violation, 68 of them throwing a grenade, 57 with one gone off, 88 tying across and 19 catching the plane, and over 150 runs as the game ships with money to spend, with none, two of them buying by chance and having it delivered, both run again after the sling's change, 100 and 150 runs, with none; `cargo sim check` on a script that buys and waits out the delivery, 1,000 frames, its three checks passing; and contact sheets of the list, a delivery from the helicopter's coming to the crate's opening, an anchor dragged by the plane and a grenade thrown and gone off, looked at by the agent. The browser's build was not checked: this machine has no clang. Not yet played by the owner.
