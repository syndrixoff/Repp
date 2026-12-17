//! Upper-body movements. `a` is the effort (0 start, 1 peak), `t` the position in the cycle (0..1).
use super::base::*;
use super::gear::*;
use super::rig::*;
use min_engine::render_3d::{v3, Xf, M3, V3};

const WIDE: f32 = 13.0;

/// Posture for standing or seated arm work.
fn post(r: &mut Rig, o: &O) {
    if o.seated {
        let z = r.seat_z() + 0.06;
        r.sit(z, 0.0);
        if o.inc > 0.0 {
            r.machine_seat(90.0 - o.inc, o.g == G::Machine);
        } else if o.g == G::Machine {
            r.machine_seat(4.0, true);
        } else {
            r.seat_bench(z - 0.10);
        }
    } else {
        r.stand(0.135, 10.0);
    }
}

// ---------------------------------------------------------------- arms
/// k: 0 standing/seated, 1 preacher, 2 spider (chest on incline), 3 concentration, 4 drag, 5 bayesian (cable behind),
/// 6 overhead cable, 7 incline bench, 8 lying, 9 cross body, 10 waiter, 11 rope
pub fn curl(r: &mut Rig, o: &O, a: f32, t: f32) {
    match o.k {
        1 => {
            let z = r.seat_z() + 0.04;
            r.sit(z, 10.0);
            r.stool(z - 0.10);
            let m = M3::rot(V3::X, 48.0);
            let c = r.chest() + v3(0.0, -0.30, -0.17);
            r.pad(c, m, v3(0.28, 0.035, 0.17));
            r.post(v3(0.0, c.y + 0.02, 0.0), c + v3(0.0, 0.02, -0.08));
            r.prop.rod(v3(-0.25, c.y + 0.02, 0.025), v3(0.25, c.y + 0.02, 0.025), 0.028, FRAME);
        }
        2 => {
            r.body(50.0, 0.0, 0.0, 0.0, -15.0);
            r.hips_at(v3(0.0, 0.0, 0.80));
            for x in LR {
                r.plant(x, 0.2, -0.28, 0.0, 6.0, 30.0);
            }
            chest_pad(r, 50.0);
        }
        3 => {
            let z = r.seat_z() + 0.05;
            r.sit(z, 34.0);
            for x in LR {
                r.plant(x, 0.30, r.thigh * 0.8, 0.0, 22.0, 0.0);
            }
            r.seat_bench(z - 0.10);
        }
        7 => {
            r.supine(r.seat_z() + 0.08, 55.0, r.thigh + 0.04);
            let h = r.hips();
            r.bench(h, 55.0);
        }
        8 => {
            r.supine(0.44 + r.lie, 0.0, 0.34);
            let h = r.hips();
            r.bench(h, 0.0);
        }
        _ => post(r, o),
    }
    for &x in o.sides() {
        let a = o.eff(x, a, t);
        let top = if o.g == G::Bb || o.g == G::Ez { 118.0 } else { 126.0 };
        let el = 8.0 + top * a;
        let sup = if o.sup > 60.0 && matches!(o.g, G::Db) && o.k != 8 { mix(40.0, 86.0, (a * 2.2).min(1.0)) } else { o.sup };
        let s = Hand::Sup(sup);
        let (fr, e, az, el, pole) = match o.k {
            1 => (M3::ID, 50.0, 90.0, 14.0 + 112.0 * a, v3(-0.02, -0.4, 1.0)),
            2 => (M3::ID, 6.0, 90.0, 8.0 + 122.0 * a, v3(0.0, -1.0, 0.1)),
            3 => (M3::ID, 16.0, 120.0, 12.0 + 118.0 * a, v3(-1.0, -0.5, 0.2)),
            4 => (M3::ID, 12.0 + 38.0 * a, -62.0, 12.0 + 108.0 * a, v3(0.0, -1.0, 0.2)),
            5 => (M3::ID, 30.0, -80.0, 10.0 + 112.0 * a, v3(0.0, -1.0, 0.2)),
            6 => (M3::ID, 92.0, 6.0, 12.0 + 112.0 * a, v3(-0.1, -0.05, 1.0)),
            7 | 8 => (M3::ID, 8.0, 10.0, 8.0 + 118.0 * a, v3(0.0, -1.0, 0.1)),
            9 => (M3::ID, WIDE, 34.0, 8.0 + 112.0 * a, v3(-0.75, -1.0, 0.0)),
            _ => (M3::ID, WIDE, mix(22.0, 36.0, a), el, v3(0.10 * (1.0 - a), -1.0, 0.0)),
        };
        r.arm(fr, x, e, az, el, pole, s);
        r.close(x, if matches!(o.g, G::Bb | G::Ez | G::Cable | G::Trx) { 0.0145 } else { 0.0175 });
        if o.g == G::None {
            r.close(x, 0.009);
        }
    }
    match o.k {
        3 => {
            let x = if o.side == 1 { R } else { L };
            let w = r.knee(x) + v3(0.0, 0.02, 0.10);
            r.reach(x, w, v3(sg(x), 0.6, 0.2), Hand::Sup(-70.0), 0.0, 0.0, 0.0);
        }
        _ => r.idle(o, false),
    }
    load(r, o, if o.k == 5 { v3(0.0, 1.0, 0.25) } else if o.k == 6 { v3(1.15, 0.0, 1.85) } else { v3(0.0, -0.75, 0.12) }, o.k == 10);
    if o.g == G::Machine {
        // curl machine: handles on arms that turn at the elbows
        for x in LR {
            let h = r.stub(x, 0.0145);
            let e = r.elbow(x) + V3::X * (sg(x) * 0.11);
            r.lever(e, v3(e.x, h.y, h.z));
            r.prop.rod(v3(e.x, h.y, h.z), h, 0.016, STEEL);
        }
        let y = r.elbow(L).y - 0.62;
        r.stack(y);
    }
}

/// Implement and cable for arm work; `from` is where the cable starts, relative to the feet.
pub fn load(r: &mut Rig, o: &O, from: V3, goblet: bool) {
    r.solve();
    let base = v3(0.0, r.hips().y, 0.0);
    match o.g {
        G::Bb | G::Ez | G::Plate if o.side == 0 || o.side == 3 => {
            if o.g == G::Plate {
                let c = r.handle(L, 0.0175).0.lerp(r.handle(R, 0.0175).0, 0.5);
                let ax = (r.handle(L, 0.0175).0 - r.handle(R, 0.0175).0).cross(r.trunk * V3::Z).unit();
                r.plate(c, ax, 0.19);
            } else {
                r.bar_in_hands(0.0145, if o.g == G::Ez { 1.25 } else { 1.9 }, if o.g == G::Ez { 0.15 } else { PLATE });
            }
        }
        G::Cable | G::Band => {
            let two = o.sides().len() == 2;
            let mut ends = Vec::new();
            for &x in o.sides() {
                ends.push(if o.k == 11 || !two || from.x != 0.0 || o.g == G::Band { r.stub(x, 0.0145) } else { r.handle(x, 0.0145).0 });
            }
            if o.g == G::Band {
                let f = if from.z < 0.4 && from.y.abs() < 0.95 { v3(0.0, -(r.ball_fwd() - 0.06), 0.015) } else { base + from };
                if two {
                    r.band(&[ends[0], f, ends[1]]);
                } else {
                    r.band(&[ends[0], f]);
                }
            } else if two && from.x == 0.0 {
                let c = ends[0].lerp(ends[1], 0.5);
                if o.k != 11 {
                    r.prop.rod(ends[0] + (ends[0] - c) * 0.35, ends[1] + (ends[1] - c) * 0.35, 0.0145, STEEL);
                }
                let p = base + from;
                let j = c + (p - c).unit() * if o.k == 11 { 0.16 } else { 0.07 };
                for (&x, e) in LR.iter().zip(&ends) {
                    if o.k == 11 {
                        // thick rope with a knob below each hand
                        let (_, ax, _) = r.handle(x, 0.0145);
                        let ax = if ax.dot(j - *e) > 0.0 { ax } else { ax * -1.0 };
                        r.prop.tube(&[(*e - ax * 0.075, 0.0135), (*e + ax * 0.05, 0.0135), (j, 0.012)], 8, ROPE);
                        r.ball_at(*e - ax * 0.085, 0.024, ROPE);
                    } else {
                        r.strap(*e, j);
                    }
                }
                r.pulley(j, p);
            } else {
                for (&x, e) in o.sides().iter().zip(&ends) {
                    let p = base + v3(sg(x) * from.x, from.y, from.z);
                    let j = *e + (p - *e).unit() * 0.10;
                    r.strap(*e, j);
                    r.pulley(j, p);
                }
            }
        }
        G::Trx => {}
        _ if goblet => {
            let (p, q) = (r.handle(L, 0.0175).0, r.handle(R, 0.0175).0);
            r.gear.push((if o.g == G::Kb { "kettlebell" } else { "dumbbell" }, Xf::new(if o.g == G::Kb { M3::ID } else { M3::rot(V3::Y, 90.0) }, p.lerp(q, 0.5) + v3(0.0, 0.0, -0.06))));
        }
        _ => {
            for &x in o.sides() {
                r.item(x, o);
            }
        }
    }
}

/// Forearm work, sitting with the forearms on the thighs. k: 0 flexion, 1 extension, 2 turning the palm, 3 side to side
pub fn wrist(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let z = r.seat_z() + 0.05;
    r.sit(z, 30.0);
    r.seat_bench(z - 0.10);
    for &x in o.sides() {
        let k = r.knee(x);
        let w = k + v3(0.0, -0.045, 0.095);
        let sup = match o.k {
            0 => 90.0,
            1 => -90.0,
            2 => mix(80.0, -70.0, a),
            _ => 0.0,
        };
        let c = match o.k {
            0 => mix(-38.0, 45.0, a),
            1 => mix(45.0, -42.0, a),
            _ => 0.0,
        };
        r.reach(x, w, v3(sg(x) * 0.5, 1.0, 0.1), Hand::Sup(sup), 0.0, 6.0, c);
        r.close(x, if o.g == G::None { 0.0175 } else { 0.0145 });
        if o.g == G::None && o.k == 2 {
            r.solve();
            let (c, a, _) = r.handle(x, 0.0175);
            r.place("flexbar", c, M3(a, a.cross(V3::Y).cross(a).unit(), a.cross(V3::Y).unit()), v3(0.30, 0.0175, 0.0175));
        }
    }
    r.idle(o, false);
    load(r, o, v3(0.0, -0.9, 0.1), false);
}

/// Wrist roller: arms held out, the hands roll the bar in turn and wind the weight up.
pub fn wrist_roller(r: &mut Rig, _o: &O, a: f32, t: f32) {
    r.stand(0.15, 8.0);
    let turns = (t * 6.0).fract();
    for x in LR {
        let s = r.shoulder(x);
        let c = if (x == L) == (turns < 0.5) { ((turns * 2.0).fract() * std::f32::consts::PI).sin() * 26.0 } else { 0.0 };
        let p = v3(sg(x) * 0.13, s.y - r.arm_len() * 0.86, s.z - 0.10);
        r.hold_c(x, p, V3::X * -sg(x), 0.0175, v3(sg(x) * 0.5, 0.2, -1.0), 0.0, 0.0, c);
    }
    r.solve();
    let c = r.handle(L, 0.0175).0.lerp(r.handle(R, 0.0175).0, 0.5);
    r.prop.rod(c - V3::X * 0.26, c + V3::X * 0.26, 0.0175, WOOD);
    let w = v3(c.x, c.y - 0.02, mix(0.35, c.z - 0.30, a));
    r.prop.tube(&[(c, 0.005), (w, 0.005)], 6, ROPE);
    r.plate(w - V3::Z * 0.12, V3::X, 0.12);
}

