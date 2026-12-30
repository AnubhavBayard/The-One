//! How Henry moves and looks. Knows nothing about X11. Lengths are pixels, y points down.

use std::{
    f32::consts::PI,
    ops::{Add, Mul, Sub},
    time::Duration,
};

pub const SIZE: usize = 128; // side of its window
pub const STEP: Duration = Duration::from_micros(8333); // 120 steps a second
const DT: f32 = 1.0 / 120.0;

const GRAVITY: f32 = 2600.0;
const RUN: f32 = 650.0; // top speed on the floor, pixels a second
const LEAP_FROM: f32 = 220.0; // how far to the side the mouse may be when it jumps from the floor
const DIVE: f32 = 2200.0; // fastest it flies sideways after a wall jump, pixels a second
const MISSED: f32 = 1200.0; // slowest it flies on to the wall after a miss
const STUN: f32 = 1.8; // seconds it sits stunned
const EDGE: f32 = 14.0; // from the hip to the side of the screen when it kicks off
const FAST: f32 = 3500.0; // mouse speed that strains its grip, pixels a second
const GRIP: f32 = 0.3; // seconds of that before it falls off
const HOLD: V = V::new(6.0, 15.0); // from the tip of the pointer to where the hands go

const TORSO: f32 = 18.0;
const HEAD_UP: f32 = 11.0; // neck to middle of the head
const HEAD: f32 = 8.0;
const ARM: f32 = 13.0; // half an arm
const LEG: f32 = 13.0; // half a leg
const THICK: f32 = 1.7; // half the width of a line
const OUTLINE: f32 = 1.5;
const LIGHT: f32 = 245.0;
const DARK: f32 = 25.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct V {
    pub x: f32,
    pub y: f32,
}
impl V {
    pub const fn new(x: f32, y: f32) -> V {
        V { x, y }
    }
    fn len(self) -> f32 {
        self.x.hypot(self.y)
    }
    fn unit(self) -> V {
        self * (1.0 / self.len().max(0.001))
    }
    fn at_most(self, max: f32) -> V {
        self * (max / self.len().max(max))
    }
}
impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        V::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        V::new(self.x * k, self.y * k)
    }
}

const HIP: usize = 0;
const NECK: usize = 1;
const SKULL: usize = 2;
const ELBOWS: [usize; 2] = [3, 5];
const HANDS: [usize; 2] = [4, 6];
const KNEES: [usize; 2] = [7, 9];
const FEET: [usize; 2] = [8, 10];
const JOINTS: usize = 11;
const SIDES: [f32; 2] = [-1.0, 1.0];
/// The head is not here: it always sits straight on the torso.
const BONES: [(usize, usize, f32); 9] = [
    (4, 3, ARM),
    (6, 5, ARM),
    (3, NECK, ARM),
    (5, NECK, ARM),
    (NECK, HIP, TORSO),
    (HIP, 7, LEG),
    (HIP, 9, LEG),
    (7, 8, LEG),
    (9, 10, LEG),
];
type Pose = [V; JOINTS];

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Run,
    Crouch,
    ToEdge,
    Kick,
    Dive,
    Miss,
    Splat,
    Drop,
    Stun,
    Air,
    Hang,
}

pub struct Stickman {
    pub screen: V,
    state: State,
    clock: f32,    // seconds in this state
    dazed: f32,    // seconds until it can grab again
    rush: f32,     // speed of the mouse, averaged because some devices report rarely
    strain: f32,   // seconds the grip has been strained
    still: u32,    // steps without visible movement
    stride: f32,   // where in its step it is, radians
    facing: f32,   // -1 left, 1 right
    edge: f32,     // the side of the screen for the wall jump, -1 left, 1 right
    flight: f32,   // seconds from the kick to the mouse
    pull: f32,     // gravity after a miss, weak enough to reach the wall
    speed: V,      // of the hip, pixels a second; not used while hanging
    joints: Pose,  // on the screen
    before: Pose,  // one step ago
    mouse: V,
}

/// Where the elbow or knee goes when a limb of two equal halves reaches from a to b.
fn bend(a: V, b: V, half: f32, side: f32) -> V {
    let d = b - a;
    let out = (half * half - d.len().powi(2) / 4.0).max(0.0).sqrt() * side;
    let u = d.unit();
    a + d * 0.5 + V::new(u.y, -u.x) * out
}

