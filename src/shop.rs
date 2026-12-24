//! The shop: a computer on a post by the button, at the island's foot. While
//! the deck waits at the button, before a run and between its rounds, a
//! player on their feet beside it opens it with `a`: a list of what the run's
//! money buys. Up and down choose a row, `a` buys it and `b` closes the list.
//! What is bought is on order, and the supply helicopter brings it in a crate
//! ([`crate::supply`]).
//!
//! The list may be longer than the screen is tall: [`SHOP_ROWS`] of its rows
//! are drawn, the ones about the chosen row ([`window`]), with a mark above
//! or below them where the list goes on.
//!
//! The money is the crew's, the run's, so anyone may spend it. The list is a
//! player's own: which row they have chosen is in their [`crate::Member`],
//! and only they see it.

use std::ops::Range;

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    CANVAS_SIZE, CHUTE, COMPUTER, DARK, DETONATE, Event, FIRE, GOODS, HUD_INK, HUD_SHADE, PAINT,
    MATERIAL, Material, Phase, RETICLE_OFF, SEA, STEEL, Ship, TEXT_SCALE, THROW, TIE, Tuning, Upgrade, World,
};

/// Where the computer's post stands on the deck, at the island's foot on the
/// bow's side of the button, so the walk from the crew's starts to the button
/// does not run into it, and the box a player bumps into and a plunger sticks
/// to.
pub const COMPUTER_AT: Vec3 = vec3(766.0, 92.0, 0.0);
pub const COMPUTER_SIZE: Vec3 = vec3(12.0, 14.0, 24.0);

/// The list on the screen: its panel, and where its lines are.
const PANEL: Rect = Rect::new(120.0, 40.0, 400.0, 296.0);
const ROWS_Y: f32 = 88.0;
const ROW_STEP: f32 = 21.0;

/// The most rows of the list on the screen at once. A list of more scrolls
/// with the chosen row.
pub const SHOP_ROWS: usize = 10;

/// Under the last row on the screen, and the two lines of small text under
/// the list: the mark that it goes on has the gap between.
const ROWS_END: f32 = ROWS_Y + (SHOP_ROWS - 1) as f32 * ROW_STEP + 8.0 * TEXT_SCALE as f32;
const UNDER_Y: f32 = ROWS_END + 18.0;

// The panel is on the canvas, above the hint bar, and holds its last line.
const _: () = assert!(PANEL.x + PANEL.w <= CANVAS_SIZE.0 as f32);
const _: () = assert!(PANEL.y + PANEL.h <= crate::BAR.band.y);
const _: () = assert!(UNDER_Y + 22.0 <= PANEL.y + PANEL.h);

/// The rows on the screen of a list of `rows` whose chosen row is `chosen`,
/// `shown` of them at most: the chosen row is in the middle where the list
/// goes on both ways, and the window stops at the list's ends. It follows
/// from the chosen row alone, so the list keeps no place of its own.
pub fn window(chosen: usize, rows: usize, shown: usize) -> Range<usize> {
    let shown = shown.min(rows);
    let chosen = chosen.min(rows.saturating_sub(1));
    let top = chosen.saturating_sub(shown / 2).min(rows - shown);
    top..top + shown
}

/// A thing the shop sells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    /// An anchor one player shoves about: stick a plunger in it and tie
    /// across to the plane, and the plane drags it down the deck.
    Anchor,
    /// One too heavy for a player to shove, which stops more.
    HeavyAnchor,
    /// A pulse grenade: thrown, its fuse burns and it pushes everything near
    /// it away.
    Grenade,
    /// A parachute: thrown, it sticks to what it meets and opens behind it
    /// once that goes fast.
    Parachute,
    /// A spool of cable: each line tied across uses a length of it.
    Cable,
    /// A pole to plant in the deck and tie lines to, higher up.
    Pole,
    /// A deck fan, which blows on everything in front of it.
    Fan,
    /// The next row of rings in the deck, put in at once and kept for the
    /// run.
    RingRow,
    /// A stack of boxes, to pile up and shove about.
    Boxes,
    /// A net to hang between two planted poles, which catches a plane by
    /// its nose, hook or no hook.
    Net,
    /// The detonator, the crew's for the run: a grenade thrown has no fuse
    /// and waits on a channel for its thrower's click ([`crate::detonator`]).
    Detonator,
    /// A ramp, a wedge the plane's wheels ride up and drop off
    /// ([`crate::ramp`]).
    Ramp,
    /// The ship's upgrades, each bought once for the run and stood on a
    /// mount ([`crate::upgrade`]).
    Harpoon,
    Winch,
    Foam,
    /// What a line may be made of besides rope, each bought once for the run
    /// ([`crate::material`]).
    Chain,
    Band,
    /// The other ship to run on, for nothing, before a run's first round
    /// ([`crate::ship`]).
    Ship,
}

