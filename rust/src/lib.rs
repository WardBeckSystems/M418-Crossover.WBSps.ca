// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M418 Crossover: one input (1 … 64 channels) split into 2 … 6 ways for the loudspeakers of a PA (Public Address) zone, each way
//! its own flow `wbs-xov-<n>-<way>` (the Tap's racks write them; DSP (Digital Signal Processing) audit 2026-12-13, issue #127).
//!
//!   WAYS     2 … 6, the crossover points F1 … F5 rising (20 hertz … 20 kilohertz)
//!   ALIGN    LR (Linkwitz-Riley: the ways sum flat) or `BW` (Butterworth: −3 decibels at the point)
//!   SLOPE    12 … 96 decibels an octave (an LR's in steps of 12)
//!   per way  GAIN (−40 … +12 decibels), polarity (`INV`), DELAY (0 … 1000 milliseconds to the sample, the M423K's line)
//!
//! The ways are a tree that sums to an all-pass: way k is the high passes of the points below it, the low pass of
//! its own point, and the all-passes of the points above it (what that point's low and high pass sum to), so that
//! the ways in line add up to one all-pass of every point:
//!
//! ```text
//!   way 1   LP1 · AP2 · AP3 …          way k   HP1 … HP(k−1) · LPk · AP(k+1) …          way N   HP1 … HP(N−1)
//! ```
//!
//! An LR of order 2m sums as LP + (−1)^m HP (LR2 and LR6 have the high way inverted inside), and the all-pass is the
//! Butterworth all-pass of order m. A Butterworth's all-pass is that of its complex poles (exact for odd orders).
//! The sections are the variable filter's (Ward-Beck-Plugin-Core filter-design prototype.rs), bilinear: every section of one point
//! shares one warping, so the sum is exact in the digital domain too (the magnitude-matched sections are not
//! complementary).
//!
//! IN out: every way is silent. Why: a full-range signal must never reach a tweeter.
//!
//! Why: a PA zone's loudspeakers are 2 … 6 boxes or drivers; the console's zone feed must be split, timed and
//! levelled for them.
//!
//! Build with it: `examples/use_it.rs`.

use serde_json::{json, Map, Value};
use wbs_filter_design::biquad::{self, Cascade, Coefficients, MAXIMUM_CHANNELS};
use wbs_filter_design::prototype::{self, Family, Kind};

/// The most ways.
pub const MAXIMUM_WAYS: usize = 6;
/// The longest delay of a way, milliseconds (the M423K's).
pub const MAXIMUM_DELAY_MILLISECONDS: f64 = 1000.0;
/// The most sections of one way: five high passes of order 16 (8 sections each) and nothing else, or four, a low
/// pass and room. Why: each way's cascade is taken once.
const SECTIONS: usize = 48;

/// The settings of one way: gain decibels, polarity inverted, delay milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// GAIN, decibels (−40 … +12)
    pub gain_decibels: f64,
    /// `INV`: the polarity turned
    pub invert: bool,
    /// DELAY, milliseconds (0 … MAXIMUM_DELAY_MILLISECONDS)
    pub delay_milliseconds: f64,
}

/// The delay line of one way: a ring per channel, as long as its delay needs.
struct DelayLine {
    buffers: Vec<Vec<f32>>,
    write_position: usize,
    delay_samples: usize,
}

impl DelayLine {
    /// Makes the line ready for `ch` channels and a delay of `d` samples (it grows, never on a block that keeps both).
    fn fit(&mut self, channel_count: usize, delay_samples: usize) {
        let length = delay_samples + 1;
        if self.buffers.len() != channel_count || self.buffers.first().is_some_and(|buffer| buffer.len() < length) {
            self.buffers = vec![vec![0.0; length.next_power_of_two()]; channel_count];
            self.write_position = 0;
        }
        self.delay_samples = delay_samples;
    }

    /// Delays `chans` in place by its delay. Why: each way lines up with the others to the sample.
    fn run(&mut self, channels: &mut [Vec<f32>]) {
        if self.delay_samples == 0 {
            return;
        }
        let frames = channels.first().map_or(0, |channel| channel.len());
        let first_write = self.write_position;
        for (channel, buffer) in channels.iter_mut().zip(self.buffers.iter_mut()) {
            let length = buffer.len();
            let mut write_position = first_write;
            for sample in channel.iter_mut() {
                buffer[write_position] = *sample;
                *sample = buffer[(write_position + length - self.delay_samples) % length];
                write_position = (write_position + 1) % length;
            }
        }
        if let Some(length) = self.buffers.first().map(|buffer| buffer.len()) {
            self.write_position = (first_write + frames) % length;
        }
    }
}

