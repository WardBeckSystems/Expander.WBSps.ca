// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M467E, the Expander: softens room noise between words without a gate's open and shut. Below THRESHOLD every dB the
//! input falls becomes RATIO dB at the output (1:2: 10 dB under gives 20 dB under), down to RANGE.
//!
//! The M467 Noise Gate family, E for expander (DSP Modules Audit 2026-12-13, 2026|59, item 3.1, XTM.WBSps.ca#138;
//! user, 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repo"). This repo's DSP, wrapped as an
//! insert by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in
//! the XTM's LEVEL rack (PROCESSING ▸ LEVEL), beside the limiters and levelers.
//!
//! The signal, per sample:
//!
//! 1. The detector: the peak of the channels (LINK in: the loudest channel; out: each its own), held at once and
//!    falling with RELEASE (10 … 2000 ms, one pole), as the M467 gate's envelope. Why instant: an attack on the
//!    detector reads a sine's crest short, and under the knee every dB short is RATIO − 1 dB too much taken.
//! 2. The curve, in dB: over THRESHOLD (−80 … 0 dBFS) unity; under it, gain = (RATIO − 1) × (env − THRESHOLD), so the
//!    output falls RATIO dB for each dB the input falls; never below −RANGE (0 … 80 dB). The M467's S-curve is a gate;
//!    this is a straight line of slope RATIO under the knee.
//! 3. The gain opens with ATTACK (0.1 … 50 ms, one pole on the gain in dB) and closes as the envelope falls; the same
//!    on the linked channels.
//!
//! IN out: straight through.

use serde_json::{json, Map, Value};

/// THRESHOLD, dBFS: lowest and highest. Why: `set` checks each control against its range, and the face draws them.
pub const THLD_DB: (f32, f32) = (-80.0, 0.0);
/// RATIO: dB out for each dB in under THRESHOLD (1:1.5 … 1:4).
pub const RATIO: (f32, f32) = (1.5, 4.0);
/// RANGE, dB: the most it takes.
pub const RANGE_DB: (f32, f32) = (0.0, 80.0);
/// ATTACK, ms: how fast it opens.
pub const ATTACK_MS: (f32, f32) = (0.1, 50.0);
/// RELEASE, ms: how fast it closes.
pub const RELEASE_MS: (f32, f32) = (10.0, 2000.0);
/// How fast the gain-reduction meter falls back, dB/s. Why: a face that reads every 100 ms must still see a dip.
const FALL_DB_S: f32 = 40.0;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(k: &str, v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| format!("{k} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn num(k: &str, v: &Value, (lo, hi): (f32, f32)) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} must be {lo} … {hi}"));
    }
    Ok(x)
}

/// dB of a linear value (−200 for silence). Why: the curve works in dB.
fn db(x: f32) -> f32 {
    if x > 1e-10 { 20.0 * x.log10() } else { -200.0 }
}

/// The one-pole coefficient for a time constant `ms` at `rate`. Why: ATTACK and RELEASE.
fn pole(ms: f32, rate: u32) -> f32 {
    (-1.0 / (ms.max(0.01) * 1e-3 * rate as f32)).exp()
}

/// The M467E: its controls, the envelopes and the meters.
pub struct M467E {
    insert: bool,
    thld_db: f32,
    ratio: f32,
    range_db: f32,
    attack_ms: f32,
    release_ms: f32,
    link: bool,
    /// one envelope and one gain (dB) per channel (LINK: the first only)
    env: Vec<f32>,
    g: Vec<f32>,
    /// the gain reduction now (dB, ≥ 0), and the meter that holds it
    gr_db: f32,
    gr_meter: f32,
    env_db: f32,
}

impl Default for M467E {
    fn default() -> M467E {
        M467E::new()
    }
}

impl M467E {
    /// In, THRESHOLD −45 dBFS, RATIO 1:2, RANGE 30 dB, ATTACK 1 ms, RELEASE 150 ms, LINK in. Why: a gentle start that
    /// takes room tone down 30 dB at most and leaves speech alone.
    pub fn new() -> M467E {
        M467E { insert: true, thld_db: -45.0, ratio: 2.0, range_db: 30.0, attack_ms: 1.0, release_ms: 150.0, link: true, env: Vec::new(), g: Vec::new(), gr_db: 0.0, gr_meter: 0.0, env_db: -200.0 }
    }

