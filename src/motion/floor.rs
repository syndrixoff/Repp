//! Core work, cardio, stretching and yoga. `a` is the effort or depth of the stretch, `t` the position in the cycle (0..1).
use super::base::*;
use super::gear::*;
use super::lower::{hands_behind, on_palms, side_arms};
use super::rig::*;
use super::upper::{load, pike, toes_down, trx_straps};
use min_engine::render_3d::{v3, Xf, M3, V3};
use std::f32::consts::{PI, TAU};

fn arms_on_floor(r: &mut Rig, lat: f32) {
    for x in LR {
        let p = v3(sg(x) * lat, r.shoulder(x).y - (r.uarm + r.farm) * 0.94, 0.035);
        r.reach(x, p, v3(sg(x), 0.0, 0.0), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
    }
}
fn arms_overhead(r: &mut Rig, spread: f32) {
    for x in LR {
        let f = r.trunk;
        r.arm(f, x, 170.0 - spread, 20.0, 6.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
    }
}

// ---------------------------------------------------------------- core
/// Curl-ups. k: 0 crunch, 1 sit-up, 2 decline, 3 legs up, 4 oblique, 5 kneeling cable, 6 machine, 7 ball/dome, 8 arms straight up, 9 side
pub fn crunch(r: &mut Rig, o: &O, a: f32, t: f32) {
    let a = if o.k == 4 { twin(t).1 } else { a };
    match o.k {
        5 => {
            r.kneel(None, 18.0);
            let h = r.hips();
            r.body(mix(22.0, 46.0, a), mix(2.0, 62.0, a), if o.sup == 4.0 { 14.0 * a } else { 0.0 }, 0.0, 12.0 * a);
            r.hips_at(v3(0.0, 0.16, h.z - 0.06));
            for x in LR {
                let k = v3(sg(x) * 0.12, 0.0, 0.055);
                r.leg_ik(x, k + v3(0.0, r.shank, 0.015), FW + DN * 0.35, Some(M3::rot(V3::X, 165.0)));
            }
            for x in LR {
                let p = r.head() + r.trunk * Rig::out(x, 0.12, 0.10, 0.06);
                r.hold(x, p, r.dir(x, 0.1, -0.3, 1.0), 0.0145, r.dir(x, 0.5, 0.9, -0.6), 0.0, 6.0);
            }
            load(r, &O { k: 11, g: G::Cable, side: 0, ..*o }, v3(0.0, -0.80, 2.05), false);
            return;
        }
        6 => {
            let z = r.seat_z() + 0.07;
            r.sit(z, 0.0);
            let h = r.hips();
            r.machine_seat(2.0, true);
            r.body(mix(-2.0, 12.0, a), mix(0.0, 44.0, a), 0.0, 0.0, 10.0 * a);
            r.hips_at(h);
            for x in LR {
                r.plant(x, 0.16, r.thigh + 0.06, 0.0, 8.0, 0.0);
                let p = r.at_chest(x, 0.15, 0.15, 0.06);
                r.hold(x, p, r.dir(x, 0.0, -0.3, 1.0), 0.0145, r.dir(x, 0.5, 0.6, -1.0), 0.0, 6.0);
                r.stub(x, 0.0145);
            }
            let c = r.chest() + r.trunk * v3(0.0, -r.front - 0.04, -0.06);
            r.roller(c, V3::X, 0.18, 0.05);
            return;
        }
        9 => {
            r.side_lying(R);
            let h = r.hips();
            let m = r.pelvis;
            r.body_m(m, 0.0, 26.0 * a, 0.0, 0.0);
            r.hips_at(h);
            for x in LR {
                r.leg_fk(x, 30.0, 0.0, 0.0, 50.0, 10.0);
            }
            r.hands_at_head();
            return;
        }
        _ => {}
    }
    let full = o.k == 1 || (o.k == 2 && o.sup != 1.0);
    let z = match o.k {
        2 => 0.50 + r.lie,
        7 => 0.50,
        _ => r.lie,
    };
    let dec = if o.k == 2 { -16.0 } else { 0.0 };
    let up = if full { a } else { 0.0 };
    let curl = if full { (a * PI).sin() * 26.0 + 22.0 * a } else { 52.0 * a };
    let twist = match o.k {
        4 => (if t < 0.5 { 1.0 } else { -1.0 }) * 34.0 * a * if o.side == 3 { 1.0 } else { 1.0 },
        _ => 0.0,
    };
    r.body(-90.0 + dec + up * if o.k == 2 { 78.0 } else { 70.0 }, curl, 0.0, twist, 8.0 * a);
    r.hips_at(v3(0.0, 0.0, z));
    for x in LR {
        match o.k {
            2 => {
                let m = M3::rot(V3::X, -90.0 + dec);
                let w = r.hips() + m * Rig::out(x, 0.12, 0.14, -0.50) + v3(0.0, -0.02, -0.06);
                r.leg_ik(x, w, v3(0.0, -0.4, 1.0), None);
            }
            3 => r.leg_fk(x, 90.0 + dec, 2.0, 0.0, if o.inc == 1.0 { 4.0 } else { 88.0 }, 10.0),
            7 => r.plant(x, 0.17, 0.46, 0.0, 8.0, 0.0),
            _ if o.sup == 5.0 => r.leg_ik(x, v3(sg(x) * 0.12, -0.62, 0.07), v3(sg(x), -0.2, 0.25), Some(M3::rot(V3::X, -60.0))),
            _ => r.plant(x, 0.14, 0.52, 0.0, 6.0, 0.0),
        }
    }
    if o.k == 2 {
        let h = r.hips();
        r.bench(h, dec);
    } else if o.k == 7 {
        if o.inc == 1.0 {
            dome_at(r, 0.16);
            r.shift_by(V3::Z * -0.10);
            for x in LR {
                r.plant(x, 0.17, 0.46, 0.0, 8.0, 0.0);
            }
        } else {
            let h = r.hips();
            r.ball_at(v3(0.0, h.y + 0.14, 0.28), 0.28, BALL);
        }
    } else {
        r.mat(-0.95, 0.95);
    }
    match o.g {
        G::None | G::Band if o.k == 8 || o.sup == 5.0 => {
            for x in LR {
                let s = r.shoulder(x);
                r.reach(x, s + v3(0.0, -0.22 * a, 1.0) * ((r.uarm + r.farm) * 0.97), v3(sg(x), 0.4, 0.0), Hand::Sup(0.0), 0.0, 10.0 * a, 0.0);
            }
        }
        G::None | G::Band if o.sup == 7.0 => r.arms_crossed(),
        G::None | G::Band => r.hands_at_head(),
        _ => {
            for x in LR {
                let p = r.at_chest(x, 0.12, r.front + 0.07, -0.08);
                r.hold(x, p, r.dir(x, 0.0, 0.0, 1.0), 0.0145, r.dir(x, 0.7, 0.0, -1.0), 0.0, 8.0);
            }
            let c = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
            if o.g == G::Db {
                r.gear.push(("dumbbell", Xf::new(M3::ID, c)));
            } else if o.g == G::Kb {
                r.gear.push(("kettlebell", Xf::new(r.trunk, c + r.trunk * V3::Z * 0.1)));
            } else {
                r.plate(c, r.trunk * V3::Y, 0.17);
            }
        }
    }
}
fn dome_at(r: &mut Rig, y: f32) {
    super::lower::dome(r, y, false);
}

/// Lying leg work. k: 0 leg raise, 1 reverse crunch, 2 bicycle, 3 flutter, 4 scissors, 5 wipers, 6 V-up, 7 dead bug, 8 hollow, 9 knee tuck,
/// 10 toe touch, 11 heel taps, 12 dragon flag, 13 wheel/circles, 14 jackknife alternate, 15 candle/roll over, 16 seated tuck, 17 six inch hold, 18 toe taps
pub fn leg_core(r: &mut Rig, o: &O, a: f32, t: f32) {
    let s1 = (t * TAU).sin();
    let half = t < 0.5;
    let z0 = r.lie + if o.g == G::Machine { 0.44 } else { 0.0 };
    match o.k {
        6 | 14 | 16 => {
            let k = a;
            r.body(mix(-84.0, -38.0, k), 10.0 + 14.0 * k, 0.0, 0.0, 4.0);
            r.hips_at(v3(0.0, 0.0, z0));
            for x in LR {
                let f = if o.k == 14 && (half != (x == L)) { 4.0 } else { mix(6.0, 58.0, k) };
                let tuck = o.k == 16;
                r.leg_fk(x, if tuck { mix(22.0, 106.0, k) } else { f }, 1.0, 0.0, if tuck { mix(14.0, 96.0, k) } else { 4.0 }, 30.0);
            }
            if o.k == 16 {
                hands_behind(r);
            } else {
                for x in LR {
                    let f = r.trunk;
                    // from overhead, over the face, to the shins
                    let top = r.foot(x).lerp(r.knee(x), 0.25);
                    let s = r.shoulder(x);
                    let k = (k * 1.15).min(1.0);
                    let d = (f * v3(sg(x) * 0.12, -0.15, 1.0)).lerp((top - s).unit(), k) + f * FW * (0.8 * (k * PI).sin());
                    r.reach(x, s + d.unit() * ((r.uarm + r.farm) * 0.97), v3(sg(x), 0.3, 0.0), Hand::Sup(-60.0), 0.0, 10.0 * k, 0.0);
                }
            }
        }
        12 => {
            let lift = mix(8.0, 76.0, 1.0 - a);
            r.body(-90.0 - lift, 0.0, 0.0, 0.0, lift * 0.75);
            r.hips_at(v3(0.0, 0.0, 1.0));
            for x in LR {
                r.leg_fk(x, 2.0, 1.0, 0.0, if o.sup == 5.0 { 90.0 } else { 3.0 }, 35.0);
            }
            let c = r.chest();
            let z = 0.44 + 0.10;
            r.shift_by(v3(0.0, 0.30 - c.y, z - c.z));
            let b = v3(0.0, -0.10, 0.0);
            r.gear.push(("bench", Xf::new(M3::ID, b + V3::Y * 0.02)));
            for x in LR {
                let p = v3(sg(x) * 0.15, 0.44, 0.44);
                r.hold(x, p, v3(0.0, -0.3, 1.0), 0.025, v3(sg(x) * 0.6, 0.2, 1.0), 0.0, 0.0);
            }
            return;
        }
        15 => {
            let k = a;
            r.body(mix(-90.0, -158.0, k), mix(0.0, 22.0, k), 0.0, 0.0, mix(0.0, 50.0, k));
            r.hips_at(v3(0.0, 0.0, 1.0));
            for x in LR {
                r.leg_fk(x, mix(86.0, if o.sup == 5.0 { 20.0 } else { 108.0 }, k), 1.0, 0.0, 4.0, 30.0);
            }
            let c = r.chest();
            r.shift_by(v3(0.0, 0.40 - c.y, mix(r.back, 0.11, k) - c.z));
            arms_on_floor(r, 0.28);
        }
        _ => {
            let curl = match o.k {
                2 | 10 => 34.0,
                8 | 17 => 22.0,
                11 => 24.0,
                _ => 0.0,
            };
            let c = if o.k == 10 { curl * a } else { curl };
            let tw = if o.k == 2 { -26.0 * s1 } else { 0.0 };
            let side = if o.k == 11 { 16.0 * s1 } else { 0.0 };
            let lift = if o.k == 1 || (o.k == 0 && o.sup == 3.0) { 26.0 * ease((a - 0.45) / 0.55) } else { 0.0 };
            r.body(-90.0 - lift, c + lift * 0.9, side, tw, if o.k == 8 || o.k == 17 { 4.0 } else { c * 0.25 });
            r.hips_at(v3(0.0, 0.0, z0 + lift * 0.004));
            for x in LR {
                let s = if x == L { s1 } else { -s1 };
                match o.k {
                    0 => r.leg_fk(x, mix(6.0, 88.0, a) + lift * 0.4, 1.0, 0.0, 4.0, 30.0),
                    1 | 9 => r.leg_fk(x, mix(if o.k == 9 { 16.0 } else { 78.0 }, 116.0, a) + lift * 0.4, 1.0, 0.0, mix(if o.k == 9 { 12.0 } else { 84.0 }, 112.0, a), 20.0),
                    2 => r.leg_fk(x, 58.0 + 42.0 * s, 1.0, 0.0, 58.0 + 48.0 * s, 25.0),
                    3 => r.leg_fk(x, 16.0 + 9.0 * (if x == L { 1.0 } else { -1.0 }) * (t * TAU * 3.0).sin(), 1.0, 0.0, 5.0, 35.0),
                    4 => r.leg_fk(x, 26.0 + 5.0 * s, 8.0 + 14.0 * (0.5 + 0.5 * (t * TAU * 2.0).cos()) - 10.0, 0.0, 4.0, 35.0),
                    5 => {
                        let w = 52.0 * s1;
                        let p = r.pelvis;
                        r.pelvis = p * M3::rot(V3::Y, 0.0);
                        let m = M3::rot(V3::Y, w);
                        let keep = r.pelvis;
                        r.pelvis = m * keep;
                        r.leg_fk(x, 88.0, 1.0, 0.0, if o.sup == 5.0 { 90.0 } else { 6.0 }, 20.0);
                        r.pelvis = keep;
                    }
                    7 => {
                        let act = (half && x == R) || (!half && x == L);
                        let k = if act && !o.iso { ((t * 2.0 % 1.0) * PI).sin() } else { 0.0 };
                        r.leg_fk(x, mix(90.0, 14.0, k), 1.0, 0.0, mix(90.0, 12.0, k), 0.0);
                    }
                    8 => r.leg_fk(x, if o.sup == 5.0 { 60.0 } else { 20.0 }, 1.0, 0.0, if o.sup == 5.0 { 80.0 } else { 3.0 }, 35.0),
                    10 => r.leg_fk(x, 90.0, 1.0, 0.0, 4.0, 0.0),
                    11 => r.plant(x, 0.16, 0.40, 0.0, 6.0, 0.0),
                    13 => {
                        let (s, c) = (t * TAU).sin_cos();
                        r.leg_fk(x, 56.0 - 34.0 * c, if x == L { 14.0 * s } else { -14.0 * s } + 1.0, 0.0, 5.0, 30.0);
                    }
                    18 => {
                        let act = (half && x == R) || (!half && x == L);
                        let k = if act { ((t * 2.0 % 1.0) * PI).sin() } else { 0.0 };
                        r.leg_fk(x, mix(90.0, 46.0, k), 1.0, 0.0, 88.0, 20.0);
                    }
                    _ => r.leg_fk(x, 12.0, 1.0, 0.0, 3.0, 35.0),
                }
            }
            if o.k == 8 && o.inc == 1.0 {
                // rocking
                let w = 8.0 * s1;
                let h = r.hips();
                r.body(-90.0 + w, 22.0, 0.0, 0.0, 4.0);
                r.hips_at(h + V3::Z * (0.012 * s1.abs()));
                for x in LR {
                    r.leg_fk(x, 20.0, 1.0, 0.0, 3.0, 35.0);
                }
            }
            match o.k {
                2 => r.hands_at_head(),
                7 => {
                    for x in LR {
                        let act = (half && x == L) || (!half && x == R);
                        let k = if act && !o.iso { ((t * 2.0 % 1.0) * PI).sin() } else { 0.0 };
                        let f = r.trunk;
                        r.arm(f, x, mix(90.0, 168.0, k), 88.0, 4.0, v3(0.0, 0.0, 1.0), Hand::Sup(0.0));
                    }
                }
                8 | 17 if o.sup != 5.0 && o.k == 8 => arms_overhead(r, 0.0),
                10 => {
                    for x in LR {
                        let s = r.shoulder(x);
                        let d = (r.foot(x) - s).unit();
                        r.reach(x, s + d * (r.uarm + r.farm) * 0.97, v3(sg(x), 0.3, 0.0), Hand::Sup(-60.0), 0.0, 12.0 * a, 0.0);
                    }
                }
                11 => {
                    for x in LR {
                        let p = v3(sg(x) * 0.28, r.hips().y - 0.12 - 0.07 * sg(x) * s1, 0.07);
                        r.reach(x, p, v3(sg(x), 0.0, 0.8), Hand::Sup(-10.0), 0.0, 0.0, 0.0);
                    }
                }
                _ if o.g == G::Machine => arms_on_floor_at(r, 0.36),
                _ => arms_on_floor(r, if o.k == 5 { 0.62 } else { 0.24 }),
            }
        }
    }
    if o.g == G::Machine {
        r.gear.push(("bench", Xf::new(M3::ID, v3(0.0, 0.34, 0.0))));
    } else {
        r.mat(-0.95, 1.0);
    }
}

/// Hanging or supported leg raises. k: 0 hanging knees, 1 hanging straight, 2 toes to bar, 3 captain's chair knees, 4 captain's chair straight,
/// 5 L-sit on floor/bars, 6 hold tucked, 7 kipping, 8 hanging L hold, 9 side swing
pub fn hang_core(r: &mut Rig, o: &O, a: f32, t: f32) {
    let a = if o.iso { 0.95 + 0.03 * a } else { a };
    match o.k {
        3 | 4 => {
            let z = 1.14 * r.s();
            r.body(-6.0, 10.0 * a, 0.0, 0.0, 6.0);
            r.hips_at(v3(0.0, 0.0, 1.0));
            let c = r.chest();
            let want = z + r.uarm + 0.05;
            r.shift_by(v3(0.0, -c.y, want - c.z));
            for x in LR {
                r.leg_fk(x, mix(4.0, 92.0, a), 1.0, 0.0, if o.k == 3 { mix(10.0, 100.0, a) } else { 5.0 }, 25.0);
                let s = r.shoulder(x);
                let e = v3(sg(x) * 0.25, s.y, z + 0.045);
                r.reach(x, e + v3(0.0, -r.farm, 0.02), v3(0.0, 0.3, -1.0), Hand::Sup(0.0), 6.0, 0.0, 0.0);
                r.close(x, 0.0145);
                r.pad(v3(sg(x) * 0.25, s.y - 0.14, z - 0.035), M3::ID, v3(0.055, 0.21, 0.03));
                r.stub(x, 0.0145);
                r.post(v3(sg(x) * 0.31, s.y + 0.28, 0.0), v3(sg(x) * 0.31, s.y + 0.28, z + 0.1));
                r.prop.rod(v3(sg(x) * 0.31, s.y + 0.28, z - 0.06), v3(sg(x) * 0.25, s.y, z - 0.06), 0.02, FRAME);
                r.prop.rod(v3(sg(x) * 0.31, s.y - 0.35, 0.03), v3(sg(x) * 0.31, s.y + 0.5, 0.03), 0.028, FRAME);
            }
            let c = r.chest();
            r.pad(c + v3(0.0, r.back + 0.06, -0.20), M3::ID, v3(0.14, 0.035, 0.28));
        }
        5 => {
            let on_bars = o.g != G::None;
            let hz = if o.g == G::Trx { 0.9 } else if on_bars { 0.80 } else if o.sup == 5.0 { 0.46 } else { 0.12 };
            r.body(6.0, 10.0, 0.0, 0.0, 0.0);
            r.hips_at(v3(0.0, 0.0, 1.0));
            let c = r.chest();
            r.shift_by(v3(0.0, -c.y, hz + r.arm_len() * 0.95 - c.z));
            for x in LR {
                if o.sup == 5.0 {
                    r.leg_fk(x, 108.0, 1.0, 0.0, 112.0, 25.0);
                } else {
                    r.leg_fk(x, if o.sup == 3.0 { 112.0 } else { 92.0 }, if o.sup == 4.0 { 34.0 } else { 1.0 }, 0.0, 4.0, 35.0);
                }
                r.hold(x, v3(sg(x) * 0.25, 0.0, hz), FW, 0.0175, v3(sg(x) * 0.2, 1.0, 0.0), -6.0, 0.0);
            }
            if o.g == G::Trx {
                for x in LR {
                    let h = r.handle(x, 0.0175).0;
                    super::upper::ring(r, h, V3::Y);
                    r.strap(h + V3::Z * 0.22, v3(h.x, h.y, 2.8));
                }
            } else {
                r.parallel_bars(0.0, hz, 0.25);
            }
        }
        _ => {
            let z = 2.22 * r.s();
            let sw = if o.k == 7 { (t * TAU).sin() } else { 0.0 };
            r.hang(z, if o.k == 7 { (a - 0.2).max(0.0) } else { 0.0 }, mix(0.0, if o.k == 2 { -46.0 } else { -14.0 }, a) + sw * 16.0);
            for x in LR {
                match o.k {
                    0 | 6 => r.leg_fk(x, mix(4.0, 106.0, a), 1.0, 0.0, mix(10.0, 108.0, a), 25.0),
                    2 => r.leg_fk(x, mix(4.0, 128.0, a), 1.0, 0.0, 5.0, 25.0),
                    7 => r.leg_fk(x, 20.0 - sw * 34.0, 1.0, 0.0, 14.0, 30.0),
                    9 => {
                        let k = (t * TAU).sin();
                        let keep = r.pelvis;
                        r.pelvis = M3::rot(V3::Z, 46.0 * k) * keep;
                        r.leg_fk(x, 84.0, 1.0, 0.0, 70.0, 20.0);
                        r.pelvis = keep;
                    }
                    _ => r.leg_fk(x, mix(4.0, 90.0, a), 1.0, 0.0, 5.0, 25.0),
                }
            }
            if o.g == G::Ez {
                // feet resting on something in front is drawn by the caller
            }
            for x in LR {
                let h = v3(sg(x) * 0.25, 0.0, z);
                r.hold(x, h, if o.g == G::Trx { BK } else { V3::X * -sg(x) }, 0.0145, r.dir(x, 0.6, 0.1, -1.0), 10.0, 0.0);
            }
            if o.g == G::Trx {
                for x in LR {
                    let h = r.handle(x, 0.0145).0;
                    super::upper::ring(r, h, V3::Y);
                    r.strap(h + V3::Z * 0.22, v3(h.x, h.y, 3.0));
                }
            } else {
                r.high_bar(v3(0.0, 0.0, z), 0.72);
            }
        }
    }
}

/// Planks. k: 0 forearm, 1 high, 2 side, 3 reverse, 4 mountain climber, 5 jacks, 6 bear hold, 7 bird dog, 8 reach/taps, 9 knee to elbow, 10 up-down,
/// 11 side with leg lift, 12 TRX tuck/pike, 13 ab wheel, 14 inchworm, 15 body saw, 16 ball tuck, 17 feet raised, 18 leg lift, 19 side dips, 20 squat thrust
pub fn plank(r: &mut Rig, o: &O, a: f32, t: f32) {
    let l = r.arm_len() * 0.93;
    let half = t < 0.5;
    let pulse = ((t * 2.0 % 1.0) * PI).sin();
    match o.k {
        2 | 11 | 19 => {
            let down = if o.side == 2 { R } else { L };
            let dip = if o.k == 19 { 0.14 * a } else { 0.0 };
            let straight = o.sup == 3.0;
            let m0 = if down == R { M3(V3::Z, V3::X, V3::Y) } else { M3(-V3::Z, -V3::X, V3::Y) };
            let sh = if straight { l } else { r.uarm + 0.05 };
            // line from shoulder to feet
            let len = r.torso + r.leg_at(3.0);
            let roll = ((sh - 0.10) / len).asin().to_degrees();
            let m = M3::rot(V3::X, roll) * m0;
            r.body_m(m, 0.0, if o.k == 19 { sg(down) * -10.0 * a } else { 0.0 }, 0.0, 0.0);
            r.hips_at(v3(0.0, 0.0, 1.0));
            let s = r.shoulder(down);
            r.shift_by(v3(0.0, -s.y, sh - s.z - dip));
            let h = r.hips();
            for x in LR {
                if o.g == G::None && o.sup == 1.0 {
                    r.leg_fk(x, 4.0, 0.0, 0.0, 88.0, 20.0);
                } else if o.k == 11 && x != down {
                    r.leg_fk(x, 0.0, mix(4.0, 34.0, a), 0.0, 4.0, 0.0);
                } else {
                    let z = if o.g == G::Trx { 0.34 } else { 0.07 + if x == down { 0.0 } else { 0.07 } };
                    let dy = (r.leg_at(3.0).powi(2) - (h.z - z).powi(2)).max(0.1).sqrt();
                    r.leg_ik(x, v3(h.x + (m * FW).x * if x == down { -0.02 } else { 0.03 }, h.y - dy, z), m * FW, None);
                }
            }
            let f = m * FW;
            let s = r.shoulder(down);
            if straight {
                r.palm(down, v3(s.x, s.y, 0.0), f, V3::Z, v3(f.x * -1.0, 0.3, 0.0));
            } else {
                r.reach(down, v3(s.x + f.x * r.farm, s.y, 0.045), DN, Hand::Sup(-60.0), 0.0, 0.0, 0.0);
                r.close(down, 0.009);
            }
            let up = 1 - down;
            if o.sup == 4.0 || o.k == 19 {
                let p = r.shoulder(up) + V3::Z * ((r.uarm + r.farm) * 0.97);
                r.reach(up, p, v3(0.0, 1.0, 0.0), Hand::Sup(0.0), 0.0, 0.0, 0.0);
            } else {
                r.hand_on_hip(up);
            }
            if o.g == G::Trx {
                let p = r.foot(up);
                r.strap(p, v3(0.0, p.y - 0.05, 2.4));
            }
            if o.g == G::Kb {
                let p = r.shoulder(up) + V3::Z * ((r.uarm + r.farm) * 0.97);
                r.hold(up, p, v3(0.0, -1.0, 0.0), 0.0175, v3(0.0, 1.0, 0.0), 0.0, 0.0);
                r.in_hand(up, "kettlebell", 0.0175, v3(-f.x, 0.0, -0.3));
            }
            r.mat(-1.2, 0.5);
        }
        3 => {
            let sh = if o.sup == 2.0 { r.uarm + 0.04 } else { l };
            let table = o.sup == 5.0;
            let dip = if o.iso { 0.0 } else { 0.16 * (1.0 - a) };
            if table {
                r.body(-90.0, 0.0, 0.0, 0.0, 10.0);
                r.hips_at(v3(0.0, 0.0, r.shank + r.ankle + 0.02 - dip));
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, 0.0));
                let h = r.hips();
                for x in LR {
                    r.plant(x, 0.16, -h.y + r.thigh + 0.06, 0.0, 6.0, 0.0);
                }
            } else {
                let len = r.torso + r.leg_at(2.0);
                let s = ((sh - 0.10) / len).asin().to_degrees();
                r.body(-90.0 + s, 0.0, 0.0, 0.0, 10.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, sh - c.z - dip * 0.4));
                let h = r.hips();
                r.shift_by(V3::Z * 0.0);
                for x in LR {
                    let z = 0.085;
                    let dy = (r.leg_at(3.0).powi(2) - (h.z - z).powi(2)).max(0.1).sqrt();
                    let lift = if o.k == 3 && o.inc == 1.0 && ((x == L) == half) { pulse * 0.42 } else { 0.0 };
                    r.leg_ik(x, v3(sg(x) * 0.10, h.y - dy, z + lift), V3::Z, Some(M3::rot(V3::X, -50.0)));
                }
            }
            for x in LR {
                let s = r.shoulder(x);
                if o.sup == 2.0 {
                    r.reach(x, v3(s.x, s.y - r.farm, 0.045), DN + BK * 0.1, Hand::Sup(-80.0), 0.0, 0.0, 0.0);
                } else {
                    r.palm(x, v3(s.x * 1.1, s.y + 0.02, 0.0), if table { FW } else { v3(sg(x) * 0.5, 0.9, 0.0) }, V3::Z, v3(sg(x) * 0.2, 1.0, 0.0));
                }
            }
            r.mat(-1.2, 0.6);
        }
        6 => {
            r.body(86.0, 0.0, 0.0, 0.0, -10.0);
            r.hips_at(v3(0.0, 0.0, r.thigh + 0.16));
            for x in LR {
                let h = r.hip(x);
                r.plant_r(x, v3(sg(x) * 0.11, h.y + r.shank * 0.86, 0.0), M3::rot(V3::X, 62.0), FW + DN * 0.2);
            }
            on_palms(r);
            r.mat(-0.8, 0.8);
        }
        7 => {
            r.all_fours(0.0, -10.0);
            on_palms(r);
            let x = if o.side == 1 || (o.side != 2 && half) { L } else { R };
            let k = if o.iso { 1.0 } else if o.side == 0 || o.side == 3 { ease(pulse * 1.15) } else { a };
            r.leg_fk(1 - x, mix(84.0, -4.0, k), 1.0, 0.0, mix(92.0, 4.0, k), 10.0);
            let s = r.shoulder(x);
            let dn = v3(s.x * 1.05, s.y - 0.02, 0.07);
            let out = v3(s.x, s.y - (r.uarm + r.farm) * 0.97, s.z + 0.03);
            if k > 0.05 {
                r.reach(x, dn.lerp(out, k), v3(sg(x) * 0.4, 0.6, -0.4), Hand::Sup(0.0), 0.0, 8.0 * k, 0.0);
            }
        }
        13 => {
            let k = a;
            let reach = mix(0.22, 0.78, k);
            // kneeling, hips follow the hands
            let pit = mix(58.0, 92.0, k);
            r.body(pit, mix(26.0, 4.0, k), 0.0, 0.0, -6.0);
            let th = mix(12.0, 58.0, k).to_radians();
            r.hips_at(v3(0.0, -th.sin() * r.thigh, 0.055 + th.cos() * r.thigh));
            for x in LR {
                r.leg_ik(x, v3(sg(x) * 0.10, r.shank, 0.09), FW, Some(M3::rot(V3::X, 120.0)));
            }
            let s = r.chest();
            let y = s.y - ((r.arm_len() * 0.96).powi(2) - (s.z - 0.09).powi(2)).max(0.004).sqrt().max(reach * 0.1);
            for x in LR {
                r.hold(x, v3(sg(x) * if o.g == G::Bb { 0.22 } else { 0.12 }, y, if o.g == G::Bb { PLATE } else { 0.09 }), V3::X * -sg(x), 0.0145, v3(sg(x), 0.5, 0.5), 0.0, 10.0 * k);
            }
            if o.g == G::Bb {
                r.bar_in_hands(0.0145, 1.9, PLATE);
            } else if o.g == G::Trx {
                for x in LR {
                    let h = r.stub(x, 0.0145);
                    r.strap(h, v3(0.0, h.y + 0.5, 2.3));
                }
            } else {
                r.gear.push(("ab_wheel", Xf::new(M3::rot(V3::X, k * 400.0), v3(0.0, y, 0.09))));
            }
            r.mat(-0.15, 0.65);
        }
        12 | 16 => {
            let pk = o.sup == 2.0;
            let sh = l;
            let fz = if o.k == 16 { 0.56 } else { 0.34 };
            if pk {
                let f = mix(4.0, 62.0, a);
                r.body(84.0 + f, 0.0, 0.0, 0.0, -8.0);
            } else {
                r.body(mix(84.0, 92.0, a), 14.0 * a, 0.0, 0.0, -8.0);
            }
            r.hips_at(v3(0.0, 0.0, 1.0));
            let c = r.chest();
            r.shift_by(v3(0.0, -c.y, sh - c.z));
            let h = r.hips();
            for x in LR {
                let leg = if pk { r.leg_at(3.0) } else { r.leg_at(mix(4.0, 112.0, a)) };
                let dz = (h.z - fz).clamp(-leg * 0.95, leg * 0.95);
                let dy = (leg * leg - dz * dz).max(0.0).sqrt();
                r.leg_ik(x, v3(sg(x) * 0.08, h.y + dy, fz), DN + FW * 0.5, Some(M3::rot(V3::X, 110.0)));
            }
            r.plank_hands(r.sh_w + 0.03, 0.0, 0.02, 4.0, 0.6);
            let f = r.foot(L);
            if o.k == 16 {
                r.ball_at(v3(0.0, f.y - 0.06, 0.265), 0.265, BALL);
            } else {
                for x in LR {
                    let p = r.foot(x);
                    r.strap(p, v3(0.0, r.chest().y + 1.25, 2.4));
                }
            }
        }
        14 | 20 => {
            // fold, walk out, walk back, stand
            let k = if o.k == 14 { 1.0 - (2.0 * t - 1.0).abs() } else { a };
            let k = if o.k == 14 && o.sup == 2.0 { 0.40 + 0.60 * ease(k) } else { k };
            if o.k == 20 {
                let j = ease(a);
                let sh = l;
                r.body(mix(96.0, 78.0, j), mix(20.0, 0.0, j), 0.0, 0.0, -10.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, sh - c.z));
                let h = r.hips();
                for x in LR {
                    let y = mix(h.y + 0.10, h.y + r.leg_at(4.0) * 0.96, j);
                    r.leg_ik(x, v3(sg(x) * 0.12, y, 0.13 + 0.10 * (j * PI).sin()), v3(sg(x) * 0.3, -1.0, -0.2), Some(M3::rot(V3::X, mix(40.0, 74.0, j))));
                }
                r.plank_hands(r.sh_w + 0.04, 0.0, 0.02, 4.0, 0.6);
            } else if k < 0.22 {
                let f = ease(k / 0.22);
                r.hinge_pose(88.0 * f, 14.0 * f);
                for x in LR {
                    let s = r.shoulder(x);
                    r.reach(x, v3(s.x, s.y - 0.02, s.z - (r.uarm + r.farm) * 0.97), v3(sg(x), 0.5, 0.0), Hand::Sup(-40.0), 0.0, 0.0, 0.0);
                }
            } else {
                let w = (k - 0.22) / 0.78;
                pike(r, mix(l * 0.72, l, w), mix(80.0, 0.0, ease(w)));
                if w > 0.9 {
                    toes_down(r);
                }
                let st = (t * TAU * 6.0).sin() * 0.05 * (1.0 - w);
                r.plank_hands(r.sh_w + 0.03, 0.0, 0.02 + st, 4.0, 0.6);
            }
            if o.k == 14 {
                let y = r.toe(L).y;
                r.shift_by(v3(0.0, 0.75 - y, 0.0));
            }
            r.mat(-0.7, 1.5);
        }
        _ => {
            let fore = o.k == 0 || o.k == 15 || (o.k == 10 && false);
            let low = o.k == 10;
            let pd = if low { 1.0 - ease((1.0 - (2.0 * t - 1.0).abs()) * 2.4 - 0.5) } else { 0.0 };
            let up = if low { pd } else { 1.0 };
            let sh = if fore { r.uarm + 0.05 } else if low { mix(r.uarm + 0.05, l, up) } else { l };
            let saw = if o.k == 15 { 0.10 * (t * TAU).sin() } else { 0.0 };
            let hz = if o.k == 1 && o.inc > 0.0 && o.sup != 3.0 { o.inc } else { 0.0 };
            let toes = if o.k == 17 || o.sup == 3.0 { if o.inc > 0.0 { o.inc } else { 0.44 } } else { 0.0 };
            r.plank(sh, hz, toes, if o.k == 10 || o.k == 8 { 3.0 } else { 0.0 });
            if o.k == 15 {
                r.shift_by(V3::Y * saw);
            }
            if fore || (low && up < 0.3) {
                r.forearms(r.sh_w + 0.01, hz);
            } else {
                r.plank_hands(r.sh_w + 0.04, hz, 0.02, 4.0, 0.6);
            }
            let x = if half { L } else { R };
            match o.k {
                4 | 9 => {
                    let h = r.hip(x);
                    let f = r.foot(x);
                    let cross = if o.sup == 2.0 { -0.14 } else if o.k == 9 { 0.20 } else { 0.0 };
                    let k = pulse;
                    let to = v3(h.x + sg(x) * cross, h.y - 0.06, 0.24);
                    r.leg_ik(x, f.lerp(to, k), v3(sg(x) * if o.k == 9 { 0.8 } else { 0.0 }, -1.0, -0.1), None);
                }
                5 => {
                    let k = 0.5 - 0.5 * (t * TAU * 2.0).cos();
                    for s in LR {
                        let p = r.toe(s);
                        r.plant_r(s, v3(sg(s) * mix(0.07, 0.38, k), p.y, 0.05 * (k * PI).sin()), M3::rot(V3::X, 68.0), DN);
                    }
                }
                8 => {
                    let s = r.shoulder(x);
                    let dn = v3(sg(x) * (r.sh_w + 0.04), s.y - 0.02, 0.07);
                    let to = if o.sup == 2.0 { r.foot(1 - x) + v3(0.0, -0.28, 0.06) } else { v3(s.x, s.y - 0.56, s.z + 0.02) };
                    r.reach(x, dn.lerp(to, pulse), v3(sg(x) * 0.6, 0.6, 0.0), Hand::Sup(0.0), 0.0, 8.0 * pulse, 0.0);
                }
                18 => {
                    r.leg_fk(x, -20.0 * pulse, 2.0, 0.0, 3.0, 10.0);
                }
                _ => {}
            }
            if toes > 0.0 {
                let y = r.toe(L).y;
                if o.g == G::Trx {
                    for x in LR {
                        let p = r.foot(x);
                        r.strap(p, v3(0.0, p.y - 0.05, 2.4));
                    }
                } else {
                    r.gear.push(("bench", Xf::new(M3::rot(V3::Z, 90.0), v3(0.0, y + 0.02, 0.0))));
                }
            } else if hz > 0.0 {
                let y = r.chest().y;
                if o.k == 1 && o.sup == 6.0 {
                    super::lower::dome(r, y, true);
                } else {
                    r.step_box(v3(0.0, y - 0.04, hz * 0.5), v3(0.36, 0.18, hz * 0.5));
                }
            } else {
                r.mat(-0.6, 1.5);
            }
        }
    }
}
impl Rig<'_> {
    /// Standing fold used by walking and stretching movements.
    pub fn hinge_pose(&mut self, ang: f32, knee: f32) {
        self.balance = true;
        self.body(ang, ang * 0.35, 0.0, 0.0, ang * 0.1);
        self.legs_under(0.12, 6.0, knee);
    }
}

