//! Quantities with different meanings use different Rust types. A number in
//! JSON stays a number. Construction tags the unit and leaves range checks to
//! the strategy and calculation that know the context.
//!
//! A 25 basis point rate on 30% turnover costs 0.00046875 at a NAV of 0.625.
//!
//! ```
//! use simtick::units::{BasisPoints, Nav, Turnover};
//! let cost = BasisPoints::new(25.0).cost_on(Nav::new(0.625), Turnover::new(0.3));
//! assert_eq!(cost.value(), 0.00046875);
//! ```
//!
//! A single holding's portfolio weight cannot serve as turnover.
//!
//! ```compile_fail,E0308
//! use simtick::units::{BasisPoints, Nav, PortfolioWeight};
//! BasisPoints::new(25.0).cost_on(Nav::new(0.625), PortfolioWeight::new(0.3));
//! ```
//!
//! A rate quoted in basis points cannot serve as an allocation cap.
//!
//! ```compile_fail,E0308
//! use simtick::{backtest::Strategy, units::BasisPoints};
//! let _ = Strategy { cap: Some(BasisPoints::new(25.0)), ..Strategy::default() };
//! ```
//!
//! A percentage return cannot be deducted as an amount of portfolio value.
//!
//! ```compile_fail,E0308
//! use simtick::units::{Nav, ReturnFraction};
//! Nav::new(0.625).after_cost(ReturnFraction::new(0.1));
//! ```
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

macro_rules! unit {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize, JsonSchema)]
        #[serde(transparent)]
        #[schemars(inline)]
        pub struct $name(f64);

        impl $name {
            /// Label a value already expressed in this unit, without rescaling it.
            pub const fn new(value: f64) -> Self {
                Self(value)
            }

            /// Read the number in its original unit.
            pub const fn value(self) -> f64 {
                self.0
            }
        }
    };
}

unit!(
    /// Quoted fee rate. One basis point is one ten-thousandth.
    BasisPoints
);
unit!(
    /// Fraction of the portfolio held in a single stock.
    PortfolioWeight
);
unit!(
    /// Fractional change in value. For example, 0.10 means a 10% gain.
    ReturnFraction
);
unit!(
    /// One-way fraction traded. A sum across closes can exceed one.
    Turnover
);
unit!(
    /// Net asset value, starting at one at the initial endowment.
    Nav
);
unit!(
    /// Fee amount measured in the same units as net asset value.
    TradingCost
);

impl BasisPoints {
    /// Charge the rate on the share of pre-trade value that changes hands.
    pub fn cost_on(self, pre_nav: Nav, turnover: Turnover) -> TradingCost {
        TradingCost::new(pre_nav.value() * (turnover.value() * self.value() / 10_000.0))
    }
}

impl Nav {
    pub fn after_cost(self, cost: TradingCost) -> Self {
        Self::new(self.value() - cost.value())
    }

    pub fn return_since(self, opening: Self) -> ReturnFraction {
        ReturnFraction::new(self.value() / opening.value() - 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_keeps_the_original_numbers() {
        fn round_trip<T: Serialize + for<'a> Deserialize<'a> + std::fmt::Debug + PartialEq>(
            quantity: T,
            number: &str,
        ) {
            assert_eq!(serde_json::to_string(&quantity).unwrap(), number);
            assert_eq!(serde_json::from_str::<T>(number).unwrap(), quantity);
        }
        round_trip(BasisPoints::new(25.0), "25.0");
        round_trip(PortfolioWeight::new(0.3), "0.3");
        round_trip(ReturnFraction::new(-0.2), "-0.2");
        round_trip(Turnover::new(1.5), "1.5");
        round_trip(Nav::new(0.625), "0.625");
        round_trip(TradingCost::new(0.00046875), "0.00046875");
    }
}
