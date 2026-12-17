//! Maps every exercise to a movement, its variation, its equipment and the muscles that really work.
use super::base::{G, O, O0};
use super::floor::{self as fl, S};
use super::rig::Rig;
use super::{lower as lo, upper as up};

pub type MoveFn = fn(&mut Rig, &O, f32, f32);

#[derive(Clone, Copy)]
pub enum Act {
    Move(MoveFn),
    Pose(S),
    /// Hand-tuned motion by exercise number.
    Tuned(u32),
}

/// How the cycle is timed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Time {
    /// Work first, then a slower return.
    Up,
    /// Slow lowering first, then the drive.
    Down,
    /// Ease in, hold, ease out.
    Stretch,
    /// Constant cycle of this many seconds.
    Cycle(f32),
    /// Static with gentle breathing.
    Hold,
}

#[derive(Clone, Copy)]
pub struct Spec {
    pub act: Act,
    pub o: O,
    pub time: Time,
    /// Camera yaw: 0 front, 90 left side, 180 back.
    pub yaw: f32,
    pub main: &'static str,
    pub helps: &'static str,
}

impl Spec {
    /// Movements built from several stages that need smoothing where the stages meet.
    pub fn staged(&self) -> bool {
        let Act::Move(f) = self.act else { return false };
        let is = |g: MoveFn| f as usize == g as usize;
        is(lo::getup) || (is(fl::jump) && matches!(self.o.k, 2 | 12)) || (is(fl::plank) && self.o.k == 14) || (is(lo::bridge) && self.o.k == 5)
    }
}

// muscle groups
const CH: &str = "pec_mid pec_upper";
const CHU: &str = "pec_upper delt_front";
const TRI: &str = "triceps_long triceps_lateral triceps_medial";
const LATS: &str = "lats teres";
const BACK: &str = "lats rhomboids trap_mid";
const QUAD: &str = "rectus_femoris vastus_lateralis vastus_medialis";
const QG: &str = "rectus_femoris vastus_lateralis vastus_medialis glute_max";
const HAM: &str = "biceps_femoris semitendinosus";
const HG: &str = "biceps_femoris semitendinosus glute_max";
const GLU: &str = "glute_max";
const GM: &str = "glute_med tfl";
const ADD: &str = "adductors";
const CALF: &str = "calf_gastroc calf_soleus";
const ABS: &str = "abs";
const CORE: &str = "abs obliques";
const OBL: &str = "obliques";
const BIC: &str = "biceps";
const BRD: &str = "brachioradialis brachialis";
const FLEX: &str = "forearm_flexors";
const EXT: &str = "forearm_extensors";
const SHO: &str = "delt_front delt_side";
const RD: &str = "delt_rear";
const FULL: &str = "rectus_femoris vastus_lateralis vastus_medialis glute_max";
const ERE: &str = "erectors";
const CUFF: &str = "infraspinatus teres";
const HIPF: &str = "rectus_femoris abs";
const H_ARM: &str = "biceps brachialis forearm_flexors";
const H_PRESS: &str = "triceps_long triceps_lateral triceps_medial delt_front";
const H_SQ: &str = "adductors erectors biceps_femoris semitendinosus";
const H_HINGE: &str = "erectors adductors lats forearm_flexors";
const H_OHP: &str = "triceps_long triceps_lateral triceps_medial trap_upper serratus";

fn mv(f: MoveFn, o: O, time: Time, yaw: f32, main: &'static str, helps: &'static str) -> Spec {
    Spec { act: Act::Move(f), o, time, yaw, main, helps }
}
fn ps(s: S, o: O, yaw: f32, main: &'static str, helps: &'static str) -> Spec {
    Spec { act: Act::Pose(s), o, time: Time::Stretch, yaw, main, helps }
}

/// Exercises that use one of the hand-tuned motions.
fn tuned(id: usize) -> Option<u32> {
    const T: [u32; 25] = [4, 8, 11, 17, 25, 43, 87, 95, 133, 217, 269, 276, 283, 289, 315, 319, 355, 365, 392, 396, 400, 412, 770, 982, 1154];
    const SAME: [(u32, u32); 15] = [(921, 4), (1540, 4), (1037, 4), (1218, 8), (1117, 87), (235, 17), (631, 269), (824, 269), (1491, 315), (1493, 319), (619, 365), (1029, 43), (993, 25), (786, 392), (1485, 11)];
    let id = id as u32;
    T.contains(&id).then_some(id).or_else(|| SAME.iter().find(|s| s.0 == id).map(|s| s.1))
}

