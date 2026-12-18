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
use landho::{FIRE, SEATS, TIE, Tuning, World};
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

struct Client {
    seat: u32,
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
    fn new(hub: &PacketHub, players: u32, seat: u32) -> Client {
        let relay = DirectRelay::new(SEATS as u32, seat, 7, hub.packets(seat));
        let mut rollback = Rollback::new(SEATS as u32, seat, 0, WINDOW);
        for away in players..SEATS as u32 {
            rollback.unseated(away);
        }
        Client {
            seat,
            link: RollbackLink::new(rollback, relay, World::new(1, Tuning::default())),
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
            let local = held(self.seat, self.link.frame());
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
    let run = Run::<World>::new(1, Tuning::default(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.state().clone()
}

/// `players` clients that play `end` frames over a link whose packets take
/// `latency` ticks and of which `loss` in a thousand are lost.
fn played(players: u32, end: u64, latency: (u64, u64), loss: u32) -> Vec<Client> {
    let hub = PacketHub::new(SEATS as u32, 11, latency, loss);
    let mut clients: Vec<Client> = (0..players).map(|seat| Client::new(&hub, players, seat)).collect();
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
    let state = sim(first);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert_eq!(client.link.rollback().settled(), end);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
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
