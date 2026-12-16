//! Compensated summation for finite portfolio contributions and estimates.

/// Neumaier's correction preserves low bits when a large term dominates.
/// Callers must check for overflow in the result.
#[derive(Default)]
pub(crate) struct Sum {
    total: f64,
    correction: f64,
}

impl Sum {
    pub fn value(&self) -> f64 {
        self.total + self.correction
    }

    pub fn add(&mut self, term: f64) -> f64 {
        let updated = self.total + term;
        self.correction += if self.total.abs() >= term.abs() {
            (self.total - updated) + term
        } else {
            (term - updated) + self.total
        };
        self.total = updated;
        self.value()
    }
}

pub(crate) fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut acc = Sum::default();
    for term in values {
        acc.add(term);
    }
    acc.value()
}