/// Turning the trunk. k: 0 seated Russian twist, 1 wood chop high to low, 2 low to high, 3 Pallof press, 4 standing level rotation,
/// 5 landmine, 6 machine, 7 standing side bend, 8 side bend on roman chair, 9 side throw
pub fn twist(r: &mut Rig, o: &O, a: f32, t: f32) {
    let s = (t * TAU).sin();
    match o.k {
        0 => {
            let tw = 48.0 * s;
            r.body(-38.0, 16.0, 0.0, tw, 4.0);
            r.hips_at(v3(0.0, 0.0, r.back));
            for x in LR {
                r.leg_fk(x, 82.0, 2.0, 0.0, 60.0, 10.0);
            }
            r.neck(4.0, 0.0, -tw * 0.5);
            let c = r.at_chest(L, 0.0, 0.34, -0.22);
            for x in LR {
                r.hold(x, c + r.trunk * v3(sg(x) * 0.07, 0.0, 0.0), r.dir(x, 0.0, 0.2, 1.0), 0.0175, r.dir(x, 1.0, -0.2, -0.4), 0.0, 10.0);
            }
            match o.g {
                G::Plate => r.plate(c, r.trunk * V3::Y, 0.15),
                G::Kb => r.gear.push(("kettlebell", Xf::new(r.trunk, c + r.trunk * V3::Z * 0.08))),
                G::Db => r.gear.push(("dumbbell", Xf::new(r.trunk, c))),
                G::Bb => r.ball_at(c, 0.12, BALL),
                _ => {}
            }
            r.mat(-0.95, 0.6);
        }
        6 => {
            let z = r.seat_z() + 0.07;
            r.sit(z, 0.0);
            let h = r.hips();
            r.stool(z - 0.10);
            r.body(0.0, 0.0, 0.0, 44.0 * s, 0.0);
            r.hips_at(h);
            for x in LR {
                r.plant(x, 0.16, r.thigh + 0.06, 0.0, 8.0, 0.0);
                let p = r.at_chest(x, 0.22, 0.30, -0.08);
                r.hold(x, p, r.dir(x, 0.0, 0.0, 1.0), 0.0145, r.dir(x, 1.0, -0.2, -0.6), 0.0, 4.0);
                r.stub(x, 0.0145);
            }
            let c = r.chest();
            for x in LR {
                let k = r.handle(x, 0.0145).0;
                r.prop.rod(k, c + r.trunk * v3(0.0, -0.36, -0.08), 0.018, STEEL);
            }
            let c2 = c + r.trunk * v3(0.0, r.back + 0.05, -0.10);
            let m = r.trunk;
            r.pad(c2, m, v3(0.16, 0.035, 0.20));
            let y = h.y + 0.60;
            r.stack(y);
        }
        7 | 8 => {
            let k = if o.side == 3 || o.side == 0 && o.g == G::None { s } else { a };
            if o.k == 8 {
                r.side_lying(L);
                let m = M3(-V3::Z, -V3::X, V3::Y);
                r.body_m(M3::rot(V3::X, 40.0) * m, 0.0, mix(26.0, -16.0, a), 0.0, 0.0);
                r.hips_at(v3(0.0, 0.0, 0.86));
                for x in LR {
                    r.leg_fk(x, 2.0, 0.0, 0.0, 3.0, 0.0);
                }
                r.arms_crossed();
                let h = r.hips();
                r.pad(h + v3(0.0, -0.04, -0.17), M3::rot(V3::X, 40.0), v3(0.17, 0.15, 0.05));
                r.post(v3(h.x, h.y + 0.1, 0.0), h + v3(0.0, 0.02, -0.2));
                r.prop.rod(v3(h.x, h.y - 0.9, 0.03), v3(h.x, h.y + 0.5, 0.03), 0.035, FRAME);
                let f = r.foot(L);
                r.roller(v3(h.x, f.y + 0.02, f.z + 0.10), V3::X, 0.16, 0.045);
                r.post(v3(h.x + 0.2, f.y, 0.0), v3(h.x + 0.2, f.y, f.z + 0.1));
                return;
            }
            r.body(0.0, 0.0, 24.0 * k, 0.0, 0.0);
            r.legs_under(0.15, 8.0, 5.0);
            if o.sup == 2.0 {
                // arm reaching over
                for x in LR {
                    let up = ease(0.5 - 0.62 * k * sg(x));
                    let f = r.trunk;
                    r.arm(f, x, mix(16.0, 166.0, up), 8.0, mix(22.0, 14.0, up), v3(-1.0, -0.2, 0.0), Hand::Sup(0.0));
                }
            } else if o.g == G::None {
                r.hands_at_head();
            } else {
                r.hang_load(o);
                let x = 1 - o.sides()[0];
                r.hand_on_hip(x);
            }
        }
        _ => {
            let (from, to, hgt) = match o.k {
                1 => (0.52, -0.62, 1.95),
                2 => (-0.62, 0.50, 0.25),
                5 => (0.0, 0.0, 0.0),
                _ => (-0.12, -0.12, 1.15),
            };
            let tw = match o.k {
                3 => 0.0,
                5 | 9 => 40.0 * s,
                _ => mix(38.0, -42.0, a),
            };
            let bend = if o.k == 1 { 18.0 * a } else if o.k == 2 { 18.0 * (1.0 - a) } else { 4.0 };
            r.body(bend, 0.0, 0.0, tw, 0.0);
            r.balance = true;
            r.legs_under(0.22, 10.0, if o.k == 3 { 16.0 } else { 14.0 + bend });
            if o.sup == 9.0 {
                r.kneel(Some(R), 4.0);
                let h = r.hips();
                r.body(4.0, 0.0, 0.0, tw, 0.0);
                r.hips_at(h);
                r.plant(R, 0.12, r.thigh + 0.10, 0.0, 4.0, 0.0);
                r.kneel_leg(L, 0.0);
            }
            r.neck(0.0, 0.0, -tw * 0.4);
            let reach = if o.k == 3 { mix(0.20, r.arm_len() * 0.93, a) } else { 0.50 };
            let up = if o.k == 5 { 0.06 } else { mix(from, to, a) };
            let c = if o.k == 3 { r.chest() + v3(0.0, -reach, -0.10) } else { r.chest() + r.trunk * v3(0.0, -reach * (1.0 - up.abs() * 0.35), up * 0.75) };
            for x in LR {
                let p = c + r.trunk * v3(sg(x) * 0.028, 0.0, 0.0);
                r.hold(x, p, if o.k == 5 { r.dir(x, 0.0, 0.6, 1.0) } else { r.dir(x, 0.1, 0.1, 1.0) }, 0.0145, r.dir(x, 0.8, -0.1, -1.0), 0.0, 10.0);
            }
            match o.g {
                G::Landmine => super::upper::landmine(r, c),
                G::Cable | G::Machine => {
                    r.pulley(c, v3(1.15, r.hips().y - 0.10, if o.k == 3 { c.z } else { hgt }));
                }
                G::Band => {
                    let p = v3(1.15, r.hips().y - 0.10, if o.k == 3 { c.z } else { hgt });
                    r.band(&[c, p]);
                    r.prop.rod(v3(p.x, p.y, 0.0), v3(p.x, p.y, 2.1), 0.03, FRAME);
                }
                G::Bb => r.ball_at(c + r.trunk * v3(0.0, -0.10, 0.0), 0.14, BALL),
                G::Plate => r.plate(c, r.trunk * V3::Y, 0.15),
                G::Db => r.gear.push(("dumbbell", Xf::new(M3::ID, c))),
                _ => {}
            }
        }
    }
}