/// How far p is from the line between a and b.
fn from_line(p: V, a: V, b: V) -> f32 {
    let (along, d) = (p - a, b - a);
    let t = ((along.x * d.x + along.y * d.y) / (d.x * d.x + d.y * d.y).max(0.001)).clamp(0.0, 1.0);
    (along - d * t).len()
}

/// Roughly how far p is from the outline of a small five-pointed star around 0, 0.
fn from_star(p: V) -> f32 {
    let half = PI / 5.0;
    let angle = ((p.x.atan2(-p.y) + half).rem_euclid(2.0 * half) - half).abs();
    let (tip, notch) = (V::new(5.0, 0.0), V::new(half.cos(), half.sin()) * 2.2);
    // Every point folds onto one straight edge from a tip to the notch beside it.
    let (from_tip, edge) = (V::new(angle.cos(), angle.sin()) * p.len() - tip, (notch - tip).unit());
    from_tip.x * edge.y - from_tip.y * edge.x
}

/// The pixels of the picture within `margin` of the box from a to b: index and middle of each.
fn around(a: V, b: V, margin: f32) -> impl Iterator<Item = (usize, V)> {
    let range = |a: f32, b: f32| (a.min(b) - margin).max(0.0) as usize..((a.max(b) + margin).max(0.0) as usize + 1).min(SIZE);
    let columns = range(a.x, b.x);
    range(a.y, b.y)
        .flat_map(move |y| columns.clone().map(move |x| (y * SIZE + x, V::new(x as f32 + 0.5, y as f32 + 0.5))))
}

impl Stickman {
    pub fn new(screen: V) -> Stickman {
        // It drops in from above.
        let start = [V::new(screen.x / 2.0, -60.0); JOINTS];
        Stickman {
            screen,
            state: State::Air,
            clock: 0.0,
            dazed: 2.0,
            rush: 0.0,
            strain: 0.0,
            still: 0,
            stride: 0.0,
            facing: 1.0,
            edge: -1.0,
            flight: 0.0,
            pull: 0.0,
            speed: V::new(0.0, 0.0),
            joints: start,
            before: start,
            mouse: V::new(0.0, 0.0),
        }
    }

    pub fn mouse(&self) -> V {
        self.mouse
    }

    /// Hanging and no longer swinging: nothing changes until the mouse moves.
    pub fn at_rest(&self) -> bool {
        self.still > 60
    }

    fn enter(&mut self, state: State) {
        self.state = state;
        self.clock = 0.0;
        self.strain = 0.0;
        self.still = 0;
    }

    fn floor(&self) -> f32 {
        self.screen.y - 4.0
    }

    /// Call once per STEP with the position of the pointer.
    pub fn step(&mut self, mouse: V) {
        let moved = (mouse - self.mouse).len();
        self.mouse = mouse;
        self.rush += (moved / DT - self.rush) * 0.15;
        self.clock += DT;
        self.dazed = (self.dazed - DT).max(0.0);
        let mut hold = mouse + HOLD;
        hold.y = hold.y.min(self.floor());

        if self.state != State::Hang {
            self.move_free(hold);
            let reach = (hold - self.joints[NECK]).len();
            if self.dazed == 0.0 && reach < 2.0 * ARM + 8.0 {
                self.enter(State::Hang);
            }
            return;
        }

        self.swing(hold);
        self.strain = if self.rush > FAST { self.strain + DT } else { (self.strain - DT / 2.0).max(0.0) };
        if self.strain > GRIP {
            self.speed = ((self.joints[HIP] - self.before[HIP]) * (1.0 / DT)).at_most(1800.0);
            self.enter(State::Air);
            self.dazed = 0.6;
            return;
        }
        let shift = (0..JOINTS).map(|i| (self.joints[i] - self.before[i]).len()).fold(moved, f32::max);
        self.still = if shift < 0.03 { self.still + 1 } else { 0 };
    }

