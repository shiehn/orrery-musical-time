//! A block's transport: where a looping 7/8 clock at 120 bpm stands at the start of each 512-frame block, as a plugin
//! host writes it for the plugin (quarter notes, seconds, the bar start and the transport bits), and the chase offsets
//! at 48 kHz. Run it with `cargo run -p orrery-time --example transport`.
use orrery_time::{
    BF_BAR_START_VALID, BF_LOOPING, BF_PLAYING, Tempo, Transport, bar_start, chase_frames,
};

const SAMPLE_RATE: f64 = 48_000.0;
const BLOCK: u64 = 512;

fn main() {
    let tempo = Tempo::new(120.0, 7, 8, 0.0);
    // Two bars of 7/8 (3.5 quarter notes each) at 120 bpm: 7 quarter notes, 3.5 s, 168,000 frames.
    let loop_frames = (7.0 * 60.0 / tempo.bpm * SAMPLE_RATE) as u64;
    let mut out = Vec::new();
    for block in [0, 1, 100, 328, 329] {
        let pos = block * BLOCK;
        let t = Transport::at(pos, loop_frames, SAMPLE_RATE, tempo, true);
        assert_eq!(
            t.flags & (BF_PLAYING | BF_LOOPING | BF_BAR_START_VALID),
            BF_PLAYING | BF_LOOPING | BF_BAR_START_VALID
        );
        // The bar start is the last whole 3.5-quarter-note bar at or before the position.
        assert_eq!(t.bar_start_ppq, bar_start(t.ppq, 0.0, 3.5));
        out.push(format!(
            "block {block:>3}: frame {:>6}  ppq {:>8.4}  {:>7.4} s  bar starts at ppq {}",
            t.time_samples, t.ppq, t.time_seconds, t.bar_start_ppq
        ));
    }
    let (offset, margin) = chase_frames(SAMPLE_RATE);
    out.push(format!(
        "chase at {SAMPLE_RATE} Hz: offset {offset} frames, end margin {margin} frames"
    ));
    for l in out {
        println!("{l}");
    }
}

#[test]
fn the_example_runs() {
    main();
}
