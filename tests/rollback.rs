//! The game under rollback (the engine's A128), with no window and no
//! network: clients over the engine's packet link in memory, which is late and
//! loses packets by a seed, the seats no client takes away from frame 0. Each
//! turns its view every frame, so every guess of the others' input is wrong
//! and every frame is stepped again as deep as the link is late. All must
//! settle on the world `sim` gives for the inputs they held.
//!
//! `cargo test --release --test rollback -- --nocapture --ignored` prints what
//! it cost: the frames stepped again, the deepest, and the longest time one
//! display frame's steps took, for two players and for six.

// The one place a clock is read: what the steps cost is the question here.
// The game itself reads none.
#![allow(clippy::disallowed_types)]

use std::time::{Duration, Instant};

use engine::prelude::*;
use landho::{
    CHUTE, DETONATE, FIRE, MATERIAL, Material, SEATS, Ship, THROW, TIE, Tuning, Upgrade, World,
};
use net::{DirectRelay, PacketHub, Rollback, RollbackLink};

/// The window the shipped player plays a rollback match with.
const WINDOW: u32 = 12;

/// What player `seat` holds at frame `frame`: it walks round, turns its view
/// a little every frame, shoots and reels some of the time, and ties across
/// now and then.
fn held(seat: u32, frame: u64) -> Input {
    let leg = (frame / 50 + u64::from(seat)) % 4;
    let turn = ((frame + u64::from(seat) * 7) % 9) as i16 - 4;
    let tilt = if (frame / 30).is_multiple_of(2) { 2 } else { -2 };
    let input = Input {
        up: leg == 0 || leg == 1,
        left: leg == 1,
        right: leg == 3,
        a: frame.is_multiple_of(97),
        b: frame.is_multiple_of(211),
        look: (turn, tilt),
        ..Input::NONE
    };
    let input = if frame % 120 < 40 { input.holding(FIRE) } else { input };
    if frame % 150 == 75 { input.holding(TIE) } else { input }
}

/// What player `seat` holds with the shop's gear: as [`held`], and a grenade
/// thrown, the detonator clicked and `a` pressed, which sets a ramp down or a
/// grenade's channel, each now and then and each seat at frames of its own.
fn held_with_gear(seat: u32, frame: u64) -> Input {
    let input = held(seat, frame);
    let at = frame + u64::from(seat) * 13;
    let input = Input {
        a: at % 45 == 20,
        ..input
    };
    let input = if at % 40 == 5 { input.holding(THROW) } else { input };
    if at % 70 == 60 { input.holding(DETONATE) } else { input }
}

/// A world whose crew has the detonator, and three grenades and a ramp each.
fn geared() -> World {
    let mut world = World::new(1, Tuning::at_once());
    world.detonator = true;
    for member in &mut world.crew {
        member.grenades = 3;
        member.ramps = 1;
    }
    world
}

/// What player `seat` holds with the ship's upgrades and every kind of line:
/// as [`held`], and `a` held for a while, which cranks a winch, a parachute
/// thrown and their gun switched to the next material now and then.
fn held_with_lines(seat: u32, frame: u64) -> Input {
    let input = held(seat, frame);
    let at = frame + u64::from(seat) * 17;
    let input = Input {
        a: at % 90 < 25,
        ..input
    };
    let input = if at % 35 == 3 { input.holding(MATERIAL) } else { input };
    let input = if at % 80 == 50 { input.holding(CHUTE) } else { input };
    if at % 95 == 90 { input.holding(DETONATE) } else { input }
}

/// A world on `ship` whose crew has the detonator, every material and
/// `upgrades`, and a parachute each, the turboprop on fire coming in.
fn refitted(ship: Ship, upgrades: &[Upgrade]) -> World {
    let turboprop = vec!["turboprop".to_string()];
    let mut world = World::new(1, Tuning {
        ship,
        run: turboprop.clone(),
        boat_run: turboprop,
        ..Tuning::at_once()
    });
    world.detonator = true;
    world.materials = vec![Material::Chain, Material::Band];
    for upgrade in upgrades {
        world.fit_out(*upgrade);
    }
    for member in &mut world.crew {
        member.chutes = 1;
    }
    // Everyone by a mount, the second seat's by the next.
    let mounts = world.ship.mounts();
    world.physics.place(landho::PLAYER, mounts[0] + vec3(-14.0, 8.0, 10.0), Turn3::NONE);
    world
}

/// What a client's player holds at a frame, by their seat.
type Pilot = fn(u32, u64) -> Input;

struct Client {
    seat: u32,
    pilot: Pilot,
    link: RollbackLink<World, DirectRelay<net::MemoryPackets>>,
    settled: Vec<Vec<Input>>,
    stalls: u64,
    again: u64,
    deepest: u64,
    longest: Duration,
    total: Duration,
    ticks: u64,
}

impl Client {
    fn new(hub: &PacketHub, players: u32, seat: u32, start: &World, pilot: Pilot) -> Client {
        let relay = DirectRelay::new(SEATS as u32, seat, 7, hub.packets(seat));
        let mut rollback = Rollback::new(SEATS as u32, seat, 0, WINDOW);
        for away in players..SEATS as u32 {
            rollback.unseated(away);
        }
        Client {
            seat,
            pilot,
            link: RollbackLink::new(rollback, relay, start.clone()),
            settled: Vec::new(),
            stalls: 0,
            again: 0,
            deepest: 0,
            longest: Duration::ZERO,
            total: Duration::ZERO,
            ticks: 0,
        }
    }