/// Back of the body. k: 0 roman chair extension, 1 superman, 2 swimmers (arms moving), 3 alternating arm and leg, 4 machine extension, 5 prone Y/T/W, 6 snow angel
pub fn back_ext(r: &mut Rig, o: &O, a: f32, t: f32) {
    let a = if o.iso { 0.97 } else { a };
    match o.k {
        0 => {
            let m0 = 46.0;
            let z = 0.92 * r.s();
            let pit = mix(m0 + 74.0, m0 - 2.0, a);
            r.body(pit, mix(16.0, 0.0, a), 0.0, 0.0, -8.0);
            r.hips_at(v3(0.0, 0.0, z));
            let d = v3(0.0, (m0 as f32).to_radians().sin(), -(m0 as f32).to_radians().cos());
            for x in LR {
                let w = r.hip(x) + d * r.leg_at(4.0);
                r.leg_ik(x, w, v3(0.0, -1.0, -0.6), Some(M3::rot(V3::X, m0 * 0.8)));
            }
            let h = r.hips();
            let n = v3(0.0, -(m0 as f32).to_radians().cos(), -(m0 as f32).to_radians().sin());
            let m = M3(V3::X, n, V3::X.cross(n));
            r.pad(h + d * 0.16 + n * (r.front + 0.05), m, v3(0.19, 0.045, 0.14));
            let f = r.foot(L);
            let fy = v3(0.0, f.y, f.z);
            r.prop.cuboid(Xf::new(M3::rot(V3::X, m0 * 0.8), fy + v3(0.0, -0.06, -0.10)), v3(0.22, 0.13, 0.012), 0.005, IRON);
            r.roller(fy - d * 0.10 - n * 0.085, V3::X, 0.22, 0.045);
            let base = v3(0.0, f.y + 0.05, 0.03);
            r.post(base, h + d * 0.2 + n * (r.front + 0.11));
            r.prop.rod(v3(0.0, f.y + 0.35, 0.03), v3(0.0, h.y - 0.55, 0.03), 0.035, FRAME);
            r.post(v3(0.0, h.y - 0.35, 0.03), h + d * 0.2 + n * (r.front + 0.11));
            if o.heavy {
                for x in LR {
                    let p = r.at_chest(x, 0.12, r.front + 0.07, -0.08);
                    r.hold(x, p, r.dir(x, 0.0, 0.0, 1.0), 0.0145, r.dir(x, 0.7, 0.0, -1.0), 0.0, 8.0);
                }
                let c = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
                r.plate(c, r.trunk * V3::Y, 0.17);
            } else {
                r.arms_crossed();
            }
        }
        4 => {
            let z = r.seat_z() + 0.07;
            r.sit(z, 0.0);
            let h = r.hips();
            r.stool(z - 0.10);
            r.body(mix(40.0, -14.0, a), mix(16.0, 0.0, a), 0.0, 0.0, -4.0);
            r.hips_at(h);
            for x in LR {
                r.plant(x, 0.15, r.thigh + 0.07, 0.0, 6.0, 0.0);
            }
            r.arms_crossed();
            let c = r.chest() + r.trunk * v3(0.0, r.back + 0.05, -0.02);
            r.roller(c, V3::X, 0.20, 0.06);
            r.lever(h + v3(0.28, 0.05, -0.05), c + V3::X * 0.28);
            r.prop.rod(c, c + V3::X * 0.28, 0.018, STEEL);
            r.stack(h.y + 0.75);
        }
        _ => {
            let bench = o.g == G::Machine;
            let z = r.front + if bench { 0.46 } else { 0.0 };
            r.prone(z, if o.k == 3 { 12.0 } else { mix(2.0, if o.k == 1 { 30.0 } else { 18.0 }, a) });
            let half = t < 0.5;
            let p = ((t * 2.0 % 1.0) * PI).sin();
            for x in LR {
                let k = match o.k {
                    3 => {
                        if half != (x == L) {
                            p
                        } else {
                            0.0
                        }
                    }
                    1 | 2 => a,
                    _ => 0.1,
                };
                r.leg_fk(x, -16.0 * k, 3.0, 2.0, 3.0, 45.0);
            }
            let s = 0.5 - 0.5 * (t * TAU).cos();
            for x in LR {
                let f = r.trunk;
                let (e, el) = match o.k {
                    1 | 3 => (if o.sup == 5.0 { 92.0 } else { 168.0 }, 8.0),
                    2 | 6 => (mix(168.0, 12.0, s), if o.k == 2 { 70.0 * (s * PI).sin() } else { 4.0 }),
                    _ if o.sup == 5.0 => (92.0, 4.0),
                    _ if o.sup == 3.0 => (14.0, 4.0),
                    _ => {
                        const YTW: [(f32, f32); 4] = [(140.0, 4.0), (92.0, 4.0), (70.0, 80.0), (140.0, 4.0)];
                        let p = (t * 3.0).min(2.999);
                        let (i, k) = (p as usize, ease((p.fract() - 0.55) / 0.45));
                        (mix(YTW[i].0, YTW[i + 1].0, k), mix(YTW[i].1, YTW[i + 1].1, k))
                    }
                };
                r.arm(f, x, e, mix(14.0, -8.0, if o.k == 1 || o.k == 5 { a } else { 0.6 }), el, v3(0.0, 0.0, 1.0), Hand::Sup(0.0));
                if o.g == G::Db {
                    r.close(x, 0.0175);
                    r.item(x, o);
                }
            }
            if bench {
                r.gear.push(("bench", Xf::new(M3::ID, v3(0.0, 0.18, 0.0))));
            } else {
                r.mat(-1.05, 1.05);
            }
        }
    }
}

/// Breathing and bracing: k 0 standing, 1 lying, 2 kneeling, 3 sitting
pub fn breathe(r: &mut Rig, o: &O, a: f32, _t: f32) {
    match o.k {
        1 => {
            r.on_floor(0.50);
            if o.sup == 5.0 {
                for x in LR {
                    r.leg_fk(x, 90.0, 4.0, 0.0, 90.0, 0.0);
                }
            }
            let tilt = if o.inc == 1.0 { 10.0 * a } else { 0.0 };
            r.body(-90.0 - tilt, tilt, 0.0, 0.0, 0.0);
            r.hips_at(v3(0.0, 0.0, r.back));
            for x in LR {
                if o.sup == 5.0 {
                    r.leg_fk(x, 90.0, 4.0, 0.0, 90.0, 0.0);
                } else {
                    r.plant(x, 0.14, 0.42, 0.0, 6.0, 0.0);
                }
            }
        }
        3 => easy_sit(r),
        _ => r.stand(0.13, 8.0),
    }
    for x in LR {
        let up = if x == L { -0.10 } else { -0.34 };
        let p = r.at_chest(x, 0.0 + sg(x) * 0.02, r.front + 0.045 + 0.018 * a, up);
        r.reach(x, p + r.trunk * v3(sg(x) * 0.04, 0.0, 0.0), r.dir(x, 1.0, 0.0, -0.8), Hand::Sup(-40.0), 2.0 * a, 4.0, 0.0);
    }
}
/// Cross-legged sitting.
pub fn easy_sit(r: &mut Rig) {
    r.body(0.0, 0.0, 0.0, 0.0, 0.0);
    r.hips_at(v3(0.0, 0.0, r.back + 0.02));
    for x in LR {
        let w = v3(-sg(x) * 0.12, -0.30 - if x == L { 0.10 } else { 0.0 }, 0.07);
        r.leg_ik(x, w, v3(sg(x), -0.35, 0.10), None);
    }
    r.mat(-0.75, 0.55);
}
fn hands_on_knees(r: &mut Rig) {
    for x in LR {
        let p = r.knee(x) + v3(-sg(x) * 0.02, 0.05, 0.075);
        r.reach(x, p, v3(sg(x) * 0.6, 0.8, 0.0), Hand::Sup(-80.0), 0.0, 0.0, 0.0);
    }
}

// ---------------------------------------------------------------- cardio
fn swing_arms(r: &mut Rig, p: f32, amp: f32, bend: f32) {
    for x in LR {
        let s = if x == L { -p } else { p };
        let an = s * amp;
        r.arm(M3::ID, x, an.abs().max(4.0), if an >= 0.0 { 84.0 } else { -84.0 }, bend + 8.0 * s, v3(-0.12, -1.0, 0.25), Hand::Sup(0.0));
        r.close(x, 0.034);
    }
}
/// Puts the lowest foot on the ground.
fn ground(r: &mut Rig, z: f32) {
    r.solve();
    let low = LR.iter().map(|&x| (r.foot(x).z - r.ankle).min(r.toe(x).z - 0.035)).fold(f32::MAX, f32::min);
    r.shift_by(V3::Z * (z - low));
}
/// Cyclic locomotion. k: 0 walk, 1 run, 2 sprint, 3 high knees, 4 butt kicks, 5 march, 6 skip, 7 backward walk, 8 carry walk, 9 stairs, 10 toy soldier kicks, 11 climbing
pub fn gait(r: &mut Rig, o: &O, _a: f32, t: f32) {
    let p = t * TAU;
    let lean = match o.k {
        1 => 6.0,
        2 => 14.0,
        9 => 10.0,
        7 => -2.0,
        8 | 0 => 2.0,
        _ => 2.0,
    } + o.inc * 0.4;
    r.body(lean, 0.0, 0.0, 6.0 * p.sin() * if o.k == 8 { 0.2 } else { 1.0 }, -lean * 0.5);
    r.hips_at(v3(0.0, 0.0, r.hip_z - 0.02));
    for x in LR {
        let q = p + if x == L { 0.0 } else { PI };
        let q = if o.k == 7 { -q } else { q };
        let (s, c) = q.sin_cos();
        // s > 0: thigh forward; c > 0: thigh travelling forward (swing phase)
        let sw = c.max(0.0);
        let (hip, knee, pt) = match o.k {
            1 => (14.0 + 34.0 * s, 16.0 + 84.0 * sw + 10.0 * (1.0 - s.abs()), 16.0 - 22.0 * s),
            2 => (22.0 + 50.0 * s, 18.0 + 100.0 * sw, 24.0 - 20.0 * s),
            3 => (44.0 + 48.0 * s, 48.0 + 48.0 * s, 10.0),
            4 => (8.0 + 8.0 * s, 62.0 + 54.0 * s, 24.0),
            5 | 6 => (42.0 + 46.0 * s, 46.0 + 46.0 * s, 8.0 + if o.k == 6 { 18.0 } else { 0.0 }),
            9 => (40.0 + 26.0 * s, 46.0 + 34.0 * s, 6.0),
            10 => (40.0 * s.max(0.0) * 1.9, 6.0, -4.0),
            _ => (4.0 + 25.0 * s, 8.0 + 48.0 * (q + 0.6).cos().max(0.0).powi(2), 6.0 - 12.0 * s),
        };
        r.leg_fk(x, hip + lean, 1.0, 2.0, knee, pt);
    }
    let fly = match o.k {
        1 => 0.05 * (2.0 * p).cos().max(0.0),
        2 => 0.07 * (2.0 * p).cos().max(0.0),
        3 | 6 => 0.05 * (2.0 * p).sin().abs(),
        4 => 0.03 * (2.0 * p).sin().abs(),
        _ => 0.0,
    };
    let deck = if o.g == G::Machine { 0.14 } else { 0.0 };
    ground(r, deck + fly);
    match o.k {
        8 => {
            let o2 = O { g: o.g, ..*o };
            match o.sup as i32 {
                4 => {
                    for &x in o.sides() {
                        r.overhead(x, &o2, 1.0);
                    }
                    r.idle(&o2, false);
                }
                3 => {
                    for x in LR {
                        let q = r.at_chest(x, 0.10, r.front + 0.16, -0.12);
                        r.reach(x, q, r.dir(x, 0.7, 0.1, -1.0), Hand::Sup(20.0), 0.0, 8.0, 0.0);
                    }
                    let c = r.chest() + v3(0.0, -r.front - 0.10, -0.12);
                    r.prop.tube(&[(c - V3::X * 0.30, 0.07), (c - V3::X * 0.26, 0.12), (c + V3::X * 0.26, 0.12), (c + V3::X * 0.30, 0.07)], 16, [120, 104, 78]);
                }
                _ => r.hang_load(&o2),
            }
        }
        10 => {
            for x in LR {
                let s = if x == L { (p + PI).sin() } else { p.sin() };
                r.arm(M3::ID, x, mix(14.0, 84.0, s.max(0.0)), 88.0, 6.0, v3(0.0, -1.0, 0.0), Hand::Sup(-70.0));
            }
        }
        9 if o.g == G::Machine => {
            for x in LR {
                let q = r.at_chest(x, 0.30, 0.34, -0.32);
                r.hold(x, q, FW, 0.0175, v3(sg(x) * 0.4, 1.0, -0.3), 0.0, 0.0);
            }
        }
        _ => {
            let (amp, bend) = match o.k {
                0 | 7 => (22.0, 16.0),
                1 => (34.0, 84.0),
                2 => (52.0, 88.0),
                _ => (34.0, 80.0),
            };
            swing_arms(r, p.sin(), amp, bend);
        }
    }
    if o.g == G::Machine {
        if o.k == 9 {
            for i in 0..4 {
                let z = 0.20 * i as f32 + 0.10;
                r.step_box(v3(0.0, 0.18 - 0.26 * i as f32, z * 0.5), v3(0.30, 0.13, z * 0.5));
            }
            for x in LR {
                let h = r.handle(x, 0.0175).0;
                r.prop.rod(v3(h.x, h.y + 0.5, h.z - 0.25), v3(h.x, h.y - 0.45, h.z + 0.18), 0.02, STEEL);
                r.post(v3(h.x, h.y - 0.45, 0.0), v3(h.x, h.y - 0.45, h.z + 0.18));
            }
        } else {
            let m = M3::rot(V3::X, -o.inc);
            r.prop.cuboid(Xf::new(m, v3(0.0, 0.0, 0.07)), v3(0.36, 0.86, 0.06), 0.02, IRON);
            r.prop.cuboid(Xf::new(m, v3(0.0, 0.0, 0.132)), v3(0.26, 0.82, 0.004), 0.002, ROPE);
            for s in [-1.0, 1.0] {
                r.post(v3(s * 0.38, -0.72, 0.08), v3(s * 0.38, -0.80, 1.12));
                r.prop.rod(v3(s * 0.38, -0.80, 1.05), v3(s * 0.38, -0.30, 1.0), 0.02, STEEL);
            }
            r.prop.cuboid(Xf::new(M3::rot(V3::X, 28.0), v3(0.0, -0.82, 1.18)), v3(0.36, 0.03, 0.14), 0.01, FRAME);
        }
    }
}