impl Item {
    /// The shop's list, in its order.
    pub const ALL: [Item; 18] = [
        Item::Anchor,
        Item::HeavyAnchor,
        Item::Grenade,
        Item::Parachute,
        Item::Cable,
        Item::Pole,
        Item::Fan,
        Item::RingRow,
        Item::Boxes,
        Item::Net,
        Item::Detonator,
        Item::Ramp,
        Item::Harpoon,
        Item::Winch,
        Item::Foam,
        Item::Chain,
        Item::Band,
        Item::Ship,
    ];

    /// The material for lines it is, if it is one.
    pub fn material(self) -> Option<Material> {
        match self {
            Item::Chain => Some(Material::Chain),
            Item::Band => Some(Material::Band),
            _ => None,
        }
    }

    /// The upgrade of the ship it is, if it is one.
    pub fn upgrade(self) -> Option<Upgrade> {
        match self {
            Item::Harpoon => Some(Upgrade::Harpoon),
            Item::Winch => Some(Upgrade::Winch),
            Item::Foam => Some(Upgrade::Foam),
            _ => None,
        }
    }

    /// Its name on the shop's list.
    pub fn name(self) -> &'static str {
        match self {
            Item::Anchor => "ANCHOR",
            Item::HeavyAnchor => "HEAVY ANCHOR",
            Item::Grenade => "PULSE GRENADE",
            Item::Parachute => "PARACHUTE",
            Item::Cable => "CABLE SPOOL",
            Item::Pole => "POLE",
            Item::Fan => "DECK FAN",
            Item::RingRow => "RING ROW",
            Item::Boxes => "BOXES X5",
            Item::Net => "NET",
            Item::Detonator => "DETONATOR",
            Item::Ramp => "RAMP",
            Item::Harpoon => "HARPOON",
            Item::Winch => "WINCH POST",
            Item::Foam => "FOAM CANNON",
            Item::Chain => "CHAIN",
            Item::Band => "RUBBER BAND",
            Item::Ship => "CHANGE SHIPS",
        }
    }

    /// Its name under the reticle.
    pub fn short(self) -> &'static str {
        match self {
            Item::Anchor | Item::HeavyAnchor => "ANCHOR",
            Item::Grenade => "GRENADE",
            Item::Parachute => "PARACHUTE",
            Item::Cable => "CABLE",
            Item::Pole => "POLE",
            Item::Fan => "FAN",
            Item::RingRow => "RING",
            Item::Boxes => "BOX",
            Item::Net => "NET",
            Item::Detonator => "DETONATOR",
            Item::Ramp => "RAMP",
            Item::Harpoon => "HARPOON",
            Item::Winch => "WINCH",
            Item::Foam => "FOAM CANNON",
            Item::Chain => "CHAIN",
            Item::Band => "BAND",
            Item::Ship => "SHIP",
        }
    }

    /// What the list says of it, one line.
    pub fn about(self) -> &'static str {
        match self {
            Item::Anchor => "PLUNGER IT, THEN TIE ACROSS TO THE PLANE.",
            Item::HeavyAnchor => "STOPS MORE. TOO HEAVY FOR ONE TO SHOVE.",
            Item::Grenade => "WALK OVER IT TO TAKE IT. {throw} THROWS IT.",
            Item::Parachute => "{chute} STICKS IT ON. OPENS AT SPEED.",
            Item::Cable => "MORE CABLE. EACH TIE ACROSS USES A LENGTH.",
            Item::Pole => "CARRY IT, {a} PLANTS IT. TIE LINES UP HIGH.",
            Item::Fan => "BLOWS WHAT'S IN FRONT. {a} TURNS IT YOUR WAY.",
            Item::RingRow => "A PAIR OF RINGS IN THE DECK, FOR THE RUN.",
            Item::Boxes => "FIVE BOXES TO PILE UP IN THE PLANE'S WAY.",
            Item::Net => "{a} AT TWO POLES HANGS IT. CATCHES ANY PLANE.",
            Item::Detonator => "NO FUSES: {detonate} SETS OFF CHANNEL 1, THEN 2, 3.",
            Item::Ramp => "{a} SETS IT. JOLTS A PLANE SLOWER, AT A COST.",
            Item::Harpoon => "ON A MOUNT. {fire} BESIDE IT SPEARS ANY PLANE.",
            Item::Winch => "ON A MOUNT. TIE IT TO THE PLANE, HOLD {a}.",
            Item::Foam => "ON A MOUNT. SLOWS PLANES, TRIPS RUNNERS.",
            Item::Chain => "FOR EVERY GUN. {material} SETS IT. HOLDS HARD.",
            Item::Band => "FOR EVERY GUN. {material} SETS IT. SHOOTS BACK.",
            Item::Ship => "PATROL BOAT OR CARRIER. TINY DECK, BETTER PAY.",
        }
    }

    /// What it costs.
    pub fn price(self, tuning: &Tuning) -> u32 {
        match self {
            Item::Anchor => tuning.anchor_price,
            Item::HeavyAnchor => tuning.heavy_anchor_price,
            Item::Grenade => tuning.grenade_price,
            Item::Parachute => tuning.chute_price,
            Item::Cable => tuning.cable_price,
            Item::Pole => tuning.pole_price,
            Item::Fan => tuning.fan_price,
            Item::RingRow => tuning.row_price,
            Item::Boxes => tuning.boxes_price,
            Item::Net => tuning.net_price,
            Item::Detonator => tuning.detonator_price,
            Item::Ramp => tuning.ramp_price,
            Item::Harpoon => tuning.harpoon_price,
            Item::Winch => tuning.winch_price,
            Item::Foam => tuning.foam_price,
            Item::Chain => tuning.chain_price,
            Item::Band => tuning.band_price,
            Item::Ship => 0,
        }
    }
}

