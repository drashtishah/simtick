/// Strategy validation guarantees a nonzero interval. The opening endowment
/// uses the first close, regardless of the lag on subsequent orders.
pub(super) fn signal_month(month: u32, interval: u32, lag: u32) -> Option<u32> {
    match month {
        0 => Some(0),
        m if m.is_multiple_of(interval) => m.checked_sub(lag),
        _ => None,
    }
}