/// Static grip work: k 0 hold at the sides, 1 pinch plates, 2 squeeze a gripper
pub fn grip_hold(r: &mut Rig, o: &O, a: f32, _t: f32) {
    r.stand(0.13, 8.0);
    if o.k == 2 {
        for &x in o.sides() {
            r.arm(M3::ID, x, 14.0, 60.0, 88.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
            r.close(x, mix(0.030, 0.009, a));
            r.solve();
            let (c, ax, n) = r.handle(x, 0.0175);
            let j = c + ax * 0.06;
            // the spring sits above the fist, the two grips close as the hand closes
            r.place("gripper", j - ax * 0.03 + n * 0.006, M3(n, ax, n.cross(ax)), v3(mix(0.17, 0.10, a), 0.16, 0.16));
        }
        r.idle(o, false);
    } else {
        r.hang_load(o);
    }
}

/// Triceps. k: 0 overhead, 1 pushdown, 2 kickback, 3 skullcrusher, 4 lying on the floor, 5 Tate press, 6 machine, 7 cross-body cable
pub fn triceps(r: &mut Rig, o: &O, a: f32, t: f32) {
    let bar = matches!(o.g, G::Bb | G::Ez);
    match o.k {
        2 => r.hinge(58.0, 22.0, 0.14),
        3 | 5 => {
            r.supine(0.44 + r.lie, o.inc, 0.34);
            let h = r.hips();
            r.bench(h, o.inc);
        }
        4 => r.on_floor(0.50),
        6 => post(r, &O { seated: true, g: G::Machine, ..*o }),
        1 | 7 => {
            r.body(8.0, 0.0, 0.0, 0.0, -4.0);
            r.legs_under(0.12, 8.0, 10.0);
        }
        _ => post(r, o),
    }
    if o.k == 0 && !bar && o.side == 0 && matches!(o.g, G::Db | G::Kb | G::Plate) {
        // one weight in both hands behind the head
        for x in LR {
            r.arm(M3::ID, x, 166.0, 70.0, 112.0 - 102.0 * a, v3(-0.28, 1.0, 0.0), Hand::Sup(60.0));
            r.close(x, 0.025);
        }
        r.solve();
        let c = r.handle(L, 0.025).0.lerp(r.handle(R, 0.025).0, 0.5);
        let f = (r.wrist(L).lerp(r.wrist(R), 0.5) - r.elbow(L).lerp(r.elbow(R), 0.5)).unit();
        match o.g {
            G::Plate => r.plate(c, V3::X.cross(f), 0.17),
            G::Kb => r.gear.push(("kettlebell", Xf::new(M3::frame(-DN, V3::X), c))),
            _ => r.gear.push(("dumbbell", Xf::new(M3(f, f.cross(V3::X).unit(), V3::X), c - V3::Z * 0.06))),
        }
        return;
    }
    for &x in o.sides() {
        let a = o.eff(x, a, t);
        let n = Hand::Sup(if bar { -70.0 } else if o.k == 1 && o.sup == 90.0 { -80.0 } else { o.sup.clamp(-85.0, 85.0) });
        match o.k {
            1 => r.arm(M3::ID, x, 12.0, 60.0, 104.0 - 98.0 * a, v3(-0.1, -1.0, 0.0), n),
            2 => {
                let f = r.trunk;
                r.arm(f, x, 10.0, -90.0, 92.0 - 84.0 * a, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
            }
            3 | 4 => r.arm(M3::ID, x, 180.0 - 8.0, -90.0, 106.0 - 98.0 * a, v3(-0.06, 1.0, 0.0), n),
            5 => r.arm(M3::ID, x, mix(128.0, 172.0, a), 10.0, 118.0 * (1.0 - a) + 8.0, v3(-1.0, 0.0, -0.3), Hand::Sup(-80.0)),
            6 => r.arm(M3::ID, x, 22.0, -60.0, 96.0 - 84.0 * a, v3(0.0, -1.0, 0.0), Hand::Sup(0.0)),
            7 => r.arm(M3::ID, x, 62.0, 60.0, 112.0 - 102.0 * a, v3(-1.0, -0.2, 0.2), Hand::Sup(0.0)),
            _ => r.arm(M3::ID, x, 166.0, 60.0, 112.0 - 102.0 * a, v3(-0.15, 1.0, 0.0), n),
        }
        r.close(x, if matches!(o.g, G::Db | G::Kb) { 0.0175 } else { 0.0145 });
    }
    if o.k == 2 && o.side != 0 {
        let x = if o.side == 1 { R } else { L };
        let w = r.knee(x) + v3(0.0, 0.05, 0.12);
        r.reach(x, w, v3(sg(x), 0.5, 0.2), Hand::Sup(-60.0), 0.0, 0.0, 0.0);
    } else {
        r.idle(o, false);
    }
    if o.k == 6 {
        for x in LR {
            let h = r.stub(x, 0.0145);
            let y = r.hips().y + 0.34;
            r.lever(v3(h.x, y, 0.95), h);
        }
        return;
    }
    let from = match o.k {
        1 => v3(0.0, -0.62, 2.05),
        2 => v3(0.0, -0.9, 0.55),
        3 | 4 => v3(0.0, 1.35, 0.25),
        7 => v3(-0.95, -0.12, 1.75),
        _ => v3(0.0, 0.85, if o.k == 0 { 0.9 } else { 0.2 }),
    };
    let rope = o.k == 1 && o.g == G::Cable && o.side == 0 && o.sup == 0.0;
    load(r, &if rope { O { k: 11, ..*o } } else { *o }, from, false);
}

// ---------------------------------------------------------------- shoulders
/// Overhead press. k: 0 normal, 1 behind the neck, 2 Arnold, 3 leg drive, 4 split jerk, 5 landmine, 6 Z/Cuban style, 7 kneeling
pub fn press(r: &mut Rig, o: &O, a: f32, t: f32) {
    if o.k == 3 {
        let dip = (1.0 - ((t - 0.10) / 0.09).abs()).max(0.0);
        r.squat(dip * 0.24, 2.0, 0.15, 10.0, 0.0, 0.0);
    } else if o.k == 4 {
        let s = ease((t - 0.12) / 0.14) * (1.0 - ease((t - 0.62) / 0.2));
        if s < 0.02 {
            r.stand(0.14, 8.0);
        } else {
            r.split(L, 0.26 * s, 0.62 * s, 0.0, 0.0);
        }
    } else if o.k == 5 {
        r.body(12.0, 0.0, 0.0, 0.0, -8.0);
        r.legs_under(0.16, 8.0, 12.0);
    } else if o.k == 7 {
        r.kneel(Some(L), 0.0);
    } else {
        post(r, o);
        if o.inc > 0.0 && o.g != G::Machine {
            // an upright bench
        }
    }
    let k = |x: usize| if o.k == 3 || o.k == 4 { ease((t - 0.13) / 0.16) * (1.0 - ease((t - 0.66) / 0.22)) } else { o.eff(x, a, t) };
    match o.g {
        G::Bb | G::Ez | G::Smith if o.side == 0 => {
            r.bar_press(o, k(L), o.k == 1, if o.k == 1 { 1.35 } else { o.w });
            if o.g == G::Smith {
                let y = r.handle(L, 0.0145).0.y;
                r.smith_rails(y);
            }
        }
        G::Landmine => {
            for &x in o.sides() {
                let a = k(x);
                let lo = r.at_chest(x, if o.side == 0 { 0.03 } else { 0.10 }, r.front + 0.10, -0.06);
                let hi = r.at_chest(x, if o.side == 0 { 0.03 } else { 0.06 }, 0.50, 0.30);
                r.hold(x, lo.lerp(hi, a), v3(-sg(x) * 0.3, 0.6, 0.8), 0.025, r.dir(x, 0.5, 0.1, -1.0), 4.0 * a, 12.0 * a);
            }
            r.idle(o, false);
            r.solve();
            let x = o.sides()[0];
            let h = if o.side == 0 { r.handle(L, 0.025).0.lerp(r.handle(R, 0.025).0, 0.5) } else { r.handle(x, 0.025).0 };
            landmine(r, h);
        }
        G::Machine => {
            for &x in o.sides() {
                let a = k(x);
                let s = r.shoulder(x);
                let lo = v3(sg(x) * 0.27, s.y - 0.05, s.z + 0.04);
                let hi = v3(sg(x) * 0.22, s.y - 0.04, s.z + r.arm_len() * 0.96);
                r.hold(x, lo.lerp(hi, a), v3(-sg(x), -0.1, 0.0), 0.0145, r.dir(x, 0.7, 0.3, -1.0), 6.0 * a, 0.0);
                let h = r.stub(x, 0.0145);
                let y = r.hips().y + 0.52;
                r.lever(v3(sg(x) * 0.27, y, 1.12), h + v3(sg(x) * 0.07, 0.0, 0.0));
            }
            r.idle(o, false);
        }
        _ => {
            for &x in o.sides() {
                let a = k(x);
                let s = r.shoulder(x);
                let (lo, ax0) = if o.k == 2 { (r.at_chest(x, 0.12, r.front + 0.14, 0.03), v3(sg(x), 0.0, 0.0)) } else { (v3(s.x + sg(x) * 0.15, s.y - 0.035, s.z + 0.135), v3(-sg(x), -0.25, 0.0)) };
                let hi = v3(s.x * 0.72, s.y - 0.005, s.z + r.arm_len() * 0.98);
                let mut p = lo.lerp(hi, a);
                let open = (a * std::f32::consts::PI).sin();
                p.x += sg(x) * open * if o.k == 2 { 0.15 } else { 0.04 };
                let ax = if o.k == 2 { M3::rot(V3::Z, sg(x) * 180.0 * (a * 1.4).min(1.0)) * ax0 } else if o.sup.abs() < 30.0 { v3(0.0, 1.0, 0.1) } else { ax0 };
                r.hold(x, p, ax, 0.0175, r.dir(x, if o.k == 2 { mix(0.1, 1.0, open) } else { 0.8 }, if o.k == 2 { mix(0.8, 0.2, a) } else { 0.25 }, -1.0), 7.0 * a, 0.0);
                if o.g == G::Kb {
                    if o.sup == 1.0 {
                        r.in_hand(x, "kettlebell", 0.0175, V3::Z);
                    } else {
                        r.in_hand(x, "kettlebell", 0.0175, v3(sg(x) * 0.4, 1.0, -0.3));
                    }
                } else if o.g == G::Band {
                    let h = r.stub(x, 0.0145);
                    r.band(&[h, r.elbow(x) + v3(0.0, 0.06, -0.06), v3(h.x * 0.5, -(r.ball_fwd() - 0.06), 0.015)]);
                } else if o.g == G::Plate {
                    // drawn below
                } else if o.g != G::None {
                    r.item(x, o);
                } else {
                    r.close(x, 0.009);
                }
            }
            if o.g == G::Plate {
                let (p, q) = (r.handle(L, 0.0175).0, r.handle(R, 0.0175).0);
                r.plate(p.lerp(q, 0.5), V3::Y, 0.19);
            }
            r.idle(o, o.side != 0 && !o.seated);
        }
    }
}
/// Bar pivoting on the floor in front, its free end at `h`.
pub fn landmine(r: &mut Rig, h: V3) {
    let p = v3(0.0, h.y - (2.1f32.powi(2) - h.z * h.z).max(0.2).sqrt(), 0.05);
    let d = (h - p - V3::Z * 0.045).unit();
    r.prop.tube(&[(p, 0.014), (p + d * 1.72, 0.014), (p + d * 1.73, 0.025), (h + d * 0.08, 0.025)], 10, STEEL);
    r.plate(p + d * 1.80, d, 0.17);
    r.gear.push(("landmine", Xf::new(M3::ID, v3(p.x, p.y, 0.0))));
    // the tube of the model points half way up along +y
    let (sx, k) = (V3::X.off(d).unit(), std::f32::consts::FRAC_1_SQRT_2);
    let e = sx.cross(d);
    r.gear.push(("landmine_arm", Xf::new(M3(sx, (d - e) * k, (d + e) * k), p + V3::Z * 0.045)));
    r.load.push((h, 0.1));
}

/// Raises. `k`: 0 side, 1 front, 2 scaption/Y, 3 side then front, 4 leaning away, 5 lying on the side, 6 machine side raise
pub fn raise(r: &mut Rig, o: &O, a: f32, t: f32) {
    match o.k {
        4 => {
            r.body(0.0, 0.0, if o.side == 1 { 16.0 } else { -16.0 }, 0.0, 0.0);
            r.legs_under(0.1, 6.0, 5.0);
        }
        5 => r.side_lying(if o.side == 1 { R } else { L }),
        6 => post(r, &O { seated: true, g: G::Machine, ..*o }),
        _ => post(r, o),
    }
    let bar = matches!(o.g, G::Bb | G::Ez | G::Plate) && o.side == 0;
    for &x in o.sides() {
        let a = o.eff(x, a, t);
        if bar {
            let s = r.shoulder(x);
            let l = r.arm_len() * 0.97;
            let an = mix(16.0, if o.sup == 2.0 { 165.0 } else { 88.0 }, a).to_radians();
            let w = if o.g == G::Plate { 0.17 } else { 0.21 };
            let c = v3(sg(x) * w, s.y - l * an.sin(), s.z - l * an.cos());
            let ax = if o.g == G::Plate { v3(0.0, -an.cos() * 0.3, 1.0) } else { V3::X * -sg(x) };
            r.hold(x, c, ax, 0.0145, v3(sg(x), 0.4, -0.3), 0.0, 4.0 * a);
            continue;
        }
        let peak = if o.k == 2 { 150.0 } else { 88.0 };
        let (e, az, sup) = match o.k {
            1 => (mix(8.0, if o.sup == 2.0 { 165.0 } else { 86.0 }, a), mix(30.0, 88.0, (a * 2.0).min(1.0)), -70.0),
            2 => (mix(10.0, peak, a), 55.0, 0.0),
            3 => {
                let side = t < 0.5;
                let p = if side { t * 2.0 } else { t * 2.0 - 1.0 };
                let b = ease(p * 2.6) * (1.0 - ease((p - 0.5) * 2.2));
                (mix(10.0, 86.0, b), if side { 14.0 } else { 88.0 }, -60.0)
            }
            5 => (mix(4.0, 74.0, a), 8.0, -60.0),
            6 => (mix(14.0, 86.0, a), 12.0, -60.0),
            _ => (mix(WIDE - 2.0, peak, a), 18.0, -64.0),
        };
        let fr = if o.k == 5 || o.k == 4 { r.trunk } else { M3::ID };
        r.arm(fr, x, e, az, if o.k == 6 { 80.0 } else { 14.0 }, if o.k == 6 { v3(0.0, -1.0, 0.0) } else { v3(0.0, -1.0, 0.15) }, Hand::Sup(if o.k == 6 { 0.0 } else { sup }));
        r.close(x, 0.0175);
    }
    if o.k == 4 {
        let x = if o.side == 1 { R } else { L };
        let h = r.shoulder(x) + v3(sg(x) * 0.42, 0.0, -0.10);
        r.hold(x, h, V3::Z, 0.025, v3(0.0, 1.0, -0.5), 0.0, 0.0);
        r.prop.rod(v3(h.x, h.y, 0.0), v3(h.x, h.y, 2.0), 0.025, FRAME);
    } else if o.k == 5 {
        let x = if o.side == 1 { R } else { L };
        super::lower::pillow(r, x);
    } else {
        r.idle(o, o.g == G::Cable);
    }
    match o.g {
        G::Machine => {
            for x in LR {
                let e = r.elbow(x).lerp(r.shoulder(x), 0.18);
                let out = r.dir(x, 1.0, 0.0, 0.0);
                r.roller(e + out * 0.085, r.trunk * V3::Y, 0.07, 0.045);
                let y = r.hips().y + 0.30;
                r.lever(v3(r.shoulder(x).x, y, r.shoulder(x).z), e + out * 0.085 + v3(0.0, 0.10, 0.0));
            }
        }
        G::Cable if o.k != 1 && o.side != 0 => {
            let x = o.sides()[0];
            let h = r.stub(x, 0.0145);
            let y = if o.sup == 3.0 { 0.22 } else { -0.16 };
            r.pulley(h, v3(-sg(x) * 0.62, r.hips().y + y, 0.16));
        }
        _ => load(r, o, v3(0.0, if o.k == 1 { 0.8 } else { -0.1 }, 0.14), false),
    }
}

/// Rear delts. k: 0 bent over, 1 chest on incline, 2 standing cables/band, 3 machine, 4 W/Y/T on incline
pub fn rear_fly(r: &mut Rig, o: &O, a: f32, t: f32) {
    match o.k {
        0 => r.hinge(72.0, 20.0, 0.14),
        1 | 4 => {
            r.body(58.0, 0.0, 0.0, 0.0, -18.0);
            r.hips_at(v3(0.0, 0.0, 0.74));
            for x in LR {
                r.plant(x, 0.2, -0.36, 0.0, 6.0, 34.0);
            }
            chest_pad(r, 58.0);
        }
        3 => {
            let z = r.seat_z() + 0.05;
            r.sit(z, 4.0);
            let c = r.chest() + v3(0.0, -r.front - 0.045, -0.16);
            r.pad(c, M3::rot(V3::X, 4.0), v3(0.13, 0.035, 0.20));
            r.post(v3(0.0, c.y - 0.06, 0.0), c + v3(0.0, -0.04, 0.0));
            r.stool(z - 0.10);
        }
        _ => r.stand(0.14, 8.0),
    }
    for &x in o.sides() {
        let a = o.eff(x, a, t);
        let f = r.trunk;
        match o.k {
            0 => r.arm(M3::ID, x, mix(6.0, 78.0, a), 12.0, 18.0, v3(-0.6, -0.2, -0.6), Hand::Sup(-10.0)),
            1 => r.arm(M3::ID, x, mix(6.0, 80.0, a), 10.0, 18.0, v3(-0.6, -0.3, -0.6), Hand::Sup(-10.0)),
            4 => r.arm(f, x, mix(70.0, 150.0, if o.sup == 5.0 { 0.2 } else { 1.0 }), mix(80.0, 30.0, a), 10.0, v3(0.0, -1.0, 0.2), Hand::Sup(0.0)),
            _ => r.arm(f, x, 86.0, mix(94.0, 2.0, a), 14.0, v3(-0.8, -1.0, 0.0), Hand::Sup(if o.sup == 0.0 { 0.0 } else { -70.0 })),
        }
        r.close(x, if o.g == G::Db { 0.0175 } else { 0.0145 });
    }
    r.idle(o, o.k == 2);
    match o.g {
        G::Machine => {
            for &x in o.sides() {
                let h = r.stub(x, 0.0145);
                let s = v3(0.0, r.hips().y + 0.1, r.shoulder(x).z + 0.42);
                r.lever(s, v3(h.x, h.y, s.z));
                r.prop.rod(v3(h.x, h.y, s.z), h, 0.018, STEEL);
            }
            let y = r.chest().y - 0.75;
            r.stack(y);
        }
        G::Band => {
            let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
            r.band(&[p, q]);
        }
        G::Cable => {
            for &x in o.sides() {
                let h = r.stub(x, 0.0145);
                r.pulley(h, v3(-sg(x) * 0.80, r.chest().y - 0.35, if o.k == 0 { 0.2 } else { r.chest().z + 0.1 }));
            }
        }
        _ => load(r, o, v3(0.0, -1.0, 1.4), false),
    }
}
/// Incline pad under the chest of someone leaning on it face down.
pub fn chest_pad(r: &mut Rig, pitch: f32) {
    r.solve();
    let m = M3::rot(V3::X, pitch - 90.0);
    let c = r.hips().lerp(r.chest(), 0.55) + r.trunk * v3(0.0, -r.front - 0.04, 0.0);
    r.pad(c, m * M3::rot(V3::X, 90.0), v3(0.14, 0.032, 0.34));
    let y = c.y;
    r.post(v3(0.0, y + 0.05, 0.0), c + v3(0.0, 0.0, -0.05));
    r.prop.rod(v3(-0.24, y - 0.30, 0.03), v3(0.24, y - 0.30, 0.03), 0.028, FRAME);
    r.prop.rod(v3(0.0, y - 0.30, 0.03), v3(0.0, y + 0.40, 0.03), 0.03, FRAME);
    r.prop.rod(v3(-0.24, y + 0.40, 0.03), v3(0.24, y + 0.40, 0.03), 0.028, FRAME);
}

pub fn upright_row(r: &mut Rig, o: &O, a: f32, _t: f32) {
    r.stand(0.14, 8.0);
    for &x in o.sides() {
        let s = r.shoulder(x);
        let w = 0.17 * o.w;
        let lo = v3(sg(x) * w, s.y - r.front - 0.02, s.z - r.arm_len() * 0.965);
        let hi = v3(sg(x) * (w + 0.03), s.y - r.front - 0.07, s.z - 0.15);
        r.hold(x, lo.lerp(hi, a), V3::X * -sg(x), 0.0145, v3(sg(x), 0.15, 0.55 * a), 9.0 * a, 0.0);
    }
    r.idle(o, false);
    if o.g == G::Smith {
        r.bar_in_hands(0.0145, 2.0, PLATE);
        let y = r.handle(L, 0.0145).0.y;
        r.smith_rails(y);
    } else {
        load(r, o, v3(0.0, -0.45, 0.12), false);
    }
}

/// Shrugs. k: 0 standing, 1 behind the back, 2 chest on incline, 3 seated/machine
pub fn shrug(r: &mut Rig, o: &O, a: f32, _t: f32) {
    match o.k {
        2 => {
            r.body(55.0, 0.0, 0.0, 0.0, -18.0);
            r.hips_at(v3(0.0, 0.0, 0.76));
            for x in LR {
                r.plant(x, 0.2, -0.34, 0.0, 6.0, 32.0);
            }
            chest_pad(r, 55.0);
        }
        3 if o.g == G::Machine => return r.shrug_machine(a),
        3 => post(r, &O { seated: true, ..*o }),
        _ => r.stand(0.14, 8.0),
    }
    let l = r.arm_len() * 0.985;
    for &x in o.sides() {
        let s = r.shoulder(x);
        let bar = matches!(o.g, G::Bb | G::Ez | G::Smith);
        let lift = a * 0.062 * r.s();
        let (w, y) = if bar { (0.25, if o.k == 1 { r.hips().y + r.back + 0.03 } else if o.k == 2 { s.y } else { r.hips().y - r.front - 0.03 }) } else { (s.x.abs() + 0.06, s.y + 0.01) };
        let dz = (l * l - (w - s.x.abs()).powi(2) - (y - s.y).powi(2)).max(0.01).sqrt();
        let ax = if bar { V3::X * -sg(x) } else { FW };
        r.hold(x, v3(sg(x) * w, y, s.z - dz + lift), ax, 0.0145, v3(sg(x) * 0.4, 1.0, 0.0), 22.0 * a, if o.k == 2 { -8.0 * a } else { 0.0 });
    }
    r.idle(o, false);
    match o.g {
        G::Bb | G::Ez | G::Smith => {
            r.bar_in_hands(0.0145, if o.g == G::Ez { 1.25 } else { 2.0 }, PLATE);
            if o.g == G::Smith {
                let y = r.handle(L, 0.0145).0.y;
                r.smith_rails(y);
            }
        }
        G::Machine => {
            for x in LR {
                let h = r.stub(x, 0.0145);
                r.lever(v3(h.x, r.hips().y + 0.75, 0.70), h + v3(sg(x) * 0.07, 0.0, 0.0));
            }
        }
        _ => load(r, o, v3(0.0, -0.5, 0.12), false),
    }
}

/// k: 0 cable/band to the face, 1 bent over with dumbbells
pub fn face_pull(r: &mut Rig, o: &O, a: f32, _t: f32) {
    if o.k == 1 {
        r.hinge(65.0, 20.0, 0.14);
    } else if o.g == G::Trx {
        let lean = mix(-38.0, -18.0, a);
        trx_lean(r, lean, false);
    } else {
        r.body(-4.0, 0.0, 0.0, 0.0, 2.0);
        r.legs_under(0.16, 8.0, 14.0);
    }
    for x in LR {
        let far = r.at_chest(x, 0.07, r.arm_len() * 0.93, 0.02);
        let near = r.at_chest(x, 0.22, 0.14, 0.17);
        r.hold(x, far.lerp(near, a), r.dir(x, -0.35 - 0.3 * a, 0.0, 1.0 - 0.5 * a), 0.0145, r.dir(x, 1.0, -0.4, 0.15), 3.0 * a, 8.0 - 16.0 * a);
    }
    if o.g == G::Trx {
        trx_straps(r);
    } else {
        load(r, &O { k: 11, ..*o }, v3(0.0, -1.25, 1.62), false);
    }
}

/// Rotator cuff. k: 0 external standing, 1 internal standing, 2 external lying on the side, 3 external on the back/90 degrees, 4 sleeper stretch
pub fn rotate_shoulder(r: &mut Rig, o: &O, a: f32, _t: f32) {
    match o.k {
        2 | 4 => r.side_lying(if o.side == 1 { R } else { L }),
        3 => post(r, o),
        _ => r.stand(0.13, 8.0),
    }
    for &x in o.sides() {
        let f = r.trunk;
        match o.k {
            0 => {
                let d = M3::rot(V3::Z, sg(x) * mix(-62.0, 48.0, a)) * FW;
                r.arm(f, x, 8.0, 0.0, 90.0, v3(sg(x) * d.x, d.y, 0.0), Hand::Sup(0.0));
            }
            1 => {
                let d = M3::rot(V3::Z, sg(x) * mix(48.0, -62.0, a)) * FW;
                r.arm(f, x, 8.0, 0.0, 90.0, v3(sg(x) * d.x, d.y, 0.0), Hand::Sup(0.0));
            }
            2 => {
                let d = M3::rot(V3::Z, sg(x) * mix(-58.0, 50.0, a)) * FW;
                r.arm(f, x, 5.0, 0.0, 90.0, v3(sg(x) * d.x, d.y, 0.0), Hand::Sup(0.0));
            }
            _ => {
                let (s, c) = mix(-20.0, 88.0, a).to_radians().sin_cos();
                r.arm(f, x, 88.0, 8.0, 90.0, v3(0.0, -c, s), Hand::Sup(-80.0));
            }
        }
        r.close(x, 0.0175);
    }
    if o.k == 2 {
        let x = if o.side == 1 { R } else { L };
        super::lower::pillow(r, x);
    } else {
        r.idle(o, true);
    }
    if matches!(o.g, G::Cable | G::Band) && o.side != 0 {
        let x = o.sides()[0];
        let h = r.stub(x, 0.0145);
        let s = if o.k == 0 { -sg(x) } else { sg(x) };
        let p = v3(s * 0.85, h.y.min(r.chest().y - 0.1), h.z);
        if o.g == G::Cable {
            r.pulley(h, p);
        } else {
            r.band(&[h, p]);
            r.prop.rod(v3(p.x, p.y, 0.0), v3(p.x, p.y, 1.6), 0.025, FRAME);
        }
    } else if o.g == G::Band {
        let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
        r.band(&[p, q]);
    } else {
        load(r, o, v3(0.0, -0.8, 1.0), false);
    }
}

/// Circles round the head or body. k: 0 halo, 1 around the waist, 2 plate/arms around the world (lying), 3 arm circles, 4 pass-through with a stick
pub fn circle(r: &mut Rig, o: &O, _a: f32, t: f32) {
    let (s, c) = (t * std::f32::consts::TAU).sin_cos();
    match o.k {
        0 => {
            r.stand(0.15, 10.0);
            let p = r.head() + v3(s * 0.23, -c * 0.23 + 0.02, 0.02);
            for x in LR {
                r.hold(x, p + v3(sg(x) * 0.05, 0.0, 0.0), v3(0.0, 0.0, -1.0), 0.0175, r.dir(x, 1.0, 0.2, 0.1), 4.0, 0.0);
            }
            if o.g == G::Plate {
                r.plate(p, v3(s, -c, 0.0), 0.14);
            } else {
                r.gear.push(("kettlebell", Xf::new(M3::rot(V3::X, 180.0), p + v3(0.0, 0.0, -0.05))));
            }
        }
        1 => {
            r.stand(0.13, 8.0);
            let h = r.hips() + v3(0.0, 0.0, 0.02);
            let p = h + v3(s * 0.30, -c * 0.26, 0.0);
            let near = if s >= 0.0 { L } else { R };
            for x in LR {
                let q = if x == near || s.abs() < 0.25 { p + v3(sg(x) * 0.02, 0.0, 0.0) } else { h + v3(sg(x) * 0.27, -c * 0.20, 0.02) };
                r.hold(x, q, v3(c, s, 0.0) * if x == L { 1.0 } else { -1.0 }, 0.0175, v3(sg(x), 0.8, 0.3), 0.0, 0.0);
            }
            r.gear.push(("kettlebell", Xf::new(M3::rot(V3::Z, t * 360.0), p)));
        }
        2 => {
            r.supine(0.44 + r.lie, 0.0, 0.34);
            let h = r.hips();
            r.bench(h, 0.0);
            let e = mix(12.0, 168.0, 0.5 - 0.5 * c);
            for x in LR {
                let f = r.trunk;
                r.arm(f, x, e, 4.0, 14.0, v3(-0.2, -1.0, 0.0), Hand::Sup(90.0));
                r.close(x, 0.0175);
                r.item(x, o);
            }
        }
        4 => {
            r.stand(0.13, 8.0);
            let an = mix(20.0, 330.0, 0.5 - 0.5 * c);
            for x in LR {
                let f = M3::rot(V3::X, -an);
                r.arm(f, x, 30.0, 0.0, 2.0, v3(0.0, -1.0, 0.0), Hand::Sup(-80.0));
                r.close(x, 0.0145);
            }
            r.solve();
            let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
            r.prop.rod(p + (p - q).unit() * 0.1, q + (q - p).unit() * 0.1, 0.013, WOOD);
        }
        _ => {
            r.stand(0.13, 8.0);
            let dir = if o.sup < 0.0 { -1.0 } else { 1.0 };
            for x in LR {
                let (rad, e) = if o.inc > 0.0 { (o.inc, 86.0) } else { (20.0, 84.0) };
                let el = e + rad * c;
                let az = dir * rad * s;
                r.arm(M3::ID, x, el.clamp(2.0, 176.0), az, 4.0, v3(0.0, -1.0, 0.0), Hand::Sup(-70.0));
            }
        }
    }
}

/// Holding or carrying: k 0 overhead hold, 1 rack hold, 2 isometric curl, 3 goblet/front hold
pub fn hold(r: &mut Rig, o: &O, a: f32, _t: f32) {
    r.stand(0.14, 8.0);
    match o.k {
        0 if o.side == 0 && matches!(o.g, G::Bb | G::Ez) => r.bar_press(o, 1.0, false, o.w),
        0 => {
            for &x in o.sides() {
                r.overhead(x, o, 0.99 + 0.01 * a);
            }
            r.idle(o, true);
        }
        1 => {
            for &x in o.sides() {
                r.rack(x, o);
            }
            r.idle(o, true);
        }
        3 => r.goblet(o.g),
        _ => curl(r, &O { k: 0, ..*o }, 0.62 + 0.01 * a, 0.0),
    }
}

// ---------------------------------------------------------------- chest
/// Lying presses. k: 0 bench, 1 floor, 2 feet up, 3 squeeze (weights together), 4 guillotine/elbows wide, 5 JM
pub fn bench_press(r: &mut Rig, o: &O, a: f32, t: f32) {
    if o.k == 1 {
        r.on_floor(0.50);
    } else {
        r.supine(0.44 + r.lie, o.inc, if o.inc > 20.0 { 0.46 } else { 0.32 });
        if o.k == 2 {
            for x in LR {
                r.leg_fk(x, 88.0, 2.0, 0.0, 88.0, 15.0);
            }
        } else if o.inc < -5.0 {
            for x in LR {
                let w = r.hips() + r.pelvis * Rig::out(x, 0.14, 0.12, -0.46) + v3(0.0, -0.06, -0.10);
                r.leg_ik(x, w, v3(0.0, -0.5, 1.0), None);
            }
        }
        let h = r.hips();
        r.bench(h, o.inc);
    }
    let up = r.trunk * FW;
    let bar = matches!(o.g, G::Bb | G::Ez | G::Smith);
    let l = r.arm_len();
    for &x in o.sides() {
        let a = o.eff(x, a, t);
        let s = r.shoulder(x);
        let w = if bar { (r.sh_w + 0.115) * o.w } else { r.sh_w + 0.17 };
        let vert = if o.inc > 60.0 { up } else { V3::Z };
        let floor = if o.k == 1 { 0.10 } else { 0.0 };
        let down = if o.k == 5 { 0.04 } else if o.inc > 20.0 { -0.03 } else { -0.135 };
        let lo = r.chest() + r.trunk * Rig::out(x, w, r.front + 0.055 + floor, down) + if bar { V3::ZERO } else { V3::Z * -0.01 };
        let wt = if bar { w } else if o.k == 3 { 0.085 } else { r.sh_w * 0.72 };
        let hi = v3(sg(x) * wt, s.y, s.z) + vert * ((l * l - (wt - r.sh_w).powi(2)).sqrt() * 0.985);
        let lo = if o.k == 3 { v3(sg(x) * 0.085, lo.y, lo.z) } else { lo };
        let p = lo.lerp(hi, a) + v3(0.0, (a * std::f32::consts::PI).sin() * -0.015, 0.0);
        let neutral = o.sup.abs() < 30.0 || o.k == 3;
        let ax = if neutral { r.trunk * V3::Z } else { V3::X * (-sg(x) * if o.sup == 80.0 { -1.0 } else { 1.0 }) };
        let tuck = if neutral || o.w < 0.8 || o.sup == 80.0 { 0.35 } else { 0.95 };
        let rad = if o.g == G::Db || o.g == G::Kb { 0.0175 } else { 0.0145 };
        r.hold(x, p, ax, rad, r.trunk * Rig::out(x, tuck, -0.65, if o.k == 5 { 0.1 } else { -0.75 }), 0.0, 6.0 * a - 4.0);
    }
    r.idle(o, false);
    if o.side != 0 && o.side != 3 && !o.sides().is_empty() {
        let x = 1 - o.sides()[0];
        let f = r.trunk;
        r.arm(f, x, 38.0, 0.0, 60.0, v3(0.0, -1.0, 0.2), Hand::Sup(0.0));
    }
    match o.g {
        G::Kb => {
            for &x in o.sides() {
                r.in_hand(x, "kettlebell", 0.0175, v3(sg(x) * 0.5, 0.7, -0.5));
            }
        }
        G::Smith => {
            r.bar_in_hands(0.0145, 2.0, PLATE);
            let y = r.handle(L, 0.0145).0.y;
            r.smith_rails(y);
        }
        G::Plate => {
            let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
            r.plate(p.lerp(q, 0.5), up, 0.17);
        }
        _ => load(r, o, v3(0.0, 1.3, 0.4), false),
    }
}

/// Flyes lying on a bench (`k` 0), pec deck or seated machine (1), standing cables (2: `sup` -1 low to high, 0 level, 1 high to low), rings/TRX (3)
pub fn fly(r: &mut Rig, o: &O, a: f32, t: f32) {
    match o.k {
        0 => {
            r.supine(0.44 + r.lie, o.inc, if o.inc > 20.0 { 0.46 } else { 0.32 });
            if o.inc < -5.0 {
                for x in LR {
                    let w = r.hips() + r.pelvis * Rig::out(x, 0.14, 0.12, -0.46) + v3(0.0, -0.06, -0.10);
                    r.leg_ik(x, w, v3(0.0, -0.5, 1.0), None);
                }
            }
            let h = r.hips();
            r.bench(h, o.inc);
            for &x in o.sides() {
                let f = r.trunk;
                r.arm(f, x, 84.0, mix(2.0, 78.0, a), mix(34.0, 18.0, a), v3(-0.5, -1.0, 0.0), Hand::Sup(0.0));
                r.close(x, 0.0175);
            }
            r.idle(o, false);
            if o.g == G::Cable {
                for &x in o.sides() {
                    let h = r.stub(x, 0.0145);
                    r.pulley(h, v3(sg(x) * 1.15, h.y, 0.22));
                }
            } else {
                load(r, o, v3(0.0, 1.0, 0.2), false);
            }
        }
        1 => {
            let z = r.seat_z() + 0.06;
            r.sit(z, 0.0);
            r.machine_seat(2.0, true);
            for x in LR {
                let f = r.trunk;
                r.arm(f, x, 84.0, mix(-4.0, 72.0, a), 24.0, v3(-0.6, -1.0, 0.0), Hand::Sup(0.0));
                r.close(x, 0.0145);
                let h = r.stub(x, 0.0145);
                let piv = v3(sg(x) * 0.12, r.hips().y + 0.16, r.chest().z + 0.34);
                r.lever(piv, v3(h.x, h.y, piv.z));
                r.prop.rod(v3(h.x, h.y, piv.z), h, 0.018, STEEL);
            }
        }
        3 => {
            let sh = mix(0.10, 0.48, a);
            r.plank(sh + 0.05, 0.12, 0.0, 0.0);
            for x in LR {
                let s = r.shoulder(x);
                let l = r.arm_len() * 0.93;
                let dz = s.z - 0.17;
                let lat = (l * l - dz * dz).max(0.0).sqrt();
                r.hold(x, v3(s.x + sg(x) * lat, s.y, 0.17), V3::Y, 0.0145, v3(0.0, 0.3, 1.0), 0.0, 0.0);
            }
            trx_straps(r);
        }
        _ => {
            r.body(10.0, 0.0, 0.0, 0.0, -6.0);
            r.split(L, 0.12, 0.36, 10.0, 0.0);
            let (e0, e1, pz) = match o.sup as i32 {
                -1 => (28.0, 82.0, 0.25),
                1 => (100.0, 44.0, 2.05),
                _ => (84.0, 82.0, 1.35),
            };
            for &x in o.sides() {
                let a = o.eff(x, a, t);
                r.arm(M3::ID, x, mix(e0, e1, a), mix(-8.0, 82.0 + if o.side != 0 { 22.0 } else { 0.0 }, a), mix(26.0, 18.0, a), v3(-0.6, -1.0, 0.0), Hand::Sup(0.0));
                r.close(x, 0.0145);
                let h = r.stub(x, 0.0145);
                let p = v3(sg(x) * 1.20, r.chest().y + 0.28, pz);
                if o.g == G::Band {
                    r.band(&[h, p]);
                    r.post(v3(p.x, p.y, 0.0), p + V3::Z * 0.35);
                } else {
                    r.pulley(h, p);
                }
            }
            r.idle(o, true);
        }
    }
}

/// Pressing forward while seated or standing. k: 0 machine, 1 standing cable/band, 2 svend squeeze, 3 punches
pub fn chest_machine(r: &mut Rig, o: &O, a: f32, t: f32) {
    if o.k == 0 && o.inc > 0.0 && o.g == G::Machine {
        return r.incline_machine(a);
    }
    match o.k {
        0 => {
            let z = r.seat_z() + 0.06;
            r.sit(z, -o.inc * 0.5);
            r.machine_seat(o.inc.abs() * 0.5 + 2.0, true);
        }
        1 => r.split(L, 0.10, 0.36, 8.0, 0.0),
        3 => {
            r.body(6.0, 8.0, 0.0, 0.0, -6.0);
            r.split(L, 0.22, 0.30, 6.0, 0.0);
        }
        _ => post(r, o),
    }
    if o.k == 3 {
        let p = t * 2.0 % 1.0;
        let b = (p * std::f32::consts::PI).sin().powf(1.6);
        let act = if t < 0.5 { L } else { R };
        for x in LR {
            let k = if x == act { b } else { 0.0 };
            let g = r.at_chest(x, 0.10, 0.24, 0.10);
            let hit = r.at_chest(x, 0.03, r.arm_len() * 0.96, 0.06);
            r.reach(x, g.lerp(hit, k), r.dir(x, 0.5 + 0.5 * k, 0.1, -1.0), Hand::Sup(mix(10.0, -85.0, k)), 2.0, 22.0 * k, 0.0);
            r.close(x, 0.009);
        }
        return;
    }
    for &x in o.sides() {
        let a = o.eff(x, a, t);
        let w = if o.k == 2 { 0.055 } else { r.sh_w + 0.08 };
        let lo = r.at_chest(x, w, r.front + 0.07, -0.10);
        let hi = r.at_chest(x, if o.k == 2 { 0.055 } else { r.sh_w * 0.85 }, r.arm_len() * 0.955, -0.07 + o.inc * 0.004);
        let ax = if o.k == 2 { r.dir(x, 0.0, 0.15, 1.0) } else if o.sup.abs() < 30.0 { r.trunk * V3::Z } else { r.dir(x, -1.0, 0.0, 0.1) };
        r.hold(x, lo.lerp(hi, a), ax, 0.0145, r.dir(x, 0.9, -0.5, -0.45), 0.0, 8.0 * a);
        if o.g == G::Machine {
            let h = r.stub(x, 0.0145);
            let piv = v3(sg(x) * 0.36, r.hips().y + 0.02, r.chest().z + 0.50);
            r.lever(piv, h + v3(sg(x) * 0.07, 0.0, 0.0));
        }
    }
    r.idle(o, true);
    match o.g {
        G::Cable => {
            for &x in o.sides() {
                let h = r.stub(x, 0.0145);
                r.pulley(h, v3(sg(x) * 0.42, r.chest().y + 0.95, 1.25));
            }
        }
        G::Band => {
            for &x in o.sides() {
                r.stub(x, 0.0145);
            }
            let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
            let b = r.chest() + v3(0.0, r.back + 0.015, -0.08);
            r.band(&[p, v3(0.22, b.y - 0.1, b.z), v3(0.1, b.y, b.z), v3(-0.1, b.y, b.z), v3(-0.22, b.y - 0.1, b.z), q]);
        }
        G::Plate => {
            let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
            r.plate(p.lerp(q, 0.5), V3::X, 0.13);
        }
        G::Db => {
            let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
            r.gear.push(("dumbbell", Xf::new(M3::rot(V3::Y, 90.0), p.lerp(q, 0.5))));
        }
        G::Kb => {
            let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
            r.gear.push(("kettlebell", Xf::new(M3::ID, p.lerp(q, 0.5) + V3::Z * 0.08)));
        }
        _ => {}
    }
}

/// Pullover: k 0 on a bench, 1 floor, 2 cable/straight arm standing, 3 machine
pub fn pullover(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let bar = matches!(o.g, G::Bb | G::Ez);
    match o.k {
        1 => r.on_floor(0.50),
        2 => {
            r.body(mix(34.0, 14.0, a), 0.0, 0.0, 0.0, -14.0);
            r.legs_under(0.13, 8.0, 16.0);
        }
        3 => {
            let z = r.seat_z() + 0.06;
            r.sit(z, 0.0);
            r.machine_seat(4.0, true);
        }
        _ => {
            r.supine(0.44 + r.lie, 0.0, 0.34);
            let h = r.hips();
            r.bench(h, 0.0);
        }
    }
    for &x in o.sides() {
        let f = r.trunk;
        let an = match o.k {
            2 => mix(148.0, 22.0, a),
            3 => mix(165.0, 40.0, a),
            _ => mix(168.0, 94.0, a),
        };
        let (s, c) = (an.to_radians().sin(), an.to_radians().cos());
        let el = if o.k == 2 { 12.0 } else { 20.0 };
        let w = if bar || o.g == G::Cable { 0.18 } else { 0.06 };
        let l = r.arm_len() * (1.0f32 - (el / 180.0f32).powi(2)).max(0.9) * 0.99;
        let p = r.chest() + f * (v3(sg(x) * w, -s * l, -c * l));
        let ax = if bar || o.g == G::Cable { f * (V3::X * -sg(x)) } else { f * v3(-sg(x), 0.0, 0.0) };
        r.hold(x, p, ax, 0.0145, f * v3(sg(x) * 0.8, if o.k == 2 { 0.5 } else { -0.2 }, if o.k == 2 { 0.4 } else { 0.5 }), 0.0, 0.0);
    }
    r.idle(o, false);
    if !bar && matches!(o.g, G::Db | G::Kb | G::Plate) {
        let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
        let c = p.lerp(q, 0.5);
        let d = (c - r.chest()).unit();
        match o.g {
            G::Plate => r.plate(c, d.cross(V3::X), 0.17),
            G::Kb => r.gear.push(("kettlebell", Xf::new(M3::frame(-d, V3::X), c))),
            _ => r.gear.push(("dumbbell", Xf::new(M3(d, d.cross(V3::X).unit(), d.cross(d.cross(V3::X)).unit()), c + d * 0.05))),
        }
        return;
    }
    if o.g == G::Machine {
        for x in LR {
            let h = r.stub(x, 0.0145);
            let s = r.shoulder(x);
            r.lever(v3(sg(x) * 0.40, s.y, s.z), v3(sg(x) * 0.40, h.y, h.z));
            r.prop.rod(v3(sg(x) * 0.40, h.y, h.z), h, 0.018, STEEL);
        }
        return;
    }
    load(r, o, if o.k == 2 { v3(0.0, -1.05, 2.0) } else { v3(0.0, 1.5, 0.2) }, false);
}

// ---------------------------------------------------------------- back
/// Rows. k: 0 bent over, 1 one arm on a bench, 2 chest supported, 3 seated cable, 4 inverted, 5 T-bar/landmine,
/// 6 renegade, 7 standing cable/band, 8 machine seated, 9 gorilla, 10 kneeling cable, 11 high elbows (rear delt)
pub fn row(r: &mut Rig, o: &O, a: f32, t: f32) {
    if o.k == 8 && o.inc > 0.0 {
        return r.row_machine([a, a]);
    }
    let l = r.arm_len() * 0.985;
    let rad = if matches!(o.g, G::Db | G::Kb) { 0.0175 } else { 0.0145 };
    match o.k {
        3 | 8 => {
            let z = if o.k == 3 { 0.40 } else { r.seat_z() + 0.04 };
            let lean = if o.k == 3 { mix(12.0, -8.0, a) } else { 2.0 };
            r.body(lean, 0.0, 0.0, 0.0, -lean * 0.6);
            r.hips_at(v3(0.0, 0.0, z));
            for x in LR {
                if o.k == 3 {
                    let w = v3(sg(x) * 0.15, -(r.leg_at(32.0)), z - 0.10);
                    r.leg_ik(x, w, V3::Z, Some(M3::rot(V3::X, -22.0)));
                } else {
                    r.plant(x, 0.17, r.thigh + 0.06, 0.0, 8.0, 0.0);
                }
            }
            let y = r.hips().y;
            r.pad(v3(0.0, y - 0.03, z - 0.13), M3::ID, v3(0.17, 0.24, 0.035));
            r.post(v3(0.0, y, 0.0), v3(0.0, y, z - 0.16));
            r.prop.rod(v3(0.0, y + 0.25, 0.03), v3(0.0, y - 1.25, 0.03), 0.032, FRAME);
            if o.k == 3 {
                let f = r.foot(L);
                r.prop.cuboid(Xf::new(M3::rot(V3::X, -22.0), v3(0.0, f.y - 0.12, f.z + 0.02)), v3(0.27, 0.014, 0.14), 0.006, IRON);
            } else {
                let c = r.chest() + v3(0.0, -r.front - 0.045, -0.20);
                r.pad(c, M3::ID, v3(0.13, 0.035, 0.17));
                r.post(v3(0.0, c.y - 0.06, 0.03), c + v3(0.0, -0.04, 0.0));
            }
            for &x in o.sides() {
                let a = o.eff(x, a, t);
                let w = if o.w < 0.7 { 0.065 } else { 0.22 * o.w };
                let far = r.at_chest(x, w, l * 0.95, -0.14);
                let near = r.at_chest(x, w + if o.w < 0.7 { 0.0 } else { 0.02 }, r.front + 0.045, -0.30);
                let ax = if o.sup.abs() < 30.0 { r.dir(x, 0.0, 0.1, 1.0) } else { r.dir(x, if o.sup > 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0) };
                r.hold(x, far.lerp(near, a), ax, rad, r.dir(x, if o.sup.abs() < 30.0 || o.sup > 0.0 { 0.25 } else { 0.8 }, -0.8, -0.5), 0.0, 14.0 - 24.0 * a);
            }
            r.idle(o, false);
            if o.k == 8 {
                for &x in o.sides() {
                    let h = r.stub(x, 0.0145);
                    let hy = r.hips().y - 0.62;
                    r.lever(v3(h.x, hy, if o.inc > 0.0 { 1.95 } else { 0.35 }), h);
                }
                let y = r.hips().y - 1.15;
                r.stack(y);
            } else {
                load(r, &O { k: if o.w < 0.7 { 11 } else { 0 }, ..*o }, v3(0.0, -1.75, 0.46), false);
            }
        }
        4 => {
            // under a fixed bar, body straight
            let z = 1.02;
            let up = mix(0.0, 1.0, a);
            let sh = mix(z - l * 0.99, z - 0.20, up);
            let len = r.torso + r.leg_at(2.0) + 0.02;
            let tilt = ((sh - 0.16) / len).clamp(-0.5, 0.9).asin().to_degrees();
            r.body(tilt - 90.0, 0.0, 0.0, 0.0, 10.0);
            r.hips_at(v3(0.0, 0.0, 1.0));
            for x in LR {
                r.leg_fk(x, 0.0, 2.0, 4.0, 2.0, 10.0);
            }
            r.solve();
            let c = r.chest();
            r.shift_by(v3(0.0, -c.y, sh - c.z));
            for x in LR {
                let w = if o.g == G::Trx { 0.16 } else { 0.27 * o.w };
                let ax = if o.g == G::Trx { V3::Y * -1.0 } else { V3::X * (if o.sup > 0.0 && o.sup < 85.0 { sg(x) } else { -sg(x) }) };
                r.hold(x, v3(sg(x) * w, mix(0.0, -0.02, a) + 0.12, if o.g == G::Trx { sh + mix(l * 0.985, 0.16, a) } else { z }), ax, 0.0145, v3(sg(x) * 0.7, -0.4, -1.0), 0.0, 8.0 - 16.0 * a);
            }
            if o.g == G::Trx {
                trx_straps(r);
            } else {
                r.high_bar(v3(0.0, 0.12, z), 0.72);
            }
        }
        5 => {
            r.hinge(48.0, 24.0, 0.17);
            for &x in o.sides() {
                let w = if o.side == 0 { 0.06 } else { 0.0 };
                let s = r.chest();
                let lo = v3(sg(x) * w + if o.side == 0 { 0.0 } else { r.shoulder(x).x * 0.6 }, s.y - 0.03, s.z - l * 0.96);
                let hi = r.at_chest(x, w + if o.side == 0 { 0.0 } else { 0.10 }, r.front + 0.07, -0.20);
                r.hold(x, lo.lerp(hi, a), v3(0.0, -1.0, 0.25), 0.0145, r.dir(x, 0.35, -1.0, -0.2), 0.0, 10.0 - 20.0 * a);
            }
            if o.side != 0 {
                let x = 1 - o.sides()[0];
                let w = r.knee(x) + v3(0.0, 0.03, 0.11);
                r.reach(x, w, v3(sg(x), 0.6, 0.2), Hand::Sup(-60.0), 0.0, 0.0, 0.0);
            }
            r.solve();
            let h = if o.side == 0 { r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5) } else { r.handle(o.sides()[0], 0.0145).0 };
            let y = h.y + (2.0f32.powi(2) - (h.z - 0.05).powi(2)).max(0.1).sqrt();
            let p = v3(0.0, y, 0.05);
            let d = (h - p).unit();
            r.prop.tube(&[(p, 0.014), (p + d * 1.75, 0.014), (p + d * 1.76, 0.025), (h - d * -0.22, 0.025)], 10, STEEL);
            r.plate(h + d * 0.12, d, 0.18);
            r.load.push((h, 0.3));
        }
        _ => {
            match o.k {
                1 => {
                    // one knee and one hand on a flat bench
                    let x = o.sides()[0];
                    let z = 0.47;
                    r.body(78.0, 0.0, 0.0, if x == L { 4.0 } else { -4.0 }, -22.0);
                    r.hips_at(v3(sg(x) * 0.12, 0.0, z + r.thigh + 0.03));
                    r.plant(x, 0.28, -0.02, 0.0, 6.0, 0.0);
                    let k = v3(sg(x) * -0.06, 0.02, z + 0.05);
                    r.leg_ik(1 - x, k + v3(0.0, r.shank * 0.98, 0.02), FW + DN, Some(M3::rot(V3::X, 165.0)));
                    r.gear.push(("bench", Xf::new(M3(V3::X, V3::Y, V3::Z * (z / 0.44)), v3(sg(x) * -0.06, -0.12, 0.0))));
                    let p = v3(sg(1 - x) * 0.10, r.shoulder(1 - x).y - 0.04, z);
                    r.palm(1 - x, p, FW, V3::Z, v3(sg(1 - x), 0.4, 0.0));
                }
                2 => {
                    let p = 90.0 - o.inc.max(25.0);
                    r.body(p, 0.0, 0.0, 0.0, -14.0);
                    r.hips_at(v3(0.0, 0.0, 0.72));
                    for x in LR {
                        r.plant(x, 0.2, -0.36, 0.0, 6.0, 34.0);
                    }
                    chest_pad(r, p);
                }
                6 => {
                    r.plank(r.arm_len() * 0.95, 0.10, 0.0, 0.0);
                    for x in LR {
                        r.plant_r(x, r.toe(x) + v3(sg(x) * 0.13, 0.0, -0.045), M3::rot(V3::X, 70.0), DN);
                    }
                }
                7 => {
                    r.body(mix(6.0, -6.0, a), 0.0, 0.0, 0.0, 0.0);
                    r.legs_under(0.16, 8.0, 18.0);
                }
                10 => r.kneel(Some(if o.side == 1 { R } else { L }), 4.0),
                9 => r.hinge(68.0, 38.0, 0.27),
                _ => r.hinge(if o.inc > 0.0 { o.inc } else { 56.0 }, 24.0, 0.15),
            }
            let bar = matches!(o.g, G::Bb | G::Ez | G::Smith);
            for &x in o.sides() {
                let a = o.eff(x, a, t);
                let s = r.shoulder(x);
                let (far, near, ax, pole);
                if matches!(o.k, 7 | 10) {
                    let dz = if o.inc > 0.0 { 0.40 } else { -0.10 };
                    far = r.at_chest(x, if o.w < 0.7 { 0.06 } else { 0.16 * o.w }, (l * l - dz * dz).sqrt() * 0.96, dz);
                    near = r.at_chest(x, if o.w < 0.7 { 0.06 } else { 0.21 }, r.front + 0.05, if o.inc > 0.0 { -0.12 } else { -0.27 });
                    ax = if o.sup.abs() < 30.0 { r.dir(x, 0.0, 0.1, 1.0) } else { r.dir(x, if o.sup > 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0) };
                    pole = r.dir(x, 0.5, -0.9, -0.4);
                } else {
                    let w = if bar { 0.25 * o.w } else { s.x.abs() + 0.03 };
                    far = if o.k == 6 || o.k == 9 { v3(s.x * 1.02, s.y, if o.k == 6 { 0.12 } else { 0.30 }) } else { v3(sg(x) * w, s.y - if bar { 0.02 } else { 0.0 }, s.z - (l * l - (w - s.x.abs()).powi(2)).sqrt()) };
                    near = if o.k == 11 { r.at_chest(x, 0.40, r.front * 0.2, -0.02) } else { r.at_chest(x, if bar { w } else { r.sh_w + 0.055 }, if bar { r.front + 0.045 } else { 0.03 }, if o.sup > 60.0 { -0.36 } else { -0.27 }) };
                    ax = if bar { V3::X * if o.sup > 0.0 { sg(x) } else { -sg(x) } } else if o.k == 11 { r.dir(x, -1.0, 0.0, 0.2) } else { r.trunk * V3::Z };
                    pole = if o.k == 11 { r.dir(x, 1.0, -0.6, 0.0) } else { r.dir(x, if bar && o.sup <= 0.0 { 0.75 } else { 0.22 }, -1.0, -0.2) };
                }
                r.hold(x, far.lerp(near, a), ax, rad, pole, 0.0, 12.0 - 24.0 * a);
            }
            match o.k {
                1 => {}
                9 if o.side == 3 => {}
                6 => {}
                _ => {
                    if o.side == 1 || o.side == 2 {
                        let x = 1 - o.sides()[0];
                        if matches!(o.k, 7 | 10) {
                            r.hand_on_hip(x);
                        } else {
                            let w = r.knee(x) + v3(0.0, 0.03, 0.11);
                            r.reach(x, w, v3(sg(x), 0.6, 0.2), Hand::Sup(-60.0), 0.0, 0.0, 0.0);
                        }
                    }
                }
            }
            match o.g {
                G::Smith => {
                    r.bar_in_hands(0.0145, 2.0, PLATE);
                    let y = r.handle(L, 0.0145).0.y;
                    r.smith_rails(y);
                }
                G::Band if o.k == 0 => load(r, o, v3(0.0, -0.1, 0.02), false),
                _ => load(r, &O { k: if o.w < 0.7 { 11 } else { 0 }, ..*o }, v3(0.0, -1.5, if o.inc > 0.0 && o.k != 0 { 1.95 } else if o.k == 0 { 0.2 } else { 1.0 }), false),
            }
        }
    }
}

/// Pulldowns: k 0 seated, 1 kneeling, 2 half kneeling one arm, 3 behind the neck, 4 plate machine
pub fn pulldown(r: &mut Rig, o: &O, a: f32, t: f32) {
    let lean = if o.k == 3 { 6.0 } else { mix(-6.0, -16.0, a) };
    match o.k {
        1 => r.kneel(None, lean * 0.4),
        2 => r.kneel(Some(if o.side == 1 { R } else { L }), 0.0),
        _ => {
            let z = r.seat_z() + 0.08;
            r.sit(z, lean);
            r.stool(z - 0.10);
            let k = r.knee(L).lerp(r.knee(R), 0.5) + v3(0.0, 0.10, 0.10);
            r.roller(k, V3::X, 0.26, 0.05);
            r.post(v3(0.0, k.y - 0.14, 0.0), v3(0.0, k.y - 0.14, k.z + 0.02));
            r.prop.rod(v3(0.0, k.y - 0.14, k.z), k, 0.02, FRAME);
        }
    }
    let l = r.arm_len() * 0.985;
    let close = o.w < 0.75;
    for &x in o.sides() {
        let a = o.eff(x, a, t);
        let s = r.shoulder(x);
        let w = if close { if o.sup.abs() < 30.0 { 0.06 } else { 0.15 } } else { 0.36 * o.w };
        let y = r.chest().y - if o.k == 3 { -0.01 } else { 0.13 };
        let hi = v3(sg(x) * w, y, s.z + (l * l - (w - s.x.abs()).powi(2) - (y - s.y).powi(2)).max(0.05).sqrt());
        let lo = if o.k == 3 { r.chest() + r.trunk * v3(sg(x) * w, r.back * 0.8 + 0.03, 0.10) } else { r.at_chest(x, w, r.front + 0.055, -0.03) };
        let ax = if o.sup.abs() < 30.0 { v3(0.0, 1.0, 0.0) } else { V3::X * if o.sup > 0.0 { sg(x) } else { -sg(x) } };
        r.hold(x, hi.lerp(lo, a), ax, 0.0145, r.dir(x, if close { 0.3 } else { 0.8 }, if close { 0.5 } else { 0.1 }, -1.0), 12.0 * (1.0 - a), 0.0);
    }
    r.idle(o, true);
    if o.k == 4 || o.g == G::Machine {
        for &x in o.sides() {
            let h = r.stub(x, 0.0145);
            let c = r.chest();
            r.lever(v3(h.x, c.y - 0.75, 1.95), h);
            r.prop.rod(v3(h.x, c.y - 0.75, 0.0), v3(h.x, c.y - 0.75, 1.95), 0.026, FRAME);
        }
    } else if o.g == G::Band {
        let ends: Vec<V3> = o.sides().iter().map(|&x| r.stub(x, 0.0145)).collect();
        let top = v3(0.0, r.chest().y - 0.2, 2.2);
        r.high_bar(top, 0.6);
        for e in ends {
            r.band(&[e, top]);
        }
    } else {
        let c = r.chest();
        let ends: Vec<V3> = o.sides().iter().map(|&x| r.handle(x, 0.0145).0).collect();
        let m = ends.iter().fold(V3::ZERO, |p, &q| p + q) * (1.0 / ends.len() as f32);
        if ends.len() == 2 && !close {
            r.gear.push(("lat_bar", Xf::new(M3::ID, m)));
        } else if ends.len() == 2 {
            r.prop.rod(ends[0], ends[1], 0.014, STEEL);
        } else {
            r.stub(o.sides()[0], 0.0145);
        }
        r.pulley(m + V3::Z * 0.12, v3(0.0, c.y - 0.16, 2.28));
    }
}

/// Pull-ups and hangs. k: 0 pull-up, 1 hang, 2 scapular, 3 archer, 4 rings/TRX, 5 muscle-up, 6 front lever, 7 one knee on machine (assisted), 8 knees/legs raised
pub fn pullup(r: &mut Rig, o: &O, a: f32, t: f32) {
    let a = if o.k == 3 { twin(t).1 } else { a };
    let z = 2.22 * r.s();
    let w = if o.sup.abs() < 30.0 { 0.24 * o.w } else if o.sup > 0.0 { 0.20 * o.w } else { 0.36 * o.w };
    let (pull, pitch) = match o.k {
        1 => (0.0, 0.0),
        2 => (0.10 * a, -4.0),
        5 => (a.min(0.5) * 2.0, mix(-10.0, 18.0, a)),
        6 => (0.10, mix(-60.0, -88.0, a)),
        _ => (a, mix(0.0, -12.0, a)),
    };
    r.hang(z, pull, pitch);
    if o.k == 5 && a > 0.5 {
        let k = (a - 0.5) * 2.0;
        let c = r.chest();
        let t = v3(0.0, 0.02, mix(z - 0.14, z + r.arm_len() * 0.93, k));
        r.shift_by(v3(0.0, mix(0.0, t.y - c.y, k), t.z - c.z));
    }
    if o.k == 6 {
        let c = r.chest();
        r.shift_by(v3(0.0, 0.10 - c.y, z - r.arm_len() * 0.90 - c.z));
        for x in LR {
            let tuck = o.sup == 5.0;
            r.leg_fk(x, if tuck { 120.0 } else { 0.0 }, 2.0, 0.0, if tuck { 120.0 } else { 2.0 }, 30.0);
        }
    }
    if o.k == 8 {
        for x in LR {
            r.leg_fk(x, 90.0, 1.0, 0.0, 4.0, 25.0);
        }
    }
    if o.k == 3 {
        r.shift_by(V3::X * (if t < 0.5 { 0.20 } else { -0.20 } * a));
    }
    for &x in o.sides() {
        let h = v3(sg(x) * if o.k == 3 { w * 1.35 } else { w }, 0.0, z);
        let ax = if o.sup.abs() < 30.0 { BK } else { V3::X * if o.sup > 0.0 { sg(x) } else { -sg(x) } };
        let pole = if o.k == 5 && a > 0.5 { r.dir(x, 0.35, -1.0, 0.2) } else { r.dir(x, if w > 0.3 { 0.9 } else { 0.4 }, if o.sup > 0.0 { 0.8 } else { 0.15 }, -1.0) };
        let up = if o.k == 2 { 16.0 * (1.0 - a) } else { 12.0 * (1.0 - pull) };
        r.hold(x, h, ax, 0.0145, pole, up, 0.0);
    }
    r.idle(o, false);
    match o.k {
        4 => {
            for x in LR {
                let h = r.handle(x, 0.0145).0;
                ring(r, h, V3::Y);
                r.strap(h + V3::Z * 0.22, v3(h.x, h.y, 3.0));
            }
        }
        _ if o.sup.abs() < 30.0 => {
            r.high_bar(v3(0.0, 0.12, z), 0.62);
            for x in LR {
                r.prop.rod(v3(sg(x) * w, 0.12, z), v3(sg(x) * w, -0.14, z), 0.0155, STEEL);
            }
        }
        // fingertips on the lower edge of a board on the wall
        _ if o.sup == -91.0 => {
            r.place("hangboard", v3(0.0, -0.02, z + 0.045), M3::ID, v3(0.72, 0.72, 0.72));
            r.prop.cuboid(Xf::new(M3::ID, v3(0.0, -0.06, z + 0.06)), v3(0.46, 0.012, 0.16), 0.004, FRAME);
        }
        _ => r.high_bar(v3(0.0, 0.0, z), 0.72),
    }
    if o.k == 7 {
        for x in LR {
            r.leg_fk(x, 6.0, 1.0, 0.0, 92.0, 30.0);
        }
        r.solve();
        let k = r.knee(L).lerp(r.knee(R), 0.5);
        if o.g == G::Band {
            r.band(&[v3(0.02, 0.0, z), k + v3(0.05, 0.02, -0.06), k + v3(-0.05, 0.02, -0.06), v3(-0.02, 0.0, z)]);
        } else {
            r.pad(k + v3(0.0, 0.06, -0.09), M3::ID, v3(0.19, 0.17, 0.035));
            r.lever(v3(0.0, 0.72, k.z - 0.12), k + v3(0.0, 0.16, -0.12));
            r.stack(0.85);
        }
    }
    if o.heavy {
        r.dip_belt();
    }
}
pub fn ring(r: &mut Rig, h: V3, along: V3) {
    let n = 18;
    let p: Vec<(V3, f32)> = (0..=n)
        .map(|i| {
            let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            (h + V3::Z * 0.11 + along * (s * 0.11) - V3::Z * (c * 0.11), 0.014)
        })
        .collect();
    r.prop.tube(&p, 8, WOOD);
}

/// Dips. k: 0 parallel bars, 1 bench behind, 2 rings, 3 machine, 4 hold at the top, 5 floor
pub fn dip(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let a = if o.k == 4 || (o.k == 2 && o.iso) { 0.0 } else { a };
    let l = r.arm_len() * 0.955;
    match o.k {
        1 | 5 => {
            let hz = if o.k == 1 { 0.45 } else { 0.0 };
            let drop = if o.k == 1 { 0.26 } else { 0.17 };
            r.body(mix(2.0, 10.0, a), 0.0, 0.0, 0.0, -4.0);
            r.hips_at(v3(0.0, 0.0, 1.0));
            let c = r.chest();
            r.shift_by(v3(0.0, -c.y, hz + l * 0.985 - drop * a - c.z));
            if o.k == 5 {
                // hands behind, hips lifted
                r.body(-44.0, 0.0, 0.0, 0.0, 16.0);
                r.hips_at(v3(0.0, -0.36, 1.0));
                let c = r.chest();
                r.shift_by(v3(0.0, 0.0, l * 0.95 - 0.08 * a - c.z));
            }
            for x in LR {
                let h = r.hip(x);
                let y = -h.y;
                if o.sup == 5.0 || o.k == 5 {
                    r.plant(x, 0.13, y + 0.50, 0.0, 4.0, 0.0);
                } else {
                    let reach = r.leg_at(8.0);
                    let fwd = (reach * reach - (h.z - 0.08).powi(2)).max(0.05).sqrt();
                    r.leg_ik(x, v3(sg(x) * 0.11, h.y - fwd, 0.085), V3::Z, Some(M3::rot(V3::X, -50.0)));
                }
            }
            for x in LR {
                let p = v3(sg(x) * 0.22, 0.10 + if o.k == 5 { 0.06 } else { 0.0 }, hz);
                r.palm(x, p, if o.k == 1 { FW } else { v3(sg(x) * 0.2, -1.0, 0.0) }, V3::Z, v3(sg(x) * 0.2, 1.0, 0.1));
            }
            if o.k == 1 {
                r.gear.push(("bench", Xf::new(M3::rot(V3::Z, 90.0), v3(0.0, 0.26, 0.0))));
            }
        }
        3 => r.dip_machine(a),
        _ => {
            let z = 1.24 * r.s();
            let pitch = mix(4.0, if o.sup > 0.0 { 12.0 } else { 26.0 }, a);
            r.body(pitch, 0.0, 0.0, 0.0, -6.0);
            r.hips_at(v3(0.0, 0.0, 1.0));
            for x in LR {
                r.leg_fk(x, 4.0 + pitch * 0.3, 1.0, 0.0, 52.0, 30.0);
            }
            let c = r.chest();
            r.shift_by(v3(0.0, mix(0.0, -0.10, a) - c.y, z + mix(l * 0.985, l * 0.56, a) - c.z));
            let half = 0.265 * o.w;
            for x in LR {
                r.hold(x, v3(sg(x) * half, 0.0, z), FW, if o.k == 2 { 0.0145 } else { 0.0175 }, v3(sg(x) * if o.sup > 0.0 { 0.15 } else { 0.55 }, 1.0, 0.2), -6.0, 0.0);
            }
            if o.k == 2 {
                for x in LR {
                    let h = r.handle(x, 0.0145).0;
                    ring(r, h, V3::Y);
                    r.strap(h + V3::Z * 0.22, v3(h.x, h.y, 2.9));
                }
            } else if o.k == 6 {
                r.high_bar(v3(0.0, 0.0, z), 0.7);
            } else {
                r.parallel_bars(0.0, z, half);
            }
            if o.side == 7 || o.g == G::Machine {
                r.solve();
                let k = r.knee(L).lerp(r.knee(R), 0.5);
                r.pad(k + v3(0.0, 0.06, -0.09), M3::ID, v3(0.17, 0.16, 0.035));
                r.lever(v3(0.0, 0.72, k.z - 0.12), k + v3(0.0, 0.16, -0.12));
                r.stack(0.85);
            }
            if o.heavy {
                r.dip_belt();
            }
        }
    }
}

// ---------------------------------------------------------------- push-ups
/// k: 0 normal, 1 knees, 2 hands raised (inc = height), 3 feet raised, 4 clap, 5 archer, 6 one arm, 7 pike, 8 handstand,
/// 9 wall, 10 rings/TRX, 11 spiderman, 12 hindu, 13 plank to push-up, 14 planche lean, 15 shoulder taps, 16 scapular, 17 rotation, 18 on a ball
pub fn pushup(r: &mut Rig, o: &O, a: f32, t: f32) {
    let a = if matches!(o.k, 5 | 11) { twin(t).1 } else { a };
    let l = r.arm_len() * 0.93;
    let w = (r.sh_w + 0.085) * o.w;
    let low = if o.w > 1.3 { 0.17 } else { 0.15 };
    let tuck = if o.w < 0.9 { 1.0 } else { 0.5 };
    let half = t < 0.5;
    match o.k {
        7 | 8 | 12 if o.k != 12 => {
            if o.k == 8 {
                let z = mix(l, 0.41, a);
                r.body(178.0, 0.0, 0.0, 0.0, -16.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                for x in LR {
                    r.leg_fk(x, 0.0, 2.0, 0.0, 3.0, 40.0);
                }
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, z - c.z));
                r.plank_hands(w, 0.0, 0.02, 4.0, 0.4);
                let y = r.foot(L).y.max(r.hips().y) + r.back + 0.02;
                r.wall(y);
            } else {
                let sh = mix(l * 0.86, 0.32, a);
                pike(r, sh, 52.0);
                r.plank_hands(w, 0.0, mix(0.10, 0.02, a), 4.0, 0.4);
                r.mat(-0.6, 1.3);
            }
        }
        9 => {
            let d = mix(l * 0.97, 0.22, a);
            let lean = 10.0 + 9.0 * a;
            r.body(lean, 0.0, 0.0, 0.0, -lean * 0.6);
            r.hips_at(v3(0.0, 0.0, 1.0));
            for x in LR {
                r.leg_fk(x, 0.0, 1.0, 4.0, 2.0, 0.0);
            }
            r.solve();
            let f = r.toe(L);
            r.shift_by(v3(0.0, -f.y, 0.06 - f.z));
            for x in LR {
                let p = r.toe(x);
                r.plant_r(x, v3(sg(x) * 0.11, p.y, 0.0), M3::rot(V3::X, lean * 0.6), FW);
            }
            let y = r.chest().y - d;
            for x in LR {
                r.palm(x, v3(sg(x) * w, y, r.chest().z - 0.06), V3::Z, BK, v3(sg(x) * 0.6, 0.3, -1.0));
            }
            let c = r.chest().y - d;
            r.prop.cuboid(Xf::new(M3::ID, v3(0.0, c - 0.03, 1.05)), v3(0.62, 0.03, 1.05), 0.006, FRAME);
        }
        12 => {
            // sweep from a raised-hip position through a low push-up to an arched-back one
            let p = t * 3.0;
            if p < 1.0 {
                let k = ease(p);
                pike(r, mix(l * 0.86, 0.20, k), mix(50.0, 8.0, k));
            } else if p < 2.0 {
                let k = ease(p - 1.0);
                r.body(mix(84.0, 78.0, k), -34.0 * k, 0.0, 0.0, -24.0 * k);
                r.hips_at(v3(0.0, 0.0, mix(0.22, 0.17, k)));
                toes_down(r);
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, 0.0));
            } else {
                let k = ease(p - 2.0);
                r.body(78.0, -34.0 * (1.0 - k), 0.0, 0.0, -24.0 * (1.0 - k));
                pike(r, mix(l * 0.80, l * 0.86, k), 50.0 * k);
            }
            r.plank_hands(w, 0.0, 0.05, 4.0, 0.8);
            r.mat(-0.7, 1.3);
        }
        _ => {
            let (hz, toes) = match o.k {
                2 => (o.inc, 0.0),
                3 => (0.0, o.inc),
                _ => (0.0, 0.0),
            };
            let sh = match o.k {
                4 => mix(l, low + 0.02, a) + if t > 0.60 && t < 0.80 { ((t - 0.60) / 0.20 * std::f32::consts::PI).sin() * 0.10 } else { 0.0 },
                14 => l * 0.97,
                15 => l,
                16 => l - 0.045 * a,
                _ => mix(l, low, a),
            };
            if o.k == 1 {
                let len = r.torso + r.thigh;
                let tilt = ((sh - 0.055) / len).asin().to_degrees();
                r.body(90.0 - tilt, 0.0, 0.0, 0.0, -12.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                for x in LR {
                    r.leg_fk(x, 0.0, 2.0, 0.0, 70.0, 30.0);
                }
                r.solve();
                let k = r.knee(L).z;
                r.shift_by(v3(0.0, 0.0, 0.055 - k));
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, 0.0));
            } else {
                r.plank(sh, hz, toes, 0.0);
            }
            if o.k == 14 {
                let c = 0.20 * mix(0.4, 1.0, a);
                r.plank_hands(w, 0.0, -c, 60.0, 1.0);
            } else if o.k == 5 || o.k == 6 {
                let x = if o.k == 6 { o.sides()[0] } else if half { L } else { R };
                let shift = if o.k == 5 { 0.22 * a } else { 0.0 };
                r.shift_by(V3::X * (sg(x) * shift));
                for s in LR {
                    if o.k == 6 && s != x {
                        let h = r.hips() + v3(sg(s) * 0.02, -0.06, r.back + 0.05);
                        r.reach(s, h, v3(sg(s), 0.0, 0.6), Hand::Sup(-60.0), 0.0, -8.0, 0.0);
                    } else {
                        let lat = if o.k == 6 { 0.10 } else { w * 1.75 };
                        let p = v3(sg(s) * lat, r.chest().y - 0.02, 0.0);
                        r.palm(s, p, M3::rot(V3::Z, sg(s) * if o.k == 5 { -40.0 } else { 0.0 }) * FW, V3::Z, v3(sg(s), 0.8, 0.3));
                    }
                }
                if o.k == 6 {
                    for s in LR {
                        let q = r.toe(s);
                        r.plant_r(s, v3(sg(s) * 0.26, q.y, 0.0), M3::rot(V3::X, 62.0), DN);
                    }
                }
            } else if o.k == 10 {
                for x in LR {
                    let h = v3(sg(x) * w, r.chest().y - 0.01, 0.16);
                    r.hold(x, h, v3(-sg(x) * 0.5, 0.8, 0.0), 0.0145, v3(sg(x) * 0.6, 0.9, 0.3), 0.0, 0.0);
                }
                trx_straps(r);
            } else if o.k == 15 {
                let x = if half { L } else { R };
                let k = ((t * 2.0 % 1.0) * std::f32::consts::PI).sin();
                r.plank_hands(w * 0.8, 0.0, 0.02, 0.0, 0.5);
                let on = v3(sg(x) * w * 0.8, r.chest().y - 0.02, 0.10);
                let tap = r.shoulder(1 - x) + v3(0.0, -0.06, -0.10);
                r.reach(x, on.lerp(tap, k), v3(sg(x), 0.2, -0.4), Hand::Sup(-50.0), 0.0, 6.0, 0.0);
            } else if o.k == 17 {
                let x = if half { L } else { R };
                let k = ((t * 2.0 % 1.0) * std::f32::consts::PI).sin();
                let b = (1.0 - k) * 0.0 + k;
                let m = r.pelvis * M3::rot(V3::Z, sg(x) * 70.0 * b);
                let h = r.hips();
                r.body_m(m, 0.0, 0.0, sg(x) * 12.0 * b, -8.0);
                r.hips_at(h + V3::Z * (0.02 * b));
                toes_down(r);
                let y = r.chest().y;
                r.palm(1 - x, v3(sg(1 - x) * w * 0.7, y - 0.02, 0.0), FW, V3::Z, v3(sg(1 - x), 0.6, 0.0));
                let p = v3(sg(x) * w, y, 0.10).lerp(r.shoulder(x) + v3(sg(x) * 0.12, 0.0, l), k);
                r.reach(x, p, v3(sg(x) * 0.3, 1.0, 0.0), Hand::Sup(0.0), 0.0, 0.0, 0.0);
            } else {
                let turn = if o.w < 0.6 { -42.0 } else { 6.0 };
                let k = if o.k == 4 && t > 0.64 && t < 0.76 { 0.25 } else { 1.0 };
                r.plank_hands(w * k, hz + if k < 1.0 { 0.08 } else { 0.0 }, if o.w < 0.6 { -0.06 } else { 0.0 }, turn, tuck);
            }
            if o.k == 11 {
                let x = if half { L } else { R };
                let h = r.hip(x);
                let up = h + v3(sg(x) * 0.22, -0.16, -0.02);
                let toe = r.foot(x);
                r.leg_ik(x, toe.lerp(up + v3(sg(x) * 0.05, 0.30, -0.02), a), v3(sg(x), -0.8, 0.1), None);
            }
            match o.k {
                2 => r.step_box(v3(0.0, r.chest().y - 0.02, hz * 0.5), v3(0.42, 0.16, hz * 0.5)),
                3 => {
                    let y = r.toe(L).y;
                    r.step_box(v3(0.0, y + 0.06, toes * 0.5), v3(0.30, 0.18, toes * 0.5));
                }
                18 => {}
                _ => r.mat(-0.55, 1.45),
            }
            if o.g == G::Db && o.k != 10 {
                for x in LR {
                    r.gear.push(("dumbbell", Xf::new(M3::rot(V3::Z, 90.0), v3(sg(x) * w, r.chest().y, 0.055))));
                }
            }
            if o.g == G::Band {
                let (p, q) = (r.wrist(L), r.wrist(R));
                let c = r.chest() + v3(0.0, 0.0, r.back + 0.02);
                r.band(&[p, v3(0.20, c.y, c.z - 0.03), c, v3(-0.20, c.y, c.z - 0.03), q]);
            }
            if o.heavy {
                let c = r.chest().lerp(r.hips(), 0.35) + v3(0.0, 0.0, r.back + 0.035);
                r.plate(c, r.trunk * V3::Y, 0.19);
            }
        }
    }
}
/// Raised-hip support: shoulders at height `sh`, hips folded by `fold` degrees.
pub fn pike(r: &mut Rig, sh: f32, fold: f32) {
    r.body(90.0 + fold, 0.0, 0.0, 0.0, -8.0);
    r.hips_at(v3(0.0, 0.0, 1.0));
    let c = r.chest();
    r.shift_by(v3(0.0, -c.y, sh - c.z));
    let h = r.hips();
    let leg = r.leg_at(3.0) + 0.05;
    let dz = (h.z - 0.09).min(leg * 0.98);
    let dy = (leg * leg - dz * dz).max(0.0).sqrt();
    for x in LR {
        r.leg_ik(x, v3(sg(x) * 0.12, h.y + dy, 0.10 + 0.03), DN + FW * 0.4, Some(M3::rot(V3::X, 38.0)));
    }
}
pub fn toes_down(r: &mut Rig) {
    let h = r.hips();
    let leg = r.leg_at(2.0);
    let dz = h.z - 0.13;
    let dy = (leg * leg - dz * dz).max(0.0).sqrt();
    for x in LR {
        r.leg_ik(x, v3(sg(x) * 0.10, h.y + dy, 0.13), DN, Some(M3::rot(V3::X, 78.0)));
    }
}

