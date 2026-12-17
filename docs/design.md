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
- **That costs a budget.** After a late input a window steps up to twelve times in one frame, and the world is copied at each step. So a step of the whole deck, with every body and line, has well under a millisecond, and the count of bodies is the thing to watch: tens, not hundreds.
- **Bodies** are rapier's in 3D: boxes, balls, capsules, cylinders, hulls, fixed meshes, bodies the game moves, hits, what touches what, and rays. A body is pushed and twisted at its center by impulses.
- **The only joint is the hinge.** There is no rope, no spring, no ball joint and no weld, and nothing that says how hard a joint pulls. The library under the engine has all of them, a rope joint with a longest length, a spring, a ball joint, a fixed joint, and the impulse of each; the engine has not wrapped them because no game asked. This game does: a line between two bodies with a length, a stretch, and a pull that can be read is what rope, chain, rubber band, Velcro, a carried anchor, a parachute's lines, a harpoon and a crane's cable all are.
- **Nothing keeps a body upright.** A dynamic body tips as the physics tips it, and the game cannot set its turn. A player who stands and then goes limp needs one or the other.
- **The mouse** is a place on the canvas and three buttons. There is no mouse look: the pointer is never captured. The camera is the game's, one for each seat.
- **Two to six players** fit: a match has up to eight seats. A match of more than two players over a real network has not been tried yet, on any game.
- **A player who joins a running match** is something the engine has, by a rule the game names, between friends or by invite.

## Open decisions

Held here until the owner answers. Each has what the agent would choose and why.

1. **How a line is made.** One joint between two points, drawn with a sag, against a chain of small bodies that drapes, snags and trips people. *One joint.* A deck with twenty lines is twenty joints, where chains of segments would be hundreds of bodies and past a rollback step's budget. What is lost: a line does not wrap round a post or catch a leg. A winch post can be a point a line is led through, by rule.
2. **How a player's body is made.** One capsule held upright while it stands, wobbling on a soft hold, and let go to tumble when it goes limp, drawn as a chunky body whose arms and legs are swung by the drawing; against a ragdoll of jointed parts. *One capsule first.* It answers the first question at a twentieth of the cost, and six players of ten parts each are sixty bodies more in every step. A jointed ragdoll is the upgrade to weigh once dragging is funny.
3. **The camera and the aim.** A camera for each seat, high and at a fixed angle over the deck, that follows its player and draws back as the plane comes in, with the mouse as a pointer on the deck and the plane; against a camera behind the player's shoulder. *The high fixed one.* The engine has no mouse look, the whole joke reads in one picture from above, and a pointer makes the two clicks of the plunger gun exact. A gamepad then needs a way to aim: the nearest thing the player faces.
4. **The plane.** A rigid body with its real mass and landing speed, free to yaw, tip and slide when it is caught off its center; against a plane on rails at a set speed. *A free body.* A plane that swings round on one rope is the game.
5. **What damage is.** *The sum of two things:* each impact above a speed, and each moment a line's pull on the plane is above what its airframe takes. So a chain's yank costs and a long gentle stop pays, as the owner's "stop it gently" asks. A plane off the end of the deck is lost and pays nothing.
6. **What ends a run.** The owner's notes say both that a lost plane is laughed off and that a run can be beaten. *Three lost planes end the run;* a lost plane is not flown again.
7. **How few players.** The pitch says two to six. *One to six, the planes scaled to the crew:* the owner must be able to try every change alone, and `sim` plays one seat as easily as six. Whether the shipped game offers `Play alone` is then free.
8. **Joining.** *Between rounds, by friends:* the engine pauses a match for a newcomer in any case, and prep is where a new pair of hands fits.
9. **The first milestone.** *The owner's own:* one deck, one box of a plane, one player, a rope tied by walking up and pressing a button, going limp, a payout. No gun, no shop, no second player on a network, until the owner has laughed or not.

The engine's part of 1 and 2, lines as joints with a pull that is read and a body held upright, is work on the engine, to be proposed in its docs/decisions.md and accepted by the owner before it is built.