/// Jumps and full-body drills. k: 0 jumping jack, 1 rope, 2 burpee, 3 box jump, 4 broad jump, 5 side-step jack, 6 pogo, 7 frog jump, 8 tuck/high knee jump, 9 aerobics, 10 lateral box, 11 cross jack, 12 burpee without push-up
pub fn jump(r: &mut Rig, o: &O, _a: f32, t: f32) {
    match o.k {
        0 | 5 | 9 | 11 => {
            let k = 0.5 - 0.5 * (t * TAU).cos();
            let air = if o.k == 0 || o.k == 11 { 0.05 * (t * TAU).sin().abs() } else { 0.0 };
            let side = (t * PI).sin().signum();
            r.body(0.0, 0.0, 0.0, 0.0, 0.0);
            let lat = mix(0.08, if o.k == 11 { 0.30 } else { 0.36 }, k);
            let dz = (r.leg_at(8.0).powi(2) - (lat - r.hip_w).powi(2)).sqrt();
            let sx = if o.k == 5 || o.k == 9 { 0.12 * k * side } else { 0.0 };
            r.hips_at(v3(sx, 0.0, r.ankle + dz + air));
            for x in LR {
                let l = if o.k == 5 || o.k == 9 { if (x == L) == (side > 0.0) { lat } else { 0.08 } } else { lat };
                r.plant(x, l, r.ball_fwd() - r.rest_hip_fwd(), air, 10.0, 12.0 * k.min(1.0 - k) * 2.0);
                r.arm(M3::ID, x, mix(10.0, if o.k == 11 { 88.0 } else { 168.0 }, k), if o.k == 11 { mix(88.0, 0.0, k) } else { 6.0 }, 12.0, v3(-0.4, -1.0, 0.0), Hand::Sup(0.0));
            }
        }
        1 | 6 => {
            let p = (t * TAU).sin();
            let air = p.max(0.0) * 0.07;
            r.body(2.0, 0.0, 0.0, 0.0, 0.0);
            r.hips_at(v3(0.0, 0.0, r.hip_z - 0.02 + air));
            for x in LR {
                r.leg_fk(x, 8.0 - 4.0 * p, 1.0, 2.0, 14.0 - 8.0 * p, 10.0 + 24.0 * p.max(0.0));
            }
            ground(r, air);
            for x in LR {
                r.arm(M3::ID, x, 18.0, -10.0, 74.0, v3(0.45, -1.0, 0.0), Hand::Sup(10.0));
                r.close(x, 0.0145);
            }
            if o.k == 1 {
                r.solve();
                let (a, b) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
                let c = v3(0.0, r.hips().y, 0.98);
                let (s, co) = (t * TAU + PI * 0.5).sin_cos();
                let pts: Vec<(V3, f32)> = (0..=20)
                    .map(|i| {
                        let u = i as f32 / 20.0;
                        let b0 = a.lerp(b, u);
                        let h = (u * PI).sin().powf(0.6);
                        (b0 + (v3(0.0, s * 1.02, co * 1.02) + (c - b0) * 0.3) * h + V3::X * ((0.5 - u) * 0.5 * h), 0.006)
                    })
                    .collect();
                r.prop.tube(&pts, 6, BAND);
                for x in LR {
                    r.stub(x, 0.0145);
                }
            }
        }
        2 | 12 => {
            // stand -> crouch -> plank -> (push-up) -> crouch -> jump
            let l = r.arm_len() * 0.93;
            let seg = |a: f32, b: f32| ease((t - a) / (b - a));
            if t < 0.14 || t > 0.78 {
                let d = if t < 0.14 { seg(0.0, 0.14) } else { 1.0 - seg(0.78, 0.86) };
                let air = if t > 0.86 { ((t - 0.86) / 0.14 * PI).sin() } else { 0.0 };
                r.squat(d, 52.0, 0.16, 10.0, 0.05, 0.0);
                if air > 0.0 {
                    r.shift_by(V3::Z * (0.22 * air));
                    for x in LR {
                        r.leg_fk(x, 4.0, 3.0, 4.0, 8.0, 40.0 * air);
                    }
                }
                for x in LR {
                    let s = r.shoulder(x);
                    let dn = v3(s.x, s.y - 0.02, (s.z - (r.uarm + r.farm) * 0.96).max(0.07));
                    let up = s + v3(0.0, -0.04, (r.uarm + r.farm) * 0.95);
                    let k = if t > 0.5 { seg(0.80, 0.93) } else { 1.0 - seg(0.0, 0.11) };
                    let mid = s + v3(sg(x) * 0.06, -0.48, 0.0);
                    let p = if k < 0.5 { dn.lerp(mid, k * 2.0) } else { mid.lerp(up, k * 2.0 - 1.0) };
                    r.reach(x, p, v3(sg(x), 0.4, -0.2), Hand::Sup(0.0), 0.0, 0.0, 0.0);
                }
            } else {
                r.squat(1.0, 52.0, 0.16, 10.0, 0.05, 0.0);
                let start = r.shoulder(L).y;
                let out = seg(0.14, 0.28) * (1.0 - seg(0.62, 0.78));
                let low = if o.k == 2 { seg(0.32, 0.44) * (1.0 - seg(0.48, 0.60)) } else { 0.0 };
                let sh = mix(l, 0.16, low);
                let len = r.torso + r.leg_at(2.0);
                let tilt = ((sh - 0.08) / len).clamp(-0.5, 0.9).asin().to_degrees();
                r.body(mix(104.0, 90.0 - tilt, out), 20.0 * (1.0 - out), 0.0, 0.0, -10.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, sh - c.z));
                let h = r.hips();
                for x in LR {
                    let full = (r.leg_at(4.0).powi(2) - (h.z - 0.13).powi(2)).max(0.0).sqrt();
                    let y = mix(h.y + 0.06, h.y + full, out);
                    r.leg_ik(x, v3(sg(x) * 0.12, y, 0.13 + 0.08 * (out * PI).sin()), v3(sg(x) * 0.3, -1.0, -0.2), Some(M3::rot(V3::X, mix(40.0, 74.0, out))));
                }
                r.plank_hands(r.sh_w + 0.06, 0.0, 0.02, 4.0, 0.6);
                r.shift_by(v3(0.0, start, 0.0));
            }
        }
        _ => {
            let load_ = ease(t / 0.26) * (1.0 - ease((t - 0.28) / 0.08));
            let fl = ((t - 0.34) / 0.22).clamp(0.0, 1.0);
            let air = (fl * PI).sin();
            let land = if t > 0.56 { ease((t - 0.56) / 0.08) * (1.0 - ease((t - 0.66) / 0.2)) } else { 0.0 };
            let box_ = matches!(o.k, 3 | 10);
            let h = if box_ { 0.46 * r.s() } else { 0.0 };
            let back = if box_ { 1.0 - ease((t - 0.88) / 0.10) } else { 1.0 };
            let dist = match o.k {
                3 => 0.50,
                4 => 0.75,
                7 => 0.30,
                _ => 0.0,
            };
            let d = (load_ * 0.8).max(land * 0.75);
            r.squat(d, 40.0, if o.k == 7 { 0.26 } else { 0.16 }, if o.k == 7 { 30.0 } else { 10.0 }, 0.0, 0.0);
            let trav = ease(fl) * back;
            let off = if o.k == 10 { v3(-0.55 * trav, 0.0, 0.0) } else { v3(0.0, -dist * trav, 0.0) };
            let ctr = if o.k == 4 { v3(0.0, dist * 0.5, 0.0) } else { V3::ZERO };
            r.shift_by(off + ctr + V3::Z * (h * ease(fl * 1.5) * back + 0.24 * air));
            if air > 0.02 {
                for x in LR {
                    let tuck = if o.k == 8 { 104.0 } else if box_ { 62.0 } else { 34.0 };
                    r.leg_fk(x, tuck * air + 4.0, if o.k == 7 { 14.0 } else { 3.0 }, 4.0, tuck * air + 8.0, 20.0);
                }
            }
            for x in LR {
                let sw = mix(-40.0 * load_ + 8.0, 112.0, ease((t - 0.20) / 0.22)) * (1.0 - ease((t - 0.44) / 0.18)) + (34.0 * land + 8.0) * ease((t - 0.44) / 0.18);
                r.arm(M3::ID, x, sw.abs(), if sw < 0.0 { -82.0 } else { 82.0 }, 22.0, v3(0.0, -1.0, 0.2), Hand::Sup(0.0));
                r.close(x, 0.034);
            }
            if box_ {
                let y = -r.ball_fwd() + 0.06;
                let c = if o.k == 10 { v3(-0.55, y, h * 0.5) } else { v3(0.0, y - 0.50, h * 0.5) };
                r.step_box(c, v3(0.30, 0.27, h * 0.5));
            }
        }
    }
}