pub fn spec(id: usize, name: &str, equipment: &str, muscle: &str) -> Spec {
    // a few display names say less than the movement needs
    let name = match id {
        214 => "Low Row (Suspension)",
        677 => "Heel Flicks",
        798 => "Plank with Alternating Leg Lift",
        985 => "Ankle dorsiflexion rocks",
        1319 => "Leg Raises, Standing",
        _ => name,
    };
    let n = name.to_lowercase();
    let has = |k: &str| n.contains(k);
    let any = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    let g = gear(&n, equipment);
    let left = has("left");
    let right = has("right") && !has("upright") && !has("bright");
    let one = any(&["single arm", "single-arm", "one arm", "one-arm", "1-arm", "unilateral", "one armed", "one-handed", "(single"]);
    let one_leg = any(&["single leg", "single-leg", "one leg"]);
    let side = if left { 1 } else if right { 2 } else if one { 2 } else if one_leg { 1 } else { 0 };
    let iso = any(&["isometric", "iso hold", " hold", "static"]);
    let seated = has("seated") || has("sitting");
    let heavy = has("weighted");
    let o = O { g, side, iso, seated, heavy, ..O0 };
    let alt = has("alternat");
    let s3 = if alt { 3 } else { side };
    let t = |d: Time| if iso { Time::Hold } else { d };
    let inc = if has("decline") { -20.0 } else if has("incline") { 32.0 } else { 0.0 };
    let close = any(&["close", "narrow", "diamond"]);
    let wide = has("wide");
    let w = if close { 0.45 } else if wide { 1.4 } else { 1.0 };
    let rev = any(&["reverse grip", "reverse-grip", "underhand", "supinated", "chin up", "chin-up"]);
    let neutral = any(&["neutral", "hammer", "v grip", "v-bar"]);
    let sup = if rev { 80.0 } else if neutral { 0.0 } else { -90.0 };
    let band = g == G::Band;

    if let Some(k) = tuned(id) {
        let (main, helps, yaw) = tuned_info(k);
        return Spec { act: Act::Tuned(k), o: O { g: G::Db, ..O0 }, time: Time::Cycle(0.0), yaw, main, helps };
    }

    // ---- names that need to be read one by one
    match id {
        840 => return mv(up::dip, O { k: 2, iso: true, ..O0 }, Time::Hold, 30.0, "triceps_long triceps_lateral pec_mid", "delt_front lats abs"),
        247 => return mv(fl::plank, O { k: 10, ..O0 }, Time::Cycle(4.4), 60.0, "abs triceps_long triceps_lateral", "pec_mid delt_front obliques"),
        31 | 760 => return mv(fl::ball, O0, Time::Cycle(2.4), 55.0, "lats abs", "delt_front triceps_long glute_max"),
        406 | 1621 => return mv(fl::ball, O { k: 1, ..O0 }, Time::Cycle(2.6), 60.0, QG, SHO),
        759 | 1350 => return mv(fl::twist, O { g: G::Bb, k: if id == 1350 { 0 } else { 9 }, ..O0 }, Time::Cycle(2.6), 20.0, OBL, ABS),
        1349 => return mv(fl::leg_core, O { k: 6, ..O0 }, Time::Up, 80.0, ABS, HIPF),
        971 => return mv(lo::lunge, O { g: G::Db, k: 1, side: 1, ..O0 }, Time::Down, 60.0, QG, H_SQ),
        1044 | 413 | 416 | 429 | 1415 => return mv(fl::jump, O { k: 9, ..O0 }, Time::Cycle(1.5), 15.0, FULL, "calf_gastroc delt_side"),
        1053 | 1274 if id == 1053 => return mv(fl::gait, O { k: 2, ..O0 }, Time::Cycle(0.62), 75.0, QG, "biceps_femoris semitendinosus calf_gastroc"),
        1287 => return mv(up::curl, O { g: G::Db, sup: 4.0, ..O0 }, Time::Up, 30.0, "biceps brachialis brachioradialis", FLEX),
        1288 | 1140 => return mv(up::press, O { g: G::Db, k: 2, ..O0 }, Time::Up, 20.0, SHO, H_OHP),
        1323 => return mv(up::press, O { g: G::Db, seated: true, ..O0 }, Time::Up, 20.0, SHO, H_OHP),
        1369 | 1342 => return mv(up::triceps, O { g: G::Db, k: if id == 1342 { 3 } else { 2 }, ..O0 }, Time::Up, 80.0, TRI, RD),
        1422 => return mv(up::row, O { g: G::Cable, k: 7, inc: 1.0, sup: -90.0, ..O0 }, Time::Up, 130.0, BACK, H_ARM),
        1423 => return mv(up::row, O { g: G::Machine, k: 8, w: 0.45, sup: 0.0, ..O0 }, Time::Up, 130.0, BACK, H_ARM),
        1565 => return mv(up::bench_press, O { g: G::Bb, sup: -90.0, ..O0 }, Time::Down, 60.0, CH, H_PRESS),
        1566 => return mv(up::bench_press, O { g: G::Bb, inc: 32.0, sup: -90.0, ..O0 }, Time::Down, 60.0, CHU, TRI),
        1570 => return mv(fl::gait, O { k: 4, ..O0 }, Time::Cycle(0.75), 80.0, HAM, CALF),
        1182 => return mv(up::dip, O { k: 6, iso: true, ..O0 }, Time::Hold, 40.0, TRI, "pec_mid delt_front lats"),
        1268 | 938 | 937 | 1368 => return mv(up::dip, O { k: 4, ..O0 }, Time::Hold, 30.0, TRI, "pec_mid delt_front lats"),
        1569 => return mv(fl::plank, O { g: G::Trx, k: 12, ..O0 }, Time::Up, 80.0, CORE, HIPF),
        1026 => return mv(up::row, O { g: G::Db, k: 11, sup: -90.0, ..O0 }, Time::Up, 60.0, "delt_rear trap_mid", "rhomboids delt_side"),
        1067 => return mv(up::wrist, O { g: G::Cable, side: 2, ..O0 }, Time::Up, 35.0, FLEX, BIC),
        1065 => return mv(up::row, O { g: G::Cable, k: 7, side: 2, sup: 0.0, ..O0 }, Time::Up, 110.0, "lats brachioradialis brachialis", "biceps forearm_flexors"),
        1075 => return mv(up::rotate_shoulder, O { g: G::Cable, k: 1, side: 2, ..O0 }, Time::Up, 10.0, "pec_mid lats", "teres forearm_flexors"),
        1233 => return mv(up::curl, O { g: G::Cable, k: 6, iso: true, ..O0 }, Time::Hold, 5.0, "biceps forearm_flexors", "lats delt_side"),
        1351 => return mv(up::pulldown, O { g: G::Cable, sup: 80.0, w: 0.6, ..O0 }, Time::Up, 150.0, LATS, H_ARM),
        1249 => return mv(up::row, O { k: 4, sup: -90.0, iso: true, ..O0 }, Time::Hold, 110.0, BACK, H_ARM),
        1254 => return mv(up::pullup, O { k: 6, sup: -90.0, ..O0 }, Time::Up, 85.0, "lats abs", "teres triceps_long"),
        1212 | 152 | 1284 => return mv(fl::hang_core, O { k: 0, ..O0 }, Time::Up, 50.0, ABS, "obliques rectus_femoris forearm_flexors"),
        1222 => return ps(S::HamLying, O { side: 1, ..O0 }, 85.0, HAM, "calf_gastroc"),
        1224 | 1167 => return mv(fl::gait, O { k: if id == 1167 { 0 } else { 10 }, ..O0 }, Time::Cycle(1.6), 70.0, HAM, HIPF),
        1271 => return mv(up::pushup, O { k: 5, ..O0 }, Time::Cycle(4.0), 45.0, CH, H_PRESS),
        1219 | 1157 | 1187 => return mv(up::wrist, O { g: if id == 1187 { G::None } else { G::Db }, k: if id == 1187 { 2 } else { 3 }, side: 2, ..O0 }, Time::Up, 35.0, "forearm_flexors forearm_extensors", "brachioradialis"),
        1420 | 1184 | 1403 | 1523 => return mv(up::pullup, O { k: if id == 1403 { 0 } else { 1 }, sup: -90.0, ..O0 }, if id == 1403 { Time::Up } else { Time::Hold }, 150.0, "forearm_flexors lats", "biceps brachialis"),
        1437 | 1632 | 1225 | 1226 | 1251 | 1387 | 808 | 1002 => return mv(up::grip_hold, O { k: if id == 1387 || id == 808 { 0 } else { 2 }, g: if id == 1387 || id == 808 { G::Plate } else { G::None }, side: if id == 1226 { 2 } else { 0 }, ..O0 }, if id == 1387 || id == 808 { Time::Hold } else { Time::Cycle(2.0) }, 15.0, if id == 1002 { EXT } else { FLEX }, EXT),
        1424 => return mv(fl::breathe, O0, Time::Cycle(4.0), 10.0, "", ""),
        1244 => return mv(lo::hinge, O { k: 1, ..O0 }, Time::Down, 80.0, HG, ERE),
        1503 => return mv(up::rotate_shoulder, O { g: G::Db, k: 2, side: 2, ..O0 }, Time::Up, 250.0, "lats pec_mid", "teres"),
        1633 => return mv(fl::crawl, O { k: 0, ..O0 }, Time::Cycle(6.0), 50.0, "forearm_flexors forearm_extensors", ""),
        1019 => return mv(fl::crawl, O { k: 2, ..O0 }, Time::Cycle(2.0), 60.0, "delt_front serratus abs", QUAD),
        1086 => return ps2(S::RollLeg, O0, CALF, ""),
        1195 => return ps2(S::RollLeg, O { k: 2, ..O0 }, "tibialis peroneals", ""),
        1194 => return ps2(S::RollLeg, O { k: 3, ..O0 }, ADD, ""),
        1198 => return ps2(S::RollLeg, O { k: 1, ..O0 }, QUAD, ""),
        1223 => return ps2(S::RollLeg, O { k: 4, ..O0 }, HAM, ""),
        1196 | 1528 => return ps2(S::RollGlute, O { k: if id == 1528 { 1 } else { 0 }, ..O0 }, "glute_max glute_med", ""),
        1193 | 1197 => return ps2(S::RollIt, O0, "tfl vastus_lateralis", "glute_med"),
        1043 => return ps2(S::RollBack, O0, "trap_mid trap_lower erectors", "rhomboids"),
        1326 => return ps(S::LungeTwist, O { side: 1, ..O0 }, 60.0, "rectus_femoris biceps_femoris", "glute_max obliques"),
        1051 => return mv(lo::squat, O { g: G::Plate, sup: 3.0, ..O0 }, Time::Down, 45.0, QG, "abs adductors"),
        1073 => return mv(up::fly, O { g: G::Cable, k: 2, side: 2, ..O0 }, Time::Up, 20.0, CH, "delt_front serratus"),
        1221 => return mv(up::chest_machine, O { g: G::Machine, inc: -20.0, ..O0 }, Time::Up, 40.0, CH, H_PRESS),
        1321 | 1458 => return mv(up::chest_machine, O { g: G::Machine, ..O0 }, Time::Up, 40.0, CH, H_PRESS),
        1322 => return mv(up::chest_machine, O { g: G::Machine, inc: 25.0, ..O0 }, Time::Up, 40.0, CHU, TRI),
        1263 => return mv(up::pushup, O { k: 2, inc: 0.42, ..O0 }, Time::Down, 60.0, CHU, TRI),
        1373 => return mv(up::rear_fly, O { g: G::Machine, k: 3, ..O0 }, Time::Up, 160.0, RD, "trap_mid rhomboids infraspinatus"),
        1484 => return mv(up::press, O { g: G::Smith, seated: true, inc: 80.0, ..O0 }, Time::Up, 30.0, SHO, H_OHP),
        1615 => return mv(up::upright_row, O { g: G::Smith, ..O0 }, Time::Up, 20.0, "delt_side trap_upper", H_ARM),
        1446 | 1388 | 1266 => {
            return if id == 1446 {
                mv(up::row, O { g: G::Machine, k: 8, w: 0.45, sup: 0.0, ..O0 }, Time::Up, 130.0, BACK, H_ARM)
            } else {
                mv(up::pulldown, O { g: G::Machine, k: 4, sup: if id == 1266 { 80.0 } else { -90.0 }, ..O0 }, Time::Up, 150.0, LATS, H_ARM)
            }
        }
        1448 => return mv(up::row, O { g: G::Landmine, k: 5, sup: 0.0, ..O0 }, Time::Up, 60.0, BACK, H_ARM),
        1096 | 1295 | 1608 | 1035 => return mv(up::pulldown, O { g: G::Cable, sup: if id == 1608 || id == 1035 { 80.0 } else { -90.0 }, w: if id == 1096 || id == 1035 { 0.6 } else { 1.0 }, ..O0 }, Time::Up, 150.0, LATS, H_ARM),
        1200 | 999 | 1201 | 1000 | 1057 | 1633.. if matches!(id, 1200 | 999 | 1201 | 1000 | 1057) => return mv(up::circle, O { k: 3, sup: if id == 999 || id == 1000 { -1.0 } else { 1.0 }, inc: if id == 1057 { 16.0 } else { 0.0 }, ..O0 }, Time::Cycle(2.4), 25.0, "delt_side delt_front delt_rear", "trap_upper serratus"),
        1477 | 1478 | 1231 if id == 1477 => return mv(up::circle, O { k: 4, ..O0 }, Time::Cycle(4.5), 65.0, "delt_front pec_mid", "lats trap_lower"),
        1478 => return mv(up::raise, O { g: G::Db, k: 3, ..O0 }, Time::Cycle(6.0), 20.0, SHO, "trap_upper"),
        1162 => return mv(fl::plank, O { g: G::Kb, k: 2, side: 1, ..O0 }, Time::Hold, 270.0, OBL, "glute_med delt_side"),
        1508 => return ps2(S::Balance, O { g: G::Kb, side: 1, ..O0 }, "glute_med calf_soleus", "tibialis peroneals"),
        1509 | 443 => return ps(S::Balance, O { g: G::Bb, side: 1, ..O0 }, 20.0, "calf_soleus peroneals tibialis", "glute_med"),
        446 => return mv(lo::squat, O { k: 14, iso: false, sup: 6.0, ..O0 }, Time::Hold, 30.0, "calf_soleus tibialis peroneals", QUAD),
        1018 => return mv(fl::crawl, O { g: G::Db, ..O0 }, Time::Cycle(3.0), 50.0, CORE, "delt_front triceps_long"),
        634 => return mv(lo::squat, O { g: G::Db, sup: 3.0, ..O0 }, Time::Down, 45.0, QG, "abs"),
        1148 => return mv(lo::bridge, O { g: G::Db, k: 3, ..O0 }, Time::Up, 70.0, GLU, "adductors glute_med"),
        1199 => return mv(up::wrist, O { g: G::Db, ..O0 }, Time::Up, 35.0, FLEX, ""),
        1159 | 1119 | 1273 => return mv(up::wrist, O { g: G::Db, k: 1, iso, ..O0 }, t(Time::Up), 35.0, EXT, BRD),
        1272 => return mv(up::wrist, O { g: G::Db, iso, ..O0 }, Time::Hold, 35.0, FLEX, ""),
        1269 | 1281 | 1079 | 1080 => return mv(up::wrist, O { g, k: 2, side: 2, ..O0 }, if id == 1269 { Time::Hold } else { Time::Up }, 35.0, "forearm_flexors brachioradialis", BIC),
        996 | 1181 => return mv(up::grip_hold, O { g: G::Db, ..O0 }, Time::Hold, 15.0, FLEX, "trap_upper brachioradialis"),
        1158 => return mv(up::row, O { g: G::Db, sup: 80.0, ..O0 }, Time::Up, 60.0, BACK, H_ARM),
        1192 => return mv(up::triceps, O { g: G::Bb, k: 4, ..O0 }, Time::Up, 80.0, TRI, ""),
        1264 | 1341 | 1519 => return mv(up::triceps, O { g: if id == 1264 { G::Db } else { G::Ez }, k: 3, inc: if id == 1264 { 32.0 } else { 0.0 }, ..O0 }, Time::Up, 80.0, TRI, ""),
        1024 => return mv(up::bench_press, O { g: G::Bb, w: 0.5, sup: -90.0, ..O0 }, Time::Down, 60.0, TRI, "pec_mid delt_front"),
        1166 => return mv(up::bench_press, O { g: G::Db, sup: 0.0, ..O0 }, Time::Down, 60.0, "pec_mid triceps_long triceps_lateral", "delt_front pec_upper"),
        1010 => return mv(lo::olympic, O { g: G::Bb, k: 5, ..O0 }, Time::Cycle(5.0), 55.0, FULL, "delt_front trap_upper triceps_long"),
        1366 => return mv(up::curl, O { g: G::Cable, sup: -70.0, ..O0 }, Time::Up, 35.0, BRD, "biceps forearm_extensors"),
        1136 | 1440 | 1077 | 1584 | 1586 | 1589 | 1590 => {
            return mv(up::triceps, O { g: G::Cable, k: 1, sup: if id == 1584 { 0.0 } else { 90.0 }, iso, ..O0 }, t(Time::Up), 60.0, TRI, "forearm_extensors")
        }
        1076 | 1236 => return mv(up::triceps, O { g: G::Cable, k: 7, side: 2, ..O0 }, Time::Up, 25.0, TRI, RD),
        1587 => return mv(up::triceps, O { g: G::Db, ..O0 }, Time::Up, 70.0, TRI, ""),
        1160 => return mv(up::triceps, O { g: G::Db, k: 5, ..O0 }, Time::Up, 40.0, TRI, "pec_mid"),
        1473 | 1138 | 1041 | 1141 | 1391 | 1392 if id == 1473 => return mv(up::press, O { g: G::Db, seated: true, k: 2, ..O0 }, Time::Up, 20.0, "biceps delt_front", "delt_side triceps_long"),
        3 | 1013 | 1014 | 1031 | 241 | 1374 | 827 => {
            return mv(up::row, O { g: G::Bb, sup: if rev || id == 1014 { 80.0 } else { -90.0 }, inc: if id == 241 || id == 1374 { 76.0 } else { 0.0 }, ..O0 }, Time::Up, 60.0, BACK, "delt_rear trap_lower biceps brachialis erectors")
        }
        1476 | 1300 | 1303 if id == 1476 => return mv(up::row, O { g: G::Cable, k: 7, side: 2, sup: 0.0, ..O0 }, Time::Up, 120.0, BACK, H_ARM),
        1301 => return mv(up::row, O { g: G::Cable, k: 7, side: 2, sup: -90.0, w: 1.3, ..O0 }, Time::Up, 130.0, "delt_rear trap_mid", "rhomboids delt_side"),
        1489 | 1107 => return mv(up::raise, O { g: G::Cable, k: 2, side: if id == 1107 { 2 } else { 0 }, sup: 0.0, ..O0 }, Time::Up, 160.0, "trap_lower delt_side", "serratus trap_mid"),
        1610 | 1296 => return mv(up::pulldown, O { g: G::Cable, k: 2, side: 2, sup: 0.0, w: 0.4, ..O0 }, Time::Up, 150.0, LATS, H_ARM),
        1401 | 1561 | 1237 | 1444 => return mv(up::pullover, O { g: G::Cable, k: 2, ..O0 }, Time::Up, 110.0, LATS, "triceps_long trap_lower"),
        1255 => return mv(up::pullover, O { g: G::Cable, k: 0, ..O0 }, Time::Up, 110.0, LATS, "triceps_long"),
        1361 => return mv(up::row, O { g: G::Cable, side: 2, sup: 0.0, ..O0 }, Time::Up, 70.0, BACK, H_ARM),
        1294 => return mv(up::pullover, O { g: G::Db, ..O0 }, Time::Up, 80.0, LATS, "pec_mid triceps_long"),
        1337 => return mv(up::row, O { g: G::Db, k: 2, inc: 32.0, sup: 0.0, ..O0 }, Time::Up, 70.0, BACK, "trap_upper biceps delt_rear"),
        1581 => return mv(up::press, O { g: G::Bb, k: 1, seated: true, ..O0 }, Time::Up, 160.0, "trap_upper trap_lower", "delt_side triceps_long"),
        1155 => return mv(up::rotate_shoulder, O { g: G::Db, k: 3, ..O0 }, Time::Up, 20.0, CUFF, RD),
        1009 => return mv(up::rear_fly, O { g: G::Band, k: 2, ..O0 }, Time::Up, 20.0, "delt_rear trap_mid", CUFF),
        1175 | 1545 if id == 1175 => return mv(up::rotate_shoulder, O { g: G::None, k: 3, ..O0 }, Time::Stretch, 20.0, CUFF, RD),
        1564 => return mv(lo::hip, O { g: G::Db, k: 3, side: 1, ..O0 }, Time::Up, 270.0, GM, GLU),
        1145 => return mv(lo::hip, O { g: G::Db, k: 1, side: 1, ..O0 }, Time::Up, 80.0, GLU, HAM),
        1144 | 679 => return mv(lo::squat, O { g, k: 8, sup: if g == G::Bb { 1.0 } else { 3.0 }, inc: 1.0, w: 0.7, ..O0 }, Time::Down, 60.0, QUAD, "glute_max adductors"),
        1240 => return mv(lo::hinge, O { k: 11, side: 1, ..O0 }, Time::Cycle(4.5), 40.0, "glute_med glute_max", HAM),
        1522 | 577 | 1137 => return mv(lo::side_lunge, O { g, k: if id == 577 { 2 } else { 0 }, sup: if g == G::Bb { 1.0 } else { 0.0 }, side: 1, ..O0 }, Time::Down, 10.0, QG, "adductors glute_med"),
        1499 | 1500 | 1498 => return mv(lo::side_lunge, O { k: 0, side: if id == 1500 { 2 } else { 1 }, ..O0 }, Time::Down, 10.0, "adductors rectus_femoris vastus_medialis", "glute_max"),
        1246 | 1611 => return mv(lo::bridge, O { g, k: 1, side, ..O0 }, Time::Up, 70.0, GLU, HAM),
        1278 | 1015 | 1459 => return mv(up::shrug, O { g, k: 2, ..O0 }, Time::Up, 110.0, "trap_mid rhomboids", "trap_upper trap_lower"),
        554 | 74 | 1259 | 555 | 867 | 1232 => return mv(up::row, O { g, k: 2, inc: 35.0, side, sup: 0.0, ..O0 }, Time::Up, 70.0, BACK, "delt_rear biceps brachialis"),
        517 | 618 => return mv(up::row, O { g, k: 2, inc: 25.0, sup: -90.0, ..O0 }, Time::Up, 70.0, BACK, "delt_rear biceps"),
        984 | 143 => return mv(up::row, O { g, k: 9, side: 3, sup: 0.0, ..O0 }, Time::Cycle(4.0), 40.0, BACK, "biceps erectors"),
        1060 | 1059 => return mv(up::fly, O { g: G::Machine, k: 1, ..O0 }, Time::Up, 25.0, CH, "delt_front"),
        1061 => return mv(up::chest_machine, O { g: G::Plate, k: 2, ..O0 }, Time::Up, 25.0, CH, "delt_front"),
        1062 => return mv(up::rear_fly, O { g: G::Machine, k: 3, ..O0 }, Time::Up, 160.0, RD, "trap_mid rhomboids"),
        1046 => return mv(fl::plank, O { k: 10, ..O0 }, Time::Cycle(3.6), 60.0, "triceps_long triceps_lateral abs", "delt_front"),
        1047 | 1345 => return mv(up::curl, O { g: G::None, side: if id == 1345 { 2 } else { 0 }, ..O0 }, Time::Up, 30.0, BIC, BRD),
        1093 => return mv(fl::jump, O { k: 0, ..O0 }, Time::Cycle(1.4), 10.0, "delt_side", "calf_gastroc"),
        1188 | 1189 | 1550 => return mv(up::wrist, O { g: G::None, k: if id == 1188 { 1 } else { 0 }, side: 2, ..O0 }, Time::Up, 35.0, if id == 1188 { EXT } else { FLEX }, ""),
        410 => return mv(up::wrist_roller, O0, Time::Cycle(7.0), 35.0, "forearm_extensors forearm_flexors", SHO),
        1124 => return mv(fl::leg_core, O { g: G::Machine, ..O0 }, Time::Up, 85.0, ABS, HIPF),
        1135 => return mv(fl::leg_core, O { k: 9, iso: true, ..O0 }, Time::Up, 85.0, ABS, HIPF),
        1320 => return mv(fl::leg_core, O { k: 13, ..O0 }, Time::Cycle(3.0), 80.0, ABS, "obliques rectus_femoris"),
        1460 | 1254.. if id == 1460 => return mv(fl::leg_core, O { k: 13, ..O0 }, Time::Cycle(3.0), 80.0, CORE, HIPF),
        1325 => return mv(fl::crunch, O0, Time::Up, 80.0, ABS, ""),
        1416 => return mv(fl::crunch, O { k: 3, inc: 1.0, sup: 5.0, ..O0 }, Time::Up, 80.0, ABS, ""),
        1042 => return mv(fl::plank, O { k: 4, sup: 2.0, ..O0 }, Time::Cycle(2.4), 60.0, CORE, HIPF),
        1211 => return mv(up::pushup, O { k: 17, ..O0 }, Time::Cycle(4.0), 40.0, CORE, "delt_front"),
        1277 | 1213 | 1390 | 976 | 1557 | 973 => return mv(fl::breathe, O { k: if id == 1557 { 0 } else { 1 }, sup: if id == 973 { 5.0 } else { 0.0 }, inc: if id == 1390 { 1.0 } else { 0.0 }, ..O0 }, Time::Cycle(5.0), if id == 1557 { 20.0 } else { 80.0 }, if id == 1557 || id == 976 || id == 1390 { ABS } else { "" }, OBL),
        1125 | 1128 | 1216 | 1045 | 1419 => return mv(fl::breathe, O { k: if id == 1216 { 3 } else if id == 1128 { 1 } else { 0 }, ..O0 }, Time::Cycle(5.0), 20.0, "abs", "serratus"),
        1618 | 1582 | 1603 | 950 => {
            return if g == G::Trx {
                mv(up::trx, O { g, k: 4, ..O0 }, Time::Up, 150.0, "delt_rear trap_lower", "trap_mid rhomboids")
            } else {
                mv(fl::back_ext, O { k: 5, sup: if id == 1618 { 0.0 } else { 0.0 }, ..O0 }, Time::Cycle(6.0), 150.0, "trap_lower trap_mid delt_rear", "rhomboids erectors")
            }
        }
        992 | 1634 | 1636 | 1635 | 1252 => return mv(fl::back_ext, O { k: 5, g: if id == 1635 { G::Db } else { G::None }, ..O0 }, Time::Cycle(7.0), 150.0, "trap_lower trap_mid delt_rear", "rhomboids infraspinatus"),
        1433 => return mv(fl::back_ext, O { k: 6, ..O0 }, Time::Cycle(5.0), 150.0, "trap_lower trap_mid rhomboids", "delt_rear lats erectors"),
        1397 => return mv(fl::back_ext, O { k: 5, sup: 3.0, ..O0 }, Time::Up, 150.0, "trap_mid rhomboids", "trap_lower erectors"),
        1520 | 1064 => return mv(fl::back_ext, O { k: 1, sup: 5.0, ..O0 }, Time::Up, 130.0, "erectors trap_mid", "delt_rear glute_max"),
        1579 | 1286 | 1410 | 1040 => {
            return if id == 1579 { mv(fl::back_ext, O { k: 2, ..O0 }, Time::Cycle(4.5), 130.0, "erectors lats", "trap_lower glute_max") } else { mv(fl::plank, O { k: 7, ..O0 }, Time::Cycle(5.0), 70.0, "erectors glute_max", "abs delt_rear") }
        }
        1456 => return ps(S::Scorpion, O { side: 1, ..O0 }, 60.0, "rectus_femoris obliques", "pec_mid glute_max"),
        1030 => return mv(up::face_pull, O { g: G::Band, ..O0 }, Time::Up, 140.0, "delt_rear infraspinatus", "trap_mid rhomboids"),
        1262 | 1289 | 1505 | 1363 => return mv(up::row, O { g: if id == 1262 { G::Trx } else { G::Db }, k: if id == 1262 { 4 } else { 1 }, side: if id == 1262 { 0 } else { 2 }, sup: 0.0, ..O0 }, Time::Up, if id == 1262 { 110.0 } else { 290.0 }, BACK, H_ARM),
        1276 => return mv(up::pullup, O { sup: -90.0, ..O0 }, Time::Cycle(2.6), 150.0, LATS, "biceps calf_gastroc"),
        1414 => return mv(lo::hinge, O { g: G::Bb, k: 8, ..O0 }, Time::Down, 70.0, "erectors glute_max", "trap_mid biceps_femoris semitendinosus lats"),
        1532 => return mv(lo::hinge, O { g: G::Bb, ..O0 }, Time::Cycle(2.8), 70.0, HG, H_HINGE),
        1580 => return mv(lo::hinge, O { g: G::Trap, k: 6, ..O0 }, Time::Down, 60.0, QG, H_HINGE),
        1435 => return mv(fl::twist, O { g: G::Cable, k: 2, ..O0 }, Time::Up, 10.0, OBL, "abs delt_front"),
        1487 => return mv(up::shrug, O { g: G::None, ..O0 }, Time::Up, 160.0, "trap_upper", "trap_mid"),
        1453 | 978 => return mv(up::pullup, O { k: 2, sup: -90.0, ..O0 }, Time::Up, 160.0, "trap_lower lats", "trap_mid forearm_flexors"),
        1613 => return mv(up::row, O { g: G::Machine, k: 8, sup: -90.0, ..O0 }, Time::Up, 130.0, "rhomboids trap_mid", "delt_rear biceps"),
        1474 | 1620 | 1624 | 1480 => return ps2(S::WallAngel, O0, "trap_lower serratus", "trap_mid delt_rear"),
        1215 | 811 => return mv(lo::bridge, O { g: G::Machine, k: 6, ..O0 }, Time::Up, 70.0, GLU, HAM),
        1217 => return mv(lo::squat, O { g: G::Machine, k: 4, ..O0 }, Time::Down, 70.0, QG, ADD),
        1371 | 1375 | 1434 | 242 => return mv(lo::squat, O { g: G::Machine, k: 4, ..O0 }, Time::Down, 70.0, QG, ADD),
        1247 | 1299 | 203 | 467 | 480 | 1007 => return mv(lo::side_lunge, O { g: G::Band, k: 3, sup: if id == 1007 || id == 467 { 2.0 } else { 0.0 }, ..O0 }, Time::Cycle(1.8), 15.0, GM, "glute_max rectus_femoris vastus_lateralis"),
        1298 => return mv(lo::side_lunge, O { k: 4, ..O0 }, Time::Cycle(2.4), 10.0, "glute_med glute_max vastus_lateralis", "calf_gastroc adductors"),
        1250 => return mv(lo::squat, O { w: 1.9, sup: 7.0, iso: true, ..O0 }, Time::Hold, 10.0, "adductors vastus_medialis", QG),
        1239 => return mv(lo::squat, O { k: 0, sup: 6.0, inc: 1.0, ..O0 }, Time::Cycle(2.2), 60.0, QG, CALF),
        1525 => return mv(lo::squat, O { sup: 6.0, ..O0 }, Time::Cycle(6.5), 45.0, QG, H_SQ),
        1512 | 1529 => return mv(lo::squat, O { k: 7, ..O0 }, Time::Cycle(2.6), 55.0, QG, CALF),
        1533 => return ps(S::Sphinx, O0, 80.0, "erectors", ABS),
        1534 => return mv(fl::leg_core, O { k: 6, ..O0 }, Time::Up, 80.0, ABS, HIPF),
        1547 => return mv(lo::hip, O { k: 14, sup: 2.0, side: 1, ..O0 }, Time::Up, 30.0, "rectus_femoris sartorius", GM),
        1622 => return mv(fl::gait, O { k: 3, ..O0 }, Time::Cycle(0.9), 75.0, QG, HAM),
        1619 => return mv(lo::bridge, O { k: 5, iso: true, ..O0 }, Time::Cycle(3.0), 72.0, HG, ABS),
        1626 | 1383 | 1384 | 312 => return mv(up::pushup, O { k: 15, ..O0 }, Time::Cycle(2.4), 35.0, "abs delt_front", "obliques serratus triceps_long"),
        1561.. if id == 1594 => return mv(up::dip, O { k: 2, sup: 80.0, ..O0 }, Time::Down, 30.0, TRI, "pec_mid delt_front"),
        _ => {}
    }

    // ---- stretching, mobility, yoga
    if let Some(s) = stretch(&n, id, &o) {
        return s;
    }
    // ---- cardio
    if let Some(s) = cardio(&n, &o, id) {
        return s;
    }

    // ---- whole-body lifts
    if any(&["clean", "snatch", "jerk", "thruster", "high pull", "swing", "press under", "push press", "push ohp", "jump shrug", "squat and press"]) && !has("wing") | has("swing") {
        let cyc = |k: u8, sup: f32, main: &'static str, helps: &'static str| mv(lo::olympic, O { k, sup, inc: if has("hang") { 1.0 } else { 0.0 }, ..o }, Time::Cycle(4.6), 60.0, main, helps);
        if any(&["push press", "push ohp"]) {
            return mv(up::press, O { k: 3, ..o }, Time::Cycle(3.6), 25.0, SHO, "triceps_long triceps_lateral rectus_femoris vastus_lateralis glute_max");
        }
        if has("jerk") && !has("clean") {
            return mv(up::press, O { k: if has("split") { 4 } else { 3 }, ..o }, Time::Cycle(3.8), 55.0, SHO, "triceps_long triceps_lateral rectus_femoris vastus_lateralis glute_max");
        }
        if has("thruster") {
            return mv(lo::olympic, O { k: 4, ..o }, Time::Down, 45.0, QG, "delt_front delt_side triceps_long triceps_lateral");
        }
        if has("squat and press") {
            return mv(lo::olympic, O { k: 11, ..o }, Time::Down, 50.0, QG, "delt_front triceps_long");
        }
        if has("swing clean") || has("swing snatch") {
            return mv(lo::olympic, O { k: 3, sup: if has("snatch") { 4.0 } else { 0.0 }, side: 0, ..o }, Time::Cycle(2.2), 75.0, HG, "erectors delt_front trap_upper");
        }
        if has("swing") {
            return mv(lo::olympic, O { k: 3, ..o }, Time::Cycle(1.7), 75.0, HG, "erectors abs lats");
        }
        if has("sumo high pull") {
            return cyc(6, 0.0, "glute_max trap_upper", "adductors delt_side rectus_femoris");
        }
        if any(&["high pull", "clean pull"]) {
            return cyc(2, 0.0, "trap_upper glute_max", "delt_side biceps_femoris semitendinosus rectus_femoris");
        }
        if has("jump shrug") {
            return cyc(9, 0.0, "trap_upper glute_max", CALF);
        }
        if any(&["clean and press", "clean and jerk"]) {
            return mv(lo::olympic, O { k: 5, ..o }, Time::Cycle(5.2), 50.0, FULL, "delt_front trap_upper triceps_long");
        }
        if any(&["snatch", "press under"]) {
            let s = O { side: if g == G::Bb || has("double") { 0 } else { 2 }, ..o };
            return mv(lo::olympic, O { k: if has("muscle") { 8 } else { 1 }, sup: if any(&["power", "muscle"]) || g != G::Bb { 4.0 } else { 3.0 }, inc: if has("hang") { 1.0 } else { 0.0 }, ..s }, Time::Cycle(4.4), 50.0, FULL, "trap_upper delt_side erectors");
        }
        return mv(lo::olympic, O { k: 0, sup: if any(&["power", "dead clean", "double"]) || g != G::Bb { 0.0 } else { 3.0 }, inc: if has("hang") { 1.0 } else { 0.0 }, side: if g == G::Kb && !has("double") { 2 } else { 0 }, ..o }, Time::Cycle(4.4), 50.0, FULL, "trap_upper erectors biceps_femoris semitendinosus");
    }
    if any(&["turkish", "get up", "get ups"]) {
        return mv(lo::getup, O { g, ..O0 }, Time::Cycle(7.5), 320.0, "abs obliques delt_side", "glute_max rectus_femoris triceps_long");
    }
    if has("windmill") {
        return mv(lo::windmill, o, Time::Down, 10.0, "obliques glute_max", "delt_side biceps_femoris semitendinosus");
    }
    if has("halo") || has("around the world") {
        return if g == G::Db { mv(up::circle, O { g, k: 2, ..O0 }, Time::Cycle(4.5), 40.0, CH, "delt_front serratus") } else { mv(up::circle, O { g, k: if has("halo") { 0 } else { 1 }, ..O0 }, Time::Cycle(3.0), 20.0, if has("halo") { SHO } else { CORE }, "obliques forearm_flexors trap_upper") };
    }

    // ---- carries and holds
    if any(&["farmer", "carry", "suitcase"]) {
        let s = if has("overhead") { 4.0 } else if has("sandbag") { 3.0 } else { 0.0 };
        let sd = if any(&["suitcase"]) || (has("overhead") && !has("double")) { 2 } else { 0 };
        return mv(fl::gait, O { g: if g == G::None { G::Db } else { g }, k: 8, sup: s, side: sd, ..O0 }, Time::Cycle(1.25), 35.0, if s == 4.0 { "delt_side delt_front trap_upper" } else { "forearm_flexors trap_upper" }, "obliques abs glute_med");
    }
    if has("overhead hold") || has("single-arm overhead") {
        return mv(up::hold, O { k: 0, side: if has("barbell") { 0 } else { 2 }, g: if g == G::Landmine { G::Bb } else { g }, ..O0 }, Time::Hold, 15.0, SHO, "trap_upper serratus obliques");
    }
    if has("bottoms-up") {
        return if has("press") { mv(up::press, O { g, side: 2, sup: 1.0, ..O0 }, Time::Up, 15.0, SHO, "triceps_long forearm_flexors obliques") } else { mv(up::hold, O { g, k: 1, side: 2, ..O0 }, Time::Hold, 15.0, "forearm_flexors delt_front", "obliques") };
    }
    if has("rack hold") {
        return mv(up::hold, O { g, k: 1, ..O0 }, Time::Hold, 15.0, "abs trap_upper", "delt_front obliques");
    }
    if has("zercher hold") {
        return mv(lo::squat, O { g, sup: 5.0, ..O0 }, Time::Hold, 40.0, "abs trap_upper biceps", "erectors glute_max");
    }

    // ---- neck
    if has("neck") && any(&["curl", "flexion", "extension"]) && !has("press") {
        let ext = has("extension");
        return Spec { time: if has("isometric") { Time::Hold } else { Time::Up }, ..ps(if has("lateral") { S::NeckSide } else if ext { S::NeckExt } else { S::NeckCurl }, O { heavy: heavy || muscle == "Neck" && has("weight"), ..O0 }, 70.0, "neck", if ext { "trap_upper" } else { "" }) };
    }

    // ---- triceps
    if any(&["tricep", "skull", "jm press", "pushdown", "pressdown", "kickback", "tate"]) && !any(&["glute", "leg", "dip", "kneeling kick", "band glute", "quadruped", "push up", "cable glute"]) && (muscle != "Glutes" && muscle != "Quadriceps") {
        if any(&["kickback"]) {
            return mv(up::triceps, O { k: 2, side: if one || g == G::Kb { 2 } else { 0 }, ..o }, Time::Up, 75.0, TRI, RD);
        }
        if any(&["pushdown", "pressdown"]) || (g == G::Cable && !has("overhead") && !has("extension")) {
            return mv(up::triceps, O { k: 1, sup: if has("rope") { 0.0 } else { 90.0 }, ..o }, Time::Up, 60.0, TRI, "forearm_extensors");
        }
        if has("jm press") {
            return mv(up::bench_press, O { k: 5, w: 0.7, sup: -90.0, ..o }, Time::Down, 70.0, TRI, "pec_mid delt_front");
        }
        if any(&["skull", "lying"]) {
            return mv(up::triceps, O { k: 3, inc, ..o }, Time::Up, 75.0, TRI, "");
        }
        if has("wide-elbow") {
            return mv(up::bench_press, O { k: 3, sup: 0.0, ..o }, Time::Down, 60.0, TRI, "pec_mid delt_front");
        }
        if g == G::Trx {
            return mv(up::trx, O { k: 1, ..o }, Time::Down, 75.0, TRI, "abs delt_front");
        }
        if any(&["press"]) && g == G::Machine {
            return mv(up::dip, O { k: 3, sup: 80.0, ..o }, Time::Up, 50.0, TRI, "pec_mid delt_front");
        }
        if g == G::Machine {
            return mv(up::triceps, O { k: 6, ..o }, Time::Up, 60.0, TRI, "");
        }
        return mv(up::triceps, O { k: 0, sup: 0.0, seated, ..o }, Time::Up, 65.0, TRI, "delt_front");
    }

    // ---- leg isolation
    if any(&["leg extension", "extension, leg"]) {
        return mv(lo::legs, O { g: G::Machine, k: 1, side: if one_leg { 1 } else { 0 }, ..O0 }, t(Time::Up), 70.0, QUAD, "");
    }
    if any(&["leg curl", "hamstring curl", "hamstrings curl", "leg curls"]) {
        let sd = if one_leg || id == 1308 { 1 } else { 0 };
        if any(&["nordic"]) {
            return mv(lo::legs, O { k: 6, ..O0 }, Time::Down, 80.0, HAM, "glute_max calf_gastroc");
        }
        if any(&["ball", "trx", "glider", "bodyweight"]) || id == 1510 {
            return mv(lo::legs, O { g, k: 5, sup: if any(&["glider"]) { 2.0 } else { 0.0 }, side: sd, ..O0 }, Time::Up, 80.0, HAM, "glute_max calf_gastroc");
        }
        if has("standing") || band || id == 1308 {
            return mv(lo::legs, O { g: if g == G::None { G::Band } else { g }, k: 4, side: 1, ..O0 }, Time::Up, 75.0, HAM, "calf_gastroc");
        }
        if any(&["seated", "sitting"]) {
            return mv(lo::legs, O { g: G::Machine, k: 3, side: sd, ..O0 }, Time::Up, 75.0, HAM, "calf_gastroc");
        }
        return mv(lo::legs, O { g: G::Machine, k: 2, side: sd, ..O0 }, Time::Up, 80.0, HAM, "calf_gastroc");
    }
    if has("nordic") {
        return if has("reverse") { mv(lo::squat, O { k: 13, ..O0 }, Time::Down, 80.0, QUAD, ABS) } else { mv(lo::legs, O { k: 6, ..O0 }, Time::Down, 80.0, HAM, "glute_max calf_gastroc") };
    }
    if has("glute ham") {
        return mv(lo::legs, O { g: G::Machine, k: 7, ..O0 }, Time::Up, 80.0, HG, "erectors calf_gastroc");
    }
    if any(&["terminal knee"]) {
        return mv(lo::legs, O { g, k: 10, side: 1, ..O0 }, Time::Up, 70.0, "vastus_medialis vastus_lateralis rectus_femoris", "");
    }
    if any(&["quad sets", "knee extension with over"]) {
        return mv(lo::legs, O { k: 11, side: 1, ..O0 }, Time::Up, 70.0, QUAD, "");
    }

    // ---- calves and shins
    if any(&["calf", "toe press", "soleus", "plantar"]) && !any(&["stretch", "roller", "squat and"]) {
        let sd = if one_leg || left || right { if right { 2 } else { 1 } } else { 0 };
        if any(&["leg press", "calf press", "calf extension", "plantar"]) {
            return mv(lo::legs, O { g: G::Machine, k: 8, side: 0, ..O0 }, Time::Up, 70.0, CALF, "");
        }
        let k = if any(&["seated", "sitting"]) { 1 } else if has("donkey") { 2 } else if any(&["hack"]) { 4 } else if g == G::Smith { 5 } else if g == G::Machine { 4 } else { 0 };
        return mv(lo::calf, O { g: if k == 2 && g != G::Machine { G::None } else { g }, k, side: sd, iso, ..O0 }, t(Time::Up), 130.0, if k == 1 { "calf_soleus" } else { CALF }, if k == 1 { "calf_gastroc" } else { "peroneals" });
    }
    if any(&["tibialis", "dorsiflexion"]) && !has("stretch") && !has("rock") {
        return mv(lo::calf, O { g: if g == G::Kb { g } else { G::None }, k: 3, ..O0 }, Time::Up, 60.0, "tibialis", "peroneals");
    }

    // ---- hips
    if let Some(s) = hips(&n, &o, id, muscle, t(Time::Up)) {
        return s;
    }
    // ---- squats, lunges, presses, hinges
    if let Some(s) = legs_main(&n, &o, id) {
        return s;
    }
    // ---- core
    if let Some(s) = core(&n, &o, id) {
        return s;
    }

    // ---- curls
    if has("curl") && !any(&["jefferson", "curl and press"]) {
        if any(&["wrist", "forearm"]) {
            return mv(up::wrist, O { g: if g == G::None { G::Bb } else { g }, k: if has("reverse") { 1 } else { 0 }, side, ..O0 }, Time::Up, 35.0, if has("reverse") { EXT } else { FLEX }, "brachioradialis");
        }
        if g == G::Trx {
            return mv(up::trx, O { g, k: 0, ..O0 }, Time::Up, 70.0, BIC, BRD);
        }
        let hammer = any(&["hammer", "neutral"]) || (has("rope"));
        let reverse = any(&["reverse", "internally"]);
        let sp = if hammer { 4.0 } else if reverse { -66.0 } else if has("waiter") { 88.0 } else { 86.0 };
        let machine = g == G::Machine && (id == 46 || has("preacher"));
        let k = if has("preacher") || machine {
            1
        } else if any(&["spider"]) {
            2
        } else if has("concentration") {
            3
        } else if has("drag") {
            4
        } else if any(&["bayesian", "behind the back"]) {
            5
        } else if any(&["overhead", "high curl"]) {
            6
        } else if has("incline") {
            7
        } else if has("lying") {
            8
        } else if any(&["cross body", "cross-body", "pinwheel"]) {
            9
        } else {
            0
        };
        let g = if machine { G::Machine } else if k == 6 && g == G::Machine { G::Cable } else if g == G::Machine { G::Cable } else if g == G::None { G::Db } else { g };
        let sd = if k == 3 { 2 } else if k == 9 { 3 } else if k == 1 && matches!(g, G::Db) && one { 2 } else { s3 };
        let main = if hammer || k == 9 { "biceps brachialis brachioradialis" } else if reverse { BRD } else { BIC };
        let helps = if reverse { "biceps forearm_extensors" } else if hammer { EXT } else { "brachialis brachioradialis" };
        let tm = if sd == 3 { Time::Cycle(4.8) } else { t(Time::Up) };
        return mv(up::curl, O { g, side: sd, k: if (has("rope") || (hammer && g == G::Cable)) && k == 0 { 11 } else { k }, sup: sp, seated: seated && k == 0, iso, ..O0 }, tm, if k == 5 || k == 6 { 20.0 } else { 35.0 }, main, helps);
    }
    if has("wrist") {
        return mv(up::wrist, O { g, k: if any(&["extension", "reverse"]) { 1 } else { 0 }, side, ..O0 }, Time::Up, 35.0, if has("extension") { EXT } else { FLEX }, "");
    }

    // ---- shoulders
    if any(&["face pull", "facepull"]) {
        return if g == G::Db { mv(up::face_pull, O { g, k: 1, ..O0 }, Time::Up, 60.0, RD, "trap_mid rhomboids infraspinatus") } else { mv(up::face_pull, O { g: if g == G::Machine { G::Cable } else { g }, ..O0 }, Time::Up, 145.0, "delt_rear trap_mid", "infraspinatus teres rhomboids") };
    }
    if any(&["shrug"]) {
        let k = if has("behind") { 1 } else if any(&["chest supported", "incline"]) { 2 } else if g == G::Machine { 3 } else { 0 };
        return mv(up::shrug, O { g, k, seated: k == 3, ..O0 }, Time::Up, 155.0, "trap_upper", "trap_mid forearm_flexors");
    }
    if has("upright row") {
        return mv(up::upright_row, O { g: if g == G::Machine { G::Cable } else { g }, ..O0 }, Time::Up, if matches!(g, G::Cable | G::Machine) { 62.0 } else { 20.0 }, "delt_side trap_upper", "delt_front biceps brachialis");
    }
    if any(&["external rotation", "rotator", "internal rotation", "shoulder rotation"]) {
        let int = has("internal");
        let k = if any(&["lying"]) { 2 } else if int { 1 } else { 0 };
        let g = if g == G::None { G::Band } else { g };
        return mv(up::rotate_shoulder, O { g, k, side: if g == G::Band && k == 0 { 0 } else { 2 }, ..O0 }, Time::Up, if k == 2 { 250.0 } else { 10.0 }, if int { "lats pec_mid" } else { CUFF }, if int { "teres" } else { RD });
    }
    if any(&["pull apart", "pullapart", "pull-apart", "scapular retraction"]) {
        return mv(up::rear_fly, O { g: G::Band, k: 2, sup: if has("external") { 0.0 } else { -70.0 }, ..O0 }, Time::Up, 15.0, "delt_rear trap_mid", "rhomboids infraspinatus");
    }
    if any(&["reverse fly", "reverse flye", "rear delt", "rear-delt", "reverse flies", "bent-over lateral", "y raise", "y-raise", "chest-supported rear", "scaption"]) && !has("row") {
        if any(&["y raise", "y-raise"]) {
            return mv(up::rear_fly, O { g, k: 4, ..O0 }, Time::Up, 150.0, "trap_lower delt_side", "trap_mid rhomboids");
        }
        let k = if any(&["chest supported", "chest-supported", "incline"]) { 1 } else if g == G::Machine { 3 } else if matches!(g, G::Cable | G::Band) { 2 } else { 0 };
        return mv(up::rear_fly, O { g, k, side: if g == G::Cable && one { 2 } else { 0 }, ..O0 }, Time::Up, if k == 2 { 160.0 } else { 120.0 }, RD, "trap_mid rhomboids infraspinatus");
    }
    if any(&["lateral raise", "lateral raises", "side lateral", "lateral-to-front", "side and front", "shoulder raise"]) {
        let k = if any(&["to-front", "and front"]) { 3 } else if has("lean") { 4 } else if any(&["side-lying", "side lying"]) { 5 } else if g == G::Machine { 6 } else { 0 };
        let g = if g == G::Plate { G::Db } else { g };
        let sd = if k == 5 || k == 4 || (g == G::Cable) { 2 } else { side };
        return mv(up::raise, O { g, k, side: sd, seated: seated && k == 0, sup: if has("back") { 3.0 } else { -64.0 }, iso, ..O0 }, if k == 3 { Time::Cycle(6.0) } else { t(Time::Up) }, if k == 5 { 250.0 } else { 10.0 }, "delt_side", "delt_front trap_upper");
    }
    if any(&["front raise", "plate raise"]) {
        let g = if g == G::Machine { G::Cable } else { g };
        if g == G::Trx {
            return mv(up::trx, O { g, k: 5, ..O0 }, Time::Down, 70.0, "delt_front", "abs serratus");
        }
        return mv(up::raise, O { g, k: 1, side, sup: if has("overhead") { 2.0 } else { -70.0 }, ..O0 }, Time::Up, 50.0, "delt_front", "delt_side pec_upper serratus");
    }

    // ---- presses
    let chesty = muscle == "Chest" || any(&["bench press", "chest press", "floor press", "push-up", "push up", "pushup"]);
    if any(&["push up", "push ups", "push-up", "push-ups", "pushup", "press-up", "press up", "pushups"]) {
        return pushups(&n, &o, w);
    }
    if any(&["dip"]) && !any(&["chin tuck"]) {
        let (k, sp) = if any(&["bench dip", "chair", "between two", "reverse plank", "floor", "crab", "bench dips"]) { (if any(&["floor", "crab", "reverse plank"]) { 5 } else { 1 }, if has("hd") { 5.0 } else { 0.0 }) } else if has("seated") { (3, 80.0) } else if any(&["ring", "trx"]) { (2, 0.0) } else if has("straight bar") { (6, 0.0) } else { (0, if any(&["tricep"]) || muscle == "Triceps" || muscle == "Biceps" { 80.0 } else { 0.0 }) };
        let tri = sp == 80.0 || k == 1 || k == 5;
        return mv(up::dip, O { g: if any(&["assisted"]) { G::Machine } else { G::None }, k, sup: sp, side: if has("assisted") { 7 } else { 0 }, heavy, ..O0 }, if k == 3 { Time::Up } else { Time::Down }, 40.0, if tri { TRI } else { CH }, if tri { "pec_mid delt_front" } else { H_PRESS });
    }
    if any(&["fly", "flye", "flys", "cross-over", "crossover", "cross over", "pec deck", "butterfly"]) {
        if g == G::Trx {
            return mv(up::fly, O { g, k: 3, ..O0 }, Time::Up, 30.0, CH, "delt_front abs");
        }
        if g == G::Cable || (g == G::Machine && any(&["cable"])) || band {
            let lv = if any(&["low pulley", "low-cable", "low cable", "upper"]) { -1.0 } else if any(&["lower", "bent over", "crossovers", "high"]) && !has("low") | has("lower") { 1.0 } else { 0.0 };
            return mv(up::fly, O { g: if band { G::Band } else { G::Cable }, k: 2, sup: lv, side, ..O0 }, Time::Up, 10.0, if lv < 0.0 { CHU } else { CH }, "delt_front serratus");
        }
        if g == G::Machine || g == G::None {
            return mv(up::fly, O { g: G::Machine, k: 1, ..O0 }, Time::Up, 25.0, CH, "delt_front");
        }
        return mv(up::fly, O { g, k: 0, inc, ..O0 }, Time::Up, 40.0, if inc > 0.0 { CHU } else { CH }, "delt_front biceps");
    }
    if any(&["svend", "plate press", "squeeze (svend"]) {
        return mv(up::chest_machine, O { g, k: 2, ..O0 }, Time::Up, 30.0, CH, "delt_front triceps_long");
    }
    if chesty && any(&["press", "bench"]) || any(&["incline press", "hex press", "squeeze press", "spoto", "larsen", "floor press", "chest variation", "static hold", "floor ez-bar press"]) {
        if matches!(g, G::Machine | G::None) && !has("barbell") {
            return mv(up::chest_machine, O { g: G::Machine, inc: inc * 0.8, side, ..O0 }, Time::Up, 40.0, if inc > 0.0 { CHU } else { CH }, H_PRESS);
        }
        if matches!(g, G::Cable | G::Band) {
            return mv(up::chest_machine, O { g, k: 1, side, ..O0 }, Time::Up, 35.0, CH, H_PRESS);
        }
        if g == G::Trx {
            return mv(up::trx, O { g, k: 2, ..O0 }, Time::Down, 50.0, CH, "triceps_long triceps_lateral delt_front abs");
        }
        let k = if has("floor") { 1 } else if any(&["feet up", "larsen", "no leg drive"]) { 2 } else if any(&["hex", "squeeze"]) { 3 } else { 0 };
        let db = matches!(g, G::Db | G::Kb);
        let sp = if rev { 80.0 } else if db && (close || neutral || k == 3) { 0.0 } else { -90.0 };
        let tri = close && !has("chest");
        return mv(up::bench_press, O { g, k, inc, w: if close { 0.5 } else if wide { 1.3 } else { 1.0 }, sup: sp, side, iso, ..O0 }, t(Time::Down), 55.0, if tri { TRI } else if inc > 0.0 { CHU } else { CH }, if tri { "pec_mid delt_front" } else if inc > 0.0 { "pec_mid triceps_long triceps_lateral" } else { H_PRESS });
    }
    if any(&["press", "ohp"]) {
        let incl = has("incline") && has("bench");
        if incl {
            return mv(up::bench_press, O { g, inc: 32.0, sup: -90.0, ..O0 }, Time::Down, 55.0, CHU, TRI);
        }
        if g == G::Landmine {
            return mv(up::press, O { g, k: 5, side: if one { 2 } else { 0 }, ..O0 }, Time::Up, 50.0, "delt_front pec_upper", "triceps_long triceps_lateral serratus");
        }
        let k = if any(&["behind the neck", "behind-the"]) { 1 } else if any(&["arnold", "diagonal", "curl and press"]) { 2 } else { 0 };
        let bar = matches!(g, G::Bb | G::Ez);
        let g = if g == G::None { if has("bodyweight") { G::None } else { G::Db } } else { g };
        let sd = if bar { 0 } else if g == G::Kb && !has("double") { 2 } else { side };
        return mv(up::press, O { g, k, side: sd, seated: seated || g == G::Machine || has("incline"), inc: if has("incline") || (seated && !matches!(g, G::Machine)) { 78.0 } else { 0.0 }, sup: if neutral { 0.0 } else { -90.0 }, iso, ..O0 }, t(Time::Up), 25.0, SHO, H_OHP);
    }

    // ---- back
    if any(&["pullover", "pull over", "straight arm", "straight-arm", "rope pullover"]) {
        let k = if any(&["floor"]) { 1 } else if any(&["straight arm", "straight-arm", "pulldown"]) || g == G::Cable { 2 } else if g == G::Machine { 3 } else { 0 };
        return mv(up::pullover, O { g: if k == 2 { G::Cable } else { g }, k, ..O0 }, Time::Up, if k == 2 { 110.0 } else { 80.0 }, LATS, "triceps_long pec_mid serratus");
    }
    if any(&["muscle up", "muscle ups", "muscle-up"]) {
        return mv(up::pullup, O { k: 5, sup: -90.0, g, ..O0 }, Time::Cycle(4.4), 60.0, "lats triceps_long triceps_lateral", "pec_mid biceps trap_lower");
    }
    if any(&["front lever"]) {
        return mv(up::pullup, O { k: 6, sup: if has("tuck") { 5.0 } else { -90.0 }, ..O0 }, if any(&["raise", "pull-up"]) { Time::Up } else { Time::Hold }, 85.0, "lats abs", "teres triceps_long erectors");
    }
    if any(&["pull up", "pull-up", "pull ups", "pull-ups", "pullup", "chin up", "chin-up", "chin ups", "chin-ups", "dead hang", "deadhang", "hang", "vertical traction"]) && !any(&["leg", "knee", "l-sit", "pike", "tuck", "cleans"]) {
        if any(&["dead hang", "deadhang", "arch hang", "ring dead"]) {
            return mv(up::pullup, O { k: if g == G::Trx { 4 } else { 1 }, g, sup: if g == G::Trx { 0.0 } else { -90.0 }, ..O0 }, Time::Hold, 150.0, "forearm_flexors lats", "trap_lower teres");
        }
        if has("vertical traction") {
            return mv(up::pulldown, O { g: G::Machine, k: 4, sup: -90.0, ..O0 }, Time::Up, 150.0, LATS, H_ARM);
        }
        let chin = any(&["chin"]);
        let k = if any(&["assisted", "band assisted"]) || band { 7 } else if any(&["archer", "typewriter"]) { 3 } else if any(&["scapular"]) { 2 } else if g == G::Trx || has("ring") { 4 } else { 0 };
        let sp = if chin || rev { 80.0 } else if any(&["neutral", "commando", "close", "towel"]) { 0.0 } else { -90.0 };
        let tm = if k == 3 { Time::Cycle(5.0) } else if any(&["kipping"]) { Time::Cycle(1.8) } else if any(&["negative", "eccentric"]) { Time::Cycle(6.0) } else { t(Time::Up) };
        let top = iso || has("flexed");
        return mv(up::pullup, O { g: if band { G::Band } else { G::None }, k, sup: sp, w: if has("wide") { 1.3 } else if has("close") { 0.7 } else { 1.0 }, iso: top, heavy, ..O0 }, if top { Time::Hold } else { tm }, 155.0, if chin { "lats biceps" } else { LATS }, "biceps brachialis rhomboids trap_lower forearm_flexors");
    }
    if any(&["pulldown", "pull-down", "pull down"]) {
        let k = if has("kneeling") { if one { 2 } else { 1 } } else if has("behind") { 3 } else if g == G::Machine && any(&["(machine", "iso-lateral"]) { 4 } else { 0 };
        return mv(up::pulldown, O { g: if band { G::Band } else if k == 4 { G::Machine } else { G::Cable }, k, side: if one { 2 } else { 0 }, sup, w: if close || has("v-bar") { 0.5 } else if wide { 1.2 } else if rev { 0.6 } else { 1.0 }, iso, ..O0 }, t(Time::Up), 155.0, LATS, "biceps brachialis rhomboids trap_lower");
    }
    if any(&["inverted row", "australian", "body row", "ring row", "trx row", "trx rows", "low row", "inverted rows"]) {
        return if g == G::Trx || has("trx") || has("ring") { if any(&["inverted"]) { mv(up::row, O { g: G::Trx, k: 4, sup: 0.0, ..O0 }, Time::Up, 110.0, BACK, H_ARM) } else { mv(up::trx, O { g: G::Trx, k: 3, ..O0 }, Time::Up, 120.0, BACK, H_ARM) } } else { mv(up::row, O { k: 4, sup: -90.0, ..O0 }, Time::Up, 110.0, BACK, H_ARM) };
    }
    if any(&["row", "bench pull", "gorilla"]) && !has("narrow ") | has("row") {
        let helps = "delt_rear trap_lower biceps brachialis";
        if any(&["renegade"]) {
            return mv(up::row, O { g: G::Db, k: 6, side: 3, sup: 0.0, ..O0 }, Time::Cycle(4.2), 45.0, "lats rhomboids trap_mid abs", "obliques triceps_long biceps");
        }
        if g == G::Landmine {
            let sd = if any(&["meadows", "unilateral"]) { 2 } else { 0 };
            return mv(up::row, O { g: G::Landmine, k: 5, side: sd, sup: 0.0, ..O0 }, Time::Up, 60.0, BACK, helps);
        }
        if any(&["rear delt row"]) {
            return mv(up::row, O { g, k: 11, sup: -90.0, ..O0 }, Time::Up, 60.0, RD, "trap_mid rhomboids biceps");
        }
        if any(&["seated", "long-pulley", "single arm cable row", "iso-lateral", "leverage", "mid row"]) || g == G::Machine {
            let machine = g == G::Machine && !any(&["cable"]);
            if any(&["chest-supported", "chest supported"]) {
                return mv(up::row, O { g: if has("smith") { G::Smith } else { G::Db }, k: 2, inc: 35.0, sup: -90.0, ..O0 }, Time::Up, 70.0, BACK, helps);
            }
            if has("smith") {
                return mv(up::row, O { g: G::Smith, sup, ..O0 }, Time::Up, 60.0, BACK, helps);
            }
            return mv(up::row, O { g: if machine { G::Machine } else if band { G::Band } else { G::Cable }, k: if machine { 8 } else { 3 }, side, inc: if has("high") { 1.0 } else { 0.0 }, w: if any(&["wide"]) { 1.3 } else if any(&["bar grip", "machine"]) { 1.0 } else { 0.45 }, sup: if any(&["bar", "wide"]) && !has("v ") { -90.0 } else { 0.0 }, ..O0 }, Time::Up, 135.0, BACK, helps);
        }
        if matches!(g, G::Cable | G::Band) {
            let k = if any(&["bent"]) { 0 } else if any(&["kneeling"]) { 10 } else { 7 };
            return mv(up::row, O { g, k, side, inc: if has("high") { 1.0 } else { 0.0 }, sup: if k == 0 && !one { -90.0 } else { 0.0 }, w: if one { 1.0 } else { 0.6 }, ..O0 }, Time::Up, if k == 0 { 60.0 } else { 130.0 }, BACK, helps);
        }
        if any(&["upright"]) {
            return mv(up::upright_row, o, Time::Up, 20.0, "delt_side trap_upper", H_ARM);
        }
        if matches!(g, G::Bb | G::Ez | G::Smith) {
            return mv(up::row, O { g, sup, ..O0 }, Time::Up, 60.0, BACK, "delt_rear trap_lower biceps brachialis erectors");
        }
        let single = one || any(&["dumbbell row", "kroc", "heavy row", "single arm"]);
        return if single { mv(up::row, O { g: if g == G::None { G::Db } else { g }, k: 1, side: 2, sup: 0.0, ..O0 }, Time::Up, 290.0, BACK, helps) } else { mv(up::row, O { g: if g == G::None { G::Db } else { g }, sup: 0.0, ..O0 }, Time::Up, 60.0, BACK, helps) };
    }
    if any(&["back extension", "hyperextension", "extensions, back", "hyperextensions", "superman", "lower back ext"]) {
        if has("superman") {
            return mv(fl::back_ext, O { k: 1, ..O0 }, Time::Up, 110.0, "erectors glute_max", "trap_lower biceps_femoris semitendinosus delt_rear");
        }
        let seat = g == G::Machine && !any(&["hyper", "bench"]) || id == 29;
        return mv(fl::back_ext, O { g: G::None, k: if seat { 4 } else { 0 }, heavy, iso, ..O0 }, t(Time::Up), 100.0, "erectors", "glute_max biceps_femoris semitendinosus");
    }

    fallback(&n, &o, muscle)
}

