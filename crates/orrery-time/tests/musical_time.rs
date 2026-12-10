//! `quarters_per_bar`, `frames_per_quarter`, `quarters_to_frames` and `ppq_at`: worked values, and each function equal
//! bit for bit to the expression its documentation states, in its order of operations, over a seeded sweep.

use orrery_time::{frames_per_quarter, ppq_at, quarters_per_bar, quarters_to_frames};

/// A small deterministic generator (xorshift64), so the sweep is the same on every target.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn quarters_per_bar_worked_values() {
    assert_eq!(quarters_per_bar(4.0, 4.0), 4.0);
    assert_eq!(quarters_per_bar(3.0, 4.0), 3.0);
    assert_eq!(quarters_per_bar(7.0, 8.0), 3.5);
    assert_eq!(quarters_per_bar(6.0, 8.0), 3.0);
    assert_eq!(quarters_per_bar(5.0, 16.0), 1.25);
}

#[test]
fn frames_per_quarter_worked_values() {
    assert_eq!(frames_per_quarter(120.0, 48_000.0), 24_000.0);
    assert_eq!(frames_per_quarter(120.0, 44_100.0), 22_050.0);
    assert_eq!(frames_per_quarter(120.0, 44_103.0), 22_051.5);
}

/// A bar of 3/4 at 120 bpm and 44,103 Hz is exactly 66,154.5 frames: a tie, which a caller rounds by its own rule.
#[test]
fn a_bar_of_three_four_at_44103_hz_is_an_exact_half() {
    let bar = quarters_per_bar(3.0, 4.0) * frames_per_quarter(120.0, 44_103.0);
    assert_eq!(bar, 66_154.5);
    assert_eq!(bar.round(), 66_155.0, "half away from zero");
    assert_eq!(bar.round_ties_even(), 66_154.0, "half to even");
}

#[test]
fn quarters_to_frames_worked_values() {
    assert_eq!(quarters_to_frames(1.0, 120.0, 44_100.0), 22_050.0);
    assert_eq!(quarters_to_frames(2.0, 120.0, 44_100.0), 44_100.0);
    assert_eq!(quarters_to_frames(0.0, 97.0, 48_000.0), 0.0);
    assert_eq!(quarters_to_frames(-1.0, 120.0, 48_000.0), -24_000.0);
}

#[test]
fn ppq_at_worked_values() {
    assert_eq!(ppq_at(0, 44_100.0, 120.0, 4), 0.0);
    assert_eq!(ppq_at(22_050, 44_100.0, 120.0, 4), 1.0);
    assert_eq!(ppq_at(88_200, 44_100.0, 120.0, 4), 4.0);
    assert_eq!(ppq_at(-22_050, 44_100.0, 120.0, 4), -1.0);
    // A denominator of 0 is taken as 1.
    assert_eq!(
        ppq_at(44_100, 44_100.0, 60.0, 0),
        ppq_at(44_100, 44_100.0, 60.0, 1)
    );
    // The position of frame 0 is +0.0, never −0.0.
    assert_eq!(ppq_at(0, 44_100.0, 120.0, 8).to_bits(), 0.0f64.to_bits());
}

/// `quarters × frames_per_quarter` is not `quarters_to_frames`: the extra rounding shows somewhere in the sweep,
/// which is why the function states its order.
#[test]
fn quarters_to_frames_is_not_quarters_times_frames_per_quarter() {
    let mut r = Rng(0x00DD_BA11);
    let mut differ = 0;
    for _ in 0..100_000 {
        let q = r.unit() * 64.0;
        let bpm = 20.0 + r.unit() * 280.0;
        let rate = 8_000.0 + r.unit() * 184_000.0;
        if quarters_to_frames(q, bpm, rate).to_bits()
            != (q * frames_per_quarter(bpm, rate)).to_bits()
        {
            differ += 1;
        }
    }
    assert!(differ > 0);
}

/// Each function equals its documented expression bit for bit over meters, tempos, rates and positions.
#[test]
fn each_function_is_its_documented_expression() {
    let mut r = Rng(0x5EED_0123_4567_89AB);
    let dens = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0];
    for _ in 0..200_000 {
        let num = (1 + r.next() % 32) as f64;
        let den = dens[(r.next() % 6) as usize];
        assert_eq!(
            quarters_per_bar(num, den).to_bits(),
            (num * 4.0 / den).to_bits()
        );
        let bpm = 20.0 + r.unit() * 280.0;
        let rate = 8_000.0 + r.unit() * 184_000.0;
        assert_eq!(
            frames_per_quarter(bpm, rate).to_bits(),
            (60.0 * rate / bpm).to_bits()
        );
        let q = (r.unit() - 0.25) * 1_000.0;
        assert_eq!(
            quarters_to_frames(q, bpm, rate).to_bits(),
            (q * 60.0 * rate / bpm).to_bits()
        );
        let frames = (r.next() % 400_000_000) as i64 - 1_000_000;
        let d = den as u16;
        let t = frames as f64 / rate;
        let want = 0.0 + 4.0 * ((t - 0.0) * (1.0 / (240.0 / (bpm * den)))) / den;
        assert_eq!(ppq_at(frames, rate, bpm, d).to_bits(), want.to_bits());
    }
}
