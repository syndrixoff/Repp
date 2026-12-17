//! Lower-body movements and whole-body lifts. `a` is the depth or effort, `t` the position in the cycle (0..1).
use super::base::*;
use super::gear::*;
use super::rig::*;
use super::upper::{landmine, load, trx_lean, trx_straps};
use min_engine::render_3d::{v3, Xf, M3, V3};

/// How the load of a squat or lunge is carried, chosen by `O::sup`:
/// 0 at the sides / none, 1 on the back, 2 in front, 3 goblet, 4 overhead, 5 zercher, 6 arms forward, 7 arms crossed, 8 hands at head, 9 one weight between the legs
fn carry(r: &mut Rig, o: &O, d: f32) {
    match o.sup as i32 {
        1 => r.bar_on_back(o.g),
        2 if matches!(o.g, G::Bb | G::Ez) => r.bar_in_front(),
        2 => {
            for &x in o.sides() {
                r.rack(x, o);
            }
            r.idle(o, true);
        }
        3 => r.goblet(o.g),
        4 if matches!(o.g, G::Bb | G::Ez) => r.bar_press(o, 1.0, false, 1.5),
        4 => {
            for &x in o.sides() {
                r.overhead(x, o, 1.0);
            }
            r.idle(o, true);
        }
        5 => {
            r.solve();
            for x in LR {
                let p = r.at_chest(x, 0.06, r.front + 0.17, -0.12);
                r.reach(x, p, r.dir(x, 0.7, -0.1, -1.0), Hand::Sup(40.0), 0.0, 8.0, 0.0);
                r.close(x, 0.009);
            }
            r.solve();
            let c = r.elbow(L).lerp(r.elbow(R), 0.5);
            let f = (r.wrist(L).lerp(r.wrist(R), 0.5) - c).unit();
            r.barbell(c + f * 0.05 + V3::Z * 0.055, V3::X, 2.1, 0.225);
            r.load.push((c, 0.5));
        }
        7 => r.arms_crossed(),
        8 => r.hands_at_head(),
        9 => {
            r.solve();
            let l = r.arm_len() * 0.975;
            for x in LR {
                let s = r.shoulder(x);
                let c = v3(sg(x) * 0.05, s.y - 0.04, s.z - (l * l - (s.x.abs() - 0.05).powi(2)).sqrt());
                r.hold(x, c, V3::X * -sg(x), 0.0175, v3(sg(x), 0.4, 0.0), 0.0, 6.0);
            }
            let (p, q) = (r.handle(L, 0.0175).0, r.handle(R, 0.0175).0);
            let c = p.lerp(q, 0.5);
            if o.g == G::Kb {
                r.gear.push(("kettlebell", Xf::new(M3::ID, c)));
            } else {
                r.gear.push(("dumbbell", Xf::new(M3::rot(V3::Y, 90.0), c - V3::Z * 0.08)));
            }
            r.load.push((c, 0.25));
        }
        6 => {
            for x in LR {
                let k = d.clamp(0.0, 1.0);
                r.arm(M3::ID, x, mix(16.0, 84.0, k), mix(30.0, 86.0, k), 10.0, v3(-0.1, -0.6, 0.4), Hand::Sup(-60.0));
            }
        }
        _ if o.g == G::None || o.g == G::Band => {
            for x in LR {
                r.hand_on_hip(x);
            }
        }
        _ => r.hang_load(o),
    }
}

/// Squats. k: 0 free, 1 wall, 2 box/bench behind, 3 Smith, 4 hack/pendulum machine, 5 belt, 6 sissy, 7 jump, 8 heels high,
/// 9 landmine, 10 TRX, 11 pulse, 12 ball at wall, 13 reverse Nordic, 14 balance dome
pub fn squat(r: &mut Rig, o: &O, a: f32, t: f32) {
    let wide = o.w > 1.25;
    let (w, out) = if wide { (0.30 * o.w / 1.4, 34.0) } else if o.w < 0.8 { (0.09, 6.0) } else { (0.185, 18.0) };
    let deep = if o.inc > 0.0 { 0.10 } else { -0.01 };
    let lean = match o.sup as i32 {
        1 => 38.0,
        2 | 3 | 5 => 20.0,
        4 => 24.0,
        _ => 30.0,
    } - if wide { 8.0 } else { 0.0 } - if o.k == 8 { 12.0 } else { 0.0 };
    match o.k {
        1 | 12 => {
            let k = if o.iso { 0.97 } else { a };
            r.body(0.0, 0.0, 0.0, 0.0, 0.0);
            let z = mix(r.hip_z - 0.05, r.shank + r.ankle + 0.01, k);
            r.hips_at(v3(0.0, 0.0, z));
            for x in LR {
                r.plant(x, 0.15, r.thigh + 0.10, 0.0, 6.0, 0.0);
            }
            let y = r.hips().y + r.back + 0.01;
            if o.k == 12 {
                let c = r.hips() + v3(0.0, r.back + 0.24, 0.18);
                r.ball_at(c, 0.28, BALL);
                r.wall(y + 0.52);
            } else {
                r.wall(y);
            }
            carry(r, &O { sup: if o.sup == 0.0 && o.g == G::None { 7.0 } else { o.sup }, ..*o }, a);
            return;
        }
        3 | 4 => {
            // back against the machine: trunk stays near its angle, feet ahead
            let tilt = if o.k == 4 { -18.0 } else { 10.0 * a };
            r.body(tilt, 0.0, 0.0, 0.0, if o.k == 4 { 10.0 } else { -4.0 });
            let z = mix(r.hip_z - 0.03, r.shank + r.ankle - 0.02, a);
            let y0 = if o.k == 4 { (z - 0.5) * -0.32 } else { 0.0 };
            r.hips_at(v3(0.0, y0 + if o.k == 3 { 0.07 * a } else { 0.0 }, z));
            for x in LR {
                r.plant(x, w, if o.k == 4 { 0.42 } else { 0.24 }, if o.k == 4 { 0.10 } else { 0.0 }, out, if o.k == 4 { -14.0 } else { 0.0 });
            }
            if o.k == 4 {
                let m = r.trunk;
                r.prop.cuboid(Xf::new(M3::rot(V3::X, -14.0), v3(0.0, -0.40, 0.065)), v3(0.34, 0.24, 0.014), 0.006, IRON);
                let c = r.chest().lerp(r.hips(), 0.45) + m * v3(0.0, r.back + 0.045, 0.0);
                r.pad(c, m, v3(0.16, 0.034, 0.34));
                for s in [-1.0, 1.0] {
                    let b = c + m * v3(s * 0.28, 0.09, 0.0);
                    let up = m * V3::Z;
                    let z0 = -(b.z - 0.04) / up.z;
                    r.prop.rod(b + up * z0, b + up * (z0 + 2.05), 0.026, FRAME);
                }
                r.bar_on_back(G::Machine);
            } else {
                carry(r, o, a);
                let y = if o.sup == 2.0 { r.chest().y - r.front - 0.02 } else { r.chest().y + r.back * 0.5 };
                r.smith_rails(y);
            }
            return;
        }
        6 => {
            let k = a;
            let l = r.thigh;
            let knee_z = r.shank * 0.97;
            let lean = mix(0.0, -42.0, k);
            r.body(lean, 0.0, 0.0, 0.0, 14.0 * k);
            let th = mix(4.0, 62.0, k).to_radians();
            let (hy, hz) = (th.sin() * l - 0.20 * k, knee_z + th.cos() * l);
            r.hips_at(v3(0.0, hy - 0.05, hz - 0.03));
            for x in LR {
                r.plant(x, 0.11, 0.10, 0.0, 6.0, mix(0.0, 42.0, k));
            }
            if o.heavy {
                r.goblet(G::Plate);
            } else {
                let h = r.hips() + v3(-0.42, -0.1, 0.1);
                r.reach(R, h, v3(-0.4, 1.0, -0.5), Hand::Sup(0.0), 0.0, 0.0, 0.0);
                r.prop.rod(v3(h.x, h.y, 0.0), v3(h.x, h.y, 1.5), 0.025, FRAME);
                r.close(R, 0.025);
                r.hand_on_hip(L);
            }
            return;
        }
        7 => {
            let load_ = ease(t / 0.32) * (1.0 - ease((t - 0.36) / 0.10));
            let air = if (0.42..0.72).contains(&t) { ((t - 0.42) / 0.30 * std::f32::consts::PI).sin() } else { 0.0 };
            let land = if t > 0.72 { ((t - 0.72) / 0.28 * std::f32::consts::PI).sin() * 0.45 } else { 0.0 };
            let d = (load_ * 0.85).max(land);
            r.squat(d, 36.0, w, out * 0.6, -0.02, 0.0);
            if air > 0.0 {
                let up = v3(0.0, 0.0, 0.30 * air * r.s());
                r.shift_by(up);
                for x in LR {
                    r.leg_fk(x, 4.0, 4.0, 6.0, 10.0, 45.0 * air);
                }
            }
            for x in LR {
                let up = ease((t - 0.33) / 0.15) * (1.0 - ease((t - 0.54) / 0.22));
                let sw = mix(mix(20.0, -38.0, d), 150.0, up);
                let (e, az) = (sw.abs().max(3.0), if sw < 0.0 { -80.0 } else { 80.0 });
                r.arm(M3::ID, x, e, az, 24.0, v3(0.0, -1.0, 0.2), Hand::Sup(0.0));
                r.close(x, 0.025);
            }
            if o.g != G::None {
                r.hang_load(o);
            }
            return;
        }
        10 => {
            r.squat(a, 16.0, w, out, 0.06, 0.0);
            for x in LR {
                let p = r.at_chest(x, 0.12, r.arm_len() * mix(0.62, 0.94, a), mix(-0.16, 0.04, a));
                r.hold(x, p, r.dir(x, 0.0, 0.1, 1.0), 0.0145, r.dir(x, 0.5, -0.3, -1.0), 0.0, 6.0);
            }
            for x in LR {
                let h = r.stub(x, 0.0145);
                r.strap(h, v3(0.0, -1.15, 2.4));
            }
            return;
        }
        13 => {
            let k = a * 48.0;
            r.body(-k, 0.0, 0.0, 0.0, 0.0);
            let th = k.to_radians();
            r.hips_at(v3(0.0, th.sin() * r.thigh, 0.055 + th.cos() * r.thigh));
            for x in LR {
                let y = -0.0;
                let kn = v3(sg(x) * 0.12, y, 0.055);
                r.leg_ik(x, kn + v3(0.0, r.shank, 0.02), FW, Some(M3::rot(V3::X, 165.0)));
            }
            r.arms_crossed();
            r.mat(-0.5, 0.9);
            return;
        }
        _ => {}
    }
    let k = if o.iso { 0.94 + 0.015 * a } else if o.k == 11 { mix(0.72, 1.0, a) } else { a };
    r.squat(k, lean, w, out, deep, if o.k == 8 { 14.0 } else { 0.0 });
    if o.k == 14 {
        let y = -r.ball_fwd() + 0.06;
        r.shift_by(V3::Z * 0.17);
        for x in LR {
            r.plant(x, w * 0.75, r.ball_fwd(), 0.17, 6.0, 0.0);
        }
        dome(r, y, false);
    }
    if o.k == 9 {
        for x in LR {
            let p = r.at_chest(x, 0.035, r.front + 0.12, -0.10);
            r.hold(x, p, r.dir(x, 0.1, 0.5, 1.0), 0.025, r.dir(x, 0.5, 0.0, -1.0), 0.0, 10.0);
        }
        r.solve();
        let h = r.handle(L, 0.025).0.lerp(r.handle(R, 0.025).0, 0.5);
        landmine(r, h);
        return;
    }
    if o.k == 5 {
        for x in LR {
            let p = r.at_chest(x, 0.18, 0.46, -0.16);
            r.hold(x, p, V3::X * -sg(x), 0.0145, r.dir(x, 0.6, -0.3, -1.0), 0.0, 4.0);
        }
        let h = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
        r.prop.rod(v3(-0.4, h.y, h.z), v3(0.4, h.y, h.z), 0.0155, FRAME);
        let c = r.hips();
        for s in [-1.0, 1.0] {
            r.strap(c + v3(s * 0.15, -0.03, -0.05), v3(0.0, c.y - 0.02, (c.z - 0.48).max(0.12)));
        }
        r.plate(v3(0.0, c.y - 0.02, (c.z - 0.52).max(0.12)), V3::Z, 0.17);
        return;
    }
    if o.k == 2 {
        let z = r.shank + r.ankle - 0.10 - r.back * 0.3;
        let y = (r.ball_fwd() - 0.125 - r.thigh) * -1.0;
        r.step_box(v3(0.0, y + 0.10, z * 0.5), v3(0.26, 0.20, z * 0.5));
    }
    carry(r, o, k);
    if o.g == G::Band {
        if o.k == 0 && o.inc == 0.0 {
            r.loop_band(-0.16);
        } else {
            let s = [r.shoulder(L), r.shoulder(R)];
            r.band(&[s[0] + V3::Z * 0.06, v3(0.12, -r.ball_fwd() + 0.06, 0.01), v3(-0.12, -r.ball_fwd() + 0.06, 0.01), s[1] + V3::Z * 0.06]);
        }
    }
}
/// Balance dome, flat side up when `flip`.
pub fn dome(r: &mut Rig, y: f32, flip: bool) {
    let m = if flip { M3::rot(V3::X, 180.0) } else { M3::ID };
    if flip {
        r.solid.push(super::settle::Solid::Slab(M3::ID, v3(0.0, y, 0.105), v3(0.30, 0.30, 0.105), true));
    } else {
        r.solid.push(super::settle::Solid::Ball(v3(0.0, y, 0.2 - 0.356), 0.356));
    }
    r.place("dome", v3(0.0, y, if flip { 0.21 } else { 0.0 }), m, v3(0.32, 0.32, 0.20));
}