fn ps2(s: S, o: O, main: &'static str, helps: &'static str) -> Spec {
    Spec { act: Act::Pose(s), o, time: if s == S::WallAngel { Time::Up } else { Time::Cycle(3.6) }, yaw: if s == S::WallAngel { 10.0 } else { 70.0 }, main, helps }
}

fn gear(n: &str, equipment: &str) -> G {
    let has = |k: &str| n.contains(k);
    if has("smith") {
        return G::Smith;
    }
    let tbar = ["t bar", "t-bar"].iter().any(|k| n.starts_with(k) || n.contains(&format!(" {k}")));
    if has("landmine") || tbar || has("meadows") {
        return G::Landmine;
    }
    if has("(band)") {
        return G::Band;
    }
    if has("trap bar") || has("hex bar") {
        return G::Trap;
    }
    if has("ez-bar") || has("ez bar") || has("sz-bar") {
        return if equipment == "Cable" { G::Cable } else { G::Ez };
    }
    if has("trx") || (has("ring") && !has("string") && !has("during") && !has("spring") && equipment != "Barbell") && (has("ring ") || has("rings")) {
        return G::Trx;
    }
    match equipment {
        "Barbell" => G::Bb,
        "Dumbbell" => G::Db,
        "Kettlebell" => G::Kb,
        "Plate" => G::Plate,
        "Cable" => G::Cable,
        "Resistance Band" => G::Band,
        "Suspension" => G::Trx,
        "Machine" if has("cable") || has("rope") || has("pushdown") || has("pressdown") => G::Cable,
        "Machine" => G::Machine,
        _ if has("band") && !has("husband") => G::Band,
        _ if has("dumbbell") => G::Db,
        _ if has("kettlebell") => G::Kb,
        _ if has("barbell") => G::Bb,
        _ if has("cable") => G::Cable,
        _ => G::None,
    }
}