    fn done(&self, end: u64) -> bool {
        self.link.frame() >= end && self.settled.len() as u64 >= end
    }

    /// One display frame, as the player's window does it.
    fn tick(&mut self, end: u64) {
        let began = Instant::now();
        let mut events = Vec::new();
        let again = self.link.poll(&mut events, &mut self.settled).unwrap();
        self.again += again;
        self.deepest = self.deepest.max(again);
        if self.link.frame() < end {
            let local = (self.pilot)(self.seat, self.link.frame());
            let stepped = self.link.step(local, &mut events, &mut self.settled);
            if !stepped && !self.link.rollback().ready() {
                self.stalls += 1;
            }
        }
        let took = began.elapsed();
        self.longest = self.longest.max(took);
        self.total += took;
        self.ticks += 1;
    }
}

/// The world `sim` gives for a match's settled inputs.
fn sim(settled: &[Vec<Input>]) -> World {
    let mut script = Script::new();
    for inputs in settled {
        script.add(inputs, 1);
    }
    let run = Run::<World>::new(1, Tuning::at_once(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.state().clone()
}

/// `players` clients that play `end` frames from a new world over a link whose
/// packets take `latency` ticks and of which `loss` in a thousand are lost.
/// Each ends on the world `sim` gives.
fn played(players: u32, end: u64, latency: (u64, u64), loss: u32) -> Vec<Client> {
    let start = World::new(1, Tuning::at_once());
    let clients = settled(&start, held, players, end, latency, loss);
    assert!(
        *clients[0].link.state() == sim(&clients[0].settled),
        "the match did not end on the world sim gives"
    );
    clients
}

/// The same from the world `start`, each player holding what `pilot` says.
/// Each ends on `start` stepped straight through by the settled inputs.
fn settled(
    start: &World,
    pilot: Pilot,
    players: u32,
    end: u64,
    latency: (u64, u64),
    loss: u32,
) -> Vec<Client> {
    let hub = PacketHub::new(SEATS as u32, 11, latency, loss);
    let mut clients: Vec<Client> = (0..players).map(|seat| Client::new(&hub, players, seat, start, pilot)).collect();
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)), "the match did not end");
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let mut state = start.clone();
    for inputs in first {
        state.step_players(inputs, &mut Vec::new());
    }
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert_eq!(client.link.rollback().settled(), end);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world a straight run gives",
            client.seat + 1
        );
    }
    assert_eq!(state.crew_size(), players as usize);
    clients
}

#[test]
fn two_players_who_guess_wrong_every_frame_end_on_the_world_sim_gives() {
    // Two to six frames late, 33 to 100 ms, and a tenth of the packets lost:
    // through the prep, the approach and into the catch.
    let clients = played(2, 480, (2, 6), 100);
    for client in &clients {
        assert!(client.again > 480, "{} stepped again", client.again);
        assert!(client.deepest <= u64::from(WINDOW));
    }
    let world = clients[0].link.state();
    assert!(world.done.shot, "no one shot: {:?}", world.done);
}

#[test]
fn a_crew_with_the_detonator_and_ramps_ends_on_one_world() {
    // Grenades thrown, channels set and called and ramps set down, all of
    // them guessed wrong and stepped again, on a deck a plane rolls down.
    for players in [2, 6] {
        let clients = settled(&geared(), held_with_gear, players, 480, (2, 6), 100);
        for client in &clients {
            assert!(client.again > 480, "{} stepped again", client.again);
        }
        let world = clients[0].link.state();
        assert!(world.done.threw && world.done.detonated, "{players}: {:?}", world.done);
        let set = world.crew[..players as usize].iter().filter(|member| member.ramps == 0);
        assert!(set.count() > 0, "{players}: no one set a ramp down");
    }
}

#[test]
fn a_crew_with_upgrades_and_every_kind_of_line_ends_on_one_world() {
    // A harpoon and foam on the carrier and a winch on the patrol boat, all
    // of it guessed wrong and stepped again.
    let starts = [
        (refitted(Ship::Carrier, &[Upgrade::Foam, Upgrade::Harpoon]), 2),
        (refitted(Ship::Patrol, &[Upgrade::Winch]), 6),
    ];
    for (start, players) in starts {
        let clients = settled(&start, held_with_lines, players, 480, (2, 6), 100);
        for client in &clients {
            assert!(client.again > 480, "{} stepped again", client.again);
        }
        let world = clients[0].link.state();
        let foam = world.ship == Ship::Patrol || world.done.foamed;
        assert!(foam, "no one sprayed: {:?}", world.done);
        let lined = world.crew.iter().any(|member| member.shot_with != Material::Rope);
        assert!(lined, "no one shot anything but rope");
    }
}

#[test]
#[ignore = "a measure, run in release: cargo test --release --test rollback -- --nocapture --ignored"]
fn what_a_match_costs_for_two_and_for_six() {
    println!("players  again/frame  deepest  waited  mean ms  longest ms");
    for players in [2, 6] {
        let clients = played(players, 900, (2, 6), 100);
        for client in &clients {
            println!(
                "{players:<8} {:<12.1} {:<8} {:<7} {:<8.2} {:.2}",
                client.again as f64 / client.ticks as f64,
                client.deepest,
                client.stalls,
                client.total.as_secs_f64() * 1000.0 / client.ticks as f64,
                client.longest.as_secs_f64() * 1000.0,
            );
        }
    }
}
