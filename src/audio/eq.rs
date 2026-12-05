// src/audio/eq.rs
use std::f32::consts::PI;

use crate::settings::{EQ_BAND_FREQS, EqSettings};

#[derive(Clone, Copy, Debug)]
struct BiquadCoeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Default for BiquadCoeffs {
    fn default() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct BiquadState {
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BiquadState {
    #[inline]
    fn process(&mut self, x: f32, c: &BiquadCoeffs) -> f32 {
        let y = c.b0 * x + c.b1 * self.x1 + c.b2 * self.x2 - c.a1 * self.y1 - c.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// 10-band stereo peaking equalizer + soft limiter.
pub struct StereoEq {
    sample_rate: f32,
    enabled: bool,
    preamp_linear: f32,
    coeffs: [BiquadCoeffs; 10],
    left: [BiquadState; 10],
    right: [BiquadState; 10],
}

impl StereoEq {
    pub fn new(sample_rate: f32, settings: &EqSettings) -> Self {
        let mut eq = Self {
            sample_rate: sample_rate.max(8000.0),
            enabled: settings.enabled,
            preamp_linear: db_to_linear(settings.preamp_db),
            coeffs: [BiquadCoeffs::default(); 10],
            left: [BiquadState::default(); 10],
            right: [BiquadState::default(); 10],
        };
        eq.recompute(settings);
        eq
    }

    pub fn update(&mut self, sample_rate: f32, settings: &EqSettings) {
        let sr = sample_rate.max(8000.0);
        if (sr - self.sample_rate).abs() > 1.0 {
            self.sample_rate = sr;
            self.left = [BiquadState::default(); 10];
            self.right = [BiquadState::default(); 10];
        }
        self.enabled = settings.enabled;
        self.preamp_linear = db_to_linear(settings.preamp_db);
        self.recompute(settings);
    }

    fn recompute(&mut self, settings: &EqSettings) {
        let q = 1.41_f32;
        for (i, &freq) in EQ_BAND_FREQS.iter().enumerate() {
            let gain_db = settings.bands_db[i].clamp(-12.0, 12.0);
            if gain_db.abs() < 0.05 || freq >= self.sample_rate * 0.45 {
                self.coeffs[i] = BiquadCoeffs::default();
            } else {
                self.coeffs[i] = peaking_eq(self.sample_rate, freq, q, gain_db);
            }
        }
    }

    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        if !self.enabled {
            return (soft_limit(l), soft_limit(r));
        }
        let mut out_l = l * self.preamp_linear;
        let mut out_r = r * self.preamp_linear;
        for i in 0..10 {
            let c = &self.coeffs[i];
            out_l = self.left[i].process(out_l, c);
            out_r = self.right[i].process(out_r, c);
        }
        (soft_limit(out_l), soft_limit(out_r))
    }
}

fn peaking_eq(sample_rate: f32, freq: f32, q: f32, gain_db: f32) -> BiquadCoeffs {
    let a = 10.0_f32.powf(gain_db / 40.0);
    let w0 = 2.0 * PI * freq / sample_rate;
    let cos_w0 = w0.cos();
    let alpha = w0.sin() / (2.0 * q);

    let b0 = 1.0 + alpha * a;
    let b1 = -2.0 * cos_w0;
    let b2 = 1.0 - alpha * a;
    let a0 = 1.0 + alpha / a;
    let a1 = -2.0 * cos_w0;
    let a2 = 1.0 - alpha / a;

    BiquadCoeffs {
        b0: b0 / a0,
        b1: b1 / a0,
        b2: b2 / a0,
        a1: a1 / a0,
        a2: a2 / a0,
    }
}

#[inline]
fn db_to_linear(db: f32) -> f32 {
    10.0_f32.powf(db.clamp(-18.0, 18.0) / 20.0)
}

#[inline]
pub fn soft_limit(sample: f32) -> f32 {
    if sample.abs() <= 0.92 {
        sample
    } else {
        sample.signum() * (0.92 + 0.08 * ((sample.abs() - 0.92) / 0.08).tanh())
    }
}

/// Lightweight 24-band Goertzel spectrum tap for the live visualizer and mini player.
pub struct SpectrumAnalyzer {
    bins: [f32; 24],
    freqs: [f32; 24],
}

impl Default for SpectrumAnalyzer {
    fn default() -> Self {
        let mut freqs = [0.0_f32; 24];
        let min_f = 45.0_f32;
        let max_f = 14_000.0_f32;
        for (i, f) in freqs.iter_mut().enumerate() {
            let t = i as f32 / 23.0;
            *f = min_f * (max_f / min_f).powf(t);
        }
        Self {
            bins: [0.0; 24],
            freqs,
        }
    }
}

impl SpectrumAnalyzer {
    pub fn push_mono(&mut self, samples: &[f32], sample_rate: f32) -> [f32; 24] {
        let n = samples.len().min(512);
        if n < 32 || sample_rate <= 0.0 {
            for b in &mut self.bins {
                *b *= 0.82;
            }
            return self.bins;
        }
        let slice = &samples[samples.len() - n..];
        let nf = n as f32;

        for (idx, &freq) in self.freqs.iter().enumerate() {
            if freq >= sample_rate * 0.45 {
                self.bins[idx] *= 0.8;
                continue;
            }
            let omega = 2.0 * PI * freq / sample_rate;
            let coeff = 2.0 * omega.cos();
            let mut s1 = 0.0_f32;
            let mut s2 = 0.0_f32;
            for (i, &x) in slice.iter().enumerate() {
                // Hann window
                let w = 0.5 * (1.0 - (2.0 * PI * i as f32 / (nf - 1.0)).cos());
                let s0 = x * w + coeff * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            let power = (s1 * s1 + s2 * s2 - coeff * s1 * s2).max(0.0);
            let mag = (power.sqrt() / (nf * 0.25)).clamp(0.0, 1.0);
            let scaled = (mag * 3.2).powf(0.65).clamp(0.0, 1.0);
            self.bins[idx] = if scaled > self.bins[idx] {
                self.bins[idx] * 0.35 + scaled * 0.65
            } else {
                self.bins[idx] * 0.82 + scaled * 0.18
            };
        }
        self.bins
    }

    pub fn decay(&mut self) -> [f32; 24] {
        for b in &mut self.bins {
            *b *= 0.84;
            if *b < 0.005 {
                *b = 0.0;
            }
        }
        self.bins
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_eq_passes_signal_cleanly() {
        let mut eq = StereoEq::new(48_000.0, &EqSettings::default());
        let (l, r) = eq.process_stereo(0.5, -0.25);
        assert!((l - 0.5).abs() < 1e-5);
        assert!((r + 0.25).abs() < 1e-5);
    }

    #[test]
    fn soft_limiter_bounds_peaks() {
        assert!(soft_limit(5.0) <= 1.0);
        assert!(soft_limit(-5.0) >= -1.0);
    }
}