fn pushups(n: &str, o: &O, w: f32) -> Spec {
    let any = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    let has = |k: &str| n.contains(k);
    let mut c = O { w: if w < 1.0 { 0.5 } else if w > 1.0 { 1.6 } else { 1.0 }, heavy: o.heavy, g: if o.g == G::Band || o.g == G::Db { o.g } else { G::None }, ..O0 };
    let (mut main, mut helps, mut yaw) = (CH, H_PRESS, 62.0);
    let mut tm = Time::Down;
    c.k = if any(&["handstand"]) {
        (main, helps, yaw) = (SHO, "triceps_long triceps_lateral trap_upper serratus", 55.0);
        8
    } else if has("pike") {
        (main, helps) = (SHO, "triceps_long triceps_lateral serratus");
        7
    } else if has("hindu") {
        tm = Time::Cycle(5.0);
        (main, helps) = ("delt_front pec_mid", "triceps_long erectors");
        12
    } else if any(&["planche"]) {
        (main, helps) = ("delt_front pec_mid", "triceps_long serratus abs");
        14
    } else if any(&["wall"]) {
        yaw = 118.0;
        9
    } else if any(&["knee push", "kneeling push"]) {
        1
    } else if any(&["incline", "hands on ball"]) {
        c.inc = 0.42;
        2
    } else if any(&["decline", "bench feet"]) {
        c.inc = 0.42;
        (main, helps) = (CHU, "pec_mid triceps_long triceps_lateral");
        3
    } else if any(&["clap", "plyo", "explosive"]) {
        tm = Time::Cycle(2.6);
        4
    } else if any(&["archer", "side to side", "typewriter"]) {
        tm = Time::Cycle(5.0);
        5
    } else if any(&["one arm", "one armed", "single"]) {
        c.side = 2;
        6
    } else if any(&["ring", "trx"]) {
        10
    } else if has("spiderman") {
        tm = Time::Cycle(5.0);
        11
    } else if has("scapular") {
        (main, helps) = ("serratus", "trap_mid pec_mid");
        16
    } else if any(&["rotation"]) {
        tm = Time::Cycle(4.5);
        17
    } else if has("dome") {
        c.inc = 0.21;
        2
    } else if has("stability ball") {
        c.inc = 0.50;
        3
    } else if any(&["plank push"]) {
        tm = Time::Cycle(3.6);
        (main, helps) = ("triceps_long triceps_lateral abs", "pec_mid delt_front");
        return mv(fl::plank, O { k: 10, ..O0 }, tm, 60.0, main, helps);
    } else if any(&["tyson"]) {
        c.k = 4;
        0
    } else {
        0
    };
    if c.w < 0.6 || any(&["triceps"]) {
        (main, helps) = (TRI, "pec_mid delt_front");
    }
    mv(up::pushup, c, tm, yaw, main, helps)
}