/// The buttons a player pressed this step and did not hold the step before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fresh {
    pub a: bool,
    pub up: bool,
    pub down: bool,
}

/// The mark that the list goes on, at `at`: an arrowhead the way it goes, up
/// or down, and how many rows are off the screen that way.
fn more(d: &mut DrawList, at: Vec2, count: usize, up: bool) {
    let (tip, base) = if up { (at.y + 1.0, at.y + 7.0) } else { (at.y + 7.0, at.y + 1.0) };
    d.triangle(vec2(at.x, base), vec2(at.x + 10.0, base), vec2(at.x + 5.0, tip), PAINT)
        .tag("hud", 8);
    d.text(vec2(at.x + 16.0, at.y), format!("{count} MORE"), PAINT)
        .tag("hud", 8);
}

/// The computer's post, a fixed box.
pub fn computer_body(at: Vec3, friction: f32) -> NewBody3 {
    let middle = at + vec3(0.0, 0.0, COMPUTER_SIZE.z / 2.0);
    NewBody3::fixed(Shape3::Box { size: COMPUTER_SIZE }, middle).friction(friction)
}

impl World {
    /// The world with what a run starts with in its purse.
    pub(crate) fn with_start_money(mut self) -> World {
        self.money = self.tuning.start_money;
        self.cable = self.tuning.start_cable;
        self
    }

    /// Whether seat `seat` can work the shop's computer now: the deck waits
    /// at the button, and they stand on their feet within reach of it.
    pub fn can_shop(&self, seat: usize) -> bool {
        let Some(member) = self.crew.get(seat) else {
            return false;
        };
        if self.phase != Phase::Waiting || !member.here || member.limp > 0 {
            return false;
        }
        let gap = (self.player(seat).pos - self.ship.computer_at()).ground().length();
        gap <= self.tuning.shop_reach
    }

