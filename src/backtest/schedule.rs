/// Strategy validation guarantees a nonzero interval. The opening endowment
/// uses the first close, regardless of the lag on subsequent orders.
pub(super) fn signal_month(month: u32, interval: u32, lag: u32) -> Option<u32> {
    observation(month, month.is_multiple_of(interval), lag)
}

pub(crate) fn observation(month: u32, scheduled: bool, lag: u32) -> Option<u32> {
    match (month, scheduled) {
        (0, _) => Some(0),
        (_, true) => month.checked_sub(lag),
        (_, false) => None,
    }
}