    /// Hanging: the hands hold on, the rest is a rag doll below them.
    fn swing(&mut self, hold: V) {
        for i in 0..JOINTS {
            let speed = ((self.joints[i] - self.before[i]) * 0.99).at_most(25.0);
            self.before[i] = self.joints[i];
            self.joints[i] = self.joints[i] + speed + V::new(0.0, GRAVITY * DT * DT);
        }
        for s in 0..2 {
            // Keeps the legs and elbows a little apart.
            self.joints[FEET[s]].x += SIDES[s] * 700.0 * DT * DT;
            self.joints[ELBOWS[s]].x += SIDES[s] * 2500.0 * DT * DT;
        }
        let floor = self.floor();
        for _ in 0..24 {
            for s in 0..2 {
                self.joints[HANDS[s]] = hold + V::new(SIDES[s] * 3.0, 0.0);
            }
            for (a, b, length) in BONES {
                let d = self.joints[b] - self.joints[a];
                let fix = d * ((d.len() - length) / d.len().max(0.001));
                if HANDS.contains(&a) {
                    self.joints[b] = self.joints[b] - fix;
                } else {
                    self.joints[a] = self.joints[a] + fix * 0.5;
                    self.joints[b] = self.joints[b] - fix * 0.5;
                }
            }
            for j in &mut self.joints {
                j.y = j.y.min(floor);
            }
        }
        self.joints[SKULL] = self.joints[NECK] + (self.joints[NECK] - self.joints[HIP]).unit() * HEAD_UP;
    }