/// One-legged squats. k: 0 pistol, 1 shrimp, 2 to a box, 3 with support, 4 TRX
pub fn pistol(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let x = if o.side == 1 { L } else { R };
    let f = 1 - x;
    let d = if o.k == 2 { a * 0.92 } else { a };
    r.balance = true;
    let lean = mix(2.0, 36.0, d);
    r.body(lean, -4.0 * d, 0.0, 0.0, -lean * 0.5);
    let low = r.shank + r.ankle - if o.k == 2 { -0.02 } else { 0.06 };
    let y = r.rest_hip_fwd() + r.shift - 0.16 * d;
    r.hips_at(v3(-sg(x) * r.hip_w * 0.75, -y, mix(r.hip_z - 0.012, low, d)));
    r.plant(x, 0.03, r.ball_fwd(), 0.0, 6.0, 0.0);
    if o.k == 1 {
        r.leg_fk(f, mix(10.0, 34.0, d), 2.0, 0.0, mix(60.0, 128.0, d), 40.0);
    } else {
        r.leg_fk(f, mix(22.0, 84.0 + lean * 0.85, d), 2.0, 0.0, mix(14.0, 8.0, d), -8.0);
    }
    match o.k {
        3 | 4 => {
            for s in LR {
                let p = r.at_chest(s, 0.12, r.arm_len() * 0.86, 0.02);
                r.hold(s, p, r.dir(s, 0.0, 0.1, 1.0), 0.0145, r.dir(s, 0.5, -0.3, -1.0), 0.0, 6.0);
            }
            for s in LR {
                let h = r.stub(s, 0.0145);
                r.strap(h, v3(0.0, -1.2, 2.4));
            }
        }
        _ if o.g != G::None => r.goblet(o.g),
        _ => {
            for s in LR {
                r.arm(M3::ID, s, mix(20.0, 86.0, d), mix(40.0, 86.0, d), 8.0, v3(0.0, -1.0, 0.2), Hand::Sup(-60.0));
            }
        }
    }
    if o.k == 2 {
        let h = r.hips();
        let z = low - 0.10;
        r.step_box(v3(0.0, -(r.rest_hip_fwd() + r.shift - 0.16) + 0.06, z * 0.5), v3(0.26, 0.18, z * 0.5));
        let _ = h;
    }
}

/// Lunges. k: 0 split squat in place, 1 step forward, 2 step back, 3 walking, 4 rear foot raised, 5 jump switch, 6 TRX rear foot
pub fn lunge(r: &mut Rig, o: &O, a: f32, t: f32) {
    let x = match o.side {
        1 => L,
        2 => R,
        _ if o.k == 3 || o.k == 5 => {
            if t < 0.5 {
                L
            } else {
                R
            }
        }
        _ => L,
    };
    let len = 0.74 * r.s();
    let lean = if o.sup == 4.0 { 2.0 } else { 8.0 };
    match o.k {
        1 | 2 => {
            // stepping: the moving foot travels while the body sinks
            let go = ease(a * 1.6);
            let d = ease((a - 0.25) / 0.75);
            let front = if o.k == 1 { x } else { x };
            if go < 0.03 {
                r.stand(0.10, 4.0);
            } else {
                r.split(front, d, len * go, lean * d, 0.0);
                // keep the planted foot where it started
                let keep = if o.k == 1 { 1 - x } else { x };
                let want = -r.ball_fwd();
                let now = r.toe(keep).y;
                r.shift_by(v3(0.0, want - now, 0.0));
                let lift = (go * std::f32::consts::PI).sin() * 0.07;
                if lift > 0.005 {
                    let m = 1 - keep;
                    let p = r.foot(m) + V3::Z * lift;
                    r.leg_ik(m, p, FW, Some(M3::rot(V3::X, if o.k == 1 { -12.0 } else { 40.0 })));
                }
            }
        }
        3 => {
            let p = (t * 2.0) % 1.0;
            let d = (p * std::f32::consts::PI).sin().powi(2);
            r.split(x, d, len * mix(0.04, 1.0, ease(d * 1.5)), lean * d, 0.0);
        }
        5 => {
            let p = (t * 2.0) % 1.0;
            let air = if p > 0.62 { ((p - 0.62) / 0.38 * std::f32::consts::PI).sin() } else { 0.0 };
            let d = if p < 0.5 { ease(p / 0.4) } else { 1.0 - ease((p - 0.5) / 0.15) };
            let sw = if p > 0.62 { 1.0 - 2.0 * ease((p - 0.62) / 0.38) } else { 1.0 };
            if sw >= 0.0 {
                r.split(x, d, (len * sw).max(0.05), 6.0, 0.0);
            } else {
                r.split(1 - x, d, (len * -sw).max(0.05), 6.0, 0.0);
            }
            r.shift_by(V3::Z * (0.20 * air));
        }
        4 | 6 => {
            r.split(x, a, 0.80 * r.s(), 12.0, if o.k == 6 { 0.40 } else { 0.50 });
            let p = r.toe(1 - x);
            if o.k == 4 {
                r.gear.push(("bench", Xf::new(M3::rot(V3::Z, 90.0), v3(0.0, p.y + 0.10, 0.0))));
            } else {
                let f = r.foot(1 - x);
                r.strap(f, v3(0.0, f.y, 2.4));
            }
        }
        _ => r.split(x, if o.iso { 0.95 + 0.02 * a } else { a }, len, lean, 0.0),
    }
    if o.k == 5 || (o.k == 3 && o.g == G::None) {
        for s in LR {
            let f = if s == x { -30.0 } else { 34.0 };
            r.arm(M3::ID, s, f32::abs(f), if f < 0.0 { -80.0 } else { 80.0 }, 78.0, v3(0.0, -1.0, 0.2), Hand::Sup(0.0));
            r.close(s, 0.025);
        }
        return;
    }
    if o.inc == 2.0 {
        // press at the top of the lunge
        for &s in o.sides() {
            r.overhead(s, o, 1.0 - a);
        }
        r.idle(o, true);
        return;
    }
    carry(r, o, a);
}

/// Side movements. k: 0 lateral lunge, 1 curtsy, 2 cossack, 3 band walk, 4 skater bound, 5 crossover slide
pub fn side_lunge(r: &mut Rig, o: &O, a: f32, t: f32) {
    match o.k {
        3 => {
            let s = (t * std::f32::consts::TAU).sin();
            r.balance = true;
            r.body(24.0, -3.0, 0.0, 0.0, -14.0);
            let y = r.rest_hip_fwd() + r.shift - 0.07;
            r.hips_at(v3(0.02 * s, -y, r.shank + r.ankle + r.thigh * 0.80));
            let b = r.ball_fwd();
            let k = 0.5 + 0.5 * s;
            r.plant(L, mix(0.16, 0.32, k), b, if s.abs() < 0.8 && (t * std::f32::consts::TAU).cos() > 0.0 { 0.03 } else { 0.0 }, 4.0, 0.0);
            r.plant(R, 0.20, b, 0.0, 4.0, 0.0);
            r.hands_together(0.26, -0.12);
            r.loop_band(if o.sup == 2.0 { 0.72 } else { -0.14 });
        }
        4 => {
            let p = (t * 2.0) % 1.0;
            let x = if t < 0.5 { L } else { R };
            let air = if p < 0.4 { (p / 0.4 * std::f32::consts::PI).sin() } else { 0.0 };
            let d = if p > 0.4 { ((p - 0.4) / 0.6 * std::f32::consts::PI).sin() } else { 0.0 };
            let side = sg(x) * mix(-0.42, 0.42, ease(p / 0.42));
            r.body(mix(14.0, 34.0, d), 0.0, 0.0, 0.0, -12.0);
            r.hips_at(v3(side, 0.04, mix(0.84, 0.66, d) * r.s() + 0.12 * air));
            let f = v3(side + sg(x) * 0.10, -0.12, 0.0);
            let k = ease(p / 0.42);
            let free = |s: usize| v3(side - sg(s) * 0.20, 0.34, 0.20);
            let land = f + V3::Z * (0.10 * air);
            let off = v3(side + sg(1 - x) * 0.10, -0.12, 0.10 * air);
            r.plant_r(x, free(x).lerp(land, k), M3::rot(V3::X, 40.0 * (1.0 - k)), FW);
            r.plant_r(1 - x, off.lerp(free(1 - x), k), M3::rot(V3::X, 40.0 * k), FW);
            for s in LR {
                let w = (if s != x { 46.0 } else { -46.0 }) * (2.0 * k - 1.0);
                r.arm(M3::ID, s, f32::abs(w).max(4.0), if w >= 0.0 { 84.0 } else { -70.0 }, 70.0, v3(0.0, -1.0, 0.2), Hand::Sup(0.0));
            }
        }
        1 | 5 => {
            let x = if o.side == 2 { R } else { L };
            let k = ease(a * 1.5);
            let d = ease((a - 0.2) / 0.8);
            r.body(12.0 * d, 0.0, 0.0, 0.0, -6.0 * d);
            r.hips_at(v3(sg(x) * 0.05 * k, 0.02 * d, mix(r.hip_z - 0.015, r.shank + r.ankle + 0.07, d)));
            r.plant(x, 0.12, r.ball_fwd() + 0.05, 0.0, 8.0, 0.0);
            r.plant_r(1 - x, v3(sg(1 - x) * mix(0.12, -0.24, k), mix(-r.ball_fwd(), 0.50, k), 0.0), M3::rot(V3::X, mix(0.0, 52.0, k)), v3(sg(1 - x) * 0.45, -1.0, -0.3));
            carry(r, o, a);
        }
        _ => {
            let x = match o.side {
                2 => R,
                _ => L,
            };
            let k = if o.k == 2 { 1.0 } else { ease(a * 1.5) };
            let wide = 0.47 * r.s();
            let lean = mix(0.0, if o.k == 2 { 24.0 } else { 34.0 }, a);
            r.body(lean, 0.0, 0.0, 0.0, -lean * 0.5);
            let low = if o.k == 2 { r.shank + r.ankle - 0.10 } else { r.shank + r.ankle + 0.04 };
            let top = if o.k == 2 { (r.leg_at(3.0).powi(2) - (wide - 0.08).powi(2)).sqrt() + r.ankle } else { r.hip_z - 0.015 };
            r.hips_at(v3(sg(x) * mix(0.0, wide - 0.10, a), mix(0.0, 0.15, a) - r.rest_hip_fwd(), mix(top, low, a)));
            r.plant(x, mix(0.12, wide, k), r.ball_fwd(), 0.0, 14.0, 0.0);
            r.plant(1 - x, mix(0.12, if o.k == 2 { wide } else { 0.26 }, k), r.ball_fwd(), 0.0, if o.k == 2 { 10.0 } else { 4.0 }, 0.0);
            carry(r, &O { sup: if o.g == G::None && o.sup == 0.0 { 6.0 } else { o.sup }, ..*o }, a);
        }
    }
}

