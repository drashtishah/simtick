//! Compensated summation for finite portfolio contributions and estimates.

/// Neumaier's correction preserves low bits when a large term dominates.
/// Callers must check for overflow in the result.
pub(crate) fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut total = 0.0_f64;
    let mut correction = 0.0;
    for term in values {
        let updated = total + term;
        correction += if total.abs() >= term.abs() {
            (total - updated) + term
        } else {
            (term - updated) + total
        };
        total = updated;
    }
    total + correction
}
