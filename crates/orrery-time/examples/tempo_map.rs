//! A tempo map: 120 bpm in 4/4, then 90 bpm in 7/8 from bar 3, at 48 kHz, and where its ticks, frames, tempo
//! changes and bars fall. Run it with `cargo run -p orrery-time --example tempo_map`.
use orrery_time::{Grid, MeterChange, PPQ, TempoChange, TempoMap};
use std::num::NonZeroU32;

fn main() {
    // 120 bpm in 4/4, then 90 bpm in 7/8 from bar 3.
    let bar = 4 * PPQ;
    let map = TempoMap::new(
        48_000,
        &[
            TempoChange::new(0, 120_000),
            TempoChange::from_bpm(2 * bar, 90.0),
        ],
        &[MeterChange::new(0, 4, 4), MeterChange::new(2 * bar, 7, 8)],
    )
    .expect("a valid map");

    assert_eq!(map.frame_at(PPQ), 24_000); // one quarter note at 120 bpm, 48 kHz
    assert_eq!(map.frame_at(2 * bar), 192_000); // two bars
    assert_eq!(map.tick_at_or_after(24_000), PPQ - 1); // ⌈26 879 × 25/28⌉ is already 24 000
    assert_eq!(map.next_tempo_change(0), Some(2 * bar));
    assert_eq!(map.next_grid(2 * bar, Grid::Bar), 2 * bar + 7 * PPQ / 2); // one 7/8 bar
    assert_eq!(
        map.next_grid(-1, Grid::Bars(NonZeroU32::new(2).unwrap())),
        0
    );
}