/// Cardio machines and sports. k: 0 upright bike, 1 recumbent, 2 air bike, 3 rower, 4 elliptical, 5 ski erg, 6 swimming, 7 skating, 8 skiing, 9 snowboard,
/// 10 rope slams, 11 sled push, 12 sled pull, 13 rope climb, 14 climbing wall, 15 spin standing, 16 kickboard, 17 sled row
pub fn cardio(r: &mut Rig, o: &O, _a: f32, t: f32) {
    let p = t * TAU;
    match o.k {
        0 | 1 | 2 | 15 => {
            let rec = o.k == 1;
            let z = if rec { 0.62 } else { 1.00 * r.s() };
            let lean = match o.k {
                1 => -22.0,
                2 => 10.0,
                _ => 34.0,
            };
            r.body(lean, if rec { 0.0 } else { 8.0 }, 0.0, 0.0, -lean * 0.45);
            r.hips_at(v3(0.0, 0.0, z));
            let c = if rec { v3(0.0, -0.72, 0.52) } else { v3(0.0, -0.17, z - r.leg_at(30.0) + 0.09) };
            for x in LR {
                let q = p + if x == L { 0.0 } else { PI };
                let a = v3(sg(x) * 0.10, c.y - q.sin() * 0.165, c.z + q.cos() * 0.165);
                let toe = if rec { -62.0 } else { 14.0 + 10.0 * q.sin() };
                let m = M3::rot(V3::X, toe);
                r.plant_r(x, a + m * V3::Z * 0.01, m, if rec { v3(0.0, -0.3, 1.0) } else { FW + V3::Z * 0.3 });
                r.prop.cuboid(Xf::new(m, a - m * V3::Z * 0.012), v3(0.045, 0.05, 0.010), 0.004, ROPE);
                r.prop.rod(v3(sg(x) * 0.055, c.y, c.z), v3(sg(x) * 0.055, a.y, a.z), 0.014, STEEL);
                r.prop.rod(v3(sg(x) * 0.055, a.y, a.z), v3(sg(x) * 0.12, a.y, a.z), 0.008, STEEL);
            }
            r.prop.tube(&[(c - V3::X * 0.03, 0.10), (c + V3::X * 0.03, 0.10)], 22, IRON);
            if rec {
                r.machine_seat(22.0, false);
                for x in LR {
                    let h = r.hips() + v3(sg(x) * 0.27, -0.08, -0.02);
                    r.hold(x, h, FW, 0.0175, v3(sg(x) * 0.4, 1.0, 0.0), 0.0, 0.0);
                    r.stub(x, 0.0175);
                }
                r.prop.rod(v3(0.0, 0.2, 0.06), v3(0.0, c.y - 0.2, 0.06), 0.04, FRAME);
                r.post(v3(0.0, c.y, 0.06), c);
                return;
            }
            let sw = if o.k == 2 { 0.10 * p.sin() } else { 0.0 };
            for x in LR {
                let h = v3(sg(x) * 0.23, r.chest().y - if o.k == 2 { 0.40 } else { 0.42 } + sg(x) * sw, if o.k == 2 { z + 0.30 } else { z + 0.13 });
                r.hold(x, h, if o.k == 2 { v3(0.0, -0.2, 1.0) } else { v3(0.0, -1.0, 0.15) }, 0.0175, v3(sg(x) * 0.6, 0.5, -1.0), 0.0, 6.0);
                r.stub(x, 0.0175);
                let k = r.handle(x, 0.0175).0;
                if o.k == 2 {
                    r.lever(v3(sg(x) * 0.16, c.y - 0.18, c.z), k);
                } else {
                    r.prop.rod(k, v3(0.0, k.y + 0.12, k.z - 0.03), 0.015, STEEL);
                }
            }
            let hy = r.hips();
            r.pad(v3(0.0, hy.y + 0.02, z - 0.115), M3::rot(V3::X, 4.0), v3(0.075, 0.13, 0.028));
            let hub = v3(0.0, c.y - 0.46, 0.30);
            r.prop.tube(&[(hub - V3::X * 0.025, 0.25), (hub + V3::X * 0.025, 0.25)], 30, if o.k == 2 { FRAME } else { IRON });
            r.post(v3(0.0, 0.06, 0.10), v3(0.0, hy.y + 0.02, z - 0.13));
            r.post(c, v3(0.0, 0.05, 0.12));
            r.post(hub, v3(0.0, c.y - 0.34, z + 0.08));
            r.post(c, hub);
            r.prop.rod(v3(-0.25, 0.30, 0.03), v3(0.25, 0.30, 0.03), 0.03, FRAME);
            r.prop.rod(v3(-0.25, hub.y - 0.12, 0.03), v3(0.25, hub.y - 0.12, 0.03), 0.03, FRAME);
            r.prop.rod(v3(0.0, 0.30, 0.05), v3(0.0, hub.y - 0.12, 0.05), 0.035, FRAME);
        }
        3 => {
            // legs, then back, then arms; return in reverse
            let q = if t < 0.42 { t / 0.42 } else { 1.0 - (t - 0.42) / 0.58 };
            let leg = ease(q / 0.62);
            let back = ease((q - 0.40) / 0.40);
            let arm = ease((q - 0.62) / 0.38);
            let pit = mix(30.0, -18.0, back);
            r.body(pit, 8.0, 0.0, 0.0, -pit * 0.5);
            let z = 0.46;
            let fy = -0.62;
            let d = mix(r.leg_at(118.0), r.leg_at(12.0), leg);
            let y = fy + (d * d - (z - 0.24f32).powi(2)).max(0.0).sqrt();
            r.hips_at(v3(0.0, y, z));
            for x in LR {
                r.leg_ik(x, v3(sg(x) * 0.10, fy, 0.24), V3::Z, Some(M3::rot(V3::X, -38.0)));
            }
            for x in LR {
                let far = r.at_chest(x, 0.17, r.arm_len() * 0.95, -0.12);
                let near = r.at_chest(x, 0.19, r.front + 0.06, -0.24);
                r.hold(x, far.lerp(near, arm), V3::X * -sg(x), 0.0145, r.dir(x, 0.7, -0.8, -0.4), 0.0, 10.0 - 18.0 * arm);
            }
            let h = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
            r.prop.rod(h - V3::X * 0.25, h + V3::X * 0.25, 0.0145, STEEL);
            let fan = v3(0.0, -1.20, 0.42);
            r.cable(h, fan + V3::Z * 0.06);
            r.prop.tube(&[(fan - V3::X * 0.06, 0.26), (fan + V3::X * 0.06, 0.26)], 30, IRON);
            r.prop.rod(v3(0.0, -1.1, 0.24), v3(0.0, 1.05, 0.30), 0.038, FRAME);
            r.pad(v3(0.0, y, z - 0.125), M3::ID, v3(0.15, 0.12, 0.03));
            for s in [-1.0, 1.0] {
                r.prop.cuboid(Xf::new(M3::rot(V3::X, -38.0), v3(s * 0.11, fy - 0.10, 0.22)), v3(0.06, 0.16, 0.012), 0.004, ROPE);
            }
            r.post(v3(0.0, 1.0, 0.0), v3(0.0, 1.0, 0.30));
            r.post(v3(0.0, -1.1, 0.0), v3(0.0, -1.1, 0.24));
        }
        4 => {
            r.body(6.0, 0.0, 0.0, 5.0 * p.sin(), -4.0);
            r.hips_at(v3(0.0, 0.0, r.hip_z + 0.20));
            for x in LR {
                let q = p + if x == L { 0.0 } else { PI };
                let a = v3(sg(x) * 0.12, -0.16 - q.sin() * 0.27, 0.26 + q.cos() * 0.10);
                let m = M3::rot(V3::X, 10.0 + 12.0 * q.cos());
                r.plant_r(x, a, m, FW);
                r.prop.cuboid(Xf::new(m, a + v3(0.0, 0.08, -0.02)), v3(0.065, 0.17, 0.014), 0.006, ROPE);
                r.prop.rod(a + v3(0.0, 0.1, -0.03), v3(sg(x) * 0.12, 0.72 - q.sin() * 0.05, 0.30 + q.cos() * 0.10), 0.02, STEEL);
                let h = v3(sg(x) * 0.24, r.chest().y - 0.42 + q.sin() * 0.15, r.chest().z - 0.10);
                r.hold(x, h, v3(0.0, -0.15, 1.0), 0.0175, v3(sg(x) * 0.6, 0.7, -1.0), 0.0, 6.0);
                let k = r.handle(x, 0.0175).0;
                r.prop.rod(k + V3::Z * 0.12, v3(sg(x) * 0.22, -0.62, 0.75), 0.018, STEEL);
            }
            r.prop.tube(&[(v3(-0.05, 0.78, 0.32), 0.28), (v3(0.05, 0.78, 0.32), 0.28)], 28, IRON);
            r.prop.rod(v3(0.0, 0.9, 0.05), v3(0.0, -0.80, 0.05), 0.04, FRAME);
            r.post(v3(0.0, -0.66, 0.05), v3(0.0, -0.66, 1.35));
            r.prop.cuboid(Xf::new(M3::rot(V3::X, 24.0), v3(0.0, -0.66, 1.42)), v3(0.16, 0.03, 0.10), 0.01, FRAME);
        }
        5 | 8 => {
            let s = 0.5 - 0.5 * p.cos();
            let pit = mix(4.0, 44.0, s);
            r.balance = o.k == 5;
            r.body(pit, 12.0 * s, 0.0, 0.0, -pit * 0.4);
            r.legs_under(0.13, 4.0, mix(12.0, 44.0, s));
            for x in LR {
                let f = M3::ID;
                let an = mix(138.0, -22.0, s);
                r.arm(f, x, an.abs().max(2.0), if an < 0.0 { -84.0 } else { 84.0 }, mix(40.0, 18.0, s), v3(0.0, -0.8, 1.0), Hand::Sup(-20.0));
                r.close(x, 0.0145);
            }
            if o.k == 5 {
                let y = r.hips().y - 0.85;
                r.prop.cuboid(Xf::new(M3::ID, v3(0.0, y - 0.1, 1.1)), v3(0.12, 0.05, 1.1), 0.01, FRAME);
                r.prop.tube(&[(v3(0.0, y - 0.04, 1.95), 0.24), (v3(0.0, y - 0.14, 1.95), 0.24)], 28, IRON);
                for x in LR {
                    let h = r.stub(x, 0.0145);
                    r.cable(h, v3(sg(x) * 0.08, y, 2.1));
                }
            } else {
                for x in LR {
                    let f = r.toe(x);
                    r.prop.cuboid(Xf::new(M3::ID, v3(f.x, f.y + 0.05, 0.004)), v3(0.045, 0.85, 0.008), 0.004, BAND);
                    let h = r.handle(x, 0.0145).0;
                    let tip = v3(h.x + sg(x) * 0.08, h.y + mix(-0.05, 0.55, s), 0.02);
                    r.prop.rod(h + (h - tip).unit() * 0.06, tip, 0.009, STEEL);
                }
            }
        }
        6 | 16 => {
            let z = 0.62;
            r.prone(z, 4.0);
            let roll = if o.k == 6 && o.sup != 5.0 { 22.0 * p.sin() } else { 0.0 };
            let m = M3::rot(V3::Y, roll) * r.pelvis;
            let h = r.hips();
            r.body_m(m, -4.0, 0.0, 0.0, -14.0);
            r.hips_at(h);
            for x in LR {
                let k = (p * 3.0 + if x == L { 0.0 } else { PI }).sin();
                r.leg_fk(x, 2.0 + 12.0 * k, 2.0, 0.0, 10.0 - 6.0 * k, 50.0);
            }
            if o.k == 16 {
                for x in LR {
                    let q = r.shoulder(x) + v3(-sg(x) * 0.04, -0.52, 0.04);
                    r.reach(x, q, v3(sg(x), 0.2, -0.3), Hand::Sup(-70.0), 0.0, 8.0, 0.0);
                }
                let c = r.wrist(L).lerp(r.wrist(R), 0.5);
                r.prop.cuboid(Xf::new(M3::ID, c + v3(0.0, -0.04, -0.05)), v3(0.16, 0.22, 0.016), 0.01, BAND);
            } else {
                for x in LR {
                    let q = p + if x == L { 0.0 } else { PI };
                    let f = r.trunk;
                    let pull = q.cos();
                    // above water the elbow leads, below the arm sweeps back
                    let an = q.rem_euclid(TAU).to_degrees();
                    let el = if an < 180.0 { 20.0 + 40.0 * (q.sin()) } else { 60.0 * (-q.sin()) };
                    let fwd = M3::rot(V3::X, -an);
                    r.arm(f * fwd, x, 10.0, 0.0, el, v3(0.0, -1.0, 0.0), Hand::Sup(-60.0));
                    let _ = pull;
                }
            }
            r.prop.cuboid(Xf::new(M3::ID, v3(0.0, 0.0, 0.50)), v3(0.62, 1.35, 0.004), 0.002, [54, 92, 128]);
        }
        7 | 9 => {
            let s = p.sin();
            if o.k == 9 {
                r.body_m(M3::rot(V3::Z, 70.0) * M3::rot(V3::X, 18.0) * M3::rot(V3::Y, 6.0 * s), 0.0, 0.0, -30.0, 0.0);
                r.hips_at(v3(0.0, 0.0, 0.72 * r.s() + 0.05 * (2.0 * p).cos()));
                for x in LR {
                    let q = v3(0.05, sg(x) * 0.26, 0.05);
                    let m = M3::rot(V3::Z, 80.0);
                    r.plant_r(x, q, m, m * FW);
                }
                for x in LR {
                    r.arm(M3::ID, x, 58.0 + 10.0 * s, if x == L { -60.0 } else { 70.0 }, 24.0, v3(0.0, -0.5, 0.0), Hand::Sup(-60.0));
                }
                r.prop.cuboid(Xf::new(M3::rot(V3::Z, 0.0), v3(0.0, 0.0, 0.025)), v3(0.13, 0.76, 0.012), 0.01, BAND);
                return;
            }
            let x = if s >= 0.0 { L } else { R };
            let k = s.abs();
            r.body(36.0, 6.0, 0.0, 14.0 * s, -18.0);
            r.hips_at(v3(0.16 * s, 0.0, 0.74 * r.s()));
            for y in LR {
                let g = v3(0.16 * s + sg(y) * 0.08, -0.18, 0.03);
                let out = v3(0.16 * s + sg(y) * 0.42, 0.34, 0.16);
                let k = if y == x { 0.0 } else { ease(k) };
                r.plant_r(y, g.lerp(out, k), M3::rot(V3::Z, sg(y) * (8.0 + 22.0 * k)) * M3::rot(V3::X, 24.0 * k), FW);
            }
            for y in LR {
                let f = y != x;
                r.arm(M3::ID, y, mix(10.0, 56.0, k), if f { 84.0 } else { -76.0 }, 30.0, v3(-0.3, -1.0, 0.0), Hand::Sup(0.0));
            }
        }
        10 => {
            let dbl = o.sup == 2.0;
            let s = 0.5 - 0.5 * (p * 2.0).cos();
            let d = if dbl { 0.30 + 0.24 * (1.0 - s) } else { 0.34 };
            r.squat(d, 44.0, 0.22, 14.0, 0.0, 0.0);
            for x in LR {
                let k = if dbl { s } else { 0.5 + 0.5 * (p * 2.0 + if x == L { 0.0 } else { PI }).sin() };
                let h = r.at_chest(x, 0.19, 0.46, mix(-0.46, 0.12, k));
                r.hold(x, h, r.dir(x, 0.0, 0.6, 1.0), 0.025, r.dir(x, 0.6, -0.6, -1.0), 0.0, 8.0);
                let c = r.handle(x, 0.025).0;
                let pts: Vec<(V3, f32)> = (0..=22)
                    .map(|i| {
                        let u = i as f32 / 22.0;
                        let w = ((u * 3.0 - t * if dbl { 2.0 } else { 2.0 }) * TAU + if x == L || dbl { 0.0 } else { PI }).sin();
                        let z = mix(c.z, 0.02, (u * 2.2).min(1.0)) + 0.16 * w.max(-0.1) * (1.0 - u) * (u * 5.0).min(1.0);
                        (v3(mix(c.x, sg(x) * 0.08, u), c.y - u * 1.9, z.max(0.02)), 0.019)
                    })
                    .collect();
                r.prop.tube(&pts, 8, ROPE);
            }
        }
        11 => {
            let lean = 52.0;
            r.body(lean, 0.0, 0.0, 4.0 * p.sin(), -22.0);
            r.hips_at(v3(0.0, 0.0, 0.74 * r.s()));
            for x in LR {
                let (s, c) = (p + if x == L { 0.0 } else { PI }).sin_cos();
                r.leg_fk(x, 78.0 + 34.0 * s, 1.0, 2.0, 54.0 + 34.0 * s + 14.0 * c.max(0.0), 10.0 - 14.0 * s);
            }
            ground(r, 0.0);
            for x in LR {
                let h = r.at_chest(x, 0.22, 0.46, 0.20);
                r.hold(x, h, v3(0.0, 0.25, 1.0), 0.025, r.dir(x, 0.6, -0.4, -1.0), 0.0, 8.0);
            }
            let a = r.handle(L, 0.025).0;
            for s in [-1.0, 1.0] {
                r.prop.rod(v3(s * a.x, a.y, 0.10), v3(s * a.x, a.y, a.z + 0.16), 0.025, STEEL);
                r.prop.cuboid(Xf::new(M3::ID, v3(s * a.x, a.y - 0.36, 0.05)), v3(0.04, 0.55, 0.05), 0.02, IRON);
            }
            r.prop.rod(v3(-a.x, a.y - 0.4, 0.10), v3(a.x, a.y - 0.4, 0.10), 0.03, FRAME);
            let c = v3(0.0, a.y - 0.4, 0.20);
            r.prop.rod(c - V3::Z * 0.1, c + V3::Z * 0.22, 0.025, STEEL);
            r.plate(c, V3::Z, 0.22);
            r.plate(c + V3::Z * 0.045, V3::Z, 0.22);
        }
        12 | 17 => {
            r.body(mix(-16.0, -20.0, 0.5 + 0.5 * p.sin()), 0.0, 0.0, 0.0, 8.0);
            r.hips_at(v3(0.0, 0.0, 0.72 * r.s()));
            let k = 0.5 + 0.5 * p.sin();
            for x in LR {
                r.plant(x, 0.17, 0.34 + if o.k == 12 { sg(x) * 0.12 * p.cos() } else { 0.0 }, 0.0, 8.0, 0.0);
                let far = r.at_chest(x, 0.14, r.arm_len() * 0.94, -0.18);
                let near = r.at_chest(x, 0.20, r.front + 0.06, -0.26);
                r.hold(x, if o.k == 17 { far.lerp(near, k) } else { far }, r.dir(x, 0.0, 0.1, 1.0), 0.0145, r.dir(x, 0.3, -1.0, -0.4), 0.0, 6.0);
                let h = r.stub(x, 0.0145);
                r.strap(h, v3(0.0, -2.0, 0.14));
            }
            let c = v3(0.0, -2.2, 0.0);
            for s in [-1.0, 1.0] {
                r.prop.cuboid(Xf::new(M3::ID, c + v3(s * 0.22, 0.0, 0.05)), v3(0.04, 0.4, 0.05), 0.02, IRON);
            }
            r.plate(c + V3::Z * 0.16, V3::Z, 0.22);
        }
        13 | 14 => {
            let s = 0.5 + 0.5 * p.sin();
            let z = 1.28 * r.s();
            r.body(if o.k == 13 { -10.0 } else { 4.0 }, 8.0, 0.0, 0.0, -14.0);
            r.hips_at(v3(0.0, 0.0, z));
            let wall = o.k == 14;
            for x in LR {
                let k = if x == L { s } else { 1.0 - s };
                if wall {
                    let f = v3(sg(x) * 0.24, -0.36, z - mix(0.78, 0.46, 1.0 - k));
                    r.plant_r(x, f, M3::rot(V3::X, -6.0), v3(sg(x) * 0.8, -1.0, 0.1));
                    r.prop.ball(Xf::new(M3::ID, f + v3(0.0, -0.05, -0.03)), v3(0.07, 0.05, 0.04), -1.0, 10, BAND);
                } else {
                    r.leg_ik(x, v3(sg(x) * 0.05, -0.30, z - mix(0.62, 0.50, s)), v3(sg(x) * 0.7, -1.0, 0.3), None);
                }
                let h = v3(if wall { sg(x) * 0.28 } else { 0.0 }, if wall { -0.40 } else { -0.22 }, r.chest().z + mix(0.14, 0.50, k));
                r.hold(x, h, if wall { V3::X * -sg(x) } else { V3::Z }, if wall { 0.025 } else { 0.0175 }, v3(sg(x) * 0.6, 0.3, -1.0), 8.0 * k, 0.0);
                if wall {
                    r.prop.ball(Xf::new(M3::ID, h + v3(0.0, -0.02, -0.01)), v3(0.07, 0.05, 0.04), -1.0, 10, WOOD);
                }
            }
            if wall {
                r.prop.cuboid(Xf::new(M3::ID, v3(0.0, -0.48, 1.4)), v3(0.75, 0.04, 1.4), 0.01, FRAME);
            } else {
                r.prop.tube(&[(v3(0.0, -0.22, 0.05), 0.02), (v3(0.0, -0.22, 3.0), 0.02)], 10, WOOD);
            }
        }
        _ => {}
    }
}

/// Ball work. k: 0 slam, 1 wall ball, 2 side throw (see twist)
pub fn ball(r: &mut Rig, o: &O, _a: f32, t: f32) {
    if o.k == 0 {
        let up = ease(t / 0.34) * (1.0 - ease((t - 0.40) / 0.14));
        let held = t < 0.48 || t > 0.82;
        let d = if t < 0.40 { 0.62 * (1.0 - ease(t / 0.3)) } else { 0.62 * ease((t - 0.40) / 0.16) };
        r.squat(d, 70.0, 0.20, 14.0, 0.0, 0.0);
        for x in LR {
            let s = r.shoulder(x);
            let lo = v3(sg(x) * 0.12, s.y - 0.18, (s.z - (r.uarm + r.farm) * 0.9).max(0.16));
            let hi = v3(sg(x) * 0.12, s.y + 0.02, s.z + (r.uarm + r.farm) * 0.93);
            let mut q = lo.lerp(hi, up);
            q.y -= (up * PI).sin() * 0.30;
            r.reach(x, q, v3(sg(x), 0.5, -0.2), Hand::Sup(-10.0), 4.0 * up, 4.0, 0.0);
        }
        let w = r.wrist(L).lerp(r.wrist(R), 0.5);
        let dir = (w - r.elbow(L).lerp(r.elbow(R), 0.5)).unit();
        let h = w + dir * 0.10;
        let c = if held { v3(h.x, h.y, h.z.max(0.13)) } else { v3(h.x, r.hips().y - 0.45, 0.13) };
        r.ball_at(c, 0.13, BALL);
    } else {
        let d = if t < 0.35 { ease(t / 0.3) } else { 1.0 - ease((t - 0.35) / 0.16) };
        r.squat(d, 22.0, 0.19, 18.0, 0.03, 0.0);
        let thr = ease((t - 0.44) / 0.12) * (1.0 - ease((t - 0.78) / 0.14));
        for x in LR {
            let lo = r.at_chest(x, 0.13, r.front + 0.12, -0.04);
            let hi = r.at_chest(x, 0.13, 0.24, 0.50);
            r.reach(x, lo.lerp(hi, thr), r.dir(x, 0.5, 0.0, -1.0), Hand::Sup(40.0), 4.0 * thr, 6.0, 0.0);
        }
        let w = r.wrist(L).lerp(r.wrist(R), 0.5) + v3(0.0, -0.06, 0.12);
        let fly = ((t - 0.54) / 0.26).clamp(0.0, 1.0);
        let top = v3(0.0, w.y - 0.55, 2.75);
        let c = if fly <= 0.0 || fly >= 1.0 { w } else { w.lerp(top, (fly * PI).sin()) };
        r.ball_at(c, 0.15, BALL);
        let y = r.hips().y - 1.10;
        r.wall(y);
    }
}

/// Bear crawl, crab and similar. k: 0 bear, 1 crab, 2 animal walk straight legs
pub fn crawl(r: &mut Rig, o: &O, _a: f32, t: f32) {
    let p = t * TAU;
    if o.k == 1 {
        plank(r, &O { k: 3, sup: 5.0, iso: true, ..O0 }, 1.0, 0.0);
        return;
    }
    let pit = if o.k == 2 { 112.0 } else { 88.0 };
    r.body(pit, 0.0, 0.0, 5.0 * p.sin(), -12.0);
    r.hips_at(v3(0.0, 0.0, 1.0));
    let c = r.chest();
    r.shift_by(v3(0.0, -c.y, r.arm_len() * 0.90 - c.z));
    for x in LR {
        let q = p + if x == L { 0.0 } else { PI };
        let h = r.hip(x);
        let back = if o.k == 2 { 0.30 } else { 0.22 };
        r.plant_r(x, v3(sg(x) * 0.12, h.y + back - 0.15 * q.sin(), 0.06 * q.cos().max(0.0)), M3::rot(V3::X, if o.k == 2 { 20.0 } else { 54.0 }), FW + DN * 0.1);
        let s = r.shoulder(x);
        let a = v3(s.x * 1.1, s.y - 0.02 + 0.14 * q.sin(), 0.06 * (-q.cos()).max(0.0));
        r.palm(x, a, FW, V3::Z, v3(sg(x) * 0.4, 1.0, 0.0));
    }
    if o.g == G::Db {
        r.gear.push(("dumbbell", Xf::new(M3::ID, v3(0.35 * p.cos(), r.chest().y + 0.15, 0.055))));
    }
}

// ---------------------------------------------------------------- stretching and yoga
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum S {
    DownDog, DogPedal, DogLeg, Child, Cobra, Sphinx, CatCow, Camel, BridgePose, FoldStand, FoldHalf, FoldSit, Butterfly, Frog, Pigeon, Warrior1, Warrior2, Warrior3,
    Triangle, SideAngle, Tree, Chair, ChairTwist, LowLunge, HalfSplit, LungeTwist, Quad, QuadLying, HamLying, HamStand, Figure4, TwistLying, TwistSit, CrossArm, TriStretch, Chest, Lat,
    NeckSide, NeckTurn, NeckNod, NeckCircle, ChinTuck, CalfWall, WristStretch, HappyBaby, Corpse, EasySit, Straddle, Ninety, Shoulderstand, Plow, Fish, Bow, Locust, Boat, Eagle, Dancer, Crow,
    StandSplit, Splits, SideSplit, Hero, Puppy, OpenBook, ThreadNeedle, KneeChest, Garland, WideFold, HalfMoon, WallAngel, Mountain, HipFlexor, ItBand, Adductor, RollLeg, RollBack, RollGlute, RollIt,
    AnkleRock, AnkleRoll, Balance, SideBendSit, Biceps, Sleeper, Scorpion, Wheel, Handstand, Planche, DeepSquat, GermanHang, HumanFlag, Elbowlever, NeckCurl, NeckExt, LegsWall, ArmsUpSky, BackShoulder,
}