    /// Whether `a` opens the shop for seat `seat`: they can work it, and where
    /// the button is in reach too, the computer is the nearer.
    pub fn wants_shop(&self, seat: usize) -> bool {
        if !self.can_shop(seat) {
            return false;
        }
        if !self.can_press(seat) {
            return true;
        }
        let at = self.player(seat).pos;
        let (computer, button) = (self.ship.computer_at(), self.ship.button_at());
        (at - computer).ground().length() <= (at - button).ground().length()
    }

    /// How many more things the crew may buy: what the deck holds, less what
    /// lies on it, what is on order or in the helicopter's crate, and the
    /// grenades in the crew's pockets, each of which is a body once thrown.
    pub fn room(&self) -> usize {
        let pocketed: u32 = self
            .crew
            .iter()
            .map(|member| {
                member.grenades + member.chutes + member.poles + member.nets + member.ramps
            })
            .sum();
        let stack = self.tuning.box_stack.max(1) as usize;
        let bodies = |items: &[Item]| -> usize {
            items.iter().map(|item| if *item == Item::Boxes { stack } else { 1 }).sum()
        };
        let aboard = self.supply.as_ref().map_or(0, |supply| bodies(&supply.cargo));
        let held = self.goods.len() + bodies(&self.orders) + aboard + pocketed as usize;
        (GOODS as usize).saturating_sub(held)
    }

    /// The boxes on the ship and on their way.
    pub fn boxes(&self) -> u32 {
        let on_deck = self.goods.iter().filter(|good| good.item == Item::Boxes).count() as u32;
        let ordered = |items: &[Item]| items.iter().filter(|item| **item == Item::Boxes).count() as u32;
        let aboard = self.supply.as_ref().map_or(0, |supply| ordered(&supply.cargo));
        on_deck + (ordered(&self.orders) + aboard) * self.tuning.box_stack.max(1)
    }