    /// The gain in dB (≤ 0) for an envelope of `e_db`. Why: the curve, exposed for the tests and the face's drawing.
    pub fn curve_db(&self, e_db: f32) -> f32 {
        if e_db >= self.thld_db {
            0.0
        } else {
            ((self.ratio - 1.0) * (e_db - self.thld_db)).max(-self.range_db)
        }
    }

    /// Expands `chans` (planar, in place). Why: the insert's process; it does not allocate once the channels are known.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate == 0 || chans.is_empty() {
            return;
        }
        let n = chans[0].len();
        if !self.insert {
            self.gr_db = 0.0;
            self.gr_meter = (self.gr_meter - FALL_DB_S * n as f32 / sample_rate as f32).max(0.0);
            return;
        }
        if self.env.len() != chans.len() {
            self.env = vec![0.0; chans.len()];
            self.g = vec![0.0; chans.len()];
        }
        let (ka, kr) = (pole(self.attack_ms, sample_rate), pole(self.release_ms, sample_rate));
        let mut deepest = 0.0f32;
        let mut loudest = 0.0f32;
        for i in 0..n {
            let groups = if self.link { 1 } else { chans.len() };
            for ch in 0..groups {
                let p = if self.link { chans.iter().map(|c| c[i].abs()).fold(0.0f32, f32::max) } else { chans[ch][i].abs() };
                let e = p.max(kr * self.env[ch] + (1.0 - kr) * p);
                self.env[ch] = e;
                let want = self.curve_db(db(e));
                let g0 = self.g[ch];
                let g_db = if want > g0 { ka * g0 + (1.0 - ka) * want } else { want };
                self.g[ch] = g_db;
                let g = 10f32.powf(g_db / 20.0);
                if self.link {
                    for c in chans.iter_mut() {
                        c[i] *= g;
                    }
                } else {
                    chans[ch][i] *= g;
                }
                deepest = deepest.max(-g_db);
                loudest = loudest.max(e);
            }
        }
        self.gr_db = deepest;
        self.env_db = db(loudest);
        self.gr_meter = deepest.max(self.gr_meter - FALL_DB_S * n as f32 / sample_rate as f32);
    }

    /// The settings, as the insert grammar has them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "thld_db": self.thld_db, "ratio": self.ratio, "range_db": self.range_db, "attack_ms": self.attack_ms, "release_ms": self.release_ms, "link": self.link})
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let (mut ins, mut t, mut r, mut rg, mut a, mut rl, mut l) = (self.insert, self.thld_db, self.ratio, self.range_db, self.attack_ms, self.release_ms, self.link);
        for (k, v) in c {
            match k.as_str() {
                "insert" => ins = flag(k, v)?,
                "thld_db" => t = num(k, v, THLD_DB)?,
                "ratio" => r = num(k, v, RATIO)?,
                "range_db" => rg = num(k, v, RANGE_DB)?,
                "attack_ms" => a = num(k, v, ATTACK_MS)?,
                "release_ms" => rl = num(k, v, RELEASE_MS)?,
                "link" => l = flag(k, v)?,
                _ => return Err(format!("M467E has no setting '{k}'")),
            }
        }
        (self.insert, self.thld_db, self.ratio, self.range_db, self.attack_ms, self.release_ms, self.link) = (ins, t, r, rg, a, rl, l);
        Ok(())
    }

    /// The meters: `gr_db` (held, falling 40 dB/s), `env_db` (the detector), `open` (less than 1 dB taken: the lamp).
    pub fn meters(&self) -> Value {
        json!({"gr_db": self.gr_meter, "env_db": self.env_db.max(-120.0), "open": self.gr_db < 1.0, "lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sine of `amp` peak at 1 kHz, `secs` long, through `m` in 256-sample blocks; gives the output.
    fn run(m: &mut M467E, amp: f32, secs: f32, chans: usize) -> Vec<Vec<f32>> {
        let n = (48000.0 * secs) as usize;
        let mut out: Vec<Vec<f32>> = (0..chans).map(|_| (0..n).map(|i| amp * (std::f32::consts::TAU * 1000.0 * i as f32 / 48000.0).sin()).collect()).collect();
        let mut at = 0;
        while at < n {
            let e = (at + 256).min(n);
            let mut sl: Vec<&mut [f32]> = out.iter_mut().map(|c| &mut c[at..e]).collect();
            m.process(48000, &mut sl);
            at = e;
        }
        out
    }

    fn peak_db(x: &[f32]) -> f32 {
        db(x.iter().fold(0.0f32, |m, v| m.max(v.abs())))
    }

    #[test]
    fn ten_db_under_at_one_to_two_gives_twenty_under() {
        // The done-when of XTM.WBSps.ca#138: THRESHOLD −40 dBFS, RATIO 1:2. A tone 10 dB under (−50 dBFS peak) leaves
        // at −60: 20 dB under the threshold (to 0.1 dB).
        // At 1:1.5, −55; at 1:4, 10 dB under gives 40 dB under (RANGE 80).
        for (ratio, want) in [(2.0, -60.0), (1.5, -55.0), (4.0, -80.0)] {
            let mut m = M467E::new();
            m.set(json!({"thld_db": -40.0, "ratio": ratio, "range_db": 80.0}).as_object().unwrap()).unwrap();
            // three seconds: the GR meter falls back (40 dB/s) from the start, when the envelope rose from silence
            let out = run(&mut m, 10f32.powf(-50.0 / 20.0), 3.0, 2);
            let got = peak_db(&out[0][96000..]);
            assert!((got - want).abs() < 0.1, "1:{ratio}: {got:.2} dBFS, want {want}");
            let gr = m.meters()["gr_db"].as_f64().unwrap() as f32;
            assert!((gr - (-50.0 - want)).abs() < 0.3, "GR {gr}");
        }
    }

    #[test]
    fn over_the_threshold_is_untouched_and_range_holds() {
        let mut m = M467E::new();
        m.set(json!({"thld_db": -40.0, "ratio": 4.0, "range_db": 12.0}).as_object().unwrap()).unwrap();
        let out = run(&mut m, 10f32.powf(-20.0 / 20.0), 0.5, 1);
        assert!((peak_db(&out[0][12000..]) + 20.0).abs() < 0.01, "over THRESHOLD: unity");
        assert_eq!(m.meters()["open"], json!(true));
        let out = run(&mut m, 10f32.powf(-60.0 / 20.0), 1.0, 1);
        assert!((peak_db(&out[0][24000..]) + 72.0).abs() < 0.2, "RANGE 12: at most 12 dB taken");
        assert_eq!(m.meters()["open"], json!(false));
    }

    #[test]
    fn curve_is_a_straight_line_of_slope_ratio() {
        let mut m = M467E::new();
        m.set(json!({"thld_db": -30.0, "ratio": 3.0, "range_db": 80.0}).as_object().unwrap()).unwrap();
        assert_eq!(m.curve_db(-20.0), 0.0);
        assert_eq!(m.curve_db(-30.0), 0.0);
        assert!((m.curve_db(-35.0) + 10.0).abs() < 1e-4);
        assert!((m.curve_db(-50.0) + 40.0).abs() < 1e-4);
        assert_eq!(m.curve_db(-100.0), -80.0);
    }

    #[test]
    fn out_and_unlinked() {
        let mut m = M467E::new();
        m.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let out = run(&mut m, 0.001, 0.2, 1);
        assert!((peak_db(&out[0]) + 60.0).abs() < 0.01, "IN out: straight through");
        // LINK out: a loud left does not hold a quiet right open.
        let mut m = M467E::new();
        m.set(json!({"link": false, "thld_db": -40.0, "ratio": 2.0}).as_object().unwrap()).unwrap();
        let n = 48000;
        let mut l: Vec<f32> = (0..n).map(|i| 0.5 * (std::f32::consts::TAU * 1000.0 * i as f32 / 48000.0).sin()).collect();
        let mut r: Vec<f32> = l.iter().map(|x| x * 10f32.powf(-50.0 / 20.0) / 0.5).collect();
        m.process(48000, &mut [&mut l, &mut r]);
        assert!((peak_db(&l[24000..]) - db(0.5)).abs() < 0.01);
        assert!((peak_db(&r[24000..]) + 60.0).abs() < 0.3, "the right expanded on its own");
    }

    #[test]
    fn settings_are_checked() {
        let mut m = M467E::new();
        assert!(m.set(json!({"ratio": 8.0}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"thld_db": -30.0, "nope": 1}).as_object().unwrap()).is_err());
        assert_eq!(m.settings()["thld_db"], json!(-45.0), "a bad set changes nothing");
        m.set(json!({"attack_ms": 5.0, "release_ms": 500.0}).as_object().unwrap()).unwrap();
        assert_eq!((m.settings()["attack_ms"].as_f64(), m.settings()["release_ms"].as_f64()), (Some(5.0), Some(500.0)));
    }
}