fn hips(n: &str, o: &O, id: usize, muscle: &str, up_t: Time) -> Option<Spec> {
    let any = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    let has = |k: &str| n.contains(k);
    let g = o.g;
    let iso = o.iso;
    let sd = if o.side == 2 { 2 } else { 1 };
    let h = |k: u8, g: G, sup: f32, yaw: f32, main: &'static str, helps: &'static str| mv(lo::hip, O { g, k, sup, side: sd, iso, ..O0 }, up_t, yaw, main, helps);
    if any(&["leg swing", "leg swings"]) {
        let l = any(&["lateral", "crossbody"]);
        return Some(Spec { time: Time::Cycle(1.8), ..h(if l { 12 } else { 11 }, G::None, 0.0, if l { 10.0 } else { 75.0 }, if l { "adductors glute_med" } else { HAM }, HIPF) });
    }
    if has("reverse hyper") {
        return Some(mv(lo::hip, O { k: 13, ..O0 }, Time::Up, 85.0, "glute_max erectors", HAM));
    }
    if any(&["clamshell", "clamshells"]) {
        return Some(h(4, g, if has("reverse clam") { 2.0 } else { 0.0 }, if sd == 1 { 270.0 } else { 90.0 }, "glute_med", GLU));
    }
    if any(&["hydrant"]) {
        return Some(if has("circle") { Spec { time: Time::Cycle(2.6), ..h(15, g, 0.0, 130.0, "glute_med", GLU) } } else { h(5, g, 0.0, 130.0, "glute_med", "glute_max tfl") });
    }
    if any(&["copenhagen"]) {
        return Some(h(16, G::None, 0.0, 270.0, ADD, "obliques glute_med"));
    }
    if any(&["abduction", "lateral leg raise"]) && !has("stretch") {
        if any(&["seated", "machine"]) || id == 158 {
            return Some(mv(lo::hip, O { g: if g == G::Band { g } else { G::Machine }, k: 6, ..O0 }, Time::Up, 10.0, "glute_med", "tfl glute_max"));
        }
        if has("quadruped") {
            return Some(h(5, g, 0.0, 130.0, "glute_med", "glute_max tfl"));
        }
        if any(&["standing"]) {
            return Some(h(2, g, 0.0, 10.0, GM, GLU));
        }
        return Some(h(3, g, 0.0, 270.0, GM, GLU));
    }
    if any(&["single-leg side glute"]) {
        return Some(h(3, g, 2.0, 270.0, GM, GLU));
    }
    if has("adduction") {
        if any(&["seated", "machine"]) || id == 159 {
            return Some(mv(lo::hip, O { g: G::Machine, k: 7, ..O0 }, Time::Up, 10.0, ADD, ""));
        }
        if has("lying") {
            return Some(h(9, G::None, 0.0, 90.0, ADD, ""));
        }
        return Some(h(8, if g == G::None { G::Cable } else { g }, 0.0, 10.0, ADD, GM));
    }
    if any(&["side kick"]) && !has("breathing") {
        return Some(h(3, G::None, 2.0, 270.0, GM, "obliques"));
    }
    if any(&["kickback", "kickbacks", "rear kick", "donkey kick", "glute extension", "hip pulses"]) && !has("tricep") {
        if any(&["prone"]) {
            return Some(h(10, g, 2.0, 80.0, GLU, HAM));
        }
        if id == 139 || id == 1343 {
            return Some(h(18, G::Machine, 0.0, 70.0, GLU, HAM));
        }
        if matches!(g, G::Cable | G::Machine) || has("standing") {
            return Some(h(0, G::Cable, 0.0, 70.0, GLU, HAM));
        }
        return Some(h(1, g, 0.0, 75.0, GLU, HAM));
    }
    if any(&["leg raises, standing"]) {
        return Some(h(14, G::None, 2.0, 60.0, HIPF, "tfl"));
    }
    if any(&["hip raise, lying"]) {
        return Some(mv(lo::bridge, O0, Time::Up, 75.0, GLU, HAM));
    }
    if any(&["hip circle"]) {
        return Some(Spec { time: Time::Cycle(2.6), ..h(15, G::None, 0.0, 130.0, "glute_med", GLU) });
    }
    if any(&["bridge", "hip thrust", "frog pump", "glute drive", "hip raise"]) && !any(&["thoracic", "walking bridge", "back bridge", "pilates"]) {
        let k = if any(&["hip thrust"]) && !has("floor") { 1 } else if any(&["frog"]) { 3 } else if has("stability ball") { 2 } else if has("dome") { 4 } else { 0 };
        let single = any(&["single leg", "single-leg", "unilateral"]);
        let g2 = if g == G::Machine { G::Machine } else { g };
        return Some(mv(lo::bridge, O { g: g2, k, side: if single { 1 } else { 0 }, iso, sup: if has("press") { 4.0 } else { 0.0 }, w: o.w, ..O0 }, up_t, 72.0, GLU, if k == 3 { "adductors glute_med" } else { "biceps_femoris semitendinosus abs" }));
    }
    let _ = muscle;
    None
}