/// The M418 Crossover.
pub struct M418 {
    /// IN: false makes every way silent
    pub on: bool,
    /// WAYS: how many ways (2 … MAXIMUM_WAYS)
    pub ways: usize,
    /// ALIGN: Linkwitz-Riley or Butterworth
    pub family: Family,
    /// SLOPE, decibels an octave (12 … 96)
    pub slope_decibels: u32,
    /// the crossover points F1 … F5, hertz (the first ways − 1 are used)
    pub crossover_hertz: [f64; MAXIMUM_WAYS - 1],
    /// the settings of each way
    pub way: [Way; MAXIMUM_WAYS],
    rate: u32,
    chains: Vec<Cascade>,
    lines: Vec<DelayLine>,
}

impl Default for M418 {
    fn default() -> Self {
        M418::new()
    }
}

/// Gives the number in `value` if it is in `lowest` … `highest`. Why: every control is checked.
fn number(key: &str, value: &Value, lowest: f64, highest: f64) -> Result<f64, String> {
    let number = value.as_f64().ok_or_else(|| format!("{key} must be a number"))?;
    if (lowest..=highest).contains(&number) {
        Ok(number)
    } else {
        Err(format!("{key} must be {lowest} … {highest}"))
    }
}

impl M418 {
    /// Makes a 2-way LR 24 decibels an octave crossover at 1.2 kilohertz (the points above it ready for more ways), IN, every way at
    /// 0 decibels, no delay. Why: the commonest split, a two-way box.
    pub fn new() -> M418 {
        let way = Way { gain_decibels: 0.0, invert: false, delay_milliseconds: 0.0 };
        M418 {
            on: true, ways: 2, family: Family::LinkwitzRiley, slope_decibels: 24, crossover_hertz: [1200.0, 4000.0, 8000.0, 12000.0, 16000.0], way: [way; MAXIMUM_WAYS],
            rate: 0,
            chains: (0..MAXIMUM_WAYS).map(|_| Cascade::new(SECTIONS)).collect(),
            lines: (0..MAXIMUM_WAYS).map(|_| DelayLine { buffers: Vec::new(), write_position: 0, delay_samples: 0 }).collect(),
        }
    }

    /// Gives the order of each low and high pass. Why: the slope is what the face sets.
    pub fn order(&self) -> usize {
        let order = (self.slope_decibels as usize).div_ceil(6).clamp(1, 16);
        if self.family == Family::LinkwitzRiley { order.div_ceil(2).max(1) * 2 } else { order }
    }

    /// Gives the sign of each high pass inside the tree: −1 for an LR of order 2m with m odd. Why: LP + HP sums flat.
    fn high_pass_sign(&self) -> f64 {
        if self.family == Family::LinkwitzRiley && (self.order() / 2) % 2 == 1 { -1.0 } else { 1.0 }
    }

    /// Gives the sections of way `way_index` (0-based) at `rate`. Why: the design, the tests and the face's curve.
    pub fn way_sections(&self, way_index: usize, rate: f64) -> Vec<Coefficients> {
        let (order, family) = (self.order(), self.family);
        let mut out = Vec::new();
        for point in 0..way_index {
            out.extend(prototype::design(family, order, Kind::HighPass, self.crossover_hertz[point], rate));
        }
        if way_index + 1 < self.ways {
            out.extend(prototype::design(family, order, Kind::LowPass, self.crossover_hertz[way_index], rate));
        }
        for point in way_index + 1..self.ways - 1 {
            out.extend(self.allpass(point, rate));
        }
        out
    }

    /// Gives the all-pass of point `point`: what its low and high pass sum to. Why: a way below a point keeps in phase.
    fn allpass(&self, point: usize, rate: f64) -> Vec<Coefficients> {
        let order = self.order();
        let (prototype_family, prototype_order) = if self.family == Family::LinkwitzRiley { (Family::Butterworth, order / 2) } else { (Family::Butterworth, order) };
        // the complex pairs only: a real pole's all-pass is not in LP + HP (n odd: exact; LR: m odd has a real pole
        // whose first-order all-pass is in the sum, kept)
        let prewarped = prototype::bilinear_constant_of(self.crossover_hertz[point], rate);
        prototype::sections_of(&prototype::poles(prototype_family, prototype_order))
            .into_iter()
            .filter(|(_, quality_factor)| *quality_factor != 0.0 || self.family == Family::LinkwitzRiley)
            .map(|(angular_frequency, quality_factor)| prototype::section(angular_frequency, quality_factor, Kind::AllPass, prewarped))
            .collect()
    }