// ---------------------------------------------------------------- suspension trainer
/// Body straight from the heels, leaning by `lean` degrees (negative = back).
pub fn trx_lean(r: &mut Rig, lean: f32, toes: bool) {
    r.body(lean, 0.0, 0.0, 0.0, -lean * 0.3);
    r.hips_at(v3(0.0, 0.0, 1.0));
    for x in LR {
        r.leg_fk(x, 0.0, 2.0, 5.0, 2.0, 0.0);
    }
    r.solve();
    let f = r.foot(L);
    let z = if toes { r.ankle + 0.05 } else { r.ankle };
    r.shift_by(v3(0.0, -f.y, z - f.z));
    for x in LR {
        let p = r.foot(x);
        r.leg_ik(x, v3(p.x, p.y, z), FW, Some(M3::rot(V3::X, if toes { 24.0 } else { lean * 0.5 })));
    }
}
pub fn trx_straps(r: &mut Rig) {
    let a: Vec<V3> = LR.iter().map(|&x| r.stub(x, 0.0145)).collect();
    let top = v3(0.0, r.trx_y(), 2.45);
    for h in a {
        r.strap(h, top);
    }
}
impl Rig<'_> {
    /// The anchor sits where the straps hang naturally: above the hands, away from the feet.
    fn trx_y(&self) -> f32 {
        let h = self.handle(L, 0.0145).0;
        let f = self.foot(L);
        h.y + (h.y - f.y).signum() * ((2.45 - h.z) * 0.28)
    }
}
/// Suspension arm work: k 0 curl, 1 triceps, 2 chest press, 3 row, 4 Y/T fly, 5 front raise
pub fn trx(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let l = r.arm_len();
    match o.k {
        0 => {
            trx_lean(r, mix(-42.0, -24.0, a), false);
            for x in LR {
                let f = r.trunk;
                r.arm(f, x, 84.0, 88.0, 6.0 + 108.0 * a, v3(-0.05, 0.0, 1.0), Hand::Sup(86.0));
            }
        }
        1 => {
            trx_lean(r, mix(34.0, 42.0, 1.0 - a), true);
            for x in LR {
                let f = r.trunk;
                r.arm(f, x, 100.0, 88.0, 6.0 + 104.0 * (1.0 - a), v3(0.0, 0.2, 1.0), Hand::Sup(-80.0));
            }
        }
        2 => {
            trx_lean(r, mix(48.0, 36.0, a), true);
            for x in LR {
                let p = r.at_chest(x, r.sh_w + mix(0.16, 0.02, a), mix(r.front + 0.07, l * 0.95, a), -0.06);
                r.hold(x, p, r.dir(x, -1.0, 0.0, 0.2), 0.0145, r.dir(x, 1.0, -0.5, -0.4), 0.0, 4.0);
            }
        }
        4 => {
            trx_lean(r, mix(-40.0, -22.0, a), false);
            for x in LR {
                let f = r.trunk;
                r.arm(f, x, mix(86.0, 150.0, a), mix(90.0, 40.0, a), 8.0, v3(-0.3, -1.0, 0.0), Hand::Sup(0.0));
            }
        }
        5 => {
            trx_lean(r, mix(30.0, 44.0, a), true);
            for x in LR {
                let f = r.trunk;
                r.arm(f, x, mix(60.0, 165.0, a), 86.0, 8.0, v3(0.0, -1.0, 0.2), Hand::Sup(-70.0));
            }
        }
        _ => {
            trx_lean(r, mix(-44.0, -32.0, a), false);
            for x in LR {
                let p = r.at_chest(x, mix(0.10, r.sh_w + 0.02, a), mix(l * 0.95, r.front + 0.04, a), mix(-0.04, -0.24, a));
                r.hold(x, p, r.dir(x, 0.0, 0.1, 1.0), 0.0145, r.dir(x, 0.3, -0.9, -0.5), 0.0, 10.0 - 20.0 * a);
            }
        }
    }
    for x in LR {
        r.close(x, 0.0145);
    }
    trx_straps(r);
}