/// Step-ups. k: 0 front, 1 to balance (knee up), 2 dome, 3 side
pub fn step_up(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let x = if o.side == 2 { R } else { L };
    let h = if o.k == 2 { 0.19 } else { 0.40 * r.s() };
    let lean = mix(18.0, 2.0, a);
    r.body(lean, 0.0, 0.0, 0.0, -lean * 0.5);
    let y = mix(0.16, -0.26, a);
    r.hips_at(v3(sg(x) * 0.03, y, mix(r.hip_z - 0.05, r.hip_z + h - 0.02, a)));
    let b = v3(sg(x) * 0.10, -0.40, h);
    r.plant_r(x, b, M3::rot(V3::Z, sg(x) * 5.0), FW);
    let k = ease((a - 0.12) / 0.88);
    if o.k == 1 {
        let low = v3(sg(1 - x) * 0.10, 0.16, r.ankle + 0.02);
        if k < 0.05 {
            r.plant_r(1 - x, v3(sg(1 - x) * 0.10, 0.0, 0.0), M3::rot(V3::X, 20.0), FW);
        } else {
            r.leg_fk(1 - x, mix(0.0, 92.0, k), 1.0, 0.0, mix(24.0, 96.0, k), 10.0);
        }
        let _ = low;
    } else {
        let from = v3(sg(1 - x) * 0.10, 0.02, 0.0);
        let to = v3(sg(1 - x) * 0.10, -0.40, h);
        let p = from.lerp(to, k) + V3::Z * ((k * std::f32::consts::PI).sin() * 0.12);
        r.plant_r(1 - x, p, M3::rot(V3::X, mix(24.0, 0.0, k)), FW);
    }
    if o.k == 2 {
        dome(r, -0.34, false);
    } else {
        r.step_box(v3(0.0, -0.34, h * 0.5), v3(0.30, 0.21, h * 0.5));
    }
    if o.g == G::None {
        for s in LR {
            let f = if s == x { -24.0 } else { 40.0 };
            r.arm(M3::ID, s, mix(12.0, f32::abs(f), (a * std::f32::consts::PI).sin()), if f < 0.0 { -80.0 } else { 80.0 }, 60.0, v3(0.0, -1.0, 0.2), Hand::Sup(0.0));
            r.close(s, 0.025);
        }
    } else {
        carry(r, o, a);
    }
}

/// Hinges. `a` = 1 at the bottom. k: 0 conventional, 1 Romanian/stiff, 2 sumo, 3 one leg, 4 kickstand, 5 good morning,
/// 6 trap bar, 7 cable pull-through, 8 rack pull, 9 deficit, 10 jefferson curl, 11 airplane
pub fn hinge(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let x = if o.side == 2 { R } else { L };
    match o.k {
        3 | 11 => {
            r.balance = true;
            let ang = if o.iso { 78.0 } else { 80.0 * a };
            r.body(ang, -2.0, 0.0, 0.0, -ang * 0.2);
            if o.k == 11 {
                let m = M3::rot(V3::X, 80.0) * M3::rot(V3::Z, sg(x) * mix(-30.0, 34.0, a));
                r.body_m(m, 0.0, 0.0, 0.0, -10.0);
            }
            let y = r.rest_hip_fwd() + r.shift - 0.06 * a;
            let l = r.leg_at(mix(6.0, 22.0, a));
            r.hips_at(v3(-sg(x) * 0.07, -y, r.ankle + l - 0.012));
            r.plant(x, 0.02, r.ball_fwd(), 0.0, 4.0, 0.0);
            r.leg_fk(1 - x, -4.0, 1.0, 0.0, mix(16.0, 6.0, a), 0.0);
        }
        _ => {
            let (ang, knee, w) = match o.k {
                1 | 4 => (66.0, 22.0, 0.14),
                2 => (42.0, 78.0, 0.34),
                5 => (68.0, 20.0, 0.17),
                6 => (48.0, 66.0, 0.15),
                7 => (70.0, 26.0, 0.20),
                8 => (40.0, 34.0, 0.16),
                9 => (64.0, 80.0, 0.15),
                10 => (74.0, 4.0, 0.12),
                _ => (60.0, 60.0, 0.15),
            };
            r.balance = true;
            let ang = ang * a;
            r.body(ang, if o.k == 10 { 60.0 * a } else { -4.0 * a }, 0.0, 0.0, if o.k == 10 { 20.0 * a } else { -ang * 0.35 });
            r.legs_under(w, if o.k == 2 { 36.0 } else { 8.0 }, mix(6.0, knee, a));
            if o.k == 4 {
                let y = -(r.ball_fwd() - 0.30);
                r.plant_r(1 - x, v3(sg(1 - x) * w, y, 0.0), M3::rot(V3::X, 34.0), FW);
            }
            if o.k == 9 {
                r.shift_by(V3::Z * 0.07);
                for s in LR {
                    r.plant(s, w, r.ball_fwd(), 0.07, 8.0, 0.0);
                }
                r.step_box(v3(0.0, -r.ball_fwd() + 0.09, 0.035), v3(0.34, 0.20, 0.035));
            }
        }
    }
    if o.k == 11 {
        for s in LR {
            let f = r.trunk;
            r.arm(f, s, 88.0, 4.0, 6.0, v3(0.0, -1.0, 0.0), Hand::Sup(-60.0));
        }
        return;
    }
    if o.k == 5 {
        if o.g == G::Band {
            for s in LR {
                let p = r.at_chest(s, r.sh_w * 0.9, r.front * 0.6, 0.02);
                r.hold(s, p, r.dir(s, -0.6, 0.2, 0.6), 0.0145, r.dir(s, 0.4, 0.5, -1.0), 0.0, 4.0);
            }
            let c = r.chest() + r.trunk * v3(0.0, r.back + 0.0, 0.06);
            let f = -r.ball_fwd() + 0.06;
            r.band(&[v3(0.12, f, 0.01), r.shoulder(L) + r.trunk * v3(0.0, 0.0, 0.07), c, r.shoulder(R) + r.trunk * v3(0.0, 0.0, 0.07), v3(-0.12, f, 0.01)]);
        } else if o.g == G::None {
            r.hands_at_head();
        } else {
            r.bar_on_back(G::Bb);
            if o.g == G::Smith {
                let y = r.chest().y + r.back * 0.4;
                r.smith_rails(y);
            }
        }
        return;
    }
    if o.k == 7 {
        r.solve();
        for s in LR {
            let h = r.hips() + r.pelvis * v3(0.0, -0.10, 0.0);
            let p = v3(sg(s) * 0.05, mix(h.y - 0.16, r.foot(L).y + 0.20, a), mix(h.z - 0.02, 0.44, a));
            r.hold(s, p, v3(0.0, -0.6, 1.0), 0.0145, v3(sg(s), 0.2, 0.0), 0.0, 0.0);
        }
        let from = if o.g == G::Band { v3(0.0, 1.2, 0.3) } else { v3(0.0, 1.35, 0.3) };
        let m = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
        let p = v3(0.0, r.foot(L).y, 0.0) + from;
        if o.g == G::Band {
            r.band(&[m, p]);
            r.prop.rod(v3(0.0, p.y, 0.0), v3(0.0, p.y, 1.2), 0.03, FRAME);
        } else {
            r.pulley(m, p);
        }
        return;
    }
    // arms hang straight from the shoulders
    r.solve();
    let l = r.arm_len() * 0.985;
    match o.g {
        G::Bb | G::Ez | G::Smith => {
            let w = if o.k == 2 { 0.16 } else { 0.24 };
            for s in LR {
                let q = r.shoulder(s);
                let shin = r.foot(s).y - 0.10 - if o.k == 1 { 0.02 } else { 0.0 };
                let y = mix(r.hips().y - r.front - 0.03, shin, (a * 1.5).min(1.0)).min(q.y + 0.10);
                let dz = (l * l - (w - q.x.abs()).powi(2) - (y - q.y).powi(2)).max(0.05).sqrt();
                let z = (q.z - dz).max(PLATE + 0.02);
                let ax = if o.sup == 7.0 && s == R { V3::X * sg(s) } else { V3::X * -sg(s) };
                r.hold(s, v3(sg(s) * w, y, z), ax, 0.0145, v3(sg(s), 0.4, 0.0), 0.0, 4.0 * a);
            }
            r.bar_in_hands(0.0145, if o.g == G::Ez { 1.25 } else { 2.1 }, 0.225);
            if o.g == G::Smith {
                let y = r.handle(L, 0.0145).0.y;
                r.smith_rails(y);
            }
            if o.k == 8 {
                let y = r.handle(L, 0.0145).0.y;
                for s in [-1.0, 1.0] {
                    r.step_box(v3(s * 0.88, y, 0.10), v3(0.12, 0.16, 0.10));
                }
            }
        }
        G::Trap => {
            for s in LR {
                let q = r.shoulder(s);
                let w = 0.33;
                let dz = (l * l - (w - q.x.abs()).powi(2)).sqrt();
                r.hold(s, v3(sg(s) * w, q.y + 0.01, (q.z - dz).max(0.23)), FW, 0.0175, v3(sg(s) * 0.5, 1.0, 0.0), 0.0, 0.0);
            }
            let c = r.handle(L, 0.0175).0.lerp(r.handle(R, 0.0175).0, 0.5);
            r.gear.push(("trap_bar", Xf::new(M3::ID, c)));
            for s in [-1.0, 1.0] {
                r.plate(c + v3(s * 0.50, 0.0, 0.0), V3::X, 0.225);
            }
            r.load.push((c, 0.4));
        }
        G::Band => {
            for s in LR {
                let q = r.shoulder(s);
                r.hold(s, v3(sg(s) * 0.17, q.y, q.z - l * 0.97), V3::X * -sg(s), 0.0145, v3(sg(s), 0.4, 0.0), 0.0, 0.0);
            }
            let (p, q) = (r.handle(L, 0.0145).0, r.handle(R, 0.0145).0);
            let f = -r.ball_fwd() + 0.06;
            r.band(&[p, v3(0.12, f, 0.01), v3(-0.12, f, 0.01), q]);
        }
        G::None => {
            for s in LR {
                let q = r.shoulder(s);
                let k = if o.k == 3 { 0.0 } else { 0.15 };
                let w = v3(q.x * 0.8, q.y - k, q.z - (r.uarm + r.farm) * 0.96);
                r.reach(s, w, v3(sg(s), 0.4, 0.0), Hand::Sup(0.0), 0.0, 0.0, 0.0);
            }
        }
        _ if o.side != 0 && (o.k == 3 || o.k == 4) && o.inc == 1.0 => {
            let s = 1 - x;
            let q = r.shoulder(s);
            r.hold(s, v3(q.x, q.y, q.z - l), FW, 0.0175, v3(sg(s) * 0.5, 1.0, 0.0), 0.0, 0.0);
            r.item(s, o);
            r.rest_arm(x);
        }
        _ if o.k == 2 || o.sup == 9.0 => carry(r, &O { sup: 9.0, ..*o }, a),
        _ => {
            for s in LR {
                let q = r.shoulder(s);
                let lat = 0.20;
                let y = (r.foot(L).y - 0.09).min(q.y + 0.05).max(q.y - 0.10);
                let dz = (l * l - (lat - q.x.abs()).powi(2) - (y - q.y).powi(2)).max(0.05).sqrt();
                let y = mix(r.hips().y - r.front - 0.05, y, (a * 1.6).min(1.0));
                r.hold(s, v3(sg(s) * lat, y, q.z - dz), V3::X * -sg(s), 0.0175, v3(sg(s), 0.4, 0.0), 0.0, 0.0);
                r.item(s, o);
            }
        }
    }
}