    /// Gives the linear gain of way `way_index`: its gain, its polarity, and the tree's sign. Why: the design and the tests.
    pub fn way_gain(&self, way_index: usize) -> f64 {
        let way = self.way[way_index];
        let gain = 10f64.powf(way.gain_decibels / 20.0) * if way.invert { -1.0 } else { 1.0 };
        gain * self.high_pass_sign().powi(way_index as i32)
    }

    /// Gives the complex response of way `way_index` at `frequency` (filters and gain; not the delay). Why: the known answer.
    pub fn way_response(&self, way_index: usize, frequency: f64, rate: f64) -> (f64, f64) {
        let (real, imaginary) = biquad::response(&self.way_sections(way_index, rate), frequency, rate);
        let gain = self.way_gain(way_index);
        (real * gain, imaginary * gain)
    }

    /// Designs every way at the known rate into its cascade, and fits the lines. Why: after a change or a new rate.
    fn design(&mut self) {
        if self.rate == 0 {
            return;
        }
        let rate = self.rate as f64;
        for way_index in 0..self.ways {
            let sections = self.way_sections(way_index, rate);
            self.chains[way_index].set(&sections);
        }
    }

    /// Gives the delay of way `way_index` in samples at the running rate. Why: "exact to the sample" (issue #127).
    pub fn samples(&self, way_index: usize) -> usize {
        (self.way[way_index].delay_milliseconds * self.rate as f64 / 1000.0).round() as usize
    }

    /// Splits planar `input` into `outputs` (one per way, each as many channels and frames; resized here), at `rate`.
    /// Out (IN off): every way silent. Why: the Tap's racks write each way as its own flow.
    pub fn split(&mut self, rate: u32, input: &[&[f32]], outputs: &mut Vec<Vec<Vec<f32>>>) {
        if rate != self.rate && rate > 0 {
            self.rate = rate;
            self.chains.iter_mut().for_each(Cascade::reset);
            self.design();
        }
        outputs.resize_with(self.ways, Vec::new);
        let frames = input.first().map_or(0, |channel| channel.len());
        for way_index in 0..self.ways {
            let way_outputs = &mut outputs[way_index];
            way_outputs.resize_with(input.len(), Vec::new);
            for (output_channel, input_channel) in way_outputs.iter_mut().zip(input) {
                output_channel.clear();
                if self.on {
                    output_channel.extend_from_slice(input_channel);
                } else {
                    output_channel.resize(frames, 0.0);
                }
            }
            if !self.on {
                continue;
            }
            // The slices on the stack: `split` runs on audio threads, which must not allocate (WBSps.ca-Site-building-tools#43).
            let mut slices: [&mut [f32]; MAXIMUM_CHANNELS] = std::array::from_fn(|_| <&mut [f32]>::default());
            let mut channel_count = 0;
            for (slice, channel) in slices.iter_mut().zip(way_outputs.iter_mut()) {
                *slice = channel.as_mut_slice();
                channel_count += 1;
            }
            self.chains[way_index].process(&mut slices[..channel_count]);
            let gain = self.way_gain(way_index) as f32;
            if gain != 1.0 {
                way_outputs.iter_mut().for_each(|channel| channel.iter_mut().for_each(|sample| *sample *= gain));
            }
            let delay_samples = self.samples(way_index);
            self.lines[way_index].fit(input.len(), delay_samples);
            self.lines[way_index].run(way_outputs);
        }
    }

    /// Runs as a one-output insert: the ways summed back (an all-pass of every point, with each way's gain, polarity
    /// and delay). Why: the Dsp trait's process (the XTM (Ward-Beck XTM console)'s wasm, a golden file); the Tap's racks call `split`.
    pub fn process(&mut self, rate: u32, channels: &mut [&mut [f32]]) {
        let input: Vec<Vec<f32>> = channels.iter().map(|channel| channel.to_vec()).collect();
        let input_slices: Vec<&[f32]> = input.iter().map(|channel| channel.as_slice()).collect();
        let mut outputs = Vec::new();
        self.split(rate, &input_slices, &mut outputs);
        for (channel_index, channel) in channels.iter_mut().enumerate() {
            for (frame, sample) in channel.iter_mut().enumerate() {
                *sample = outputs.iter().map(|way_outputs| way_outputs[channel_index][frame]).sum();
            }
        }
    }