    /// On its feet or in the air: the hip moves, the limbs follow a pose around it.
    fn move_free(&mut self, hold: V) {
        let (hip, neck, floor) = (self.joints[HIP], self.joints[NECK], self.floor());
        let dx = hold.x - hip.x;
        // The side nearer to the mouse; near the middle it sticks to its choice.
        if self.state == State::Run && (hold.x - self.screen.x / 2.0).abs() > 100.0 {
            self.edge = (hold.x - self.screen.x / 2.0).signum();
        }
        let to_edge = if self.edge < 0.0 { EDGE } else { self.screen.x - EDGE } - hip.x;
        let to_wall = if self.facing > 0.0 { self.screen.x - hip.x } else { hip.x };
        let mut to = hip;
        match self.state {
            State::Run => {
                let high = self.mouse.y < self.screen.y / 2.0;
                // Up to the edge it rises half the way to the mouse, and is at its highest there.
                let rise = ((neck.y - hold.y) / 2.0).max(1.0);
                let time = (2.0 * rise / GRAVITY).sqrt();
                let wanted = if high { to_edge * 12.0 } else { dx * 5.0 }.clamp(-RUN, RUN);
                self.speed.x += (wanted - self.speed.x).clamp(-3500.0 * DT, 3500.0 * DT);
                self.speed.y = 0.0;
                self.stride += (self.speed.x.abs() * PI / 26.0).min(24.0) * DT;
                to.y += (floor - 25.0 - self.stride.sin().abs() * 2.0 - hip.y) * 0.25;
                if self.dazed == 0.0 && high && to_edge.abs() < RUN * time {
                    self.speed = V::new(to_edge / time, -GRAVITY * time);
                    self.enter(State::ToEdge);
                } else if self.dazed == 0.0 && !high && dx.abs() < LEAP_FROM {
                    self.enter(State::Crouch);
                }
            }
            State::ToEdge => {
                self.speed.y += GRAVITY * DT;
                self.facing = self.edge;
                if self.speed.y >= 0.0 {
                    self.enter(State::Kick);
                }
            }
            State::Kick => {
                self.speed = V::new(to_edge * 12.0, 0.0);
                self.facing = -self.edge;
                if self.clock > 0.12 {
                    // Aimed at where the mouse is now, so it misses if the mouse moves on.
                    let rise = neck.y - hold.y - ARM;
                    let time = (2.0 * rise.abs() / GRAVITY).sqrt().max(dx.abs() / DIVE).max(0.22);
                    self.speed = V::new(dx / time, -rise / time - GRAVITY * time / 2.0);
                    self.flight = time;
                    self.enter(State::Dive);
                }
            }
            State::Dive => {
                self.speed.y += GRAVITY * DT;
                if self.clock > self.flight + 0.04 {
                    self.speed.x = self.facing * self.speed.x.abs().max(MISSED);
                    let time = to_wall / self.speed.x.abs();
                    let fall = (floor - 80.0 - hip.y) * 0.6;
                    self.pull = (2.0 * (fall - self.speed.y * time) / (time * time)).clamp(0.0, GRAVITY);
                    self.enter(State::Miss);
                }
            }
            State::Miss => {
                self.speed.y += self.pull * DT;
                // Head first.
                if to_wall - (self.joints[SKULL].x - hip.x).abs() < HEAD + self.speed.x.abs() * DT {
                    self.speed = V::new(0.0, 0.0);
                    self.dazed = f32::MAX;
                    self.enter(State::Splat);
                } else if hip.y > floor - 25.0 {
                    self.dazed = f32::MAX;
                    self.enter(State::Stun);
                }
            }
            State::Splat => {
                self.speed.y = self.clock * 60.0;
                to.x += self.facing * (to_wall - 6.0) * 0.3;
                if self.clock > 0.45 {
                    self.speed.x = -self.facing * 90.0;
                    self.enter(State::Drop);
                }
            }
            State::Drop => {
                self.speed.y += GRAVITY * DT;
                if hip.y > floor - 14.0 {
                    self.enter(State::Stun);
                }
            }
            State::Stun => {
                self.speed = V::new(self.speed.x * 0.9, 0.0);
                to.y += (floor - 5.0 - hip.y) * 0.3;
                if self.clock > STUN {
                    self.dazed = 0.0;
                    self.enter(State::Run);
                }
            }
            State::Crouch => {
                self.speed.x *= 0.96;
                to.y += (floor - 13.0 - hip.y) * 0.25;
                if self.clock > 0.16 {
                    let height = (neck.y - hold.y - ARM).clamp(30.0, self.screen.y / 2.0);
                    self.speed = V::new(0.0, -(2.0 * GRAVITY * height).sqrt());
                    self.speed.x = (dx * GRAVITY / -self.speed.y).clamp(-RUN, RUN);
                    self.enter(State::Air);
                }
            }
            State::Air => {
                self.speed.y += GRAVITY * DT;
                if self.speed.y > 0.0 && hip.y > floor - 25.0 {
                    self.speed = V::new(self.speed.x * 0.3, 0.0);
                    self.dazed = 0.35;
                    self.enter(State::Run);
                }
            }
            State::Hang => unreachable!(),
        }
        if self.speed.x.abs() > 20.0 && !matches!(self.state, State::Kick | State::Drop | State::Stun) {
            self.facing = self.speed.x.signum();
        }
        to = to + self.speed * DT;
        if self.state == State::Air {
            to.x = to.x.clamp(0.0, self.screen.x);
        }

        let pose = self.pose(floor - to.y, hold - to);
        for i in 0..JOINTS {
            let around = self.joints[i] - hip;
            self.before[i] = self.joints[i];
            self.joints[i] = to + around + (pose[i] - around) * 0.22;
        }
        self.joints[HIP] = to;
        if self.state == State::Splat {
            // Flat against the side of the screen, not through it.
            for (i, joint) in self.joints.iter_mut().enumerate() {
                let room = OUTLINE + if i == SKULL { HEAD } else { THICK };
                joint.x = joint.x.clamp(room, self.screen.x - room);
            }
        }
    }