fn legs_main(n: &str, o: &O, id: usize) -> Option<Spec> {
    let any = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    let has = |k: &str| n.contains(k);
    let g = o.g;
    let iso = o.iso;
    let t = if iso { Time::Hold } else { Time::Down };
    let single = any(&["single leg", "single-leg", "one leg"]);
    let sd = if o.side == 2 { 2 } else { 1 };
    // how the weight is carried
    let carry = if any(&["zercher"]) {
        5.0
    } else if any(&["front squat", "front rack"]) {
        2.0
    } else if any(&["goblet"]) {
        3.0
    } else if has("overhead") {
        4.0
    } else if any(&["prisoner"]) {
        8.0
    } else if matches!(g, G::Bb | G::Smith | G::Ez | G::Machine) {
        1.0
    } else if g == G::Kb {
        3.0
    } else if g == G::Db {
        0.0
    } else {
        6.0
    };
    if any(&["leg press", "leg presses"]) {
        return Some(mv(lo::legs, O { g: G::Machine, k: if has("horizontal") { 9 } else { 0 }, side: if single { 1 } else { 0 }, w: if any(&["wide"]) { 1.4 } else if any(&["close", "narrow"]) { 0.5 } else { 1.0 }, inc: if has("high") { 2.0 } else { 0.0 }, ..O0 }, Time::Up, 65.0, if any(&["wide", "high"]) { "glute_max rectus_femoris vastus_lateralis vastus_medialis adductors" } else { QUAD }, "glute_max adductors biceps_femoris semitendinosus"));
    }
    if any(&["step up", "step-up", "step ups", "step-ups", "stepup"]) {
        return Some(mv(lo::step_up, O { g, k: if has("dome") { 2 } else if has("balance") { 1 } else { 0 }, side: 1, sup: if g == G::Kb { 3.0 } else { 0.0 }, ..O0 }, Time::Cycle(3.6), 60.0, QG, "biceps_femoris semitendinosus calf_gastroc"));
    }
    if any(&["good morning"]) && !any(&["pancake"]) {
        return Some(mv(lo::hinge, O { g, k: 5, ..O0 }, Time::Down, 75.0, "biceps_femoris semitendinosus erectors", GLU));
    }
    if any(&["pull through", "pull-through"]) && !has("bear") {
        return Some(mv(lo::hinge, O { g: if g == G::Band { g } else { G::Cable }, k: 7, ..O0 }, Time::Down, 75.0, HG, "erectors adductors"));
    }
    if has("jefferson") {
        return Some(mv(lo::hinge, O { g, k: 10, ..O0 }, Time::Down, 80.0, "erectors", HAM));
    }
    if any(&["deadlift", "deadlifts", "rdl", "rack pull"]) {
        let stiff = any(&["romanian", "stiff", "straight leg", "rdl"]);
        let k = if single { 3 } else if any(&["kickstand"]) { 4 } else if has("sumo") { 2 } else if g == G::Trap { 6 } else if any(&["deficit"]) { 9 } else if has("rack") { 8 } else if stiff { 1 } else { 0 };
        let g2 = if g == G::None && !single { G::Bb } else { g };
        return Some(mv(lo::hinge, O { g: g2, k, side: if k == 3 || k == 4 { 1 } else { 0 }, inc: if any(&["one-arm", "one arm"]) { 1.0 } else { 0.0 }, sup: if g == G::Kb && k == 0 { 9.0 } else { 0.0 }, iso, ..O0 }, t, if k == 2 { 35.0 } else { 70.0 }, if k == 6 { "glute_max rectus_femoris vastus_lateralis vastus_medialis" } else if k == 2 { "glute_max adductors" } else { HG }, if stiff || k == 3 { "erectors adductors lats forearm_flexors glute_med" } else { "erectors rectus_femoris vastus_lateralis vastus_medialis trap_mid lats forearm_flexors" }));
    }
    if any(&["curtsy"]) {
        return Some(mv(lo::side_lunge, O { g, k: 1, side: 1, ..O0 }, Time::Down, 15.0, "glute_max glute_med rectus_femoris vastus_lateralis vastus_medialis", ADD));
    }
    if any(&["lateral lunge", "side lunge", "lateral squat"]) {
        return Some(mv(lo::side_lunge, O { g, k: 0, side: 1, sup: if g == G::Bb { 1.0 } else { 0.0 }, ..O0 }, Time::Down, 10.0, QG, "adductors glute_med"));
    }
    if any(&["bulgarian", "rear-foot"]) && !has("stretch") {
        return Some(mv(lo::lunge, O { g: if g == G::Trx { G::None } else { g }, k: if g == G::Trx { 6 } else { 4 }, side: sd, sup: if g == G::Kb { 0.0 } else if carry == 6.0 { 0.0 } else { carry }, ..O0 }, Time::Down, 60.0, QG, "adductors biceps_femoris semitendinosus glute_med"));
    }
    if any(&["lunge", "lunges", "split squat", "split squats"]) && !any(&["stretch", "flow", "low lunge", "twist", "pulse"]) {
        if g == G::Trx {
            return Some(mv(lo::trx_lunge, O0, Time::Down, 55.0, QG, "biceps_femoris semitendinosus calf_gastroc"));
        }
        let k = if any(&["jump", "plyo"]) { 5 } else if has("walking") { 3 } else if any(&["reverse", "step back", "back lunge"]) { 2 } else if any(&["split"]) { 0 } else { 1 };
        let tm = match k {
            5 => Time::Cycle(2.4),
            3 => Time::Cycle(3.4),
            _ => t,
        };
        let s = if carry == 6.0 || (g == G::Kb && !has("goblet")) { if has("offset") { 2.0 } else { 0.0 } } else { carry };
        return Some(mv(lo::lunge, O { g, k, side: if k == 3 || k == 5 { 0 } else { sd }, sup: s, iso, inc: if has("press") { 2.0 } else { 0.0 }, ..O0 }, tm, 60.0, QG, "adductors biceps_femoris semitendinosus calf_gastroc glute_med"));
    }
    if any(&["squat row"]) {
        return Some(mv(up::row, O { g: G::Cable, k: 7, sup: 0.0, w: 0.6, ..O0 }, Time::Up, 120.0, "lats rhomboids trap_mid rectus_femoris vastus_lateralis vastus_medialis glute_max", H_ARM));
    }
    if any(&["squat", "squats", "wall sit"]) && !any(&["thrust", "squat sky", "crab"]) {
        if any(&["jump squat"]) {
            return Some(mv(lo::squat, O { g, k: 7, ..O0 }, Time::Cycle(2.2), 55.0, QG, CALF));
        }
        if any(&["pistol", "shrimp", "single-leg box"]) {
            return Some(mv(lo::pistol, O { g: if g == G::Trx { G::None } else { g }, k: if g == G::Trx { 4 } else if has("assisted") { 3 } else if has("shrimp") { 1 } else if has("box") { 2 } else { 0 }, side: sd, ..O0 }, Time::Down, 55.0, QG, "glute_med adductors biceps_femoris semitendinosus"));
        }
        if has("sissy") {
            return Some(mv(lo::squat, O { k: 6, heavy: o.heavy, ..O0 }, Time::Down, 80.0, QUAD, ABS));
        }
        if any(&["wall"]) {
            return Some(mv(lo::squat, O { k: if has("ball") { 12 } else { 1 }, iso: !has("ball"), ..O0 }, if has("ball") { Time::Down } else { Time::Hold }, 75.0, QUAD, GLU));
        }
        if any(&["hack", "pendulum", "belt", "v-squat"]) || (g == G::Machine) {
            if any(&["belt"]) {
                return Some(mv(lo::squat, O { k: 5, ..O0 }, Time::Down, 50.0, QG, ADD));
            }
            if g == G::Bb {
                return Some(mv(lo::squat, O { g, k: 8, sup: 1.0, ..O0 }, Time::Down, 60.0, QUAD, GLU));
            }
            return Some(mv(lo::squat, O { g: G::Machine, k: 4, ..O0 }, Time::Down, 68.0, QG, ADD));
        }
        let k = if g == G::Smith { 3 } else if any(&["box squat"]) { 2 } else if g == G::Trx { 10 } else if has("dome") { 14 } else if has("pulse") { 11 } else { 0 };
        let s = if has("sumo") && matches!(g, G::Db | G::Kb) { 9.0 } else if g == G::Kb && any(&["double", "front"]) { 2.0 } else if has("custom") && carry == 6.0 { 6.0 } else { carry };
        let sumo = any(&["sumo", "wide"]);
        let tm = if iso { Time::Hold } else if k == 11 { Time::Cycle(1.3) } else { Time::Down };
        return Some(mv(lo::squat, O { g: if g == G::Trx { G::None } else { g }, k, sup: s, w: if sumo { 1.4 } else { 1.0 }, inc: if any(&["full", "deep"]) { 1.0 } else { 0.0 }, side: if any(&["one arm"]) { 2 } else { 0 }, iso, ..O0 }, tm, if sumo { 20.0 } else { 45.0 }, if sumo { "rectus_femoris vastus_lateralis vastus_medialis glute_max adductors" } else { QG }, if sumo { "biceps_femoris semitendinosus erectors" } else { H_SQ }));
    }
    let _ = id;
    None
}

fn core(n: &str, o: &O, id: usize) -> Option<Spec> {
    let any = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    let has = |k: &str| n.contains(k);
    let g = o.g;
    let iso = o.iso;
    let t = if iso { Time::Hold } else { Time::Up };
    let lc = |k: u8, sup: f32, tm: Time, main: &'static str, helps: &'static str| Some(mv(fl::leg_core, O { k, sup, iso, ..O0 }, tm, 78.0, main, helps));
    let pl = |k: u8, c: O, tm: Time, yaw: f32, main: &'static str, helps: &'static str| Some(mv(fl::plank, O { k, iso, ..c }, tm, yaw, main, helps));
    if any(&["russian twist", "ball twist"]) {
        return Some(mv(fl::twist, O { g, k: 0, ..O0 }, Time::Cycle(2.8), 25.0, OBL, "abs rectus_femoris"));
    }
    if any(&["pallof", "palloff"]) {
        return Some(mv(fl::twist, O { g: if g == G::Band { g } else { G::Cable }, k: 3, sup: 0.0, ..O0 }, Time::Up, 30.0, "obliques abs", "delt_front"));
    }
    if any(&["wood", "cable twist", "trunk rotation"]) {
        return Some(mv(fl::twist, O { g: G::Cable, k: if has("down to up") { 2 } else if any(&["trunk"]) { 4 } else { 1 }, sup: 0.0, ..O0 }, Time::Up, 15.0, OBL, "abs serratus"));
    }
    if any(&["landmine 180", "landmine rotation"]) {
        return Some(mv(fl::twist, O { g: G::Landmine, k: 5, sup: 0.0, ..O0 }, Time::Cycle(3.4), 20.0, OBL, "abs delt_front"));
    }
    if any(&["torso rotation", "rotary torso"]) && g == G::Machine {
        return Some(mv(fl::twist, O { g: G::Machine, k: 6, ..O0 }, Time::Cycle(4.0), 20.0, OBL, ABS));
    }
    if any(&["torso twist", "core rotation", "spine twist"]) {
        return Some(mv(fl::twist, O { g: G::None, k: 4, sup: 0.0, ..O0 }, Time::Cycle(3.4), 15.0, OBL, ERE));
    }
    if any(&["side bend", "standing side crunch", "upper external oblique", "suitcase crunch"]) && !has("pilates") {
        return Some(mv(fl::twist, O { g, k: if id == 1614 { 8 } else { 7 }, side: if g == G::None { 0 } else { 2 }, sup: if any(&["flow", "standing side bend"]) { 2.0 } else { 0.0 }, ..O0 }, if g == G::None && id != 1614 { Time::Cycle(4.0) } else { Time::Down }, 10.0, OBL, "erectors abs"));
    }
    if any(&["wheel", "rollout", "roll out"]) && !has("leg wheel") {
        return pl(13, O { g: if matches!(g, G::Bb | G::Trx) { g } else { G::None }, ..O0 }, Time::Down, 80.0, ABS, "lats obliques serratus");
    }
    // hanging
    if any(&["hanging", "toes to bar", "captain", "parallel bars", "leg raises pull up", "knee raise"]) && !has("lying") {
        let k = if any(&["captain", "parallel"]) { if has("leg raise") { 4 } else { 3 } } else if has("toes to bar") { 2 } else if any(&["l-sit"]) { 8 } else if has("tuck") { 6 } else if any(&["pike", "leg raise", "leg raises"]) { if has("hip lift") { 2 } else { 1 } } else { 0 };
        return Some(mv(fl::hang_core, O { g: if any(&["rings"]) { G::Trx } else { G::None }, k, iso: iso || k == 8, ..O0 }, if iso || k == 8 { Time::Hold } else { Time::Up }, 55.0, ABS, "obliques rectus_femoris forearm_flexors"));
    }
    if any(&["l-sit", "l sit"]) {
        if has("pull") {
            return Some(mv(up::pullup, O { k: 8, sup: -90.0, ..O0 }, Time::Up, 80.0, "lats abs", "biceps rectus_femoris"));
        }
        return Some(mv(fl::hang_core, O { g: if g == G::Trx { g } else { G::None }, k: 5, sup: if has("tuck") { 5.0 } else if has("straddle") { 4.0 } else { 0.0 }, ..O0 }, Time::Hold, 70.0, "abs rectus_femoris", "triceps_long serratus"));
    }
    if any(&["mountain climber"]) {
        return pl(4, O0, Time::Cycle(1.2), 65.0, CORE, "rectus_femoris delt_front");
    }
    if any(&["plank jack"]) {
        return pl(5, O0, Time::Cycle(1.8), 40.0, ABS, "glute_med delt_front");
    }
    if any(&["inchworm"]) {
        return pl(14, O0, Time::Cycle(6.0), 75.0, "abs biceps_femoris semitendinosus", "delt_front erectors");
    }
    if any(&["squat thrust"]) {
        return pl(20, O0, Time::Cycle(2.0), 65.0, FULL, "abs delt_front");
    }
    if any(&["bird dog"]) {
        return pl(7, O { side: if iso { 1 } else { 0 }, ..O0 }, if iso { Time::Hold } else { Time::Cycle(5.0) }, 70.0, "erectors glute_max", "abs delt_rear");
    }
    if any(&["bear plank", "bear crawl"]) {
        return if has("crawl") { Some(mv(fl::crawl, O0, Time::Cycle(1.8), 55.0, "abs delt_front", "rectus_femoris triceps_long")) } else { pl(6, O0, Time::Hold, 60.0, ABS, "rectus_femoris delt_front") };
    }
    if any(&["side plank", "dynamic side"]) {
        let lift = any(&["leg lift"]);
        return pl(if lift { 11 } else if has("dynamic") { 19 } else { 2 }, O { g: if g == G::Trx { g } else { G::None }, side: if has("right") { 2 } else { 1 }, sup: if g == G::Trx { 0.0 } else { 0.0 }, ..O0 }, if lift && !iso || has("dynamic") { Time::Up } else { Time::Hold }, if has("right") { 90.0 } else { 270.0 }, if lift { "obliques glute_med" } else { OBL }, "abs delt_side");
    }
    if any(&["reverse plank", "reverse tabletop", "leg pull back", "back bridge"]) {
        return pl(3, O { sup: if has("tabletop") { 5.0 } else { 0.0 }, inc: if has("pilates") { 1.0 } else { 0.0 }, ..O0 }, if has("pilates") { Time::Cycle(4.0) } else { Time::Hold }, 70.0, "glute_max erectors", "triceps_long delt_rear biceps_femoris semitendinosus");
    }
    if any(&["jack knife", "jackknife", "knee tuck", "ball pike", "cocoon"]) && !any(&["seated", "downward"]) {
        if has("jackknife sit") {
            return lc(6, 0.0, Time::Up, ABS, HIPF);
        }
        if any(&["cocoon"]) {
            return lc(9, 0.0, Time::Up, ABS, HIPF);
        }
        let k = if g == G::Trx { 12 } else { 16 };
        return pl(k, O { g, sup: if has("pike") { 2.0 } else { 0.0 }, ..O0 }, Time::Up, 78.0, ABS, "rectus_femoris delt_front serratus");
    }
    if any(&["plank", "spiderman", "body saw", "trx obliques", "cross climber"]) {
        if any(&["spiderman", "elbow", "oblique"]) {
            return pl(9, O0, Time::Cycle(3.0), 45.0, CORE, "delt_front rectus_femoris");
        }
        if any(&["reach", "floor touch", "single-arm"]) {
            return pl(8, O { inc: 0.0, ..O0 }, Time::Cycle(3.4), 45.0, CORE, "delt_front glute_max");
        }
        if any(&["leg lift", "leg pull front"]) {
            return pl(18, O0, Time::Cycle(3.4), 70.0, "abs glute_max", "delt_front");
        }
        let high = any(&["high", "ring", "dome"]);
        let c = O { g: if g == G::Trx { g } else { G::None }, inc: if has("dome") { 0.21 } else if has("incline") { 0.42 } else { 0.0 }, sup: if has("dome") { 6.0 } else if any(&["decline"]) || g == G::Trx { 3.0 } else { 0.0 }, ..O0 };
        return pl(if high || c.inc > 0.0 { 1 } else if c.sup == 3.0 { 17 } else { 0 }, O { inc: if c.sup == 3.0 { 0.40 } else { c.inc }, ..c }, Time::Hold, 70.0, ABS, "obliques delt_front serratus");
    }
    // lying leg work
    if any(&["ab scissor", "scissor", "scissors"]) {
        return lc(4, 0.0, Time::Cycle(1.8), ABS, HIPF);
    }
    if any(&["flutter"]) {
        return lc(3, 0.0, Time::Cycle(2.4), ABS, HIPF);
    }
    if any(&["bicycle", "elbow to knee", "booklet"]) {
        return lc(2, 0.0, Time::Cycle(2.0), CORE, HIPF);
    }
    if any(&["dead bug", "deadbug"]) {
        return lc(7, 0.0, if iso { Time::Hold } else { Time::Cycle(4.4) }, ABS, "obliques rectus_femoris");
    }
    if any(&["dragon flag", "dragonfly"]) {
        return lc(12, 0.0, Time::Down, ABS, "lats obliques erectors");
    }
    if any(&["hollow rock"]) {
        return Some(mv(fl::leg_core, O { k: 8, inc: 1.0, ..O0 }, Time::Cycle(1.6), 78.0, ABS, HIPF));
    }
    if any(&["hollow"]) {
        return lc(8, 0.0, Time::Hold, ABS, HIPF);
    }
    if any(&["windshield", "hip crossover", "iron cross"]) {
        return Some(mv(fl::leg_core, O { k: 5, sup: if has("bent") || has("hip crossover") { 5.0 } else { 0.0 }, ..O0 }, Time::Cycle(4.0), 20.0, OBL, ABS));
    }
    if any(&["v up", "v ups", "v-up", "vpushup", "v-sits", "jack knife"]) {
        return lc(6, 0.0, Time::Up, ABS, HIPF);
    }
    if any(&["toe touch"]) {
        return lc(10, 0.0, Time::Up, ABS, "");
    }
    if any(&["heel tap", "heel touch"]) {
        return lc(11, 0.0, Time::Cycle(2.2), OBL, ABS);
    }
    if any(&["toe taps"]) {
        return lc(18, 0.0, Time::Cycle(3.4), ABS, HIPF);
    }
    if any(&["leg pull-in", "seated knee tuck"]) {
        return lc(16, 0.0, Time::Up, ABS, HIPF);
    }
    if any(&["reverse crunch"]) {
        return lc(1, 0.0, Time::Up, ABS, OBL);
    }
    if any(&["lying knee raise"]) {
        return lc(9, 0.0, Time::Up, ABS, HIPF);
    }
    if any(&["leg raise", "leg raises"]) {
        return lc(0, 0.0, Time::Up, ABS, HIPF);
    }
    if any(&["six inch"]) {
        return lc(17, 0.0, Time::Hold, ABS, HIPF);
    }
    if any(&["roll over", "roll-over"]) {
        return lc(15, 5.0, Time::Up, ABS, ERE);
    }
    // curl-ups
    if any(&["sit up", "sit-up", "sit ups", "sit-ups", "situp"]) {
        return Some(mv(fl::crunch, O { g: if o.heavy { G::Plate } else { G::None }, k: 1, sup: if has("butterfly") { 5.0 } else { 7.0 }, ..O0 }, Time::Up, 78.0, ABS, "obliques rectus_femoris"));
    }
    if any(&["crunch", "crunches"]) {
        let w = if o.heavy { G::Plate } else if matches!(g, G::Db | G::Kb) { g } else { G::None };
        let (k, gg, inc, sp) = if any(&["machine", "machine seated"]) || (g == G::Machine) {
            (6, G::Machine, 0.0, 0.0)
        } else if g == G::Cable {
            (5, G::Cable, 0.0, 0.0)
        } else if any(&["decline", "roman"]) {
            (2, w, 0.0, 1.0)
        } else if any(&["legs up", "raised legs", "wall crunch"]) {
            (3, w, 0.0, 0.0)
        } else if any(&["oblique", "cross-body"]) {
            (4, w, 0.0, 0.0)
        } else if any(&["side crunch"]) {
            (9, w, 0.0, 0.0)
        } else if has("dome") {
            (7, w, 1.0, 0.0)
        } else if has("incline") {
            (2, w, 0.0, 1.0)
        } else {
            (0, w, 0.0, 0.0)
        };
        return Some(mv(fl::crunch, O { g: gg, k, inc, sup: sp, side: if k == 4 { 3 } else { 0 }, ..O0 }, if k == 4 { Time::Cycle(4.0) } else { Time::Up }, if k == 6 || k == 5 { 70.0 } else { 78.0 }, if matches!(k, 4 | 9) { OBL } else { ABS }, if matches!(k, 4 | 9) { ABS } else { OBL }));
    }
    let _ = t;
    None
}