    /// Gives the settings: insert, ways, align (`lr` / `bw`), slope, f1 … f5 (hertz), g1 … g6 (decibels), inv1 … inv6, d1 … d6 (milliseconds),
    /// and `samples`, each way's delay in samples at the running rate (read only). Why: each control of the face is
    /// one key; racks.json keeps them; the face's red screens show the samples.
    pub fn settings(&self) -> Value {
        let mut map = Map::new();
        map.insert("insert".into(), json!(self.on));
        map.insert("ways".into(), json!(self.ways));
        map.insert("align".into(), json!(self.family.word()));
        map.insert("slope".into(), json!(self.slope_decibels));
        map.insert("samples".into(), json!((0..MAXIMUM_WAYS).map(|way_index| self.samples(way_index)).collect::<Vec<_>>()));
        for (point, frequency) in self.crossover_hertz.iter().enumerate() {
            map.insert(format!("f{}", point + 1), json!(frequency));
        }
        for (way_index, way) in self.way.iter().enumerate() {
            map.insert(format!("g{}", way_index + 1), json!(way.gain_decibels));
            map.insert(format!("inv{}", way_index + 1), json!(way.invert));
            map.insert(format!("d{}", way_index + 1), json!(way.delay_milliseconds));
        }
        Value::Object(map)
    }