    /// Where every joint wants to be, seen from the hip.
    fn pose(&self, ground: f32, hold: V) -> Pose {
        let mut p = [V::new(0.0, 0.0); JOINTS];
        let f = self.facing;
        let effort = (self.speed.x.abs() / RUN).min(1.0);
        let lean = match self.state {
            State::Run if self.dazed > 0.0 => 0.5,
            State::Run => 0.35 * effort,
            State::Crouch => 0.6,
            State::ToEdge => 0.25,
            State::Kick => 0.45,
            State::Miss => 0.9,
            State::Splat => -0.13,
            State::Drop => -0.5,
            State::Stun => (self.clock * 5.0).sin() * 0.22,
            _ if self.dazed > 0.0 => 0.12,
            _ => 0.12 + (self.speed.x.abs() / DIVE).min(1.0),
        };
        let up = V::new(lean.sin() * f, -lean.cos());
        p[NECK] = up * TORSO;
        p[SKULL] = up * (TORSO + HEAD_UP);
        for s in 0..2 {
            let side = SIDES[s];
            let turn = self.stride + s as f32 * PI;
            let (foot, hand) = match self.state {
                State::Run => (
                    V::new(turn.sin() * 14.0 * effort * f + side * 4.0 * (1.0 - effort), ground - turn.cos().max(0.0) * 10.0 * effort),
                    p[NECK] + V::new((4.0 - turn.sin() * 14.0 * effort) * f + side * 5.0 * (1.0 - effort), 17.0),
                ),
                State::Crouch => (V::new(side * 6.0, ground), p[NECK] + V::new(-16.0 * f, 14.0 + side * 2.0)),
                State::ToEdge => (
                    V::new((4.0 + side * 6.0) * f, 17.0 - side * 4.0),
                    p[NECK] + V::new(15.0 * f, -14.0 + side * 5.0),
                ),
                State::Kick => {
                    let hand = if s == 0 { V::new(-20.0 * f, -9.0) } else { (hold - p[NECK]).unit() * 22.0 };
                    (V::new((3.0 - EDGE) * f, 12.0 + side * 6.0), p[NECK] + hand)
                }
                State::Miss => {
                    let wave = (self.clock * 30.0 + s as f32 * 2.0).sin() * 8.0;
                    (up * -21.0 + V::new(0.0, wave), p[NECK] + V::new(6.0 * f + side * 14.0, wave * 1.5))
                }
                State::Splat => (V::new(4.0 * f, 16.0 + side * 8.0), p[NECK] + V::new(3.0 * f, -9.0 + side * 13.0)),
                State::Drop => (V::new((8.0 + side * 6.0) * f, 18.0 + side * 3.0), p[NECK] + V::new((6.0 + side * 9.0) * f, -19.0)),
                State::Stun => (V::new((20.0 + side * 3.0) * f, ground - 1.0), V::new(side * 14.0 - 2.0 * f, ground - 1.0)),
                _ if self.dazed > 0.0 => {
                    let wave = (self.clock * 28.0 + s as f32 * 2.0).sin() * 7.0;
                    (V::new(side * 11.0, 19.0 - wave), p[NECK] + V::new(side * 18.0, -10.0 + wave))
                }
                _ => {
                    let aim = (hold - p[NECK]).unit() * (2.0 * ARM - 1.0);
                    let legs = up * -23.0 + V::new(up.y, -up.x) * (side * 5.0);
                    (legs, p[NECK] + aim + V::new(side * 3.0, 0.0))
                }
            };
            p[FEET[s]] = foot;
            p[HANDS[s]] = hand;
            p[KNEES[s]] = bend(p[HIP], foot, LEG, f);
            p[ELBOWS[s]] = bend(p[NECK], hand, ARM, -f);
        }
        p
    }

