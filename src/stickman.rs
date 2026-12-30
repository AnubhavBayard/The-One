//! How the stickman moves and looks. Knows nothing about X11. Lengths are pixels, y points down.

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
const LEAP_FROM: f32 = 220.0; // how far to the side the mouse may be when it jumps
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

/// The pixels of the picture within `margin` of the box from a to b: index and middle of each.
fn around(a: V, b: V, margin: f32) -> impl Iterator<Item = (usize, V)> {
    let range = |a: f32, b: f32| (a.min(b) - margin).max(0.0) as usize..((a.max(b) + margin).max(0.0) as usize + 1).min(SIZE);
    let columns = range(a.x, b.x);
    range(a.y, b.y)
        .flat_map(move |y| columns.clone().map(move |x| (y * SIZE + x, V::new(x as f32 + 0.5, y as f32 + 0.5))))
}

impl Stickman {
    pub fn new(screen: V) -> Stickman {
        let start = [V::new(-40.0, screen.y - 25.0); JOINTS];
        Stickman {
            screen,
            state: State::Run,
            clock: 0.0,
            dazed: 0.0,
            rush: 0.0,
            strain: 0.0,
            still: 0,
            stride: 0.0,
            facing: 1.0,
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

    /// Running, crouching and flying: the hip moves, the limbs follow a pose around it.
    fn move_free(&mut self, hold: V) {
        let (hip, neck, floor) = (self.joints[HIP], self.joints[NECK], self.floor());
        let dx = hold.x - hip.x;
        let mut to = hip;
        match self.state {
            State::Run => {
                let wanted = (dx * 5.0).clamp(-RUN, RUN);
                self.speed.x += (wanted - self.speed.x).clamp(-3500.0 * DT, 3500.0 * DT);
                self.speed.y = 0.0;
                self.stride += (self.speed.x.abs() * PI / 26.0).min(24.0) * DT;
                to.y += (floor - 25.0 - self.stride.sin().abs() * 2.0 - hip.y) * 0.25;
                if dx.abs() < LEAP_FROM && self.dazed == 0.0 {
                    self.enter(State::Crouch);
                }
            }
            State::Crouch => {
                self.speed.x *= 0.96;
                to.y += (floor - 13.0 - hip.y) * 0.25;
                if self.clock > 0.16 {
                    let height = (neck.y - hold.y - ARM).max(30.0);
                    self.speed = V::new(0.0, -(2.0 * GRAVITY * height).sqrt());
                    self.speed.x = dx * GRAVITY / -self.speed.y;
                    self.enter(State::Air);
                }
            }
            State::Air => {
                self.speed.y += GRAVITY * DT;
                if self.dazed == 0.0 {
                    let left = (-self.speed.y / GRAVITY).max(0.1);
                    self.speed.x += (dx / left - self.speed.x).clamp(-2500.0 * DT, 2500.0 * DT);
                }
                if self.speed.y > 0.0 && hip.y > floor - 25.0 {
                    self.speed = V::new(self.speed.x * 0.3, 0.0);
                    self.dazed = 0.35;
                    self.enter(State::Run);
                }
            }
            State::Hang => unreachable!(),
        }
        if self.speed.x.abs() > 20.0 {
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
            _ => 0.12,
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
                _ if self.dazed > 0.0 => {
                    let wave = (self.clock * 28.0 + s as f32 * 2.0).sin() * 7.0;
                    (V::new(side * 11.0, 19.0 - wave), p[NECK] + V::new(side * 18.0, -10.0 + wave))
                }
                _ => {
                    let aim = (hold - p[NECK]).unit() * (2.0 * ARM - 1.0);
                    let tuck = if self.speed.y < 0.0 { 24.0 } else { 17.0 };
                    (V::new(-7.0 * f + side * 5.0, tuck + side * 2.0), p[NECK] + aim + V::new(side * 3.0, 0.0))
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
            let d = b - a;
            for (i, p) in around(a, b, THICK + OUTLINE + 1.0) {
                let along = p - a;
                let t = ((along.x * d.x + along.y * d.y) / (d.x * d.x + d.y * d.y).max(0.001)).clamp(0.0, 1.0);
                to_body[i] = to_body[i].min((along - d * t).len() - THICK);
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
        for (i, p) in around(head, head, HEAD + OUTLINE + 1.0) {
            let to_head = (p - head).len() - HEAD;
            let mut shade = DARK + (LIGHT - DARK) * cover(to_body[i]);
            shade += (DARK - shade) * cover(to_head - OUTLINE);
            shade += (LIGHT - shade) * cover(to_head);
            for side in SIDES {
                shade += (DARK - shade) * cover((p - head - look - V::new(side * 2.7, 0.0)).len() - 1.2);
            }
            put(i, shade, cover(to_head.min(to_body[i]) - OUTLINE));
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
            man.step(mouse(t));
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