/// Hip bridges. `a` = 1 at the top. k: 0 floor, 1 shoulders on a bench, 2 feet on a ball, 3 frog, 4 feet on a dome, 5 march, 6 machine
pub fn bridge(r: &mut Rig, o: &O, a: f32, t: f32) {
    let a = if o.iso { 0.97 + 0.02 * a } else { a };
    let top = 0.0;
    let bench = o.k == 1 || o.k == 6;
    let sz = if bench { 0.44 + 0.07 } else { 0.09 };
    // shoulders stay, hips rise: trunk angle from the height difference
    let l = r.torso;
    let z = if bench { mix(0.22, sz + 0.02, a) } else { mix(r.lie, if o.k == 2 { 0.36 } else { 0.30 } * r.s(), a) };
    let s = ((z - sz) / l).clamp(-0.95, 0.95).asin().to_degrees();
    r.body(-90.0 - s, if bench { 6.0 } else { 0.0 }, 0.0, 0.0, if bench { 26.0 * a } else { s * 0.8 });
    r.hips_at(v3(0.0, 0.0, z));
    let c = r.chest();
    r.shift_by(v3(0.0, 0.35 - c.y, 0.0));
    let one = o.side == 1 || o.side == 2;
    let x1 = if o.side == 2 { R } else { L };
    let h = r.hips();
    for x in LR {
        if one && x != x1 {
            r.leg_fk(x, if o.sup == 3.0 { 92.0 } else { 14.0 + 34.0 * (1.0 - a) }, 1.0, 0.0, if o.sup == 3.0 { 96.0 } else { 6.0 }, 0.0);
            continue;
        }
        match o.k {
            2 => r.leg_ik(x, v3(sg(x) * 0.10, 0.35 - l - r.leg_at(10.0) * 0.96, 0.56), V3::Z, Some(M3::rot(V3::X, -70.0))),
            3 => r.leg_ik(x, v3(sg(x) * 0.05, h.y - 0.34 + 0.02, 0.10), v3(sg(x), -0.2, 0.25), Some(M3::rot(V3::Z, sg(x) * 60.0) * M3::rot(V3::X, -40.0))),
            5 if (if t < 0.5 { L } else { R }) == x => r.leg_fk(x, 90.0, 1.0, 0.0, 92.0, 0.0),
            _ => {
                let f = if bench { -(0.35 - l - r.thigh - 0.11) } else { -(0.35 - l - 0.42 * r.s()) };
                let dz = if o.k == 4 { 0.18 } else { 0.0 };
                r.plant(x, if o.w > 1.2 { 0.24 } else { 0.15 }, f, dz, 10.0, 0.0);
            }
        }
    }
    let _ = top;
    match o.k {
        2 => r.ball_at(v3(0.0, 0.35 - l - r.leg_at(10.0) * 0.90, 0.28), 0.28, BALL),
        4 => {
            let y = r.toe(L).y + 0.05;
            dome(r, y, false);
        }
        _ => {}
    }
    if bench {
        let y = r.chest().y + 0.02;
        r.gear.push(("bench", Xf::new(M3::rot(V3::Z, 90.0), v3(0.0, y + 0.10, 0.0))));
    } else {
        r.mat(-1.05, 0.85);
    }
    let front = r.hips() + r.pelvis * v3(0.0, -r.front - 0.03, 0.02);
    match o.g {
        G::Bb | G::Smith | G::Machine => {
            for x in LR {
                r.hold(x, front + v3(sg(x) * 0.34, 0.0, 0.0), V3::X * -sg(x), 0.0145, v3(sg(x), 0.6, 0.0), 0.0, 0.0);
            }
            if o.g == G::Machine {
                r.roller(front, V3::X, 0.24, 0.05);
                for s in [-1.0, 1.0] {
                    r.lever(v3(s * 0.42, front.y - 0.75, 0.30), front + v3(s * 0.42, 0.0, 0.0));
                }
                r.prop.rod(front - V3::X * 0.42, front + V3::X * 0.42, 0.016, STEEL);
            } else {
                r.barbell(front, V3::X, 2.1, 0.225);
                r.bar_pad(front, V3::X);
                if o.g == G::Smith {
                    r.smith_rails(front.y);
                }
            }
        }
        G::Db | G::Kb => {
            if o.k == 7 || o.sup == 4.0 {
                let x = R;
                let s = r.shoulder(x);
                let p = v3(s.x, s.y, s.z + r.arm_len() * 0.98);
                r.hold(x, p, v3(1.0, 0.0, 0.0), 0.0175, v3(-1.0, 0.0, -0.4), 0.0, 0.0);
                r.item(x, o);
                let q = r.shoulder(L);
                r.reach(L, v3(q.x + 0.12, q.y - (r.uarm + r.farm) * 0.93, 0.035), v3(1.0, 0.0, 0.0), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
            } else {
                for x in LR {
                    r.hold(x, front + v3(sg(x) * 0.10, 0.0, 0.03), V3::X * -sg(x), 0.0175, v3(sg(x), 0.6, 0.0), 0.0, 0.0);
                }
                r.gear.push(("dumbbell", Xf::new(M3::ID, front + V3::Z * 0.03)));
            }
        }
        _ => {
            for x in LR {
                if bench {
                    // hands on the front of the hips, upper arms free of the bench
                    let h = r.hips() + r.pelvis * v3(sg(x) * 0.12, -r.front - 0.035, 0.05);
                    r.reach(x, h, r.dir(x, 1.0, -0.15, -0.3), Hand::Sup(-70.0), 0.0, 10.0, 0.0);
                } else {
                    let sh = r.shoulder(x);
                    let p = v3(sg(x) * 0.30, sh.y - (r.uarm + r.farm) * 0.95, 0.035);
                    r.reach(x, p, v3(sg(x), 0.0, 0.0), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
                }
            }
            if o.g == G::Band {
                r.loop_band(-0.16);
            }
        }
    }
}

/// Leg machine and band work. k: 0 leg press, 1 leg extension, 2 lying curl, 3 seated curl, 4 standing curl, 5 ball/slider curl, 6 Nordic, 7 glute-ham,
/// 8 calf press, 9 horizontal press, 10 terminal knee extension, 11 quad set
pub fn legs(r: &mut Rig, o: &O, a: f32, t: f32) {
    let bend = |from: f32, to: f32| [L, R].map(|x| if o.sides().contains(&x) { mix(from, to, o.eff(x, a, t)) } else { from });
    match o.k {
        1 if o.g == G::Machine => r.leg_extension(o, bend(94.0, 8.0)),
        2 if o.g == G::Machine => r.leg_curl(o, bend(6.0, 108.0)),
        9 if o.g == G::Machine => r.seat_press(o, a),
        0 | 8 | 9 => {
            let rec = if o.k == 9 { -22.0 } else { -38.0 };
            r.body(rec, 8.0, 0.0, 0.0, 10.0);
            r.hips_at(v3(0.0, 0.0, if o.k == 9 { 0.55 } else { 0.34 }));
            let up: f32 = if o.k == 9 { 4.0 } else { 42.0 };
            let d = v3(0.0, -up.to_radians().cos(), up.to_radians().sin());
            let k = if o.k == 8 { 1.0 } else { a };
            let reach = mix(r.leg_at(if o.inc > 0.0 { 118.0 } else { 104.0 }), r.leg_at(10.0), k);
            let n = M3::rot(V3::X, up - 90.0);
            let h = r.hips();
            let point = if o.k == 8 { mix(-18.0, 34.0, a) } else { 0.0 };
            let w = if o.w > 1.2 { 0.24 } else if o.w < 0.8 { 0.07 } else { 0.14 };
            let lift = n * v3(0.0, 0.0, if o.inc == 2.0 { 0.16 } else { 0.06 });
            for &x in o.sides() {
                let a_ = h + d * reach + lift + V3::X * (sg(x) * w);
                let fr = n * M3::rot(V3::Z, sg(x) * if o.w > 1.2 { 24.0 } else { 6.0 }) * M3::rot(V3::X, point - 90.0 + 90.0);
                r.leg_ik(x, a_, v3(sg(x) * 0.18, 0.2, 1.0), Some(M3::rot(V3::X, -90.0 + up) * M3::rot(V3::X, point) * M3::ID));
                let _ = fr;
            }
            if o.side != 0 {
                let x = 1 - o.sides()[0];
                r.plant(x, 0.24, 0.42, 0.0, 8.0, 0.0);
            }
            let x = o.sides()[0];
            let foot = r.foot(x);
            let sole = d * (r.ankle + 0.012);
            let m = M3(V3::X, d, V3::X.cross(d));
            let c = v3(0.0, foot.y, foot.z) + sole + m.2 * 0.10 + if o.k == 8 { d * (mix(-0.02, 0.03, a)) } else { V3::ZERO };
            r.prop.cuboid(Xf::new(m, c), v3(0.34, 0.016, 0.27), 0.008, IRON);
            for s in [-1.0, 1.0] {
                let b = v3(s * 0.40, h.y, h.z) + m.2 * 0.02;
                r.prop.rod(b + d * 0.35, b + d * 1.45, 0.024, STEEL);
                r.prop.rod(v3(s * 0.40, c.y, c.z), c + V3::X * (s * 0.33), 0.018, FRAME);
                r.plate(c + v3(s * 0.46, 0.0, 0.0) + d * 0.05, V3::X, 0.19);
            }
            let m = r.pelvis;
            r.pad(h + m * v3(0.0, r.back + 0.04, 0.32), m, v3(0.17, 0.036, 0.36));
            r.pad(h + v3(0.0, -0.12, -r.back - 0.05), M3::rot(V3::X, -12.0), v3(0.18, 0.17, 0.035));
            r.prop.rod(v3(0.0, h.y + 0.5, 0.03), v3(0.0, h.y - 1.2, 0.03), 0.035, FRAME);
            r.post(v3(0.0, h.y - 0.1, 0.0), h + v3(0.0, -0.1, -0.16));
            side_handles(r, h);
        }
        1 | 3 => {
            let z = 0.60;
            let lean = -10.0;
            r.body(lean, 0.0, 0.0, 0.0, 4.0);
            r.hips_at(v3(0.0, 0.0, z));
            for &x in o.sides() {
                let a = o.eff(x, a, t);
                let k = if o.k == 1 { mix(94.0, 6.0, a) } else { mix(8.0, 104.0, a) };
                r.leg_fk(x, 88.0 + lean, 3.0, 2.0, k, -6.0);
            }
            for x in LR {
                if !o.sides().contains(&x) {
                    r.leg_fk(x, 88.0 + lean, 3.0, 2.0, 94.0, 0.0);
                }
            }
            let h = r.hips();
            r.pad(h + v3(0.0, -0.18, -r.back - 0.02), M3::ID, v3(0.20, 0.24, 0.04));
            let m = M3::rot(V3::X, lean);
            r.pad(h + m * v3(0.0, r.back + 0.04, 0.34), m, v3(0.16, 0.036, 0.30));
            r.post(h + v3(0.0, -0.1, -0.14), v3(0.0, h.y - 0.1, 0.0));
            r.prop.rod(v3(0.0, h.y + 0.6, 0.03), v3(0.0, h.y - 0.5, 0.03), 0.035, FRAME);
            r.prop.rod(v3(-0.26, h.y - 0.4, 0.03), v3(0.26, h.y - 0.4, 0.03), 0.03, FRAME);
            let x = o.sides()[0];
            let (k, f) = (r.knee(x), r.foot(x));
            let dir = (f - k).unit();
            let fr = dir.cross(V3::X).unit();
            let s = if o.k == 1 { -1.0 } else { 1.0 };
            let side = if (fr * s).y * if o.k == 1 { -1.0 } else { 1.0 } >= 0.0 || true { fr } else { -fr };
            let side = if o.k == 1 { if side.dot(r.pelvis * FW + V3::Z * 0.2) > 0.0 { side } else { -side } } else if side.dot(v3(0.0, 1.0, -0.4)) > 0.0 { side } else { -side };
            let c = v3(0.0, f.y, f.z) - dir * 0.07 + side * 0.10;
            r.roller(c, V3::X, 0.25, 0.045);
            let p = v3(0.30, k.y, k.z);
            r.lever(p, v3(0.30, c.y, c.z));
            r.prop.rod(v3(0.30, c.y, c.z), c + V3::X * 0.24, 0.016, STEEL);
            if o.k == 3 {
                r.roller(k + v3(-k.x, 0.12, 0.11), V3::X, 0.22, 0.045);
            }
            r.stack(h.y + 0.62);
            side_handles(r, h);
        }
        2 => {
            let z = 0.62;
            r.prone(z, 2.0);
            for &x in o.sides() {
                let a = o.eff(x, a, t);
                r.leg_fk(x, 4.0, 4.0, 2.0, mix(6.0, 112.0, a), 0.0);
            }
            let h = r.hips();
            r.pad(v3(0.0, h.y - 0.28, z - r.front - 0.04), M3::ID, v3(0.20, 0.38, 0.035));
            r.pad(v3(0.0, h.y + 0.22, z - r.front - 0.02), M3::rot(V3::X, 4.0), v3(0.20, 0.18, 0.035));
            r.post(v3(0.0, h.y - 0.4, 0.0), v3(0.0, h.y - 0.4, z - 0.15));
            r.post(v3(0.0, h.y + 0.15, 0.0), v3(0.0, h.y + 0.15, z - 0.15));
            r.prop.rod(v3(0.0, h.y - 0.7, 0.03), v3(0.0, h.y + 0.7, 0.03), 0.035, FRAME);
            let x = o.sides()[0];
            let (k, f) = (r.knee(x), r.foot(x));
            let d = (f - k).unit();
            let b = d.cross(V3::X).unit();
            let b = if b.dot(r.trunk * BK + V3::Z * 0.1 - V3::Y * a) > 0.0 { b } else { -b };
            let c = v3(0.0, f.y, f.z) - d * 0.05 + b * 0.095;
            r.roller(c, V3::X, 0.22, 0.045);
            r.lever(v3(0.27, k.y, k.z - 0.02), v3(0.27, c.y, c.z));
            r.prop.rod(v3(0.27, c.y, c.z), c + V3::X * 0.2, 0.016, STEEL);
            r.stack(h.y - 1.0);
            for x in LR {
                let p = v3(sg(x) * 0.24, r.shoulder(x).y - 0.10, z - 0.22);
                r.hold(x, p, v3(0.0, 1.0, 0.0), 0.0145, v3(sg(x), 0.3, -0.2), 0.0, 4.0);
                r.stub(x, 0.0145);
            }
        }
        4 => {
            let x = o.sides()[0];
            r.body(10.0, 0.0, 0.0, 0.0, -6.0);
            r.legs_under(0.11, 6.0, 8.0);
            r.leg_fk(x, 4.0, 1.0, 0.0, mix(10.0, 108.0, a), 0.0);
            for s in LR {
                let p = r.at_chest(s, 0.20, 0.42, -0.10);
                r.hold(s, p, V3::X * -sg(s), 0.0145, r.dir(s, 0.5, -0.4, -1.0), 0.0, 0.0);
            }
            let h = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
            r.prop.rod(h - V3::X * 0.32, h + V3::X * 0.32, 0.0155, STEEL);
            r.post(v3(0.34, h.y, 0.0), h + V3::X * 0.34);
            r.post(v3(-0.34, h.y, 0.0), h - V3::X * 0.34);
            ankle_load(r, x, o, v3(0.0, -0.85, 0.12));
        }
        5 => {
            let z = 0.30 * r.s();
            let s = ((z - 0.09) / r.torso).asin().to_degrees();
            r.body(-90.0 - s, 0.0, 0.0, 0.0, s);
            r.hips_at(v3(0.0, 0.0, z));
            let h = r.hips();
            let ball = o.g != G::Trx && o.sup != 2.0;
            let dist = mix(r.leg_at(8.0), r.leg_at(100.0), a);
            let fz = if o.g == G::Trx { 0.30 } else if ball { 0.60 } else { 0.09 };
            for x in LR {
                if o.side != 0 && !o.sides().contains(&x) {
                    r.leg_fk(x, 60.0, 1.0, 0.0, 10.0, 0.0);
                    continue;
                }
                let dy = (dist * dist - (h.z - fz).powi(2)).max(0.03).sqrt();
                r.leg_ik(x, v3(sg(x) * 0.10, h.y - dy, fz), V3::Z, Some(M3::rot(V3::X, if ball { -72.0 } else { -60.0 })));
            }
            for x in LR {
                let p = v3(sg(x) * 0.34, r.shoulder(x).y - (r.uarm + r.farm) * 0.92, 0.035);
                r.reach(x, p, v3(sg(x), 0.0, 0.0), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
            }
            let f = r.foot(o.sides()[0]);
            if o.g == G::Trx {
                for x in LR {
                    let p = r.foot(x);
                    r.strap(p, v3(0.0, f.y - 0.1, 2.4));
                }
            } else if ball {
                r.ball_at(v3(0.0, f.y + 0.02, 0.27), 0.27, BALL);
            } else {
                for &x in o.sides() {
                    let p = r.foot(x);
                    r.place("slider", v3(p.x, p.y, 0.008), M3::ID, v3(0.09, 0.09, 0.014));
                }
            }
            r.mat(-1.2, 0.8);
        }
        6 | 7 => {
            // knees fixed, body straight from knee to head
            let ang = if o.k == 6 { mix(4.0, 62.0, a) } else { mix(88.0, 6.0, a) };
            let kz = if o.k == 6 { 0.055 } else { 0.86 };
            r.body(ang, 0.0, 0.0, 0.0, -10.0);
            let d = ang.to_radians();
            r.hips_at(v3(0.0, -d.sin() * r.thigh, kz + d.cos() * r.thigh));
            for x in LR {
                let k = v3(sg(x) * 0.12, 0.0, kz);
                r.leg_ik(x, k + v3(0.0, r.shank, 0.02), FW, Some(M3::rot(V3::X, if o.k == 6 { 120.0 } else { 88.0 })));
            }
            let f = r.foot(L);
            if o.k == 6 {
                r.roller(v3(0.0, f.y - 0.02, f.z + 0.09), V3::X, 0.26, 0.045);
                r.post(v3(0.30, f.y - 0.02, 0.0), v3(0.30, f.y - 0.02, f.z + 0.09));
                r.post(v3(-0.30, f.y - 0.02, 0.0), v3(-0.30, f.y - 0.02, f.z + 0.09));
                r.mat(-1.0, 0.2);
                for x in LR {
                    let p = r.at_chest(x, 0.16, 0.22, 0.0);
                    r.reach(x, p, r.dir(x, 0.5, -0.2, -1.0), Hand::Sup(-70.0), 0.0, 0.0, 0.0);
                }
            } else {
                r.pad(v3(0.0, -0.04, kz - 0.10), M3::rot(V3::X, 20.0), v3(0.22, 0.14, 0.05));
                r.prop.cuboid(Xf::new(M3::ID, v3(0.0, f.y + 0.13, f.z)), v3(0.22, 0.014, 0.17), 0.006, IRON);
                r.roller(v3(0.0, f.y - 0.03, f.z + 0.09), V3::X, 0.22, 0.045);
                r.roller(v3(0.0, f.y - 0.03, f.z - 0.09), V3::X, 0.22, 0.045);
                r.post(v3(0.0, f.y + 0.08, 0.0), v3(0.0, f.y + 0.08, f.z + 0.1));
                r.post(v3(0.0, -0.04, 0.0), v3(0.0, -0.04, kz - 0.13));
                r.prop.rod(v3(0.0, -0.4, 0.03), v3(0.0, f.y + 0.3, 0.03), 0.035, FRAME);
                r.arms_crossed();
            }
        }
        10 => {
            let x = o.sides()[0];
            r.body(4.0, 0.0, 0.0, 0.0, -2.0);
            r.legs_under(0.12, 6.0, mix(34.0, 4.0, a));
            r.plant(1 - x, 0.12, r.ball_fwd() - 0.14, 0.0, 6.0, 0.0);
            for s in LR {
                r.hand_on_hip(s);
            }
            let k = r.knee(x);
            let p = v3(k.x, k.y - 0.95, k.z);
            r.band(&[p + V3::X * 0.02, k + v3(0.07, 0.05, 0.0), k + v3(0.0, 0.075, 0.0), k + v3(-0.07, 0.05, 0.0), p - V3::X * 0.02]);
            r.prop.rod(v3(p.x, p.y, 0.0), v3(p.x, p.y, 1.0), 0.03, FRAME);
        }
        _ => {
            // sitting on the floor, pressing the knee down
            floor_sit(r, -12.0);
            let x = o.sides()[0];
            let h = r.hips();
            r.leg_ik(x, v3(sg(x) * 0.11, h.y - r.leg_at(mix(16.0, 2.0, a)), 0.085), V3::Z, Some(M3::rot(V3::X, -70.0)));
            if o.side != 0 {
                r.plant(1 - x, 0.14, 0.46, 0.0, 4.0, 0.0);
            }
            hands_behind(r);
        }
    }
}
fn side_handles(r: &mut Rig, h: V3) {
    for x in LR {
        let p = h + v3(sg(x) * 0.27, -0.06, -0.04);
        r.hold(x, p, v3(0.0, -1.0, 0.1), 0.0145, v3(sg(x), 0.6, 0.0), 0.0, 0.0);
        r.stub(x, 0.0145);
    }
}
/// Sitting on the floor with the legs forward.
pub fn floor_sit(r: &mut Rig, pitch: f32) {
    r.body(pitch, 0.0, 0.0, 0.0, -pitch * 0.5);
    r.hips_at(v3(0.0, 0.0, r.back));
    let l = r.leg_at(5.0);
    for x in LR {
        r.leg_ik(x, v3(sg(x) * 0.11, -l, 0.085), V3::Z, Some(M3::rot(V3::X, -72.0)));
    }
    r.mat(-1.05, 0.45);
}
pub fn hands_behind(r: &mut Rig) {
    for x in LR {
        let p = v3(sg(x) * 0.24, r.chest().y + 0.24, 0.0);
        r.palm(x, p, v3(sg(x) * 0.6, 1.0, 0.0), V3::Z, v3(sg(x) * 0.2, 0.6, 0.0));
    }
}
/// Cable or band from an ankle to a low anchor.
pub fn ankle_load(r: &mut Rig, x: usize, o: &O, from: V3) {
    r.solve();
    let (f, k) = (r.foot(x), r.knee(x));
    let p = f.lerp(k, 0.12);
    let d = (k - f).unit();
    match o.g {
        G::Cable | G::Machine => {
            r.prop.tube(&[(p - d * 0.025, 0.052), (p + d * 0.025, 0.052)], 14, ROPE);
            r.pulley(p, v3(from.x * if from.x != 0.0 { 1.0 } else { 0.0 } + if from.x == 0.0 { f.x } else { 0.0 }, from.y, from.z));
        }
        G::Band => {
            let a = if from.x == 0.0 { v3(f.x, from.y, from.z) } else { from };
            r.band(&[p, a]);
            r.prop.rod(v3(a.x, a.y, 0.0), v3(a.x, a.y, 0.6), 0.025, FRAME);
        }
        _ => {}
    }
}

/// Hip work. k: 0 standing kickback, 1 on hands and knees kickback, 2 standing abduction, 3 side-lying abduction, 4 clamshell, 5 fire hydrant,
/// 6 seated abduction machine, 7 seated adduction, 8 standing adduction, 9 side-lying adduction, 10 prone kickback, 11 leg swing front, 12 leg swing side,
/// 13 reverse hyper, 14 knee raise standing, 15 hydrant circles, 16 copenhagen, 17 reclined open, 18 standing machine kickback
pub fn hip(r: &mut Rig, o: &O, a: f32, t: f32) {
    let x = if o.side == 2 { R } else { L };
    let a = if o.iso { 0.95 + 0.03 * a } else { a };
    match o.k {
        0 | 2 | 8 | 11 | 12 | 14 | 18 => {
            let sway = (t * std::f32::consts::TAU).sin();
            let lean = match o.k {
                0 | 18 => 22.0,
                _ => 2.0,
            };
            r.body(lean, 0.0, if o.k == 2 { -sg(x) * 5.0 * a } else { 0.0 }, 0.0, -lean * 0.5);
            r.hips_at(v3(-sg(x) * 0.05, 0.0, r.hip_z - 0.02));
            let st = 1 - x;
            let b = r.ball_fwd() - r.rest_hip_fwd();
            r.plant_r(st, v3(sg(st) * 0.09, -b, 0.0), M3::rot(V3::Z, sg(st) * 6.0), FW);
            match o.k {
                0 | 18 => r.leg_fk(x, mix(lean + 10.0, -6.0, a), 1.0, 4.0, mix(20.0, if o.sup == 2.0 { 70.0 } else { 8.0 }, a), 0.0),
                2 => r.leg_fk(x, 2.0, mix(3.0, 38.0, a), 0.0, 4.0, -4.0),
                8 => r.leg_fk(x, 10.0, mix(24.0, -18.0, a), 0.0, 4.0, 0.0),
                11 => r.leg_fk(x, 18.0 + 46.0 * sway, 2.0, 0.0, 10.0, 0.0),
                12 => r.leg_fk(x, 8.0, 6.0 + 28.0 * sway, 0.0, 4.0, 0.0),
                _ => r.leg_fk(x, mix(4.0, 98.0, a), 2.0, 0.0, mix(6.0, if o.sup == 2.0 { 6.0 } else { 98.0 }, a), 10.0),
            }
            if matches!(o.k, 0 | 8 | 2 | 12 | 11 | 18) {
                // steadying hand(s) on an upright
                for s in LR {
                    let p = r.at_chest(s, 0.18, 0.44, -0.14);
                    r.hold(s, p, V3::X * -sg(s), 0.0145, r.dir(s, 0.5, -0.4, -1.0), 0.0, 0.0);
                }
                let h = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
                r.prop.rod(h - V3::X * 0.34, h + V3::X * 0.34, 0.0155, STEEL);
                for s in [-1.0, 1.0] {
                    r.post(v3(s * 0.36, h.y, 0.0), v3(s * 0.36, h.y, h.z));
                }
            } else {
                for s in LR {
                    r.hand_on_hip(s);
                }
            }
            if o.g == G::Band && o.k == 2 {
                r.loop_band(0.75);
            } else if o.k == 18 {
                let f = r.foot(x);
                r.prop.cuboid(Xf::new(M3::rot(V3::X, 40.0), f + v3(0.0, 0.05, -0.07)), v3(0.10, 0.11, 0.012), 0.005, IRON);
                r.lever(v3(sg(x) * 0.36, -0.10, 1.0), f + v3(sg(x) * 0.2, 0.05, -0.07));
            } else {
                let from = match o.k {
                    0 => v3(0.0, -0.85, 0.14),
                    2 => v3(-sg(x) * 0.90, 0.0, 0.14),
                    8 => v3(sg(x) * 0.95, 0.0, 0.14),
                    _ => v3(0.0, 0.8, 0.14),
                };
                ankle_load(r, x, o, from);
            }
        }
        1 | 5 | 15 => {
            r.all_fours(0.0, -14.0);
            on_palms(r);
            let (s, c) = (t * std::f32::consts::TAU).sin_cos();
            match o.k {
                1 => r.leg_fk(x, mix(84.0, -10.0, a), 2.0, 0.0, if o.sup == 2.0 { mix(90.0, 4.0, a) } else { mix(94.0, 84.0, a) }, 0.0),
                5 => r.leg_fk(x, 84.0, mix(0.0, 52.0, a), 0.0, 92.0, 55.0 * (1.0 - a)),
                _ => r.leg_fk(x, 70.0 + 24.0 * c, 38.0 + 12.0 * s, 0.0, 84.0 + 24.0 * c, 20.0),
            }
            match o.g {
                G::Band => r.loop_band(-0.16),
                G::Db => {
                    let k = r.knee(x);
                    r.gear.push(("dumbbell", Xf::new(M3::ID, k + (r.hip(x) - k).unit() * 0.02 + (r.foot(x) - k).unit() * 0.11)));
                }
                _ => {}
            }
        }
        3 | 4 | 9 => {
            let down = if o.k == 9 { x } else { 1 - x };
            r.side_lying(down);
            let up = 1 - down;
            match o.k {
                3 => r.leg_fk(up, if o.sup == 2.0 { 30.0 } else { -2.0 }, mix(2.0, 42.0, a), 0.0, 4.0, -4.0),
                4 => {
                    for s in LR {
                        r.leg_fk(s, 46.0, 0.0, 0.0, 88.0, 10.0);
                    }
                    let (f, k, h) = (r.foot(up), r.knee(up), r.hip(up));
                    let fw = (k - h.lerp(f, 0.5)).unit();
                    if o.sup == 2.0 {
                        // knees stay together, the foot lifts
                        r.leg_ik(up, f + V3::Z * mix(0.0, 0.24, a), fw - V3::Z * (0.35 * a), None);
                    } else {
                        r.leg_ik(up, f, fw.lerp(V3::Z, 0.62 * a), None);
                    }
                }
                _ => {
                    r.leg_fk(up, 62.0, 2.0, 0.0, 88.0, 0.0);
                    r.leg_fk(down, 0.0, mix(0.0, -20.0, a), 0.0, 3.0, -6.0);
                }
            }
            side_arms(r, down);
            if o.g == G::Band {
                r.loop_band(-0.16);
            }
            if o.g == G::Db {
                let k = r.knee(up).lerp(r.hip(up), 0.3) + V3::Z * 0.11;
                r.gear.push(("dumbbell", Xf::new(M3::ID, k)));
            }
        }
        6 | 7 => {
            let z = 0.58;
            r.sit(z, -6.0);
            let open = if o.k == 6 { mix(6.0, 40.0, a) } else { mix(40.0, 5.0, a) };
            for s in LR {
                r.leg_fk(s, 86.0, open, 0.0, 88.0, 0.0);
            }
            let h = r.hips();
            if o.g == G::Band {
                r.seat_bench(z - 0.10);
                r.loop_band(-0.12);
                for s in LR {
                    r.hand_on_hip(s);
                }
                return;
            }
            r.machine_seat(6.0, true);
            for s in LR {
                let k = r.knee(s).lerp(r.hip(s), 0.22);
                let side = M3::rot(V3::Z, sg(s) * open) * (V3::X * sg(s)) * if o.k == 6 { 1.0 } else { -1.0 };
                let m = M3::frame(V3::Z, side);
                r.pad(k + side * 0.11, m, v3(0.03, 0.13, 0.09));
                r.lever(v3(sg(s) * 0.12, h.y - 0.02, z - 0.16), k + side * 0.14 - V3::Z * 0.08);
            }
            side_handles(r, h);
        }
        13 => r.reverse_hyper(a),
        10 => {
            let z = if o.k == 13 { 0.92 } else { r.front };
            r.prone(z, 0.0);
            for s in LR {
                if o.side == 0 || s == x {
                    if o.k == 13 {
                        r.leg_fk(s, mix(84.0, -4.0, a), 4.0, 0.0, 4.0, 20.0);
                    } else {
                        r.leg_fk(s, mix(0.0, -18.0, a), 4.0, 0.0, if o.sup == 2.0 { 88.0 } else { 4.0 }, 30.0);
                    }
                }
            }
            if o.k == 13 {
                let h = r.hips();
                r.pad(v3(0.0, h.y - 0.22, z - r.front - 0.04), M3::ID, v3(0.20, 0.30, 0.04));
                r.post(v3(0.24, h.y - 0.25, 0.0), v3(0.18, h.y - 0.25, z - 0.14));
                r.post(v3(-0.24, h.y - 0.25, 0.0), v3(-0.18, h.y - 0.25, z - 0.14));
                for s in LR {
                    let p = v3(sg(s) * 0.25, r.shoulder(s).y - 0.12, z - 0.26);
                    r.hold(s, p, v3(0.0, 1.0, 0.0), 0.0145, v3(sg(s), 0.3, -0.2), 0.0, 4.0);
                    r.stub(s, 0.0145);
                }
            } else {
                for s in LR {
                    let p = r.head() + v3(sg(s) * 0.02, -0.06, -0.10 + if s == L { 0.02 } else { 0.0 });
                    r.reach(s, v3(p.x, p.y, 0.05), v3(sg(s), 0.2, 0.0), Hand::Sup(-88.0), 0.0, 0.0, 0.0);
                }
                r.mat(-0.95, 1.05);
            }
        }
        16 => {
            // side support with the upper leg on a bench
            let down = 1 - x;
            r.side_lying(down);
            let m = M3::rot(V3::X, mix(10.0, -7.0, a)) * if down == R { M3(V3::Z, V3::X, V3::Y) } else { M3(-V3::Z, -V3::X, V3::Y) };
            r.body_m(m, 0.0, 0.0, 0.0, 0.0);
            r.hips_at(v3(0.0, 0.0, 0.5));
            let s = r.shoulder(down);
            r.shift_by(v3(0.0, 0.0, r.uarm + 0.05 - s.z));
            let h = r.hips();
            let f = h + v3(0.0, -r.leg_at(4.0) * 0.97, 0.52 - h.z);
            r.leg_ik(x, v3(h.x, f.y, 0.54), m * FW, None);
            r.leg_ik(down, v3(h.x, f.y + 0.03, mix(0.10, 0.34, a)), m * FW, None);
            let s = r.shoulder(down);
            r.reach(down, v3(s.x + (m * FW).x * r.farm, s.y, 0.04), v3(0.0, 0.0, -1.0), Hand::Sup(-60.0), 0.0, 0.0, 0.0);
            r.hand_on_hip(x);
            r.gear.push(("bench", Xf::new(M3::rot(V3::Z, 90.0), v3(h.x, f.y - 0.02, 0.0))));
            r.mat(-0.4, 0.9);
        }
        _ => {}
    }
}
pub fn on_palms(r: &mut Rig) {
    for x in LR {
        let s = r.shoulder(x);
        r.palm(x, v3(s.x * 1.05, s.y - 0.02, 0.0), FW, V3::Z, v3(sg(x) * 0.4, 1.0, 0.0));
    }
}
/// Arms for lying on one side: lower arm under the head, upper hand on the floor in front.
pub fn pillow(r: &mut Rig, down: usize) {
    r.solve();
    let h = r.head();
    r.reach(down, v3(h.x, h.y + 0.10, 0.06), v3(r.trunk.1.x * -1.0, 0.6, 0.0), Hand::Sup(-40.0), 0.0, 0.0, 0.0);
}
pub fn side_arms(r: &mut Rig, down: usize) {
    pillow(r, down);
    let f = r.trunk * FW;
    let up = 1 - down;
    let p = r.chest() + f * 0.30 + v3(0.0, -0.12, 0.0);
    r.palm(up, v3(p.x, p.y, 0.0), V3::Y, V3::Z, v3(f.x, -0.4, 0.6));
}

/// Calves. k: 0 standing, 1 seated, 2 donkey, 3 shins up, 4 machine, 5 Smith, 6 hack
pub fn calf(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let rise = if o.iso { 0.95 } else { a };
    let one = o.side == 1 || o.side == 2;
    let x1 = if o.side == 2 { R } else { L };
    match o.k {
        1 => {
            let z = r.seat_z() + 0.07;
            r.sit(z, 2.0);
            let f = r.thigh + 0.06;
            for x in LR {
                r.plant(x, 0.13, f, 0.06, 4.0, mix(-16.0, 34.0, rise));
            }
            r.stool(z - 0.10);
            r.step_box(v3(0.0, -f - 0.02, 0.03), v3(0.24, 0.07, 0.03));
            let k = r.knee(L).lerp(r.knee(R), 0.5) + v3(0.0, 0.06, 0.10);
            if o.g == G::None {
                for x in LR {
                    let p = r.knee(x) + v3(0.0, 0.10, 0.10);
                    r.reach(x, p, v3(sg(x), 0.6, 0.0), Hand::Sup(-80.0), 0.0, 0.0, 0.0);
                }
            } else {
                r.pad(k, M3::ID, v3(0.24, 0.07, 0.035));
                r.lever(v3(0.0, k.y - 0.75, 0.50), k + v3(0.0, -0.05, 0.04));
                r.plate(v3(0.0, k.y - 0.35, k.z + 0.02), V3::X, 0.17);
                for x in LR {
                    r.hold(x, k + v3(sg(x) * 0.14, -0.10, 0.10), V3::X * -sg(x), 0.0145, v3(sg(x), 0.6, -0.2), 0.0, 0.0);
                }
                r.prop.rod(k + v3(-0.20, -0.10, 0.10), k + v3(0.20, -0.10, 0.10), 0.0145, STEEL);
            }
        }
        3 => {
            r.stand(0.11, 4.0);
            for x in LR {
                let an = v3(sg(x) * 0.11, -(r.ball_fwd() - 0.125), r.ankle);
                r.leg_ik(x, an, FW, Some(M3::rot(V3::X, -24.0 * rise)));
                r.rest_arm(x);
            }
            if o.g == G::Kb {
                let f = r.toe(L);
                r.gear.push(("kettlebell", Xf::new(M3::rot(V3::Z, 90.0), v3(f.x, f.y, 0.31))));
            }
        }
        _ => {
            let pitch = if o.k == 2 { 78.0 } else { 0.0 };
            r.body(pitch, 0.0, 0.0, 0.0, -pitch * 0.3);
            let step = 0.09;
            let heel = mix(-20.0, 40.0, rise);
            let lift = heel.to_radians().sin() * 0.135;
            let y = if o.k == 2 { 0.05 } else { r.rest_hip_fwd() };
            r.hips_at(v3(if one { -sg(x1) * 0.06 } else { 0.0 }, -y, r.hip_z + step + lift - 0.012));
            for x in LR {
                if one && x != x1 {
                    r.leg_fk(x, 6.0, 1.0, 0.0, 62.0, 20.0);
                } else {
                    r.plant(x, if one { 0.03 } else { 0.10 }, r.ball_fwd(), step, 5.0, heel);
                }
            }
            let b = r.ball_fwd();
            r.step_box(v3(0.0, -b - 0.05, step * 0.5), v3(0.28, 0.11, step * 0.5));
            match o.k {
                2 => {
                    for x in LR {
                        let s = r.shoulder(x);
                        r.hold(x, v3(sg(x) * 0.20, s.y - 0.10, s.z - r.arm_len() * 0.90), V3::X * -sg(x), 0.0145, v3(sg(x), 0.6, 0.0), 0.0, 0.0);
                    }
                    let h = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
                    r.prop.rod(h - V3::X * 0.34, h + V3::X * 0.34, 0.0155, STEEL);
                    for s in [-1.0, 1.0] {
                        r.post(v3(s * 0.36, h.y, 0.0), v3(s * 0.36, h.y, h.z));
                    }
                    if o.g == G::Machine {
                        let c = r.hips() + v3(0.0, 0.02, r.back + 0.04);
                        r.pad(c, M3::ID, v3(0.18, 0.12, 0.035));
                        r.lever(v3(0.0, 0.85, c.z - 0.2), c + v3(0.0, 0.05, 0.02));
                        r.stack(0.95);
                    }
                }
                4 | 6 => {
                    r.bar_on_back(G::Machine);
                    let p = r.chest();
                    for s in LR {
                        r.lever(v3(sg(s) * 0.22, p.y + 0.62, p.z + 0.02), r.shoulder(s) + V3::Z * 0.10);
                    }
                    r.stack(p.y + 0.70);
                }
                5 => {
                    r.bar_on_back(G::Bb);
                    let y = r.chest().y + r.back * 0.5;
                    r.smith_rails(y);
                }
                _ => match o.g {
                    G::None => {
                        for x in LR {
                            let p = r.at_chest(x, 0.18, 0.44, -0.16);
                            r.hold(x, p, V3::X * -sg(x), 0.0145, r.dir(x, 0.5, -0.4, -1.0), 0.0, 0.0);
                        }
                        let h = r.handle(L, 0.0145).0.lerp(r.handle(R, 0.0145).0, 0.5);
                        r.prop.rod(v3(-0.36, h.y, 1.16 * r.s() + step), v3(0.36, h.y, 1.16 * r.s() + step), 0.0155, STEEL);
                        for x in LR {
                            let g = v3(sg(x) * 0.18, h.y, 1.16 * r.s() + step);
                            r.hold(x, g, V3::X * -sg(x), 0.0145, r.dir(x, 0.5, -0.4, -1.0), 0.0, 0.0);
                        }
                        for s in [-1.0, 1.0] {
                            r.post(v3(s * 0.36, h.y, 0.0), v3(s * 0.36, h.y, 1.16 * r.s() + step));
                        }
                    }
                    G::Bb => r.bar_on_back(G::Bb),
                    _ => r.hang_load(o),
                },
            }
        }
    }
}

/// Ballistic and Olympic lifts. k: 0 clean, 1 snatch, 2 high pull, 3 swing, 4 thruster, 5 clean and press, 6 sumo high pull, 7 swing to snatch, 8 muscle snatch, 9 jump shrug, 10 one-arm swing, 11 squat and press landmine, 12 press under
pub fn olympic(r: &mut Rig, o: &O, a: f32, t: f32) {
    if matches!(o.k, 3 | 10) {
        let s = 0.5 - 0.5 * (t * std::f32::consts::TAU).cos();
        let back = 1.0 - s;
        r.balance = false;
        let ang = 62.0 * back;
        r.body(ang, -3.0, 0.0, 0.0, -ang * 0.4);
        r.shift = -0.12 * back;
        r.legs_under(0.23, 14.0, mix(5.0, 40.0, back));
        let c = r.chest();
        let an = mix(-28.0, if o.sup == 4.0 { 168.0 } else { 88.0 }, s).to_radians();
        let l = r.arm_len() * 0.965;
        let p = v3(0.0, c.y - an.sin() * l, c.z - an.cos() * l);
        for &x in o.sides() {
            r.hold(x, p + v3(if o.side == 0 { sg(x) * 0.045 } else { 0.0 }, 0.0, 0.0), V3::X * -sg(x), 0.0175, v3(sg(x), 0.2, 0.0), 0.0, 8.0);
        }
        if o.side != 0 {
            let x = 1 - o.sides()[0];
            r.arm(M3::ID, x, 40.0, -40.0, 20.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
        }
        let out = (p - c).unit();
        if o.g == G::Db {
            r.gear.push(("dumbbell", Xf::new(M3::frame(V3::X, out) * M3::rot(V3::Z, 90.0), p + out * 0.04)));
            let k = r.gear.len() - 1;
            r.gear[k].1.r = M3(out, V3::X.cross(out), V3::X);
        } else {
            r.gear.push(("kettlebell", Xf::new(M3(V3::X, (-out).cross(V3::X), -out), p)));
        }
        return;
    }
    let bar = matches!(o.g, G::Bb | G::Ez);
    if matches!(o.k, 4 | 11) {
        // squat with the load at the shoulders, then press
        let d = a;
        r.squat(d, 22.0, 0.19, 20.0, 0.04, 0.0);
        let k = 1.0 - ease((d - 0.02) / 0.35);
        if o.k == 11 {
            for x in LR {
                let lo = r.at_chest(x, 0.035, r.front + 0.12, -0.10);
                let hi = r.at_chest(x, 0.035, 0.46, 0.34);
                r.hold(x, lo.lerp(hi, k), r.dir(x, 0.1, 0.5, 1.0), 0.025, r.dir(x, 0.5, 0.0, -1.0), 0.0, 10.0);
            }
            let h = r.handle(L, 0.025).0.lerp(r.handle(R, 0.025).0, 0.5);
            landmine(r, h);
        } else if bar {
            if k < 0.02 {
                r.bar_in_front();
            } else {
                r.bar_press(o, k, false, 1.0);
            }
        } else {
            for &x in o.sides() {
                if k < 0.02 {
                    r.rack(x, o);
                } else {
                    r.overhead(x, o, k);
                }
            }
            r.idle(o, true);
        }
        return;
    }
    // floor -> hip -> catch; `t` drives the phases so the pull is fast and the return slow
    let up = ease(t / 0.22);
    let ext = ease((t - 0.18) / 0.10);
    let catch_ = ease((t - 0.28) / 0.10);
    let press_ = if o.k == 5 { ease((t - 0.46) / 0.12) } else { 0.0 };
    let down = ease((t - 0.74) / 0.22);
    let start = if o.inc == 1.0 { 0.45 } else { 1.0 };
    let hinge_ = (1.0 - up).max(down) * start;
    let high = matches!(o.k, 2 | 6 | 9);
    let absorb = if high { 0.0 } else { (catch_ * (1.0 - ease((t - 0.40) / 0.14))) * if o.sup == 3.0 { 1.0 } else { 0.42 } };
    if hinge_ > absorb {
        r.balance = true;
        let (an, kn, w) = if o.k == 6 { (44.0, 74.0, 0.32) } else { (58.0, 64.0, 0.15) };
        r.body(an * hinge_, -4.0 * hinge_, 0.0, 0.0, -an * hinge_ * 0.35);
        r.legs_under(w, if o.k == 6 { 34.0 } else { 10.0 }, mix(6.0, kn, hinge_));
    } else {
        r.squat(absorb, 18.0, if o.k == 6 { 0.32 } else { 0.18 }, if o.k == 6 { 34.0 } else { 14.0 }, 0.02, 0.0);
        let toes = ext * (1.0 - catch_) + if high { ext * (1.0 - ease((t - 0.36) / 0.2)) } else { 0.0 };
        if toes > 0.02 && absorb < 0.1 {
            let e = toes.min(1.0) * 26.0;
            r.shift_by(V3::Z * (e.to_radians().sin() * 0.125));
            for x in LR {
                r.plant(x, if o.k == 6 { 0.32 } else { 0.16 }, r.ball_fwd(), 0.0, 10.0, e);
            }
        }
    }
    r.solve();
    let l = r.arm_len() * 0.975;
    let lift = (catch_ * (1.0 - down)).clamp(0.0, 1.0);
    let overhead = matches!(o.k, 1 | 7 | 8) || o.sup == 4.0;
    for &x in o.sides() {
        let s = r.shoulder(x);
        let w = if bar { if overhead { 0.38 } else { 0.25 } } else if o.k == 6 { 0.05 } else if o.side == 0 { 0.22 } else { 0.10 };
        let y = mix(r.hips().y - r.front - 0.03, r.foot(L).y - 0.10, (hinge_ * 1.5).min(1.0)).min(s.y + 0.08);
        let dz = (l * l - (w - s.x.abs()).powi(2) - (y - s.y).powi(2)).max(0.05).sqrt();
        let hang = v3(sg(x) * w, y, (s.z - dz).max(if bar { PLATE + 0.03 } else { 0.28 }));
        let top = if high {
            let h = if o.k == 9 { -0.05 } else { 0.0 };
            if o.k == 9 { hang + V3::Z * 0.05 } else { v3(sg(x) * w, s.y - r.front - 0.07, s.z - 0.14 + h) }
        } else if overhead {
            v3(sg(x) * if bar { w } else { s.x.abs() }, s.y + 0.01, s.z + (l * l - if bar { (w - s.x.abs()).powi(2) } else { 0.0 }).sqrt() * 0.99)
        } else if bar {
            r.chest() + r.trunk * v3(sg(x) * (r.sh_w + 0.04), -r.front * 0.55 - 0.05, 0.035)
        } else {
            r.at_chest(x, r.sh_w + 0.015, r.front * 0.5 + 0.075, 0.0)
        };
        let mut p = hang.lerp(top, lift);
        if overhead {
            p.y -= (lift * std::f32::consts::PI).sin() * 0.16;
        }
        let mut ax = if bar { V3::X * -sg(x) } else { v3(-sg(x), -0.35 * lift, 0.0) };
        if press_ > 0.0 && down < 1.0 {
            let hi = v3(sg(x) * if bar { r.sh_w + 0.085 } else { s.x.abs() }, s.y + 0.01, s.z + l * 0.985);
            let k = press_ * (1.0 - ease((t - 0.66) / 0.10));
            p = p.lerp(hi, k);
            ax = V3::X * -sg(x);
        }
        let high_el = lift * (1.0 - if high { 0.0 } else { lift });
        let pole = if high { v3(sg(x), 0.15, 0.6 * lift) } else { r.dir(x, 0.3 + high_el, if bar && !overhead { 0.9 * lift } else { 0.2 }, -1.0 + 2.6 * high_el) };
        r.hold(x, p, ax, if bar { 0.0145 } else { 0.0175 }, pole, 6.0 * ext * (1.0 - catch_), 4.0);
    }
    if bar {
        r.bar_in_hands(0.0145, 2.1, 0.225);
    } else if o.k == 6 {
        let c = r.handle(L, 0.0175).0.lerp(r.handle(R, 0.0175).0, 0.5);
        r.gear.push(("kettlebell", Xf::new(M3::ID, c)));
    } else {
        for &x in o.sides() {
            if o.g == G::Kb {
                let d = v3(sg(x) * 0.6 * lift, 0.8 * lift, -1.0 + 0.6 * lift);
                r.in_hand(x, "kettlebell", 0.0175, d);
            } else {
                r.item(x, o);
            }
        }
    }
    r.idle(o, true);
    let _ = load;
}

/// Turkish get-up on the left elbow, weight in the right hand.
pub fn getup(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let x = R;
    let k = a * 3.0;
    if k < 1.0 {
        let e = ease(k);
        r.body(mix(-90.0, -42.0, e), 10.0 * e, 0.0, 14.0 * e, 6.0);
        r.hips_at(v3(0.0, 0.0, r.back));
        r.plant(x, 0.16, 0.42, 0.0, 6.0, 0.0);
        r.leg_fk(L, mix(2.0, 44.0, e), 22.0, 0.0, 3.0, 10.0);
        let s = r.shoulder(L);
        if e < 0.6 {
            r.reach(L, v3(s.x + 0.42, s.y - 0.18, 0.05), v3(0.6, 0.4, -1.0), Hand::Sup(-80.0), 0.0, 0.0, 0.0);
        } else {
            r.palm(L, v3(0.46, 0.20, 0.0), v3(1.0, 0.3, 0.0), V3::Z, v3(0.2, 1.0, 0.0));
        }
    } else if k < 2.0 {
        let e = ease(k - 1.0);
        r.body(mix(-42.0, 12.0, e), 0.0, 14.0 * e, 14.0 * (1.0 - e), 0.0);
        r.hips_at(v3(0.0, 0.0, mix(0.22, r.thigh + 0.05, e)));
        r.plant(x, 0.14, 0.44, 0.0, 6.0, 0.0);
        let kn = v3(0.12, mix(-0.30, 0.02, e), 0.055);
        r.leg_ik(L, kn + v3(0.10 * (1.0 - e) + 0.26 * (e * std::f32::consts::PI).sin(), r.shank * mix(0.2, 1.0, e), 0.03), FW + DN, Some(M3::rot(V3::X, 150.0)));
        if e < 0.7 {
            r.palm(L, v3(0.50, 0.16, 0.0), v3(1.0, 0.3, 0.0), V3::Z, v3(0.2, 1.0, 0.0));
        } else {
            r.hand_on_hip(L);
        }
    } else {
        let e = ease(k - 2.0);
        if e < 0.55 {
            r.split(x, 1.0 - e * 1.5, 0.60, 4.0, 0.0);
        } else {
            r.stand(0.12, 6.0);
        }
        r.arm(M3::ID, L, 30.0, 0.0, 12.0, FW, Hand::Sup(0.0));
    }
    r.solve();
    let s = r.shoulder(x);
    r.hold(x, v3(s.x, s.y, s.z + r.arm_len() * 0.985), v3(1.0, -0.2, 0.0), 0.0175, r.dir(x, 0.6, 0.2, -1.0), 4.0, 0.0);
    if o.g == G::Kb {
        r.in_hand(x, "kettlebell", 0.0175, v3(-0.3, 1.0, -0.4));
    } else {
        r.item(x, o);
    }
    r.mat(-0.8, 1.1);
}

/// Windmill: hips shift back, one hand up, the other to the foot.
pub fn windmill(r: &mut Rig, o: &O, a: f32, _t: f32) {
    let m = M3::rot(V3::X, 34.0 * a) * M3::rot(V3::Y, 46.0 * a);
    r.body_m(m, 0.0, 10.0 * a, -26.0 * a, 0.0);
    r.hips_at(v3(-0.07 * a, 0.06 * a, r.hip_z - 0.06));
    for x in LR {
        r.plant(x, 0.26, r.ball_fwd(), 0.0, if x == L { 26.0 } else { 6.0 }, 0.0);
    }
    r.neck(0.0, 0.0, -40.0 * a);
    let s = r.shoulder(R);
    r.hold(R, v3(s.x, s.y, s.z + r.arm_len() * 0.985), v3(1.0, -0.2, 0.0), 0.0175, v3(-1.0, 0.0, -0.3), 4.0, 0.0);
    if o.g != G::None {
        r.item(R, o);
    }
    let q = r.shoulder(L);
    let f = r.foot(L) + v3(-0.02, -0.04, 0.16);
    let rest = v3(q.x + 0.06, q.y, q.z - (r.uarm + r.farm) * 0.97);
    r.reach(L, rest.lerp(f, a), v3(1.0, 0.3, 0.0), Hand::Sup(0.0), 0.0, 0.0, 0.0);
}

/// Leg work with the suspension trainer that needs both straps at the hands.
pub fn trx_lunge(r: &mut Rig, _o: &O, a: f32, _t: f32) {
    trx_lean(r, -4.0, false);
    r.split(L, a, 0.66, 4.0, 0.0);
    for x in LR {
        let p = r.at_chest(x, 0.14, 0.40, -0.18);
        r.hold(x, p, r.dir(x, 0.0, 0.1, 1.0), 0.0145, r.dir(x, 0.4, -0.6, -1.0), 0.0, 0.0);
    }
    trx_straps(r);
}