fn cardio(n: &str, o: &O, id: usize) -> Option<Spec> {
    let any = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    let has = |k: &str| n.contains(k);
    const LEGS: &str = "rectus_femoris vastus_lateralis vastus_medialis glute_max";
    const RUN: &str = "rectus_femoris glute_max calf_gastroc";
    let ca = |k: u8, c: f32, yaw: f32, main: &'static str, helps: &'static str| Some(mv(fl::cardio, O { k, ..O0 }, Time::Cycle(c), yaw, main, helps));
    let ga = |k: u8, g: G, c: f32, main: &'static str, helps: &'static str| Some(mv(fl::gait, O { g, k, ..O0 }, Time::Cycle(c), 62.0, main, helps));
    let ju = |k: u8, c: f32, yaw: f32, main: &'static str, helps: &'static str| Some(mv(fl::jump, O { k, ..O0 }, Time::Cycle(c), yaw, main, helps));
    if any(&["burpee", "burpees"]) {
        return ju(if any(&["no push"]) { 12 } else { 2 }, 4.0, 65.0, "rectus_femoris glute_max pec_mid", "delt_front triceps_long abs calf_gastroc");
    }
    if any(&["jumping jack", "step jack"]) {
        return ju(if has("step") { 5 } else { 0 }, 1.2, 10.0, "delt_side glute_med", "calf_gastroc adductors");
    }
    if any(&["jump rope", "skipping"]) {
        return ju(1, 0.62, 30.0, CALF, "rectus_femoris delt_side forearm_flexors");
    }
    if any(&["pogo"]) {
        return ju(6, 0.6, 50.0, CALF, "tibialis");
    }
    if any(&["box jump"]) {
        return ju(if has("lateral") { 10 } else { 3 }, 3.0, if has("lateral") { 10.0 } else { 70.0 }, LEGS, CALF);
    }
    if any(&["broad jump", "approach jump"]) {
        return ju(4, 2.8, 75.0, LEGS, "calf_gastroc biceps_femoris semitendinosus");
    }
    if any(&["countermovement"]) {
        return Some(mv(lo::squat, O { k: 7, ..O0 }, Time::Cycle(2.4), 55.0, LEGS, CALF));
    }
    if any(&["frog jump"]) {
        return ju(7, 2.4, 45.0, LEGS, "adductors calf_gastroc");
    }
    if any(&["high knee jumps"]) {
        return ju(8, 2.2, 50.0, LEGS, "abs calf_gastroc");
    }
    if any(&["high knee skip"]) {
        return ga(6, G::None, 1.1, RUN, "abs");
    }
    if any(&["high knees"]) {
        return ga(if has("marching") { 5 } else { 3 }, G::None, if has("marching") { 1.6 } else { 0.8 }, "rectus_femoris abs", "calf_gastroc glute_max");
    }
    if any(&["march"]) {
        return ga(5, G::None, 1.5, "rectus_femoris abs", "calf_gastroc glute_max");
    }
    if any(&["heel flick"]) {
        return ga(4, G::None, 0.78, HAM, CALF);
    }
    if any(&["recumbent"]) {
        return ca(1, 1.1, 75.0, LEGS, "biceps_femoris semitendinosus calf_gastroc");
    }
    if any(&["air bike"]) {
        return ca(2, 0.95, 65.0, LEGS, "delt_front triceps_long lats calf_gastroc");
    }
    if any(&["spinning", "cycling", "bike"]) {
        return ca(0, 0.9, 70.0, LEGS, "biceps_femoris semitendinosus calf_gastroc");
    }
    if any(&["rowing machine"]) {
        return ca(3, 2.6, 75.0, "lats rhomboids rectus_femoris vastus_lateralis vastus_medialis glute_max", "biceps erectors biceps_femoris semitendinosus");
    }
    if any(&["elliptical"]) {
        return ca(4, 1.3, 65.0, LEGS, "delt_front lats calf_gastroc");
    }
    if any(&["ski machine", "skierg"]) {
        return ca(5, 1.9, 65.0, "lats triceps_long abs", "delt_rear glute_max erectors");
    }
    if any(&["stair", "climbmill"]) {
        return ga(9, G::Machine, 1.5, LEGS, "calf_gastroc biceps_femoris semitendinosus");
    }
    if any(&["retro"]) {
        return ga(7, G::Machine, 1.3, "vastus_medialis vastus_lateralis rectus_femoris", CALF);
    }
    if any(&["treadmill walk", "incline treadmill"]) {
        return Some(mv(fl::gait, O { g: G::Machine, inc: 7.0, ..O0 }, Time::Cycle(1.15), 65.0, "glute_max calf_gastroc", HAM));
    }
    if any(&["treadmill"]) {
        return ga(1, G::Machine, 0.74, RUN, HAM);
    }
    if any(&["sprint", "interval"]) {
        return ga(2, G::None, 0.6, "glute_max rectus_femoris biceps_femoris semitendinosus", "calf_gastroc abs");
    }
    if any(&["running", "jogging"]) && !has("stretch") {
        return ga(1, G::None, if has("jog") || has("zone") { 0.82 } else { 0.72 }, RUN, HAM);
    }
    if any(&["kickboard", "kick with board"]) {
        return ca(16, 1.4, 70.0, "glute_max rectus_femoris", "biceps_femoris semitendinosus calf_gastroc");
    }
    if any(&["swim", "stroke-and-roll"]) {
        return ca(6, 2.2, 65.0, "lats delt_front", "pec_mid triceps_long glute_max abs");
    }
    if any(&["walking", "walk"]) && !any(&["lunge", "farmer", "band", "bear", "elephant", "bridge", "treadmill"]) || n == "hiking" {
        return ga(0, G::None, if has("heel") { 2.0 } else { 1.12 }, "calf_gastroc glute_max", "rectus_femoris biceps_femoris semitendinosus");
    }
    if n == "skating" {
        return ca(7, 2.2, 20.0, "glute_max glute_med vastus_lateralis", "adductors rectus_femoris");
    }
    if n == "skiing" {
        return ca(8, 2.0, 60.0, "triceps_long lats rectus_femoris vastus_lateralis", "abs glute_max");
    }
    if n == "snowboarding" {
        return ca(9, 3.0, 60.0, LEGS, "obliques calf_soleus");
    }
    if n == "climbing" {
        return ca(14, 3.0, 160.0, "lats forearm_flexors biceps", "rectus_femoris glute_max trap_mid");
    }
    if any(&["rope climb"]) {
        return ca(13, 2.6, 150.0, "lats biceps forearm_flexors", "abs brachialis");
    }
    if any(&["battle rope"]) {
        return Some(mv(fl::cardio, O { k: 10, sup: if has("double") { 2.0 } else { 0.0 }, ..O0 }, Time::Cycle(1.2), 40.0, "delt_front delt_side", "abs forearm_flexors rectus_femoris lats"));
    }
    if any(&["sled push"]) {
        return ca(11, 1.2, 70.0, LEGS, "calf_gastroc delt_front triceps_long");
    }
    if any(&["sled row"]) {
        return ca(17, 2.2, 70.0, BACK, "biceps rectus_femoris");
    }
    if any(&["boxing", "punches", "bag training"]) {
        return Some(mv(up::chest_machine, O { g: G::None, k: 3, ..O0 }, Time::Cycle(1.2), 30.0, "delt_front pec_mid", "triceps_long triceps_lateral obliques serratus"));
    }
    let _ = (o, id);
    None
}

