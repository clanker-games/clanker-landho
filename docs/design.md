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
- **That costs a budget.** After a late input a window steps up to twelve times in one frame, and the world is copied at each step. Measured on 2026-12-16, on the owner's machine, native, in the engine's `spikes/a167/step-budget`: a deck with a plane, twenty crates, six crew and twenty lines costs a step and a copy of 0.19 ms with each crew member one capsule and each line one joint, 27 moving bodies; 0.45 ms with each crew member a ragdoll of ten parts, 81 bodies; and 1.31 ms with each line a chain of twelve links besides, 321 bodies, of which the copy is 0.82 ms. Twelve steps of that last are 15.7 ms, a whole frame. The engine's A167, proposed, copies the world another way and makes it 0.62 ms a step, 7.4 ms for twelve. So ragdolls for six fit as the engine is, and lines of links fit on a desktop once A167 is built. A browser is slower and has not been measured. The agent's first figure here, "tens, not hundreds", was a guess and too low.
- **Bodies** are rapier's in 3D: boxes, balls, capsules, cylinders, hulls, fixed meshes, bodies the game moves, hits, what touches what, and rays. A body is pushed and twisted at its center by impulses.
- **The only joint is the hinge.** There is no rope, no spring, no ball joint and no weld, and nothing that says how hard a joint pulls. The library under the engine has all of them, a rope joint with a longest length, a spring, a ball joint, a fixed joint, and the impulse of each. Wrapping them is the engine's A168, proposed on 2026-12-16 and waiting for the owner.
- **Nothing keeps a body upright.** A dynamic body tips as the physics tips it, and the game cannot set its turn. A player who stands and then goes limp needs one or the other; a body held upright is part of A168.
- **The mouse** turns the view (the engine's A166, built on 2026-12-16 for this game): a game that sets `Game::LOOK` has its window hold the mouse, and each step's input says how far it moved, with the three buttons and no pointer. A gamepad's right stick does the same. There is no look by touch, so a phone cannot play this yet. The engine's look toy, `cargo play look-toy` there, is the camera and the walk to start from.
- **Two to six players** fit: a match has up to eight seats. A match of more than two players over a real network has not been tried yet, on any game.
- **A player who joins a running match** is something the engine has, by a rule the game names, between friends or by invite.

## Decisions

The owner answered on 2026-12-16: "4-9 is good. i would say for 1 and 2 im open. 3 i think we will want mouse look so build that."

Decided:

3. **The camera and the aim.** A camera behind the player's shoulder that the mouse turns and tilts, for each seat, and the aim is the middle of the picture: the plunger gun fires along it, left click and right click as the tools say. The agent had chosen a high fixed camera with a pointer, since the engine had no mouse look; the owner chose mouse look and it was built. What follows from it: a tool is picked with the keys or the wheel, not by pointing, the shop is worked with the keys or in the engine's own menus, and the plane must read from deck height, coming in over the stern at the player.
4. **The plane.** A rigid body with its real mass and landing speed, free to yaw, tip and slide when it is caught off its center. A plane that swings round on one rope is the game.
5. **What damage is.** The sum of two things: each impact above a speed, and each moment a line's pull on the plane is above what its airframe takes. So a chain's yank costs and a long gentle stop pays. A plane off the end of the deck is lost and pays nothing.
6. **What ends a run.** Three lost planes end the run; a lost plane is not flown again.
7. **How few players.** One to six, the planes scaled to the crew, so the owner can try every change alone.
8. **Joining.** Between rounds, by friends.
9. **The first milestone.** The owner's own: one deck, one box of a plane, one player, a rope tied by walking up and pressing a button, going limp, a payout. No gun, no shop, no second player on a network, until the owner has laughed or not.

Open, the owner's to rule on. The measurement above changed what the agent would choose.

1. **How a line is made.** One joint between two points, drawn with a sag, against a chain of small bodies that drapes, snags and trips people. *One joint for the first milestone, and links tried after it.* The budget was the agent's reason for one joint, and the measurement takes most of it away: twenty lines of twelve links fit on a desktop once A167 is built. What one joint loses is a line that wraps round a mast, lies on the deck to be tripped on, or is blown by a fan, and those are jokes this game wants. What is not known is a browser's speed, and whether a chain of links holds a 747 without stretching, which a chain of many light links does under a load far heavier than itself in a solver of rapier's kind, and which nothing here has measured; one joint under the links, to carry the pull, is the usual answer. Either way needs A168.
2. **How a player's body is made.** One capsule held upright while it stands and let go to tumble when it goes limp, against a ragdoll of jointed parts. *A capsule while standing, and a ragdoll of parts from the moment it goes limp, after the first milestone has been played with the capsule alone.* Six ragdolls cost 0.45 ms a step as the engine is, so the cost no longer decides it. The capsule first still answers the first question soonest. Either way needs A168.

Both wait on the engine's A168, joints with a pull that is read and a body held upright, and are helped by A167; each is proposed in the engine's docs/decisions.md and is the owner's to accept before it is built.