    /// Why the shop will not sell `item` now, if it will not.
    pub fn refusal(&self, item: Item) -> Option<&'static str> {
        let stack = self.tuning.box_stack.max(1);
        if item.upgrade().is_some_and(|upgrade| self.fittings.owned.contains(&upgrade)) {
            Some("THE SHIP HAS ONE ALREADY.")
        } else if item.material().is_some_and(|it| self.materials.contains(&it)) {
            Some("EVERY GUN HAS IT ALREADY.")
        } else if item == Item::Ship {
            let laden = !self.goods.is_empty() || self.on_its_way() > 0;
            match () {
                () if self.round > 1 => Some("ONLY BEFORE THE FIRST ROUND."),
                () if laden => Some("NOT WITH YOUR THINGS ON THE DECK."),
                () => None,
            }
        } else if self.money < item.price(&self.tuning) {
            Some("NOT ENOUGH MONEY.")
        } else if item.upgrade().is_some() || item.material().is_some() {
            None
        } else if item == Item::RingRow {
            self.all_rows().then_some("EVERY ROW OF RINGS IS IN.")
        } else if item == Item::Detonator {
            self.detonator.then_some("THE CREW HAS ITS DETONATOR.")
        } else if item == Item::Boxes && self.boxes() + stack > self.tuning.box_most {
            Some("NO ROOM FOR MORE BOXES.")
        } else if self.room() < if item == Item::Boxes { stack as usize } else { 1 } {
            Some("NO ROOM ON THE DECK FOR MORE.")
        } else {
            None
        }
    }

    /// Buys `item` for seat `seat` with the run's money, if the shop sells
    /// it: it is on order for the supply helicopter.
    pub(crate) fn buy(&mut self, seat: usize, item: Item, events: &mut Vec<Event>) -> bool {
        if self.refusal(item).is_some() {
            return false;
        }
        self.money -= item.price(&self.tuning);
        // A row of rings is the ship's own, put in at once.
        if item == Item::RingRow {
            self.put_in_row();
        } else if item == Item::Detonator {
            // The detonator is the crew's at once, each player's own clicker.
            self.detonator = true;
        } else if let Some(upgrade) = item.upgrade() {
            self.own(upgrade, events);
        } else if let Some(material) = item.material() {
            self.materials.push(material);
        } else if item == Item::Ship {
            self.tuning.ship = match self.ship {
                Ship::Patrol => Ship::Carrier,
                _ => Ship::Patrol,
            };
            self.crew.iter_mut().for_each(|member| member.shop = None);
            let ship = self.tuning.ship_of(self.round);
            self.move_to(ship, events);
        } else {
            self.orders.push(item);
        }
        self.done.bought = true;
        events.push(Event::Bought {
            seat: seat as u32,
            item,
        });
        true
    }

    /// Seat `seat` at the shop's list: a fresh up or down moves to the row
    /// above or below, round its ends, a fresh `a` buys the row, and a fresh
    /// `b` closes the list. The gun and the throw do nothing here, and are
    /// held as they are, so closing the list fires nothing.
    pub(crate) fn browse(
        &mut self,
        seat: usize,
        input: &Input,
        fresh: Fresh,
        events: &mut Vec<Event>,
    ) {
        let rows = Item::ALL.len() as u32;
        let member = &mut self.crew[seat];
        let close = input.b && !member.held_b;
        member.held_b = input.b;
        member.held_click = input.held(FIRE);
        member.held_tie = input.held(TIE);
        member.held_throw = input.held(THROW);
        member.held_chute = input.held(CHUTE);
        member.held_detonate = input.held(DETONATE);
        member.held_material = input.held(MATERIAL);
        let Some(row) = member.shop else {
            return;
        };
        if close {
            member.shop = None;
            return;
        }
        let chosen = match (fresh.up, fresh.down) {
            (true, false) => (row + rows - 1) % rows,
            (false, true) => (row + 1) % rows,
            _ => row % rows,
        };
        member.shop = Some(chosen);
        if chosen != row {
            events.push(Event::Chose { seat: seat as u32 });
        }
        if fresh.a {
            self.buy(seat, Item::ALL[chosen as usize], events);
        }
    }

    /// After the step: the list closes for a player who can no longer work
    /// the computer, since a run began, or they were knocked down or dragged
    /// from it.
    pub(crate) fn close_shops(&mut self) {
        for seat in 0..self.crew.len() {
            if self.crew[seat].shop.is_some() && !self.can_shop(seat) {
                self.crew[seat].shop = None;
            }
        }
    }

    /// What is bought and not yet on the deck: on order, or in the crate.
    pub fn on_its_way(&self) -> usize {
        self.orders.len() + self.supply.as_ref().map_or(0, |supply| supply.cargo.len())
    }

    /// The rows of the shop's list as seat `seat` has it open: a mark on the
    /// chosen one, each thing's name and its price.
    pub fn shop_rows(&self, seat: usize) -> Option<Vec<String>> {
        let chosen = self.crew.get(seat)?.shop?;
        let rows = Item::ALL.iter().enumerate().map(|(row, item)| {
            let mark = if row as u32 == chosen { ">" } else { " " };
            let price = format!("${}", item.price(&self.tuning));
            format!("{mark} {:<14}{price:>6}", item.name())
        });
        Some(rows.collect())
    }

    /// Which of [`World::shop_rows`] are on seat `seat`'s screen: all of a
    /// short list, and of a long one the [`SHOP_ROWS`] about the chosen row.
    pub fn shop_window(&self, seat: usize) -> Option<Range<usize>> {
        let chosen = self.crew.get(seat)?.shop?;
        Some(window(chosen as usize, Item::ALL.len(), SHOP_ROWS))
    }

    /// The line under the list for seat `seat`: why the chosen row cannot be
    /// bought, or how much is on its way.
    pub fn shop_status(&self, seat: usize) -> Option<String> {
        let chosen = self.crew.get(seat)?.shop?;
        let item = Item::ALL[chosen as usize % Item::ALL.len()];
        if let Some(why) = self.refusal(item) {
            return Some(why.to_string());
        }
        if item == Item::Detonator {
            return Some("THE CREW'S AT ONCE, AND FOR THE RUN.".to_string());
        }
        if item.upgrade().is_some() {
            let full = (0..self.ship.mounts().len()).all(|slot| self.on_mount(slot).is_some());
            return Some(if full {
                "EVERY MOUNT IS TAKEN. {a} BESIDE ONE SWAPS IT.".to_string()
            } else {
                "FITTED TO A MOUNT AT ONCE, FOR THE RUN.".to_string()
            });
        }
        if item == Item::Ship {
            return Some(format!("THE CREW IS ON THE {}.", self.ship.name()));
        }
        if item.material().is_some() {
            return Some("IN EVERY GUN AT ONCE, FOR THE RUN.".to_string());
        }
        match self.on_its_way() {
            0 => Some("THE HELICOPTER BRINGS IT TO THE YELLOW SQUARE.".to_string()),
            count => Some(format!("ON ITS WAY: {count}")),
        }
    }

    /// The shop's list over seat `seat`'s picture, while they have it open.
    pub(crate) fn draw_shop(&self, seat: usize, d: &mut DrawList) {
        let Some(rows) = self.shop_rows(seat) else {
            return;
        };
        let chosen = self.crew[seat].shop.unwrap_or(0) as usize % Item::ALL.len();
        let cell = 8.0 * TEXT_SCALE as f32;
        d.rect(PANEL, HUD_SHADE).tag("hud", 5);
        d.rect_outline(PANEL, PAINT).tag("hud", 5);
        let left = PANEL.x + 16.0;
        d.text_scaled(vec2(left, PANEL.y + 12.0), "SUPPLY SHOP", TEXT_SCALE, PAINT)
            .tag("hud", 5);
        let purse = format!("${}", self.money);
        let right = PANEL.x + PANEL.w - 16.0 - purse.len() as f32 * cell;
        d.text_scaled(vec2(right, PANEL.y + 12.0), purse, TEXT_SCALE, HUD_INK)
            .tag("hud", 5);
        // The rows on the screen, the window about the chosen one, and a mark
        // over or under them with how many more the list has that way.
        let shown = window(chosen, rows.len(), SHOP_ROWS);
        let (above, below) = (shown.start, rows.len() - shown.end);
        for (place, row) in shown.enumerate() {
            let sold = self.refusal(Item::ALL[row]).is_none();
            let ink = if sold { HUD_INK } else { RETICLE_OFF };
            let at = vec2(left, ROWS_Y + place as f32 * ROW_STEP);
            d.text_scaled(at, rows[row].as_str(), TEXT_SCALE, ink).tag("hud", 6);
        }
        let names = left + 2.0 * cell;
        if above > 0 {
            more(d, vec2(names, ROWS_Y - 12.0), above, true);
        }
        if below > 0 {
            more(d, vec2(names, ROWS_END + 4.0), below, false);
        }
        d.text(vec2(left, UNDER_Y), Item::ALL[chosen].about(), HUD_INK)
            .tag("hud", 7);
        if let Some(status) = self.shop_status(seat) {
            d.text(vec2(left, UNDER_Y + 14.0), status, PAINT).tag("hud", 7);
        }
    }

    /// The computer: a blue square painted on the deck, a dark post, a steel
    /// desk on it and a screen that leans back, lit while the shop is open
    /// and dark while a run goes.
    pub(crate) fn draw_computer(&self, d: &mut DrawList) {
        let open = self.phase == Phase::Waiting;
        let at = self.ship.computer_at();
        d.block(at + vec3(0.0, 0.0, 0.15), vec3(26.0, 26.0, 0.3), SEA)
            .tag("shop", COMPUTER);
        d.block(at + vec3(0.0, 0.0, 7.0), vec3(6.0, 6.0, 14.0), DARK)
            .tag("shop", COMPUTER);
        d.block(at + vec3(0.0, 0.0, 15.5), vec3(12.0, 14.0, 3.0), STEEL)
            .tag("shop", COMPUTER);
        // The screen faces the stern, where the crew comes from, in a steel
        // case that leans back toward the bow.
        let lean = Turn3::about(vec3(0.0, 1.0, 0.0), 0.3);
        let middle = at + vec3(2.0, 0.0, 22.0);
        d.block(middle, vec3(2.0, 14.0, 10.0), STEEL)
            .orient(lean)
            .tag("shop", COMPUTER);
        let glass = if open { SEA } else { DARK };
        d.block(middle + lean.apply(vec3(-1.2, 0.0, 0.0)), vec3(0.6, 11.0, 7.0), glass)
            .orient(lean)
            .no_shadow()
            .tag("shop", COMPUTER);
    }
}