fn stretch(n: &str, id: usize, o: &O) -> Option<Spec> {
    let any = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    let has = |k: &str| n.contains(k);
    let sd = if o.side == 2 { 2 } else { 1 };
    let band = o.g == G::Band;
    let p = |s: S, k: u8, side: u8, yaw: f32, main: &'static str| Some(ps(s, O { k, side, g: if band { G::Band } else { G::None }, ..O0 }, yaw, "", main));
    let hold = |s: S, yaw: f32, main: &'static str, helps: &'static str| Some(Spec { time: Time::Hold, ..ps(s, O { side: 1, ..O0 }, yaw, main, helps) });
    // neck
    if any(&["neck", "levator", "chin tuck", "head turns", "head tilts"]) && !any(&["curl", "extension", "flexion", "behind", "pull", "press", "lat "]) {
        if any(&["circle", "cars", "half circles"]) {
            return Some(ps2n(S::NeckCircle, O { sup: if has("counter") { -1.0 } else { 1.0 }, k: u8::from(has("half")), ..O0 }));
        }
        if has("chin tuck") {
            return p(S::ChinTuck, 0, 0, 80.0, "neck");
        }
        if any(&["head turns"]) {
            return Some(ps2n(S::NeckTurn, O0));
        }
        if any(&["head tilts"]) {
            return Some(ps2n(S::NeckSide, O0));
        }
        if has("levator") {
            return p(S::NeckNod, 3, sd, 150.0, "trap_upper neck");
        }
        if has("front neck") {
            return p(S::NeckNod, 2, 0, 80.0, "neck");
        }
        if has("back neck") {
            return p(S::NeckNod, 1, 0, 110.0, "trap_upper");
        }
        return p(S::NeckSide, 0, if has("side") || o.side != 0 { sd } else { sd }, 150.0, "trap_upper neck");
    }
    // yoga and named positions
    if any(&["downward", "down dog"]) {
        return if has("pedal") {
            Some(Spec { time: Time::Cycle(2.6), ..ps(S::DogPedal, O0, 75.0, "", "calf_gastroc biceps_femoris semitendinosus lats") })
        } else if any(&["three-legged"]) {
            p(S::DogLeg, 0, 1, 75.0, "biceps_femoris semitendinosus calf_gastroc lats")
        } else if any(&["knee tuck", "knee drive"]) {
            Some(Spec { time: Time::Up, ..ps(S::DogLeg, O { k: 1, side: 1, ..O0 }, 75.0, ABS, "delt_front rectus_femoris") })
        } else if has("to plank") {
            Some(mv(fl::plank, O { k: 14, sup: 2.0, ..O0 }, Time::Cycle(5.0), 75.0, "abs delt_front", HAM))
        } else if has("upward") {
            Some(mv(up::pushup, O { k: 12, ..O0 }, Time::Cycle(5.5), 75.0, "delt_front erectors", "triceps_long biceps_femoris semitendinosus"))
        } else if has("low lunge") {
            p(S::LowLunge, 1, 1, 70.0, "rectus_femoris glute_max")
        } else {
            p(S::DownDog, 0, 0, 75.0, "biceps_femoris semitendinosus calf_gastroc lats")
        };
    }
    if has("dolphin") {
        return Some(Spec { time: Time::Hold, ..ps(S::DownDog, O0, 75.0, "delt_front serratus", "biceps_femoris semitendinosus lats") });
    }
    if any(&["child"]) {
        return p(S::Child, 0, 0, 70.0, "lats erectors");
    }
    if any(&["cobra", "upward-facing"]) {
        return p(S::Cobra, u8::from(has("upward")), 0, 75.0, "abs rectus_femoris");
    }
    if has("sphinx") {
        return p(S::Sphinx, 0, 0, 75.0, "abs");
    }
    if any(&["cat-cow", "cat stretch", "cat plank", "cat"]) && !any(&["cat grip", "education", "locat", "cate"]) {
        return Some(Spec { time: Time::Cycle(5.0), ..ps(S::CatCow, O0, 80.0, "", "erectors abs") });
    }
    if has("camel") {
        return p(S::Camel, 0, 0, 75.0, "abs rectus_femoris pec_mid");
    }
    if any(&["mountain pose"]) {
        return p(S::Mountain, 0, 0, 15.0, "calf_soleus abs");
    }
    if any(&["forward fold", "pyramid pose", "roll down", "wide-legged", "standing pancake", "elephant"]) {
        if any(&["seated", "pancake good"]) && !has("standing") {
            return p(S::FoldSit, 0, 0, 75.0, "biceps_femoris semitendinosus erectors");
        }
        if any(&["wide", "pancake"]) {
            return p(S::WideFold, 0, 0, 40.0, "adductors biceps_femoris semitendinosus");
        }
        if has("half lift") {
            return Some(Spec { time: Time::Cycle(4.5), ..ps(S::FoldHalf, O0, 75.0, "", "biceps_femoris semitendinosus erectors") });
        }
        return p(S::FoldStand, 0, 0, 75.0, "biceps_femoris semitendinosus calf_gastroc erectors");
    }
    if any(&["sit & reach", "spine stretch", "head-to-knee", "pilates saw", "seated pancake", "straddle stretch", "runners"]) && !has("lunge") {
        if any(&["head-to-knee"]) {
            return p(S::FoldSit, 1, 1, 60.0, "biceps_femoris semitendinosus erectors");
        }
        if any(&["straddle", "pancake", "saw", "spine"]) {
            return p(S::Straddle, 0, 0, 25.0, "adductors biceps_femoris semitendinosus");
        }
        return p(S::FoldSit, 0, 0, 75.0, "biceps_femoris semitendinosus erectors");
    }
    if any(&["butterfly stretch", "reclined butterfly"]) {
        return p(S::Butterfly, u8::from(has("reclined")), 0, if has("reclined") { 60.0 } else { 20.0 }, ADD);
    }
    if any(&["frog stretch"]) {
        return p(S::Frog, 0, 0, 160.0, ADD);
    }
    if has("frog stand") || has("crow") {
        return hold(S::Crow, 55.0, "delt_front triceps_long", "abs serratus forearm_flexors");
    }
    if any(&["garland", "deep squat", "squat hold", "sky reach"]) && !any(&["barbell", "dome", "zercher"]) {
        return if n == "squat hold" { Some(mv(lo::squat, O { sup: 7.0, iso: true, ..O0 }, Time::Hold, 45.0, QG, ADD)) } else { p(S::Garland, 0, 0, 35.0, "adductors glute_max calf_soleus") };
    }
    if any(&["pigeon", "pidgeon"]) {
        return p(S::Pigeon, 0, 1, 60.0, "glute_max glute_med");
    }
    if any(&["half split"]) {
        return p(S::HalfSplit, 0, 1, 75.0, HAM);
    }
    if any(&["front split"]) {
        return p(S::Splits, 0, 1, 80.0, "biceps_femoris semitendinosus rectus_femoris");
    }
    if any(&["standing split", "arabesque"]) {
        return p(S::StandSplit, 0, 1, 80.0, HAM);
    }
    if any(&["warrior iii", "rdl hold", "warrior 3"]) {
        return hold(S::Warrior3, 75.0, "glute_max biceps_femoris semitendinosus", "erectors glute_med");
    }
    if has("warrior ii") {
        return hold(S::Warrior2, 75.0, QG, "adductors delt_side");
    }
    if has("warrior i") {
        return hold(S::Warrior1, 60.0, QG, "delt_front calf_soleus");
    }
    if any(&["side angle"]) {
        return p(S::SideAngle, 0, 1, 75.0, "obliques adductors");
    }
    if has("triangle") {
        return p(S::Triangle, 0, 1, 75.0, "biceps_femoris semitendinosus obliques");
    }
    if has("revolved chair") {
        return p(S::ChairTwist, 0, 1, 40.0, "obliques glute_max");
    }
    if has("chair pose") {
        return hold(S::Chair, 60.0, QG, "erectors delt_front");
    }
    if any(&["crescent lunge", "low lunge", "lunge pulse", "runners lunge"]) {
        if has("revolved") {
            return p(S::LungeTwist, 0, 1, 60.0, "obliques rectus_femoris");
        }
        return p(S::LowLunge, 0, 1, 70.0, "rectus_femoris glute_max");
    }
    if any(&["lizard", "greatest", "lunge with twist"]) {
        return p(S::LungeTwist, 0, 1, 60.0, "rectus_femoris glute_max obliques");
    }
    if any(&["hip flexor", "couch stretch", "split stretch", "rear-foot-elevated"]) {
        return p(S::HipFlexor, 1, 1, 75.0, "rectus_femoris");
    }
    if has("half moon") {
        return hold(S::HalfMoon, 75.0, "glute_med glute_max", "obliques biceps_femoris");
    }
    if has("tree") {
        return hold(S::Tree, 15.0, "glute_med calf_soleus", "peroneals tibialis");
    }
    if any(&["single-leg balance", "supported single-leg", "tandem"]) {
        return Some(Spec { time: Time::Hold, ..ps(S::Balance, O { k: if has("tandem") { 2 } else { 0 }, side: 1, ..O0 }, 20.0, "glute_med calf_soleus", "peroneals tibialis") });
    }
    if has("eagle") {
        return hold(S::Eagle, 20.0, "glute_med adductors", "trap_mid rectus_femoris");
    }
    if has("dancer") {
        return p(S::Dancer, 0, 1, 75.0, "rectus_femoris delt_front");
    }
    if has("boat") || has("v-sit") {
        return Some(Spec { time: Time::Hold, ..ps(S::Boat, O0, 70.0, "abs rectus_femoris", "obliques") });
    }
    if has("rest") && n.starts_with("rest") || any(&["corpse"]) {
        return Some(Spec { time: Time::Cycle(5.0), ..ps(S::Corpse, O0, 60.0, "", "") });
    }
    if any(&["easy pose", "yoga", "pilates"]) && n.len() < 12 || n == "yoga" {
        return if n == "pilates" { Some(mv(fl::leg_core, O { k: 8, ..O0 }, Time::Hold, 78.0, ABS, HIPF)) } else if n == "yoga" { hold(S::Warrior2, 75.0, QG, "adductors delt_side") } else { Some(Spec { time: Time::Cycle(5.0), ..ps(S::EasySit, O0, 20.0, "", "erectors") }) };
    }
    if has("hero") {
        return p(S::Hero, 0, 0, 50.0, "rectus_femoris vastus_lateralis vastus_medialis tibialis");
    }
    if has("cow face") {
        return p(S::CowFace, 0, 0, 60.0, "glute_max glute_med");
    }
    if any(&["bretzel"]) {
        return p(S::Figure4, 0, 1, 60.0, "glute_max glute_med");
    }
    if any(&["puppy", "prayer", "bench lat", "lat stretch", "butchers"]) {
        return if any(&["puppy", "prayer"]) { p(S::Puppy, 0, 0, 75.0, "lats pec_mid") } else { p(S::Lat, 0, if has("bench") || has("butcher") { 0 } else { 1 }, 120.0, LATS) };
    }
    if any(&["shoulderstand"]) {
        return hold(S::Shoulderstand, 75.0, "abs erectors", "trap_mid glute_max");
    }
    if has("plow") {
        return p(S::Plow, 0, 0, 80.0, "erectors biceps_femoris semitendinosus");
    }
    if any(&["fish"]) {
        return p(S::Fish, 0, 0, 75.0, "pec_mid abs");
    }
    if any(&["thoracic bridge", "back bridge", "wheel pose"]) {
        return p(S::Wheel, 0, 0, 75.0, "abs rectus_femoris pec_mid");
    }
    if n == "bow pose" {
        return p(S::Bow, 0, 0, 75.0, "rectus_femoris abs pec_mid");
    }
    if has("locust") {
        return hold(S::Locust, 75.0, "erectors glute_max", "trap_mid biceps_femoris semitendinosus");
    }
    if any(&["handstand"]) && !any(&["push"]) {
        return Some(Spec { time: Time::Hold, ..ps(S::Handstand, O { k: u8::from(has("wall")), ..O0 }, 80.0, SHO, "trap_upper triceps_long abs serratus") });
    }
    if any(&["planche"]) && !any(&["push"]) {
        return Some(Spec { time: Time::Hold, ..ps(S::Planche, O { k: u8::from(any(&["tuck", "dynamic", "lean"])), ..O0 }, 75.0, "delt_front pec_mid", "serratus abs triceps_long") });
    }
    if any(&["elbow lever"]) {
        return hold(S::Elbowlever, 70.0, "abs erectors", "delt_front triceps_long");
    }
    if any(&["human flag"]) {
        return hold(S::HumanFlag, 60.0, "obliques lats", "delt_side abs");
    }
    if any(&["german hang", "back lever"]) {
        return hold(S::GermanHang, 80.0, if has("lever") { "lats pec_mid" } else { "" }, "pec_mid delt_front biceps");
    }
    if any(&["happy baby"]) {
        return p(S::HappyBaby, 0, 0, 55.0, "adductors glute_max");
    }
    if any(&["legs-up-the-wall"]) {
        return Some(Spec { time: Time::Hold, ..ps(S::LegsWall, O0, 75.0, "", HAM) });
    }
    // stretches by body part
    if any(&["90/90"]) && !has("breath") {
        return Some(Spec { time: if any(&["switch"]) { Time::Cycle(4.5) } else { Time::Hold }, ..ps(S::Ninety, O { iso: !has("switch"), ..O0 }, 25.0, "", "glute_med glute_max adductors") });
    }
    if any(&["shinbox"]) {
        return Some(Spec { time: Time::Cycle(5.0), ..ps(S::Ninety, O0, 25.0, "", "glute_med glute_max") });
    }
    if any(&["open book", "thoracic rotation", "quadruped thoracic", "torso rotation stretch"]) {
        return if any(&["quadruped", "kneeling"]) { p(S::ThreadNeedle, 2, sd, 60.0, "obliques rhomboids") } else { p(S::OpenBook, 0, 1, 270.0, "pec_mid obliques") };
    }
    if any(&["thread the needle"]) {
        return Some(Spec { time: if has("flow") { Time::Cycle(5.0) } else { Time::Stretch }, ..ps(S::ThreadNeedle, O { side: 1, ..O0 }, 50.0, "", "rhomboids delt_rear trap_mid") });
    }
    if any(&["spinal twist", "spine twist"]) {
        return if any(&["seated", "pilates"]) { p(S::TwistSit, 0, 1, 20.0, "obliques erectors") } else { p(S::TwistLying, 0, 1, 25.0, "obliques erectors glute_max") };
    }
    if any(&["knee-to-chest"]) {
        return p(S::KneeChest, 0, 1, 75.0, "glute_max erectors");
    }
    if any(&["figure-4", "figure four", "piriformis"]) {
        return p(S::Figure4, 0, 1, 60.0, "glute_max glute_med");
    }
    if any(&["it-band", "it band", "crossbody hamstring"]) && !has("foam") {
        return p(S::ItBand, 0, 1, 60.0, "tfl glute_med vastus_lateralis");
    }
    if any(&["hamstring"]) && has("stretch") {
        let lying = any(&["lying", "band", "straight leg", "single leg", "wall"]) && !has("bench") && !has("elevated");
        return if lying { p(S::HamLying, 0, 1, 78.0, "biceps_femoris semitendinosus calf_gastroc") } else { p(S::HamStand, u8::from(any(&["bench", "elevated"])), 1, 75.0, "biceps_femoris semitendinosus calf_gastroc") };
    }
    if any(&["quad stretch", "quadriceps stretch"]) {
        return p(if has("lying") { S::QuadLying } else { S::Quad }, 0, 1, 75.0, QUAD);
    }
    if any(&["adductor stretch", "adductor rock", "leg and hip stretch"]) {
        return p(S::Adductor, u8::from(any(&["rock", "leg and hip"])), 1, 15.0, ADD);
    }
    if any(&["calf stretch", "soleus stretch", "ankle stretch", "step calf", "dorsiflexion)"]) {
        return p(S::CalfWall, u8::from(has("soleus")), 1, 75.0, CALF);
    }
    if any(&["ankle roll"]) {
        return Some(Spec { time: Time::Cycle(2.2), ..ps(S::AnkleRoll, O { side: 1, ..O0 }, 40.0, "", "tibialis peroneals calf_soleus") });
    }
    if any(&["ankle mobility", "ankle dorsiflexion", "dorsiflexion rocks"]) {
        return Some(Spec { time: Time::Cycle(3.2), ..ps(S::AnkleRock, O { side: 1, g: if band { G::Band } else { G::None }, ..O0 }, 75.0, "", "calf_soleus tibialis") });
    }
    if any(&["chest stretch", "pectoral", "pec stretch", "shoulder stretch"]) && !any(&["cross-body"]) {
        if any(&["extreme shoulder", "banded shoulder"]) {
            return p(S::BackShoulder, 0, 0, 140.0, "delt_front pec_mid");
        }
        return p(S::Chest, 0, if has("doorway") || band { 0 } else { 1 }, 25.0, "pec_mid pec_upper delt_front");
    }
    if any(&["cross-body shoulder", "delt stretch", "horizontal shoulder flexion"]) {
        return p(S::CrossArm, 0, 1, 20.0, "delt_rear trap_mid");
    }
    if any(&["shoulder extension stretch"]) {
        return p(S::BackShoulder, 0, 0, 140.0, "delt_front pec_mid");
    }
    if any(&["sleeper"]) {
        return p(S::Sleeper, 0, 1, 250.0, "infraspinatus teres");
    }
    if any(&["triceps stretch"]) {
        return p(S::TriStretch, 0, sd, 150.0, "triceps_long lats");
    }
    if any(&["biceps stretch", "arm and neck stretch"]) {
        return p(S::Biceps, 0, sd, 25.0, "biceps pec_mid");
    }
    if has("kneeling wrist") {
        return p(S::KneelWrist, 0, 0, 50.0, "forearm_flexors forearm_extensors");
    }
    if any(&["wrist stretch"]) {
        return p(S::WristStretch, 0, 1, 50.0, "forearm_flexors forearm_extensors");
    }
    if any(&["quadratus", "pilates side bend"]) {
        return p(S::SideBendSit, 0, 1, 10.0, "obliques lats");
    }
    if id == 426 || n == "stretching" {
        return p(S::LungeTwist, 0, 1, 60.0, "rectus_femoris obliques pec_mid");
    }
    if has("head") && has("nod") {
        return Some(ps2n(S::NeckNod, O0));
    }
    if any(&["stretch"]) {
        return p(S::FoldStand, 0, 0, 70.0, "biceps_femoris semitendinosus erectors");
    }
    None
}
fn ps2n(s: S, o: O) -> Spec {
    Spec { time: Time::Cycle(5.0), ..ps(s, o, 20.0, "", "neck trap_upper") }
}

/// Last resort by muscle, so nothing is ever without a demonstration.
fn fallback(n: &str, o: &O, muscle: &str) -> Spec {
    let _ = n;
    let mut s = match muscle {
        "Chest" => mv(up::pushup, O0, Time::Down, 62.0, CH, H_PRESS),
        "Shoulders" => mv(up::press, O { g: o.g, sup: -90.0, ..O0 }, Time::Up, 25.0, SHO, H_OHP),
        "Biceps" => mv(up::curl, O { g: if o.g == G::None { G::Db } else { o.g }, ..O0 }, Time::Up, 35.0, BIC, BRD),
        "Triceps" => mv(up::triceps, O { g: G::Cable, k: 1, ..O0 }, Time::Up, 60.0, TRI, ""),
        "Forearms" => mv(up::wrist, O { g: G::Db, ..O0 }, Time::Up, 35.0, FLEX, EXT),
        "Abdominals" => mv(fl::crunch, O0, Time::Up, 78.0, ABS, OBL),
        "Lats" | "Upper Back" => mv(up::row, O { g: if o.g == G::None { G::Db } else { o.g }, sup: 0.0, ..O0 }, Time::Up, 60.0, BACK, H_ARM),
        "Lower Back" => mv(fl::back_ext, O { k: 1, ..O0 }, Time::Up, 110.0, ERE, GLU),
        "Glutes" => mv(lo::bridge, O0, Time::Up, 72.0, GLU, HAM),
        "Calves" => mv(lo::calf, O0, Time::Up, 130.0, CALF, ""),
        "Cardio" | "Full Body" => mv(fl::jump, O { k: 9, ..O0 }, Time::Cycle(1.5), 15.0, FULL, CALF),
        _ => mv(lo::squat, O { sup: 6.0, ..O0 }, Time::Down, 45.0, QG, H_SQ),
    };
    s.o.heavy = false;
    s.o.side = s.o.side.max(0);
    #[cfg(not(target_os = "android"))]
    eprintln!("fallback: {n} / {muscle}");
    FALLBACK.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    s
}
/// How many exercises had to use the fallback (checked by a test).
pub static FALLBACK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn tuned_info(k: u32) -> (&'static str, &'static str, f32) {
    match k {
        4 | 982 => (BIC, "brachialis brachioradialis delt_front", 35.0),
        8 | 87 => ("biceps brachialis brachioradialis", EXT, 35.0),
        412 => ("biceps brachialis", "brachioradialis forearm_extensors", 35.0),
        276 => (BRD, "biceps forearm_extensors", 35.0),
        11 => ("delt_side", "delt_front trap_upper delt_rear", 10.0),
        133 => ("delt_front", "delt_side pec_upper serratus", 50.0),
        17 | 25 => (SHO, H_OHP, 25.0),
        770 => ("delt_front:R delt_side:R", "triceps_long:R triceps_lateral:R triceps_medial:R trap_upper:R serratus:R obliques:L", 15.0),
        315 => ("trap_upper", "trap_mid forearm_flexors", 155.0),
        400 => ("delt_side trap_upper", "delt_front trap_mid biceps brachialis brachioradialis", 20.0),
        1154 => (SHO, "trap_lower trap_mid serratus", 25.0),
        43 => (BACK, "delt_rear trap_lower biceps brachialis erectors", 130.0),
        269 => (RD, "trap_mid rhomboids infraspinatus teres", 140.0),
        95 => (HG, "rectus_femoris vastus_lateralis vastus_medialis erectors adductors trap_mid forearm_flexors", 70.0),
        289 => (HG, H_HINGE, 75.0),
        217 | 283 => ("rectus_femoris:L vastus_lateralis:L vastus_medialis:L glute_max:L", "rectus_femoris:R vastus_lateralis:R vastus_medialis:R calf_gastroc:R biceps_femoris:L semitendinosus:L adductors:L", 60.0),
        355 => (QG, H_SQ, 45.0),
        365 => (CALF, "tibialis peroneals", 140.0),
        392 => (TRI, "", 70.0),
        396 => (TRI, "delt_rear lats", 80.0),
        _ => ("obliques:L", "erectors:L abs", 10.0),
    }
}
