//! Run with `kani verification/schedule.rs` from the repository root.
#[path = "../src/backtest/schedule.rs"]
mod schedule;

#[kani::proof]
fn full_width_observation_dates() {
    let fill: u32 = kani::any();
    let due: bool = kani::any();
    let lag: u32 = kani::any();
    let signal = schedule::observation(fill, due, lag);
    if fill == 0 {
        assert_eq!(signal, Some(0));
    } else {
        match signal {
            Some(t) => {
                assert!(due);
                // Widen before adding, so a wrapped date cannot pass.
                assert_eq!(u64::from(t) + u64::from(lag), u64::from(fill));
            }
            None => assert!(!due || lag > fill),
        }
    }
}

// Cross-check the interval-to-close mapping separately. The 8-bit inputs
// cover every monthly schedule and close in the first 255 months for
// intervals 1..=255. Production arithmetic still uses u32.
#[kani::proof]
fn bounded_rebalance_calendar() {
    let fill: u8 = kani::any();
    let interval: u8 = kani::any();
    kani::assume(interval != 0);
    let lag: u32 = kani::any();
    let expected = schedule::observation(u32::from(fill), fill % interval == 0, lag);
    assert_eq!(
        schedule::signal_month(u32::from(fill), u32::from(interval), lag),
        expected
    );
}