    /// Changes controls; nothing changes when one is wrong (a point out of order too: F1 < F2 < … for the ways used).
    /// Why: racks.json gives back what `settings` gave; a face turns one knob at a time.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut next = M418 { on: self.on, ways: self.ways, family: self.family, slope_decibels: self.slope_decibels, crossover_hertz: self.crossover_hertz, way: self.way, rate: 0, chains: Vec::new(), lines: Vec::new() };
        for (key, value) in changes {
            let numbered = |prefix: &str, count: usize| key.strip_prefix(prefix).and_then(|digits| digits.parse::<usize>().ok()).filter(|number| (1..=count).contains(number)).map(|number| number - 1);
            match key.as_str() {
                "insert" => next.on = value.as_bool().ok_or("insert must be true or false")?,
                "ways" => next.ways = number(key, value, 2.0, MAXIMUM_WAYS as f64)?.round() as usize,
                "align" => {
                    next.family = match value.as_str() {
                        Some("lr") => Family::LinkwitzRiley,
                        Some("bw") => Family::Butterworth,
                        _ => return Err("align must be lr or bw".into()),
                    }
                }
                "slope" => next.slope_decibels = number(key, value, 6.0, 96.0)?.round() as u32,
                "samples" => {} // read only
                _ => {
                    if let Some(point) = numbered("f", MAXIMUM_WAYS - 1) {
                        next.crossover_hertz[point] = number(key, value, 20.0, 20000.0)?;
                    } else if let Some(way_index) = numbered("inv", MAXIMUM_WAYS) {
                        next.way[way_index].invert = value.as_bool().ok_or_else(|| format!("{key} must be true or false"))?;
                    } else if let Some(way_index) = numbered("g", MAXIMUM_WAYS) {
                        next.way[way_index].gain_decibels = number(key, value, -40.0, 12.0)?;
                    } else if let Some(way_index) = numbered("d", MAXIMUM_WAYS) {
                        next.way[way_index].delay_milliseconds = number(key, value, 0.0, MAXIMUM_DELAY_MILLISECONDS)?;
                    } else {
                        return Err(format!("M418 has no control '{key}'"));
                    }
                }
            }
        }
        if next.family == Family::LinkwitzRiley && next.slope_decibels % 12 != 0 {
            return Err("an LR's slope is 12, 24 … 96".into());
        }
        if next.crossover_hertz[..next.ways - 1].windows(2).any(|pair| pair[1] <= pair[0]) {
            return Err("the points must rise: F1 < F2 < …".into());
        }
        (self.on, self.ways, self.family, self.slope_decibels, self.crossover_hertz, self.way) = (next.on, next.ways, next.family, next.slope_decibels, next.crossover_hertz, next.way);
        self.design();
        Ok(())
    }

    /// Gives the meters: `lamp` (IN), `order`, each way's delay in samples. Why: the face shows the delay to the
    /// sample, the IN lamp.
    pub fn meters(&self) -> Value {
        json!({"lamp": self.on, "order": self.order(), "samples": (0..self.ways).map(|way_index| self.samples(way_index)).collect::<Vec<_>>()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(crossover: &mut M418, settings: Value) {
        crossover.set(settings.as_object().unwrap()).unwrap();
    }

    /// Gives |Σ ways| at `frequency`, decibels. Why: the sum of a crossover's ways is the known answer.
    fn sum_decibels(crossover: &M418, frequency: f64, rate: f64) -> f64 {
        let (mut real, mut imaginary) = (0.0, 0.0);
        for way_index in 0..crossover.ways {
            let (way_real, way_imaginary) = crossover.way_response(way_index, frequency, rate);
            real += way_real;
            imaginary += way_imaginary;
        }
        10.0 * (real * real + imaginary * imaginary).log10()
    }

    /// The issue's known answer: an LR4 2-way sums flat, ± 0.1 decibels, 20 hertz … 20 kilohertz (every 1/24 octave), at 44.1, 48
    /// and 96 kilohertz; and through audio (white-ish noise, the sum's RMS (Root Mean Square) against the input's).
    #[test]
    fn linkwitz_riley_4_two_way_sums_flat() {
        for rate in [44100.0, 48000.0, 96000.0] {
            let mut crossover = M418::new();
            set(&mut crossover, json!({"ways": 2, "align": "lr", "slope": 24, "f1": 1200.0}));
            for step in 0..=240 {
                let frequency = 20.0 * 1000f64.powf(step as f64 / 240.0);
                let deviation = sum_decibels(&crossover, frequency, rate);
                assert!(deviation.abs() <= 0.1, "{rate}: {deviation:.3} dB at {frequency:.0} Hz");
            }
            // each way −6 decibels at the point
            for way_index in 0..2 {
                let (real, imaginary) = crossover.way_response(way_index, 1200.0, rate);
                assert!((10.0 * (real * real + imaginary * imaginary).log10() + 6.02).abs() < 0.05);
            }
        }
    }

    /// Every LR slope (12 … 96) and every count of ways (2 … 6) sums flat, ± 0.1 decibels. Why: the tree holds for all.
    #[test]
    fn every_linkwitz_riley_tree_sums_flat() {
        for slope in [12, 24, 36, 48, 72, 96] {
            for ways in 2..=6 {
                let mut crossover = M418::new();
                set(&mut crossover, json!({"ways": ways, "align": "lr", "slope": slope, "f1": 80.0, "f2": 400.0, "f3": 1600.0, "f4": 5000.0, "f5": 11000.0}));
                for step in 0..=120 {
                    let frequency = 20.0 * 1000f64.powf(step as f64 / 120.0);
                    let deviation = sum_decibels(&crossover, frequency, 48000.0);
                    assert!(deviation.abs() <= 0.1, "LR{} {ways}-way: {deviation:.3} dB at {frequency:.0} Hz", slope / 6);
                }
            }
        }
    }

    /// An odd Butterworth (18 decibels an octave) 3-way sums flat too, ± 0.1 decibels; an even one is −3 decibels at its points per way.
    #[test]
    fn butterworth() {
        let mut crossover = M418::new();
        set(&mut crossover, json!({"ways": 3, "align": "bw", "slope": 18, "f1": 300.0, "f2": 3000.0}));
        for step in 0..=120 {
            let frequency = 20.0 * 1000f64.powf(step as f64 / 120.0);
            assert!(sum_decibels(&crossover, frequency, 48000.0).abs() <= 0.1, "BW3 at {frequency:.0} Hz: {:.3}", sum_decibels(&crossover, frequency, 48000.0));
        }
        set(&mut crossover, json!({"slope": 24}));
        let (real, imaginary) = crossover.way_response(0, 300.0, 48000.0);
        assert!((10.0 * (real * real + imaginary * imaginary).log10() + 3.01).abs() < 0.05);
    }

    /// The issue's known answer: each way's delay is exact to the sample. An impulse through a 3-way with 0, 1.5 and
    /// 7.3 milliseconds at 48 kilohertz: each way's output is silent before round(milliseconds · 48), and the delayed way equals the undelayed
    /// one shifted by exactly that many samples. Also run in odd-sized blocks, as the Tap does.
    #[test]
    fn delays_are_exact_to_the_sample() {
        let run = |delays: [f64; 3], block: usize| {
            let mut crossover = M418::new();
            set(&mut crossover, json!({"ways": 3, "f1": 300.0, "f2": 3000.0, "d1": delays[0], "d2": delays[1], "d3": delays[2]}));
            let sample_count = 2048;
            let mut impulse = vec![0f32; sample_count];
            impulse[0] = 1.0;
            let mut ways = vec![Vec::new(); 3];
            for block in impulse.chunks(block) {
                let mut way_outputs = Vec::new();
                crossover.split(48000, &[block], &mut way_outputs);
                for way_index in 0..3 {
                    ways[way_index].extend_from_slice(&way_outputs[way_index][0]);
                }
            }
            (ways, crossover)
        };
        let (base, _) = run([0.0; 3], 64);
        let (late, crossover) = run([0.0, 1.5, 7.3], 97);
        assert_eq!(crossover.samples(1), 72);
        assert_eq!(crossover.samples(2), 350);
        for way_index in 0..3 {
            let delay_samples = crossover.samples(way_index);
            assert!(late[way_index][..delay_samples].iter().all(|sample| *sample == 0.0), "way {} before its delay", way_index + 1);
            for sample_index in 0..2048 - delay_samples {
                assert_eq!(late[way_index][sample_index + delay_samples], base[way_index][sample_index], "way {} sample {sample_index}", way_index + 1);
            }
        }
        assert_eq!(crossover.meters()["samples"], json!([0, 72, 350]));
        assert_eq!(crossover.settings()["samples"], json!([0, 72, 350, 0, 0, 0]));
    }

    /// Gain and polarity: way 2 at −6 decibels inverted reads −6 decibels with its sign flipped against way 2 plain.
    #[test]
    fn gain_and_polarity() {
        let mut crossover = M418::new();
        let (real, imaginary) = crossover.way_response(1, 5000.0, 48000.0);
        set(&mut crossover, json!({"g2": -6.0, "inv2": true}));
        let (changed_real, changed_imaginary) = crossover.way_response(1, 5000.0, 48000.0);
        let expected_gain = -(10f64.powf(-6.0 / 20.0));
        assert!((changed_real - real * expected_gain).abs() < 1e-12 && (changed_imaginary - imaginary * expected_gain).abs() < 1e-12);
    }

    /// OUT: every way silent; the one-output insert (`process`) is the sum, flat for an LR4.
    #[test]
    fn out_is_silent_and_process_is_the_sum() {
        let mut crossover = M418::new();
        let tone: Vec<f32> = (0..4800).map(|sample_index| (std::f64::consts::TAU * 1200.0 * sample_index as f64 / 48000.0).sin() as f32).collect();
        let mut output = tone.clone();
        crossover.process(48000, &mut [&mut output[..]]);
        let root_mean_square = |samples: &[f32]| (samples.iter().map(|sample| (*sample as f64).powi(2)).sum::<f64>() / samples.len() as f64).sqrt();
        assert!((20.0 * (root_mean_square(&output[2400..]) / root_mean_square(&tone[2400..])).log10()).abs() < 0.05);
        set(&mut crossover, json!({"insert": false}));
        let mut ways = Vec::new();
        crossover.split(48000, &[&tone[..]], &mut ways);
        assert!(ways.iter().all(|way_outputs| way_outputs[0].iter().all(|sample| *sample == 0.0)));
    }

    /// Settings round-trip; a wrong control, a point out of order, or an LR slope not a multiple of 12, change nothing.
    #[test]
    fn settings_round_trip_and_are_checked() {
        let mut crossover = M418::new();
        set(&mut crossover, json!({"ways": 4, "align": "bw", "slope": 30, "f1": 90.0, "f2": 900.0, "f3": 6000.0, "g3": -3.0, "inv4": true, "d2": 2.5}));
        let mut copy = M418::new();
        copy.set(crossover.settings().as_object().unwrap()).unwrap();
        assert_eq!(copy.settings(), crossover.settings());
        let before = copy.settings();
        for bad in [json!({"f2": 50.0}), json!({"align": "lr", "slope": 30}), json!({"g1": 20.0}), json!({"q": 1})] {
            assert!(copy.set(bad.as_object().unwrap()).is_err());
            assert_eq!(copy.settings(), before);
        }
    }
}