pub fn pose(r: &mut Rig, s: S, o: &O, a: f32, t: f32) {
    use S::*;
    let x = if o.side == 2 { R } else { L };
    let f = 1 - x;
    let l = r.arm_len() * 0.93;
    let wave = (t * TAU).sin();
    match s {
        DownDog | DogPedal | DogLeg | Puppy => {
            if s == Puppy {
                r.body(118.0, -14.0, 0.0, 0.0, 10.0);
                r.hips_at(v3(0.0, 0.0, r.thigh + 0.05));
                for x in LR {
                    r.kneel_leg(x, 0.0);
                    let q = r.shoulder(x);
                    let d = (l * l - q.z * q.z).max(0.0).sqrt();
                    r.palm(x, v3(q.x, q.y - d * 0.9, 0.0), FW, V3::Z, v3(sg(x), 0.2, 0.6));
                }
            } else {
                r.body(138.0, -4.0, 0.0, 0.0, 6.0);
                r.hips_at(v3(0.0, 0.0, 0.98 * r.s()));
                let h = r.hips();
                for x in LR {
                    let bend = if s == DogPedal { (0.5 + 0.5 * wave * sg(x)) * 26.0 } else { 4.0 };
                    let heel = if s == DogPedal { 10.0 + bend } else { 12.0 };
                    let y = h.y + 0.46;
                    r.plant_r(x, v3(sg(x) * 0.12, y - 0.14, 0.0), M3::rot(V3::X, heel), FW);
                }
                for x in LR {
                    let q = r.shoulder(x);
                    let d = (l * l - q.z * q.z).max(0.0).sqrt();
                    r.palm(x, v3(q.x * 1.08, q.y - d, 0.0), FW, V3::Z, v3(sg(x), 0.4, 0.2));
                }
                if s == DogLeg {
                    if o.k == 1 {
                        r.leg_fk(x, mix(-30.0, 150.0, a), 1.0, 0.0, mix(4.0, 116.0, a), 20.0);
                    } else {
                        r.leg_fk(x, mix(60.0, -22.0, a), 1.0, 0.0, 4.0, 10.0);
                    }
                }
            }
            r.mat(-1.2, 0.9);
        }
        Child => {
            r.body(mix(60.0, 92.0, a), 8.0, 0.0, 0.0, 4.0);
            r.hips_at(v3(0.0, 0.0, 0.24));
            for x in LR {
                let k = v3(sg(x) * 0.15, -0.36, 0.055);
                r.leg_ik(x, k + v3(-sg(x) * 0.05, r.shank, 0.015), v3(sg(x) * 0.2, -1.0, 0.0), Some(M3::rot(V3::X, 165.0)));
            }
            for x in LR {
                let q = r.shoulder(x);
                let d = (l * l - q.z * q.z).max(0.0).sqrt();
                r.palm(x, v3(q.x, q.y - d * 0.97, 0.0), FW, V3::Z, v3(sg(x), 0.3, 0.3));
            }
            r.mat(-1.1, 0.6);
        }
        Cobra | Sphinx => {
            let up = if s == Cobra { mix(14.0, 46.0, a) } else { 30.0 };
            r.body(92.0 - up * 0.35, -up, 0.0, 0.0, -up * 0.4);
            r.hips_at(v3(0.0, 0.0, r.front + if o.k == 1 { 0.10 } else { 0.0 }));
            let h = r.hips();
            for x in LR {
                r.leg_ik(x, v3(sg(x) * 0.09, h.y + r.leg_at(3.0), 0.075), DN, Some(M3::rot(V3::X, 160.0)));
            }
            if s == Sphinx {
                for x in LR {
                    let q = r.shoulder(x);
                    r.reach(x, v3(q.x, q.y - r.farm + 0.02, 0.045), DN + BK * 0.15, Hand::Sup(-85.0), 0.0, 0.0, 0.0);
                }
            } else {
                for x in LR {
                    let q = r.shoulder(x);
                    r.palm(x, v3(q.x * 1.1, q.y + mix(0.08, 0.03, a), 0.0), FW, V3::Z, v3(sg(x) * 0.2, 1.0, 0.2));
                }
            }
            r.mat(-0.75, 1.1);
        }
        CatCow => {
            let k = -wave;
            r.all_fours(mix(-24.0, 40.0, 0.5 + 0.5 * k), mix(-26.0, 34.0, 0.5 + 0.5 * k));
            let h = r.hips();
            let p = 84.0 + 12.0 * -k;
            r.body(p, mix(-24.0, 40.0, 0.5 + 0.5 * k), 0.0, 0.0, mix(-26.0, 30.0, 0.5 + 0.5 * k));
            r.hips_at(h);
            for x in LR {
                r.kneel_leg(x, 0.0);
            }
            on_palms(r);
        }
        Camel => {
            r.body(mix(0.0, -10.0, a), mix(0.0, -46.0, a), 0.0, 0.0, mix(0.0, -34.0, a));
            r.hips_at(v3(0.0, -0.06 * a, r.thigh + 0.05));
            for x in LR {
                r.kneel_leg(x, -0.05 * a);
                let h = r.foot(x) + v3(sg(x) * 0.03, -0.02, 0.06);
                let hip = r.hip(x) + v3(sg(x) * 0.10, 0.10, 0.04);
                r.reach(x, hip.lerp(h, a), v3(sg(x) * 0.5, 1.0, 0.0), Hand::Sup(-60.0), 0.0, -10.0, 0.0);
            }
            r.mat(-0.6, 0.9);
        }
        BridgePose => super::lower::bridge(r, &O { iso: true, ..O0 }, a, t),
        Mountain => {
            r.stand(0.08, 4.0);
            for x in LR {
                r.arm(M3::ID, x, mix(12.0, 172.0, a), 8.0, 6.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
            }
        }
        FoldStand | WideFold | StandSplit | FoldHalf => {
            let d = if s == FoldHalf { mix(58.0, 30.0, a) } else { a * if s == WideFold { 66.0 } else { 70.0 } };
            let wide = s == WideFold;
            r.balance = true;
            r.body(mix(0.0, 84.0, a.max(if s == FoldHalf { 0.9 } else { 0.0 })), d * 0.9, 0.0, 0.0, d * 0.3);
            r.legs_under(if wide { 0.46 } else { 0.09 }, if wide { 6.0 } else { 4.0 }, 5.0);
            if s == StandSplit {
                r.leg_fk(x, mix(0.0, -52.0, a), 1.0, 0.0, 4.0, 30.0);
            }
            for x in LR {
                let q = r.shoulder(x);
                let z = (q.z - (r.uarm + r.farm) * 0.95).max(0.08);
                r.reach(x, v3(q.x, q.y - 0.04, z), v3(sg(x), 0.5, 0.0), Hand::Sup(-60.0), 0.0, 4.0, 0.0);
            }
        }
        FoldSit | Straddle | SideBendSit => {
            let wide = s != FoldSit;
            let pit = mix(0.0, 36.0, a);
            r.body(pit, 46.0 * a * if s == SideBendSit { 0.2 } else { 1.0 }, if s == SideBendSit { -34.0 * a * sg(f) } else { 0.0 }, 0.0, 14.0 * a);
            r.hips_at(v3(0.0, 0.0, r.back));
            let one = o.k == 1;
            for x2 in LR {
                if one && x2 != x {
                    r.leg_ik(x2, v3(-sg(x2) * 0.02, -0.30, 0.07), v3(sg(x2), -0.3, 0.1), None);
                    continue;
                }
                let an = if wide { 48.0f32 } else { 4.0 }.to_radians();
                let d = r.leg_at(5.0);
                r.leg_ik(x2, v3(sg(x2) * (0.08 + an.sin() * d), -an.cos() * d, 0.085), V3::Z, Some(M3::rot(V3::Z, sg(x2) * an.to_degrees()) * M3::rot(V3::X, -80.0)));
            }
            for y in LR {
                let t2 = if wide { v3(sg(y) * 0.16, -0.75, 0.08) } else { r.foot(if one { x } else { y }) + v3(sg(y) * 0.05, 0.10, 0.08) };
                let q = r.shoulder(y);
                let d = t2 - q;
                let reach = (r.uarm + r.farm) * 0.97;
                let w = if d.len() > reach { q + d.unit() * reach } else { t2 };
                r.reach(y, w, v3(sg(y), 0.5, 0.2), Hand::Sup(-60.0), 0.0, 10.0 * a, 0.0);
            }
            r.mat(-1.1, 0.5);
        }
        Butterfly | Frog | Garland | DeepSquat | Hero => {
            if s == Frog {
                let hz = mix(0.42, 0.28, a);
                // shoulders at least an upper arm above the floor
                let rise = ((r.uarm + 0.06 - hz) / r.torso).clamp(-0.2, 0.5).asin().to_degrees();
                r.body(90.0 - rise, 0.0, 0.0, 0.0, -10.0);
                r.hips_at(v3(0.0, 0.0, hz));
                for x in LR {
                    let h = r.hip(x);
                    let w = v3(sg(x) * mix(0.30, 0.46, a), h.y + 0.30, 0.10);
                    r.leg_ik(x, w, v3(sg(x), -0.5, -0.6), Some(M3::rot(V3::Z, sg(x) * 70.0) * M3::rot(V3::X, 80.0)));
                }
                r.forearms(0.18, 0.0);
                r.mat(-0.9, 0.7);
                return;
            }
            if s == Garland || s == DeepSquat {
                r.squat(1.0, 24.0, 0.23, 32.0, 0.24, 0.0);
                r.hands_together(0.22, -0.16);
                return;
            }
            if s == Hero {
                r.body(0.0, 0.0, 0.0, 0.0, 0.0);
                r.hips_at(v3(0.0, 0.0, 0.17));
                for x in LR {
                    r.leg_ik(x, v3(sg(x) * 0.20, 0.06, 0.075), v3(0.0, -1.0, 0.0), Some(M3::rot(V3::X, 165.0)));
                }
                hands_on_knees(r);
                r.mat(-0.7, 0.5);
                return;
            }
            let lying = o.k == 1;
            r.body(if lying { -90.0 } else { mix(0.0, 22.0, a) }, if lying { 0.0 } else { 14.0 * a }, 0.0, 0.0, 0.0);
            r.hips_at(v3(0.0, 0.0, r.back));
            for x in LR {
                r.leg_ik(x, v3(sg(x) * 0.04, if lying { -0.52 } else { -0.34 }, 0.075), v3(sg(x), -0.2, if lying { 0.25 } else { 0.18 * (1.0 - a) + 0.02 }), Some(M3::rot(V3::Z, sg(x) * 80.0) * M3::rot(V3::X, -60.0)));
            }
            if lying {
                arms_on_floor(r, 0.36);
            } else {
                for x in LR {
                    let p = r.foot(x) + v3(sg(x) * 0.03, 0.0, 0.07);
                    r.reach(x, p, v3(sg(x), 0.5, 0.1), Hand::Sup(-60.0), 0.0, 4.0, 0.0);
                }
            }
            r.mat(-0.9, 0.95);
        }
        Pigeon | HalfSplit | LowLunge | HipFlexor | LungeTwist | Splits => {
            let (hz, pit) = match s {
                Pigeon => (0.19, mix(14.0, 60.0, a)),
                HalfSplit => (r.thigh + 0.03, mix(30.0, 62.0, a)),
                Splits => (0.15, 4.0),
                LungeTwist => (0.40, 56.0),
                _ => (mix(r.thigh + 0.05, 0.36, a), 2.0),
            };
            r.body(pit, if s == HalfSplit || s == Pigeon { 14.0 * a } else if s == LowLunge { -14.0 * a } else { 0.0 }, 0.0, if s == LungeTwist { sg(x) * 46.0 * a } else { 0.0 }, 0.0);
            r.hips_at(v3(0.0, if s == HalfSplit { 0.16 } else { 0.0 }, hz));
            match s {
                Pigeon => {
                    r.leg_ik(x, v3(-sg(x) * 0.16, -0.36, 0.07), v3(sg(x), -0.6, 0.0), None);
                }
                HalfSplit => r.leg_ik(x, v3(sg(x) * 0.10, 0.16 - (r.leg_at(5.0).powi(2) - (hz - 0.085).powi(2)).sqrt(), 0.085), V3::Z, Some(M3::rot(V3::X, -58.0))),
                Splits => r.leg_ik(x, v3(sg(x) * 0.07, -r.leg_at(3.0), 0.085), V3::Z, Some(M3::rot(V3::X, -80.0))),
                _ => r.plant(x, 0.12, 0.40 + 0.10 * a, 0.0, 4.0, 0.0),
            }
            let hy = r.hip(f).y;
            if s == HalfSplit {
                r.kneel_leg(f, 0.0);
            } else if s == LungeTwist {
                r.plant_r(f, v3(sg(f) * 0.10, 0.74, 0.0), M3::rot(V3::X, 62.0), DN + FW * 0.3);
            } else {
                // rear leg long behind
                let kz = 0.06;
                let d = ((r.thigh).powi(2) - (hz - kz).powi(2)).max(0.0).sqrt();
                let k = v3(sg(f) * 0.09, hy + d, kz);
                r.leg_ik(f, k + v3(0.0, r.shank, 0.02), DN + FW * 0.5, Some(M3::rot(V3::X, 165.0)));
            }
            match s {
                Pigeon | HalfSplit | Splits => {
                    for y in LR {
                        let q = r.shoulder(y);
                        let d = (l * l - q.z * q.z).max(0.0).sqrt() * if s == Pigeon { 0.9 } else { 0.3 };
                        if q.z < l * 1.05 {
                            r.palm(y, v3(q.x * 1.2, q.y - d, 0.0), FW, V3::Z, v3(sg(y), 0.4, 0.2));
                        } else {
                            r.reach(y, v3(sg(y) * 0.26, q.y - 0.16, q.z - (r.uarm + r.farm) * 0.95), v3(sg(y), 0.4, 0.0), Hand::Sup(-60.0), 0.0, 0.0, 0.0);
                        }
                    }
                }
                LungeTwist => {
                    let q = r.shoulder(f);
                    r.palm(f, v3(q.x + sg(f) * 0.02, q.y, 0.0), FW, V3::Z, v3(sg(f), 0.4, 0.0));
                    let u = r.shoulder(x);
                    r.reach(x, u + v3(sg(x) * 0.30 * (1.0 - a), 0.0, mix(-0.4, (r.uarm + r.farm) * 0.96, a)), v3(0.0, 1.0, 0.0), Hand::Sup(0.0), 0.0, 0.0, 0.0);
                }
                LowLunge if o.k == 0 => {
                    for y in LR {
                        r.arm(M3::ID, y, mix(30.0, 168.0, a), 40.0, 8.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
                    }
                }
                _ => {
                    let p = r.knee(x) + v3(0.0, 0.05, 0.08);
                    for y in LR {
                        r.reach(y, p + v3(sg(y) * 0.04, 0.0, if y == x { 0.0 } else { 0.02 }), v3(sg(y), 0.4, 0.2), Hand::Sup(-80.0), 0.0, 4.0, 0.0);
                    }
                }
            }
            r.mat(-1.1, 1.1);
        }
        Warrior1 | Warrior2 | SideAngle | Triangle => {
            let bent = s != Triangle;
            let side = s != Warrior1;
            let m = if side { M3::rot(V3::Z, -sg(x) * 70.0) } else { M3::ID };
            let tilt = match s {
                Triangle => 70.0 * a,
                SideAngle => 48.0 * a,
                _ => 0.0,
            };
            // trunk bends sideways over the front leg
            let m = if side { M3::rot(V3::X, tilt) * m } else { m };
            r.body_m(m, if s == Warrior1 { -8.0 } else { 0.0 }, 0.0, 0.0, 0.0);
            let hz = if bent { mix(r.hip_z - 0.12, 0.60 * r.s(), a) } else { r.hip_z - 0.14 };
            r.hips_at(v3(0.0, 0.04, hz));
            let fwd = if bent { 0.52 } else { 0.40 };
            r.plant_r(x, v3(sg(x) * 0.05, -fwd - 0.06, 0.0), M3::ID, FW);
            r.plant_r(f, v3(sg(f) * 0.08, 0.66, 0.0), M3::rot(V3::Z, sg(f) * if side { 80.0 } else { 40.0 }), if side { v3(sg(f), -0.2, 0.0) } else { FW });
            match s {
                Warrior1 => {
                    for y in LR {
                        r.arm(M3::ID, y, 172.0, 10.0, 4.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
                    }
                }
                Warrior2 => {
                    for y in LR {
                        let q = r.shoulder(y);
                        let d = if y == x { FW } else { BK };
                        r.reach(y, q + d * ((r.uarm + r.farm) * 0.98), DN, Hand::Sup(-70.0), 0.0, 0.0, 0.0);
                    }
                    r.neck(0.0, 0.0, sg(x) * 62.0);
                }
                _ => {
                    let q = r.shoulder(x);
                    let dn = v3(q.x, q.y, (q.z - (r.uarm + r.farm) * 0.96).max(0.10));
                    r.reach(x, dn, v3(sg(x) * 0.4, 0.5, 0.0), Hand::Sup(0.0), 0.0, 0.0, 0.0);
                    let u = r.shoulder(f);
                    let up = if s == SideAngle { v3(0.0, -0.75, 0.66) } else { V3::Z };
                    r.reach(f, u + up * ((r.uarm + r.farm) * 0.97), BK, Hand::Sup(0.0), 0.0, 0.0, 0.0);
                }
            }
        }
        Warrior3 | Dancer | HalfMoon => {
            r.balance = s == Warrior3;
            let pit = match s {
                Warrior3 => 80.0 * a,
                Dancer => 34.0 * a,
                _ => 78.0 * a,
            };
            let m = if s == HalfMoon { M3::rot(V3::X, pit) * M3::rot(V3::Z, sg(f) * 78.0 * a) } else { M3::rot(V3::X, pit) };
            r.body_m(m, if s == Dancer { -22.0 * a } else { 0.0 }, 0.0, 0.0, -pit * 0.3);
            r.hips_at(v3(-sg(x) * 0.05, if s == Warrior3 { -r.rest_hip_fwd() - r.shift + 0.05 } else { 0.02 }, r.hip_z - 0.03));
            let b = if s == Warrior3 { r.ball_fwd() } else { r.ball_fwd() - r.rest_hip_fwd() };
            r.plant_r(x, v3(sg(x) * 0.03, -b, 0.0), M3::ID, FW);
            match s {
                Dancer => {
                    r.leg_fk(f, -56.0 * a, 4.0, 0.0, mix(20.0, 86.0, a), 20.0);
                    let an = r.foot(f) + V3::Z * 0.03;
                    r.reach(f, an, v3(sg(f), 0.5, 0.0), Hand::Sup(0.0), 0.0, -10.0, 0.0);
                    r.arm(M3::ID, x, 118.0, 86.0, 4.0, v3(0.0, 0.0, 1.0), Hand::Sup(-60.0));
                }
                HalfMoon => {
                    r.leg_fk(f, 0.0, 36.0 * a, 0.0, 4.0, 0.0);
                    let q = r.shoulder(x);
                    r.reach(x, v3(q.x, q.y, (q.z - (r.uarm + r.farm) * 0.96).max(0.1)), BK, Hand::Sup(0.0), 0.0, 0.0, 0.0);
                    let u = r.shoulder(f);
                    r.reach(f, u + V3::Z * ((r.uarm + r.farm) * 0.97), BK, Hand::Sup(0.0), 0.0, 0.0, 0.0);
                }
                _ => {
                    r.leg_fk(f, 0.0, 1.0, 0.0, 4.0, 10.0);
                    for y in LR {
                        let k = r.trunk;
                        r.arm(k, y, if o.k == 1 { 90.0 } else { 168.0 }, 10.0, 4.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
                    }
                }
            }
        }
        Tree | Eagle | Balance | AnkleRoll => {
            r.body(if s == Eagle { 10.0 } else { 0.0 }, 0.0, 0.0, 0.0, 0.0);
            let z = if s == Eagle { r.hip_z - 0.12 } else { r.hip_z - 0.012 };
            r.hips_at(v3(-sg(x) * 0.07, -r.rest_hip_fwd() + if s == Eagle { 0.06 } else { 0.0 }, z));
            let dz = if o.g == G::Bb { 0.19 } else { 0.0 };
            if dz > 0.0 {
                r.shift_by(V3::Z * dz);
            }
            r.plant(x, 0.01, r.ball_fwd(), dz, 4.0, 0.0);
            match s {
                Tree => r.leg_ik(f, r.knee(x) + v3(sg(f) * 0.05, -0.01, 0.10), v3(sg(f), -0.25, -0.2), Some(M3::rot(V3::Y, 0.0) * M3::rot(V3::X, 62.0))),
                Eagle => {
                    let k = r.knee(x);
                    r.leg_ik(f, k + v3(sg(x) * 0.10, 0.10, -0.22), v3(sg(x) * 0.5, -1.0, 0.0), None);
                }
                AnkleRoll => r.leg_fk(f, 34.0, 4.0, 10.0 * wave, 40.0, 16.0 * (t * TAU).cos()),
                _ if o.k == 2 => {
                    r.plant(f, 0.02, r.ball_fwd() - 0.27, dz, 2.0, 0.0);
                }
                _ => r.leg_fk(f, 30.0, 2.0, 0.0, 62.0, 10.0),
            }
            match s {
                Tree => {
                    for y in LR {
                        let q = r.chest() + v3(sg(y) * 0.035, -0.02, (r.uarm + r.farm) * 0.94 - 0.02);
                        r.reach(y, q, v3(sg(y), 0.0, 0.0), Hand::Sup(0.0), 6.0, 0.0, 0.0);
                    }
                }
                Eagle => {
                    for y in LR {
                        let q = r.chest() + v3(sg(y) * -0.02, -0.30, 0.16);
                        r.reach(y, q, v3(-sg(y) * 0.3, -0.2, -1.0), Hand::Sup(0.0), 2.0, 22.0, 0.0);
                    }
                }
                _ if o.g == G::Kb => {
                    let (sn, c) = (t * TAU).sin_cos();
                    let h = r.hips();
                    let p = h + v3(sn * 0.28, -c * 0.24, 0.0);
                    for y in LR {
                        let near = (sn >= 0.0) == (y == L);
                        let q = if near { p } else { h + v3(sg(y) * 0.26, -c * 0.2, 0.04) };
                        r.hold(y, q, v3(0.0, -1.0, 0.0), 0.0175, v3(sg(y), 0.8, 0.3), 0.0, 0.0);
                    }
                    r.gear.push(("kettlebell", Xf::new(M3::rot(V3::Z, t * 360.0), p)));
                }
                _ => {
                    for y in LR {
                        r.arm(M3::ID, y, 62.0, 4.0, 10.0, v3(0.0, -1.0, 0.0), Hand::Sup(-60.0));
                    }
                }
            }
            if o.g == G::Bb {
                let y = -r.ball_fwd() + 0.07;
                super::lower::dome(r, y, false);
            }
        }
        Chair | ChairTwist => {
            r.squat(0.72, 30.0, 0.09, 4.0, 0.0, 0.0);
            if s == ChairTwist {
                let h = r.hips();
                r.body(44.0, 0.0, 0.0, sg(x) * 44.0 * a, 0.0);
                r.hips_at(h);
                for y in LR {
                    r.plant(y, 0.09, r.ball_fwd(), 0.0, 4.0, 0.0);
                }
                r.hands_together(0.20, -0.14);
            } else {
                for y in LR {
                    let k = r.trunk;
                    r.arm(k, y, 168.0, 20.0, 6.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
                }
            }
        }
        Quad | HamStand => {
            r.body(if s == HamStand { 40.0 * a } else { 0.0 }, if s == HamStand { 10.0 * a } else { 0.0 }, 0.0, 0.0, 0.0);
            r.hips_at(v3(-sg(f) * 0.05, 0.0, r.hip_z - 0.02));
            r.plant_r(f, v3(sg(f) * 0.07, -(r.ball_fwd() - r.rest_hip_fwd()), 0.0), M3::ID, FW);
            if s == Quad {
                r.leg_fk(x, mix(0.0, -8.0, a), 1.0, 0.0, mix(60.0, 134.0, a), 40.0);
                let p = r.foot(x) + v3(sg(x) * 0.02, 0.02, 0.0);
                r.reach(x, p, v3(sg(x) * 0.4, 1.0, 0.0), Hand::Sup(0.0), 0.0, -10.0, 0.0);
                r.hand_on_hip(f);
            } else {
                let h = r.hip(x);
                let z = if o.k == 1 { 0.52 } else { 0.085 };
                let y = h.y - (r.leg_at(5.0).powi(2) - (h.z - z).powi(2)).max(0.04).sqrt();
                r.leg_ik(x, v3(sg(x) * 0.09, y, z), V3::Z + FW * 0.1, Some(M3::rot(V3::X, -55.0)));
                if o.k == 1 {
                    r.step_box(v3(0.0, y - 0.04, 0.22), v3(0.28, 0.18, 0.22));
                }
                for q in LR {
                    let p = r.knee(x) + v3(sg(q) * 0.05, 0.06, 0.10);
                    r.reach(q, p, v3(sg(q), 0.5, 0.2), Hand::Sup(-70.0), 0.0, 4.0, 0.0);
                }
            }
        }
        QuadLying | Scorpion => {
            r.prone(r.front, 0.0);
            if s == Scorpion {
                let h = r.hips();
                r.body_m(M3::rot(V3::X, 90.0) * M3::rot(V3::Z, sg(x) * 46.0 * a), 0.0, 0.0, -sg(x) * 36.0 * a, 0.0);
                r.hips_at(h + V3::Z * 0.05 * a);
                r.leg_fk(x, -34.0 * a, 0.0, 0.0, mix(10.0, 92.0, a), 20.0);
                for y in LR {
                    let q = r.shoulder(y);
                    r.reach(y, v3(q.x + sg(y) * 0.52, q.y - 0.05, 0.04), v3(0.0, 0.0, 1.0), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
                }
            } else {
                r.leg_fk(x, -4.0, 1.0, 0.0, mix(40.0, 132.0, a), 30.0);
                let p = r.foot(x) + v3(sg(x) * 0.02, 0.0, 0.03);
                r.reach(x, p, v3(sg(x), 0.0, 0.6), Hand::Sup(0.0), 0.0, -14.0, 0.0);
                let h = r.head();
                r.reach(f, v3(h.x, h.y - 0.08, 0.05), v3(sg(f), 0.0, 0.2), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
            }
            r.mat(-0.95, 1.05);
        }
        HamLying | KneeChest | Figure4 | HappyBaby | ItBand | LegsWall => {
            r.on_back(0.0, 3.0, 0.0);
            match s {
                HappyBaby => {
                    for y in LR {
                        r.leg_fk(y, 112.0, 24.0, 10.0, 84.0, -10.0);
                        let p = r.foot(y) + v3(sg(y) * 0.03, 0.02, 0.06);
                        r.reach(y, p, v3(sg(y), 0.4, 0.0), Hand::Sup(0.0), 0.0, 8.0, 0.0);
                    }
                }
                LegsWall => {
                    for y in LR {
                        r.leg_fk(y, 90.0, 2.0, 0.0, 3.0, -8.0);
                    }
                    arms_on_floor(r, 0.40);
                    let y = r.foot(L).y - 0.14;
                    r.prop.cuboid(Xf::new(M3::ID, v3(0.0, y - 0.03, 0.75)), v3(0.6, 0.03, 0.75), 0.006, FRAME);
                }
                Figure4 => {
                    r.leg_fk(f, mix(60.0, 100.0, a), 2.0, 0.0, 88.0, 0.0);
                    let k = r.knee(f) + v3(0.0, 0.02, 0.06);
                    r.leg_ik(x, k + v3(sg(f) * 0.02, 0.0, 0.0), v3(sg(x), -0.1, 0.2), None);
                    for y in LR {
                        let p = r.knee(f).lerp(r.hip(f), 0.3) + v3(sg(y) * 0.07, 0.06, 0.02);
                        r.reach(y, p, v3(sg(y), 0.3, 0.0), Hand::Sup(0.0), 0.0, 8.0, 0.0);
                    }
                }
                KneeChest => {
                    for y in LR {
                        if y == x || o.side == 0 {
                            r.leg_fk(y, mix(74.0, 122.0, a), 2.0, 0.0, mix(96.0, 120.0, a), 10.0);
                        }
                        let p = r.knee(if o.side == 0 { y } else { x }) + v3(sg(y) * 0.04, -0.06, 0.04);
                        r.reach(y, p, v3(sg(y), 0.3, 0.0), Hand::Sup(0.0), 0.0, 6.0, 0.0);
                    }
                }
                _ => {
                    let m = r.pelvis;
                    if s == ItBand {
                        r.pelvis = M3::rot(V3::Y, -sg(x) * 34.0 * a) * m;
                    }
                    r.leg_fk(x, mix(50.0, 88.0, a), 2.0, 0.0, 5.0, -8.0);
                    r.pelvis = m;
                    let fo = r.foot(x);
                    for y in LR {
                        let p = r.at_chest(y, 0.08, 0.40, -0.10);
                        r.reach(y, p, r.dir(y, 1.0, -0.4, -0.6), Hand::Sup(0.0), 0.0, 6.0, 0.0);
                        r.close(y, 0.0145);
                        let h = r.handle(y, 0.0145).0;
                        if o.g == G::Band {
                            r.band(&[h, r.toe(x) + v3(sg(y) * 0.03, -0.01, 0.03)]);
                        } else {
                            let q = r.knee(x).lerp(fo, 0.2) + v3(sg(y) * 0.05, 0.04, 0.0);
                            r.reach(y, q, r.dir(y, 1.0, -0.4, -0.6), Hand::Sup(0.0), 0.0, 10.0, 0.0);
                        }
                    }
                }
            }
        }
        TwistLying | OpenBook => {
            if s == OpenBook {
                r.side_lying(R);
                let h = r.hips();
                let m = r.pelvis;
                r.body_m(m, 0.0, 0.0, 78.0 * a, 0.0);
                r.hips_at(h);
                for y in LR {
                    r.leg_fk(y, 84.0, 0.0, 0.0, 88.0, 0.0);
                }
                let q = r.shoulder(R);
                r.reach(R, v3(q.x - (r.uarm + r.farm) * 0.97, q.y, 0.05), V3::Z, Hand::Sup(0.0), 0.0, 6.0, 0.0);
                let u = r.shoulder(L);
                let an = mix(0.0, 168.0, a).to_radians();
                let w = u + v3(-an.cos(), 0.0, an.sin()) * ((r.uarm + r.farm) * 0.96);
                r.reach(L, v3(w.x, w.y, w.z.max(0.06)), v3(0.0, 1.0, 0.2), Hand::Sup(0.0), 0.0, 0.0, 0.0);
            } else {
                r.body(-90.0, 0.0, 0.0, 0.0, 0.0);
                let m = M3::rot(V3::Y, -sg(x) * 62.0 * a) * r.pelvis;
                r.body_m(m, 0.0, 0.0, sg(x) * 62.0 * a * -1.0 * -1.0, 0.0);
                r.hips_at(v3(0.0, 0.0, r.back + 0.05 * a));
                for y in LR {
                    if y == x || o.side == 0 {
                        r.leg_fk(y, 88.0, 0.0, 0.0, 88.0, 10.0);
                    } else {
                        r.leg_fk(y, 2.0, 0.0, 0.0, 4.0, 20.0);
                    }
                }
                for y in LR {
                    let q = r.shoulder(y);
                    r.reach(y, v3(q.x + sg(y) * 0.50, q.y, 0.05), v3(0.0, 0.0, -1.0), Hand::Sup(60.0), 0.0, 0.0, 0.0);
                }
            }
            r.mat(-0.95, 0.95);
        }
        TwistSit => {
            r.body(0.0, 0.0, 0.0, sg(x) * 52.0 * a, 0.0);
            r.hips_at(v3(0.0, 0.0, r.back));
            r.leg_ik(f, v3(sg(f) * 0.10, -r.leg_at(5.0), 0.085), V3::Z, Some(M3::rot(V3::X, -78.0)));
            r.plant_r(x, v3(sg(f) * 0.17, -0.50, 0.0), M3::rot(V3::Z, -sg(x) * 8.0), V3::Z + FW * 0.2);
            r.neck(0.0, 0.0, sg(x) * 30.0 * a);
            let k = r.knee(x) + v3(sg(x) * 0.10, 0.0, 0.0);
            r.reach(f, k, v3(sg(f) * 0.3, -0.6, -0.4), Hand::Sup(0.0), 0.0, 6.0, 0.0);
            let q = r.shoulder(x);
            r.palm(x, v3(q.x + sg(x) * 0.06, q.y + 0.20, 0.0), BK, V3::Z, v3(sg(x), 0.5, 0.0));
            r.mat(-1.05, 0.5);
        }
        CrossArm | TriStretch | Chest | Lat | Biceps | NeckSide | NeckTurn | NeckNod | NeckCircle | ChinTuck | WristStretch | BackShoulder | ArmsUpSky => {
            if o.seated {
                easy_sit(r);
            } else {
                r.stand(0.13, 8.0);
            }
            match s {
                CrossArm => {
                    let k = r.trunk;
                    r.arm(k, x, 86.0, mix(90.0, 148.0, a), 8.0, v3(-0.4, -0.2, 0.0), Hand::Sup(-20.0));
                    let e = r.elbow(x) + r.trunk * v3(0.0, -0.06, -0.03);
                    r.reach(f, e, r.dir(f, 0.8, 0.5, -1.0), Hand::Sup(30.0), 0.0, 8.0, 0.0);
                }
                TriStretch => {
                    r.arm(M3::ID, x, 172.0, 60.0, 132.0, v3(-0.1, 1.0, 0.0), Hand::Sup(60.0));
                    let e = r.elbow(x) + v3(0.0, 0.0, 0.02);
                    r.reach(f, e, v3(sg(f), 0.2, 0.2), Hand::Sup(40.0), 12.0, 0.0, 0.0);
                    if o.g == G::Band {
                        let w = r.wrist(x);
                        r.arm(M3::ID, f, 30.0, -80.0, 100.0, v3(-0.8, 0.0, 0.5), Hand::Sup(0.0));
                        let b = r.wrist(f);
                        r.band(&[w, b]);
                    }
                }
                Chest | Biceps => {
                    let tw = if o.side == 0 { 0.0 } else { -sg(x) * 30.0 * a };
                    let h = r.hips();
                    r.body(if o.side == 0 { 8.0 * a } else { 0.0 }, -6.0 * a, 0.0, tw, 0.0);
                    r.hips_at(h);
                    for y in LR {
                        r.plant(y, 0.13, r.ball_fwd(), 0.0, 8.0, 0.0);
                    }
                    for y in LR {
                        if o.side != 0 && y != x {
                            r.rest_arm(y);
                            continue;
                        }
                        let q = r.shoulder(y);
                        let back = mix(0.0, 0.20, a);
                        if s == Biceps {
                            r.reach(y, q + v3(sg(y) * 0.50, back, -0.04), DN, Hand::Sup(-88.0), 0.0, -8.0, 0.0);
                        } else {
                            let e = q + v3(sg(y) * r.uarm, back * 0.8, 0.0);
                            r.reach(y, e + V3::Z * r.farm, v3(sg(y), 0.4, -0.5), Hand::Sup(-80.0), 0.0, -8.0, 0.0);
                        }
                    }
                    if o.g != G::Band {
                        let w = r.wrist(x);
                        for y in LR {
                            if o.side == 0 || y == x {
                                r.prop.cuboid(Xf::new(M3::ID, v3(sg(y) * w.x.abs(), w.y - 0.07, 1.05)), v3(0.05, 0.035, 1.05), 0.006, FRAME);
                            }
                        }
                    } else {
                        let (p, q) = (r.wrist(L), r.wrist(R));
                        r.band(&[p, v3(0.0, r.chest().y + 0.16, r.chest().z), q]);
                    }
                }
                Lat => {
                    r.balance = true;
                    r.body(mix(20.0, 62.0, a), -6.0, 0.0, 0.0, 10.0);
                    r.legs_under(0.14, 8.0, 14.0);
                    for y in LR {
                        if o.side == 0 || y == x {
                            let q = r.shoulder(y);
                            let d = r.trunk * v3(0.0, -0.25, 1.0);
                            r.hold(y, q + d.unit() * ((r.uarm + r.farm) * 1.0), V3::Z, 0.025, v3(sg(y), 0.3, -0.3), 12.0, 0.0);
                        } else {
                            r.hand_on_hip(y);
                        }
                    }
                    let h = r.handle(x, 0.025).0;
                    for y in LR {
                        if o.side == 0 || y == x {
                            r.prop.rod(v3(sg(y) * h.x.abs(), h.y, 0.0), v3(sg(y) * h.x.abs(), h.y, 2.0), 0.025, FRAME);
                        }
                    }
                }
                WristStretch => {
                    let k = r.trunk;
                    r.arm(k, x, 84.0, 90.0, 4.0, v3(0.0, 0.0, 1.0), Hand::Sup(-80.0));
                    let w = r.wrist(x);
                    let m = M3::rot(V3::X, if o.k == 1 { 70.0 } else { -62.0 } * a) * M3::ID;
                    r.reach(x, w, v3(sg(x), 0.0, -0.4), Hand::Sup(if o.k == 1 { -80.0 } else { -80.0 }), 0.0, 4.0, if o.k == 1 { 66.0 * a } else { -62.0 * a });
                    let _ = m;
                    let g = w + v3(0.0, -0.10, if o.k == 1 { -0.04 } else { 0.06 });
                    r.reach(f, g, r.dir(f, 0.8, 0.2, -1.0), Hand::Sup(0.0), 0.0, 8.0, 0.0);
                    r.close(f, 0.025);
                }
                BackShoulder => {
                    for y in LR {
                        let q = r.chest() + r.trunk * v3(sg(y) * 0.05, 0.30, mix(-0.46, -0.26, a));
                        r.reach(y, q, r.dir(y, 0.6, -0.3, -0.6), Hand::Sup(0.0), 0.0, -14.0, 0.0);
                        r.close(y, 0.025);
                    }
                }
                ArmsUpSky => arms_overhead(r, 4.0),
                ChinTuck => {
                    r.neck(mix(-4.0, 12.0, a), 0.0, 0.0);
                    for y in LR {
                        r.rest_arm(y);
                    }
                }
                _ => {
                    let sd = sg(x);
                    match s {
                        NeckSide => r.neck(0.0, 40.0 * if o.side == 0 { wave } else { a * sd }, 0.0),
                        NeckTurn => r.neck(0.0, 0.0, 66.0 * if o.side == 0 { wave } else { a * sd }),
                        NeckNod => r.neck(if o.k == 2 { mix(0.0, -44.0, a) } else if o.k == 1 { mix(0.0, 44.0, a) } else { 34.0 * wave }, if o.k == 3 { 24.0 * a * sd } else { 0.0 }, if o.k == 3 { 34.0 * a * sd } else { 0.0 }),
                        _ => r.neck(28.0 * (t * TAU).cos() * if o.k == 1 { 0.6 } else { 1.0 }, 30.0 * wave * if o.sup < 0.0 { -1.0 } else { 1.0 }, 0.0),
                    }
                    if (s == NeckSide || (s == NeckNod && o.k == 3)) && o.side != 0 {
                        let h = r.head() + r.head_rot() * v3(-sd * 0.02, 0.0, 0.10);
                        r.reach(x, h, v3(sd, 0.0, 0.4), Hand::Sup(0.0), 6.0, 0.0, 0.0);
                        r.rest_arm(f);
                    } else if o.seated {
                        hands_on_knees(r);
                    } else {
                        for y in LR {
                            r.rest_arm(y);
                        }
                    }
                }
            }
        }
        NeckCurl | NeckExt => {
            if s == NeckCurl {
                r.supine(0.44 + r.back, 0.0, 0.34);
                r.neck(mix(-14.0, 44.0, a), 0.0, 0.0);
            } else {
                r.prone(0.44 + r.front + 0.02, 0.0);
                r.neck(mix(34.0, -22.0, a), 0.0, 0.0);
            }
            r.gear.push(("bench", Xf::new(M3::ID, v3(0.0, 0.0, 0.0))));
            if o.heavy {
                r.solve();
                let d = if s == NeckCurl { FW } else { BK };
                let c = r.head() + r.head_rot() * (d * 0.15 + V3::Z * 0.02);
                let ax = r.head_rot() * V3::Y;
                r.plate(c, ax, 0.11);
                for y in LR {
                    let p = c + V3::X * (sg(y) * 0.12);
                    r.reach(y, p + r.trunk * v3(sg(y) * 0.03, 0.0, -0.04), r.dir(y, 1.0, 0.0, -0.4), Hand::Sup(20.0), 4.0, 0.0, 0.0);
                }
            } else if s == NeckCurl {
                arms_on_floor_at(r, 0.44);
            } else {
                for y in LR {
                    let q = r.shoulder(y);
                    r.reach(y, v3(q.x + sg(y) * 0.08, q.y - 0.10, 0.12), v3(sg(y), 0.2, 0.0), Hand::Sup(0.0), 0.0, 0.0, 0.0);
                }
            }
        }
        CalfWall => {
            r.body(mix(6.0, 18.0, a), 0.0, 0.0, 0.0, -6.0);
            r.split(f, 0.14, 0.66, mix(6.0, 18.0, a), 0.0);
            let h = r.hips();
            let y = r.toe(x).y;
            let bent = o.k == 1;
            r.shift_by(v3(0.0, -0.06 * a, if bent { -0.10 } else { 0.0 }));
            let _ = h;
            r.plant_r(x, v3(sg(x) * 0.11, y - 0.02, 0.0), M3::ID, FW);
            if bent {
                let b = r.toe(f).y;
                r.plant(f, 0.11, -b, 0.0, 4.0, 0.0);
            }
            for q in LR {
                let s = r.shoulder(q);
                r.palm(q, v3(s.x, s.y - l * 0.92, s.z - 0.04), V3::Z, BK, v3(sg(q) * 0.4, 0.3, -1.0));
            }
            let yw = r.chest().y - l * 0.92;
            r.prop.cuboid(Xf::new(M3::ID, v3(0.0, yw - 0.03, 1.05)), v3(0.62, 0.03, 1.05), 0.006, FRAME);
        }
        AnkleRock => {
            r.kneel(Some(x), 6.0);
            let h = r.hips();
            r.hips_at(h + v3(0.0, -mix(0.0, 0.16, a), -0.01));
            r.plant(x, 0.11, r.thigh + 0.02, 0.0, 2.0, 0.0);
            let k = v3(sg(f) * 0.11, 0.0, 0.055);
            r.leg_ik(f, k + v3(0.0, r.shank, 0.015), FW + DN * 0.35, Some(M3::rot(V3::X, 165.0)));
            for y in LR {
                let p = r.knee(x) + v3(sg(y) * 0.04, 0.02, 0.07);
                r.reach(y, p, v3(sg(y), 0.4, 0.2), Hand::Sup(-80.0), 0.0, 4.0, 0.0);
            }
            if o.g == G::Band {
                let p = r.foot(x);
                r.band(&[p + v3(0.05, 0.0, 0.02), v3(p.x, 0.9, 0.06), p + v3(-0.05, 0.0, 0.02)]);
            }
        }
        Corpse => {
            r.on_back(0.0, 2.0, 0.0);
            for y in LR {
                r.leg_fk(y, 0.0, 10.0, 16.0, 2.0, 20.0);
                let q = r.shoulder(y);
                r.reach(y, v3(q.x + sg(y) * 0.22, q.y - 0.46, 0.04), v3(sg(y), 0.0, 0.0), Hand::Sup(70.0), 0.0, 0.0, 0.0);
            }
        }
        EasySit => {
            easy_sit(r);
            hands_on_knees(r);
        }
        Ninety => {
            let k = if o.iso { 1.0 } else { wave.clamp(-1.0, 1.0) };
            let lead = if k >= 0.0 { L } else { R };
            r.body(8.0, 4.0, 0.0, sg(lead) * 20.0 * k.abs(), 0.0);
            r.hips_at(v3(0.0, 0.0, r.back + 0.03));
            for y in LR {
                let s2 = if y == L { k } else { -k };
                // front leg turned out, rear leg turned in
                let w0 = v3(sg(y) * 0.28, -0.48, 0.07);
                let out = v3(-sg(y) * 0.10, -0.42, 0.07);
                let inn = v3(sg(y) * 0.52, 0.12, 0.07);
                let w = if s2 >= 0.0 { w0.lerp(out, s2) } else { w0.lerp(inn, -s2) };
                let pole = V3::Z * (1.0 - s2.abs()) + if s2 >= 0.0 { v3(sg(y), -0.5, 0.0) * s2 } else { v3(sg(y) * 0.5, -1.0, 0.0) * -s2 };
                r.leg_ik(y, w, pole + V3::Z * 0.05, None);
            }
            if o.k == 1 {
                hands_behind(r);
            } else {
                hands_behind(r);
            }
            r.mat(-0.9, 0.7);
        }
        Shoulderstand | Plow => {
            let k = if s == Plow { -228.0 } else { -176.0 };
            r.body(if s == Plow { -168.0 } else { k }, if s == Plow { 26.0 } else { 0.0 }, 0.0, 0.0, if s == Plow { 60.0 } else { 78.0 });
            r.hips_at(v3(0.0, 0.0, 1.0));
            for y in LR {
                r.leg_fk(y, if s == Plow { 124.0 } else { 4.0 }, 1.0, 0.0, 3.0, if s == Plow { -10.0 } else { 30.0 });
            }
            let c = r.chest();
            r.shift_by(v3(0.0, -c.y, 0.14 - c.z));
            if s == Plow {
                arms_on_floor(r, 0.28);
                for y in LR {
                    let q = r.shoulder(y);
                    r.reach(y, v3(sg(y) * 0.24, q.y - (r.uarm + r.farm) * 0.95, 0.04), v3(sg(y), 0.0, 0.0), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
                }
            } else {
                for y in LR {
                    let h = r.hips() + r.pelvis * v3(sg(y) * 0.08, r.back + 0.02, 0.10);
                    r.reach(y, h, v3(sg(y) * 0.4, -0.6, -1.0), Hand::Sup(60.0), 0.0, -10.0, 0.0);
                }
            }
            r.mat(-0.95, 0.95);
        }
        Fish | Wheel => {
            if s == Wheel {
                r.body(-96.0, -56.0, 0.0, 0.0, -40.0);
                r.hips_at(v3(0.0, 0.0, 0.76 * r.s()));
                let h = r.hips();
                for y in LR {
                    r.plant(y, 0.16, -h.y + 0.46, 0.0, 6.0, 0.0);
                    let q = r.shoulder(y);
                    r.palm(y, v3(q.x * 1.1, q.y + 0.26, 0.0), FW, V3::Z, v3(sg(y) * 0.3, 0.4, 0.8));
                }
            } else {
                // the chest rises until the crown of the head just rests on the floor
                let mut tip = -86.0;
                for i in 0..20 {
                    tip = -86.0 + 2.0 * i as f32;
                    r.body(tip, -36.0 * a, 0.0, 0.0, -46.0 * a);
                    r.hips_at(v3(0.0, 0.0, r.back));
                    if r.crown().z.min(r.head().z - 0.09) > 0.0 {
                        break;
                    }
                }
                for y in LR {
                    r.leg_fk(y, 90.0 + tip - 1.0, 1.0, 0.0, 3.0, 30.0);
                    let q = r.shoulder(y);
                    r.reach(y, v3(sg(y) * 0.20, q.y - 0.46, 0.05), v3(sg(y), 0.2, 0.0), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
                }
            }
            r.mat(-0.95, 0.95);
        }
        Bow | Locust => {
            r.prone(r.front, mix(4.0, if s == Bow { 46.0 } else { 30.0 }, a));
            for y in LR {
                if s == Bow {
                    r.leg_fk(y, -30.0 * a, 6.0, 0.0, mix(90.0, 98.0, a), 20.0);
                    let p = r.foot(y) + v3(sg(y) * 0.02, -0.01, 0.02);
                    r.reach(y, p, v3(sg(y), 0.0, 0.4), Hand::Sup(0.0), 0.0, -16.0, 0.0);
                } else {
                    r.leg_fk(y, -20.0 * a, 2.0, 0.0, 3.0, 45.0);
                    let k = r.trunk;
                    r.arm(k, y, 14.0, -40.0, 4.0, v3(0.0, 1.0, 0.0), Hand::Sup(0.0));
                }
            }
            r.mat(-1.0, 1.05);
        }
        Boat => {
            r.body(-40.0, 4.0, 0.0, 0.0, 6.0);
            r.hips_at(v3(0.0, 0.0, r.back));
            for y in LR {
                r.leg_fk(y, 90.0 + if o.k == 1 { -6.0 * (1.0 - a) } else { 0.0 }, if o.k == 2 { 26.0 } else { 1.0 }, 0.0, 4.0, 25.0);
                let q = r.shoulder(y);
                let p = q + v3(0.0, -1.0, 0.06).unit() * ((r.uarm + r.farm) * 0.96);
                r.reach(y, p, v3(sg(y), 0.3, -0.3), Hand::Sup(0.0), 0.0, 8.0, 0.0);
            }
            r.mat(-0.95, 0.6);
        }
        Crow | Planche | Elbowlever | Handstand | HumanFlag | GermanHang => match s {
            Handstand => {
                r.body(180.0, 0.0, 0.0, 0.0, -8.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                for y in LR {
                    r.leg_fk(y, 0.0, 1.0, 0.0, 2.0, 40.0);
                }
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, l * 0.99 - c.z));
                r.plank_hands(r.sh_w + 0.02, 0.0, 0.02, 4.0, 0.4);
                if o.k == 1 {
                    let y = r.hips().y + r.back + 0.03;
                    r.wall(y);
                }
            }
            Crow => {
                r.body(118.0, 34.0, 0.0, 0.0, -44.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y - 0.06, l * 0.78 - c.z));
                for y in LR {
                    r.leg_fk(y, 118.0, 16.0, 10.0, 134.0, 40.0);
                }
                r.plank_hands(r.sh_w + 0.02, 0.0, -0.08, 10.0, 0.5);
            }
            Planche | Elbowlever => {
                let tuck = o.k == 1;
                let low = s == Elbowlever;
                r.body(if low { 90.0 } else { 94.0 }, if tuck { 20.0 } else { 0.0 }, 0.0, 0.0, -24.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y, if low { 0.34 } else { l * 0.92 } - c.z));
                for y in LR {
                    r.leg_fk(y, if tuck { 112.0 } else { -2.0 }, 2.0, 0.0, if tuck { 124.0 } else { 3.0 }, 40.0);
                }
                for y in LR {
                    let p = v3(sg(y) * if low { 0.13 } else { r.sh_w + 0.02 }, r.chest().y + if low { 0.36 } else { 0.24 }, 0.0);
                    r.palm(y, p, M3::rot(V3::Z, sg(y) * -40.0) * FW, V3::Z, v3(sg(y) * 0.2, 1.0, 0.1));
                }
            }
            HumanFlag => {
                let m = M3(-V3::Z, -V3::X, V3::Y);
                let m = M3::rot(V3::Z, -90.0) * m;
                r.body_m(m, 0.0, 0.0, 0.0, 0.0);
                r.hips_at(v3(0.0, 0.0, 1.45));
                for y in LR {
                    r.leg_fk(y, 0.0, 1.0, 0.0, 2.0, 30.0);
                }
                let c = r.chest();
                let px = c.x + 0.52;
                for (y, z) in [(L, 0.95), (R, 2.0)] {
                    r.hold(y, v3(px, c.y, z), V3::Z * if y == L { 1.0 } else { -1.0 }, 0.0175, v3(0.0, 1.0, 0.0), 0.0, 0.0);
                }
                r.prop.rod(v3(px, c.y, 0.0), v3(px, c.y, 2.5), 0.0175, STEEL);
            }
            _ => {
                let z = 2.2 * r.s();
                r.body(150.0, 10.0, 0.0, 0.0, 10.0);
                r.hips_at(v3(0.0, 0.0, 1.0));
                for y in LR {
                    r.leg_fk(y, 70.0, 1.0, 0.0, 10.0, 30.0);
                }
                let c = r.chest();
                r.shift_by(v3(0.0, -c.y - 0.1, z - l * 0.9 - c.z));
                for y in LR {
                    r.hold(y, v3(sg(y) * 0.22, 0.0, z), V3::X * -sg(y), 0.0145, v3(sg(y), 0.5, 0.0), 0.0, -12.0);
                }
                r.high_bar(v3(0.0, 0.0, z), 0.7);
            }
        },
        SideSplit | Adductor => {
            let wide: f32 = if s == SideSplit { 0.62 } else { 0.50 };
            r.body(if s == SideSplit { 20.0 } else { 14.0 * a }, 0.0, 0.0, 0.0, -4.0);
            if s == Adductor && o.k == 1 {
                // rocking back on one knee
                r.body(84.0, 0.0, 0.0, 0.0, -10.0);
                r.hips_at(v3(0.0, mix(0.0, 0.18, a), mix(r.thigh + 0.05, r.thigh - 0.10, a)));
                let k = v3(sg(f) * 0.10, 0.0, 0.055);
                r.leg_ik(f, k + v3(0.0, r.shank, 0.015), FW + DN * 0.35, Some(M3::rot(V3::X, 165.0)));
                r.plant_r(x, v3(sg(x) * 0.66, -0.06, 0.0), M3::rot(V3::Z, sg(x) * 20.0), v3(sg(x) * 0.3, -1.0, 0.3));
                on_palms(r);
                r.mat(-0.9, 0.7);
                return;
            }
            let hz = (r.leg_at(4.0).powi(2) - (wide - 0.08).powi(2)).sqrt() + r.ankle - 0.01;
            r.hips_at(v3(if s == Adductor { sg(f) * 0.24 * a } else { 0.0 }, 0.0, hz - if s == Adductor { 0.10 * a } else { 0.0 }));
            for y in LR {
                r.plant(y, wide, 0.06, 0.0, 10.0, 0.0);
                r.hand_on_hip(y);
            }
        }
        ThreadNeedle => {
            r.all_fours(0.0, 0.0);
            let h = r.hips();
            let k = if o.k == 1 { wave * 0.5 + 0.5 } else { a };
            r.body(mix(84.0, 100.0, k), 0.0, 0.0, if o.k == 1 { mix(-40.0, 34.0, k) } else { -sg(x) * 50.0 * k }, 0.0);
            r.hips_at(h);
            for y in LR {
                r.kneel_leg(y, 0.0);
            }
            let q = r.shoulder(f);
            r.palm(f, v3(sg(f) * 0.20, q.y - 0.06, 0.0), FW, V3::Z, v3(sg(f), 0.4, 0.2));
            let u = r.shoulder(x);
            if o.k == 1 || o.k == 2 {
                let hd = r.head() + r.head_rot() * v3(sg(x) * 0.11, 0.03, 0.02);
                r.reach(x, hd, r.dir(x, 1.0, 0.3, 0.2), Hand::Sup(20.0), 4.0, 0.0, 0.0);
            } else {
                r.reach(x, v3(u.x - sg(x) * 0.50 * k, u.y, mix(0.07, 0.06, k)), v3(sg(x), 0.3, 0.4), Hand::Sup(40.0), 0.0, 10.0 * k, 0.0);
            }
        }
        WallAngel => {
            r.stand(0.13, 8.0);
            for y in LR {
                let e = mix(78.0, 156.0, a);
                r.arm(M3::ID, y, e, -2.0, mix(88.0, 22.0, a), v3(0.0, 0.0, 1.0), Hand::Sup(-88.0));
            }
            let y = r.hips().y + r.back + 0.02;
            r.wall(y);
        }
        RollLeg | RollBack | RollGlute | RollIt => {
            let m = wave * 0.12;
            match s {
                RollBack => {
                    r.body(-90.0, 0.0, 0.0, 0.0, 8.0);
                    r.hips_at(v3(0.0, m, 0.24));
                    let h = r.hips();
                    for y in LR {
                        r.plant(y, 0.16, -h.y + 0.46 + m, 0.0, 6.0, 0.0);
                    }
                    r.arms_crossed();
                    let c = r.chest() + v3(0.0, -0.14 - m, 0.0);
                    r.roller(v3(0.0, c.y, 0.075), V3::X, 0.30, 0.075);
                }
                RollGlute => {
                    r.body(-34.0, 6.0, 0.0, 0.0, 0.0);
                    r.hips_at(v3(0.0, m, 0.075 * 2.0 + r.back * 0.7));
                    let h = r.hips();
                    r.plant(L, 0.15, -h.y + 0.44, 0.0, 6.0, 0.0);
                    let k = r.knee(L);
                    r.leg_ik(R, k + v3(0.02, 0.02, 0.07), v3(-1.0, -0.2, 0.2), None);
                    hands_behind(r);
                    if o.k == 1 {
                        r.ball_at(v3(0.06, h.y + 0.04, 0.05), 0.05, BAND);
                    } else {
                        r.roller(v3(0.0, h.y + 0.03, 0.075), V3::X, 0.22, 0.075);
                    }
                }
                RollIt => {
                    let side = M3(V3::Z, V3::X, V3::Y);
                    let hz = r.hip_w + 0.095 + 0.10;
                    let rise = ((r.uarm + 0.07 + r.sh_w - hz) / r.torso).clamp(0.0, 0.8).asin().to_degrees();
                    r.body_m(M3::rot(V3::X, rise) * side, 0.0, 0.0, 0.0, 0.0);
                    r.neck(0.0, 0.0, 0.0);
                    r.hips_at(v3(0.0, m, hz));
                    let h = r.hip(R);
                    let reach = r.leg_at(6.0) * 0.99;
                    r.leg_ik(R, v3(h.x, h.y - (reach * reach - (h.z - 0.11).powi(2)).max(0.0).sqrt(), 0.11), v3(-1.0, 0.0, 0.0), None);
                    r.leg_ik(L, r.hips() + v3(-0.36, -0.36, 0.10 - r.hips().z), v3(-0.6, -0.3, 1.0), None);
                    let q = r.shoulder(R);
                    r.reach(R, v3(q.x - r.farm, q.y, 0.05), DN, Hand::Sup(-60.0), 0.0, 0.0, 0.0);
                    let p = r.chest();
                    r.palm(L, v3(p.x - 0.30, p.y - 0.12, 0.0), V3::Y, V3::Z, v3(-0.4, -0.4, 0.6));
                    let k = r.hip(R).lerp(r.knee(R), 0.5);
                    r.roller(v3(k.x, k.y - m, 0.075), V3::X, 0.20, 0.075);
                }
                _ => {
                    // k: 0 calves/hamstrings (sitting), 1 quadriceps (face down), 2 shins, 3 inner thigh
                    if o.k == 0 || o.k == 4 {
                        r.body(-14.0, 0.0, 0.0, 0.0, 4.0);
                        r.hips_at(v3(0.0, m, r.back + 0.10));
                        let h = r.hips();
                        for y in LR {
                            r.leg_ik(y, v3(sg(y) * 0.09, h.y - r.leg_at(4.0) * 0.99, 0.20), V3::Z, Some(M3::rot(V3::X, -70.0)));
                        }
                        hands_behind(r);
                        let c = if o.k == 4 { r.hip(L).lerp(r.knee(L), 0.6) } else { r.knee(L).lerp(r.foot(L), 0.5) };
                        r.roller(v3(0.0, c.y - m, 0.075), V3::X, 0.26, 0.075);
                    } else {
                        r.prone(r.front + 0.12, 4.0);
                        r.shift_by(V3::Y * m);
                        let c = match o.k {
                            2 => r.knee(L).lerp(r.foot(L), 0.4),
                            _ => r.hip(L).lerp(r.knee(L), 0.55),
                        };
                        r.forearms(0.19, 0.0);
                        if o.k == 3 {
                            r.leg_fk(R, 60.0, 50.0, 0.0, 70.0, 20.0);
                        }
                        r.roller(v3(0.0, c.y - m, 0.075), V3::X, 0.28, 0.075);
                    }
                }
            }
            r.mat(-1.15, 1.0);
        }
        Sleeper => {
            super::upper::rotate_shoulder(r, &O { k: 2, side: 2, ..O0 }, 1.0 - a, 0.0);
            let _ = side_arms;
        }
    }
    let _ = trx_straps;
}
fn arms_on_floor_at(r: &mut Rig, z: f32) {
    for x in LR {
        let q = r.shoulder(x);
        r.reach(x, v3(q.x * 0.9, q.y - (r.uarm + r.farm) * 0.95, z + 0.13), v3(sg(x), 0.0, 0.0), Hand::Sup(-60.0), 0.0, 0.0, 0.0);
    }
}
