//! Run with `kani verification/schedule.rs` from the repository root.
#[path = "../src/backtest/schedule.rs"]
mod schedule;

#[kani::proof]
fn no_early_or_missing_decisions() {
    let fill: u32 = kani::any();
    let interval: u32 = kani::any();
    let lag: u32 = kani::any();
    kani::assume(interval != 0);

    let signal = schedule::signal_month(fill, interval, lag);
    if fill == 0 {
        assert_eq!(signal, Some(0));
    } else {
        let due = fill % interval == 0;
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