    /// Draws it into SIZE x SIZE premultiplied BGRA and returns where on the screen that picture goes.
    pub fn draw(&self, pixels: &mut [u8]) -> (i32, i32) {
        let middle = (self.joints[NECK] + self.joints[HIP]) * 0.5;
        let half = SIZE as f32 / 2.0;
        let corner = V::new((middle.x - half).floor(), (middle.y - half).floor());
        let at = |joint: usize| self.joints[joint] - corner;

        // How far each pixel is from the nearest limb; only pixels close to one are worked out.
        let mut to_body = [f32::MAX; SIZE * SIZE];
        for (a, b, _) in BONES {
            let (a, b) = (at(a), at(b));
            for (i, p) in around(a, b, THICK + OUTLINE + 1.0) {
                to_body[i] = to_body[i].min(from_line(p, a, b) - THICK);
            }
        }
        // How much of a pixel is inside a shape whose edge is this far away.
        let cover = |distance: f32| (0.5 - distance).clamp(0.0, 1.0);
        let mut put = |i: usize, shade: f32, alpha: f32| {
            let grey = (shade * alpha) as u8;
            pixels[i * 4..i * 4 + 4].copy_from_slice(&[grey, grey, grey, (alpha * 255.0) as u8]);
        };
        for (i, &distance) in to_body.iter().enumerate() {
            put(i, DARK + (LIGHT - DARK) * cover(distance), cover(distance - OUTLINE));
        }
        // The head has its own outline, so arms held up pass behind it.
        let head = at(SKULL);
        let look = (self.mouse - self.joints[SKULL]).unit() * 3.0;
        let stunned = matches!(self.state, State::Splat | State::Drop | State::Stun);
        for (i, p) in around(head, head, HEAD + OUTLINE + 1.0) {
            let to_head = (p - head).len() - HEAD;
            let mut shade = DARK + (LIGHT - DARK) * cover(to_body[i]);
            shade += (DARK - shade) * cover(to_head - OUTLINE);
            shade += (LIGHT - shade) * cover(to_head);
            for side in SIDES {
                let from_eye = if stunned {
                    let (eye, arm) = (head + V::new(side * 3.2, 0.0), V::new(1.6, 1.6));
                    let other = V::new(arm.x, -arm.y);
                    from_line(p, eye - arm, eye + arm).min(from_line(p, eye - other, eye + other)) - 0.45
                } else {
                    (p - head - look - V::new(side * 2.7, 0.0)).len() - 1.2
                };
                shade += (DARK - shade) * cover(from_eye);
            }
            put(i, shade, cover(to_head.min(to_body[i]) - OUTLINE));
        }
        if self.state == State::Stun {
            for k in 0..3 {
                let turn = self.clock * 5.0 + k as f32 * 2.0 * PI / 3.0;
                let star = head + V::new(turn.cos() * 14.0, turn.sin() * 4.0 - 14.0);
                for (i, p) in around(star, star, 7.0) {
                    let distance = from_star(p - star);
                    let (light, alpha) = (cover(distance), cover(distance - 1.2));
                    for (channel, yellow) in [70.0, 205.0, 255.0].into_iter().enumerate() {
                        let old = pixels[i * 4 + channel] as f32;
                        pixels[i * 4 + channel] = ((DARK + (yellow - DARK) * light) * alpha + old * (1.0 - alpha)) as u8;
                    }
                    let old = pixels[i * 4 + 3] as f32;
                    pixels[i * 4 + 3] = (255.0 * alpha + old * (1.0 - alpha)) as u8;
                }
            }
        }
        (corner.x as i32, corner.y as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: V = V::new(1920.0, 1200.0);

    fn steps_until(man: &mut Stickman, seconds: f32, mouse: impl Fn(f32) -> V, done: impl Fn(&Stickman) -> bool) -> Option<f32> {
        (0..(seconds / DT) as u32).map(|i| i as f32 * DT).find(|&t| {
            let (hip, held) = (man.joints[HIP], hanging(man));
            man.step(mouse(t));
            let shift = (man.joints[HIP] - hip).len();
            assert!(held || hanging(man) || shift < 35.0, "jumps {shift} pixels at once, {:?}", man.state);
            assert!(man.joints.iter().all(|j| j.x.is_finite() && j.y.is_finite()));
            done(man)
        })
    }
    fn hanging(man: &Stickman) -> bool {
        man.state == State::Hang
    }

    #[test]
    fn catches_a_still_mouse_anywhere_then_rests() {
        for x in [0.0, 5.0, 400.0, 960.0, 1500.0, 1919.0] {
            for y in [0.0, 30.0, 600.0, 1100.0, 1199.0] {
                let mut man = Stickman::new(SCREEN);
                let spot = V::new(x, y);
                assert!(steps_until(&mut man, 8.0, |_| spot, hanging).is_some(), "never caught {spot:?}");
                assert!(steps_until(&mut man, 15.0, |_| spot, Stickman::at_rest).is_some(), "never rests at {spot:?}");
                assert!(hanging(&man));
            }
        }
    }

    #[test]
    fn catches_a_slowly_moving_mouse() {
        let mouse = |t: f32| V::new(960.0 + 500.0 * (t * 0.8).sin(), 500.0 + 200.0 * (t * 1.1).cos());
        assert!(steps_until(&mut Stickman::new(SCREEN), 20.0, mouse, hanging).is_some());
    }

    #[test]
    fn holds_on_in_normal_use_but_not_when_shaken() {
        let mut man = Stickman::new(SCREEN);
        let spot = V::new(900.0, 500.0);
        steps_until(&mut man, 8.0, |_| spot, hanging).unwrap();
        let normal = |t: f32| spot + V::new(400.0 * (t * 4.0).sin(), 100.0 * (t * 3.0).sin());
        assert_eq!(steps_until(&mut man, 10.0, normal, |m| !hanging(m)), None);
        let shaken = |t: f32| spot + V::new(300.0 * (t * 25.0).sin(), 0.0);
        assert!(steps_until(&mut man, 3.0, shaken, |m| !hanging(m)).is_some());
        assert!(steps_until(&mut man, 8.0, |_| spot, hanging).is_some(), "does not come back");
        // The same from a device that reports only 40 times a second.
        let slow_device = |t: f32| shaken((t * 40.0).floor() / 40.0);
        assert!(steps_until(&mut man, 3.0, slow_device, |m| !hanging(m)).is_some(), "slow device cannot shake it off");
    }

    #[test]
    fn wall_jumps_only_for_a_mouse_in_the_top_half() {
        for (x, y, edge) in [(300.0, 200.0, 0.0), (900.0, 20.0, 0.0), (1300.0, 590.0, SCREEN.x)] {
            let mut man = Stickman::new(SCREEN);
            let spot = V::new(x, y);
            assert!(steps_until(&mut man, 8.0, |_| spot, |m| m.state == State::Kick).is_some(), "no wall jump for {spot:?}");
            let hip = man.joints[HIP];
            assert!((hip.x - edge).abs() < EDGE + 10.0, "kicks off at {hip:?} for {spot:?}");
            assert!(steps_until(&mut man, 1.5, |_| spot, hanging).is_some(), "misses a still mouse at {spot:?}");
        }
        for (x, y) in [(100.0, 610.0), (960.0, 800.0), (1900.0, 1100.0)] {
            let mut man = Stickman::new(SCREEN);
            let caught = steps_until(&mut man, 8.0, |_| V::new(x, y), |m| {
                assert!(m.state != State::ToEdge, "wall jump for {x} {y}");
                hanging(m)
            });
            assert!(caught.is_some());
        }
    }

    #[test]
    fn a_miss_ends_in_the_far_wall_and_a_stun() {
        for (x, y, moved) in [(700.0, 300.0, V::new(850.0, 560.0)), (60.0, 590.0, V::new(400.0, 30.0)), (1300.0, 20.0, V::new(1000.0, 300.0))] {
            let mut man = Stickman::new(SCREEN);
            let spot = V::new(x, y);
            let far = if x < 960.0 { SCREEN.x } else { 0.0 };
            steps_until(&mut man, 8.0, |_| spot, |m| m.state == State::Dive).unwrap();
            for next in [State::Miss, State::Splat, State::Drop, State::Stun, State::Run] {
                let found = steps_until(&mut man, 3.0, |_| moved, |m| m.state == next || hanging(m));
                assert!(found.is_some() && !hanging(&man), "no {next:?} after a miss at {spot:?}, but {:?}", man.state);
                if next == State::Splat {
                    assert!((man.joints[SKULL].x - far).abs() < HEAD + DIVE * DT, "hits the wall at {:?}", man.joints[SKULL]);
                }
            }
            assert!(steps_until(&mut man, 8.0, |_| moved, hanging).is_some(), "gives up");
        }
    }

    #[test]
    fn keeps_to_its_edge_when_the_mouse_crosses_the_middle() {
        for state in [State::ToEdge, State::Kick] {
            let mut man = Stickman::new(SCREEN);
            steps_until(&mut man, 8.0, |_| V::new(700.0, 300.0), |m| m.state == state).unwrap();
            steps_until(&mut man, 2.0, |_| V::new(1500.0, 300.0), hanging);
        }
    }

    #[test]
    fn stays_inside_its_window() {
        let mut man = Stickman::new(SCREEN);
        let mouse = |t: f32| V::new(900.0 + 400.0 * (t * 6.0).sin() * (t * 0.5).sin(), 500.0 + 300.0 * (t * 2.0).cos());
        steps_until(&mut man, 60.0, mouse, |m| {
            let middle = (m.joints[NECK] + m.joints[HIP]) * 0.5;
            let far = m.joints.iter().map(|&j| (j - middle).x.abs().max((j - middle).y.abs())).fold(0.0, f32::max);
            assert!(far < SIZE as f32 / 2.0 - HEAD - 2.0, "{far} from the middle, {:?}", m.state);
            false
        });
    }
}
