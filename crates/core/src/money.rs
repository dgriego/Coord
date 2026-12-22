//! Money rules. Whole numbers only: cents, parts per million, thousandths, seconds.
//! Every rule rounds once, half away from zero, at the step named here.
use serde::{Deserialize, Serialize};
use std::iter::Sum;
use std::ops::{Add, AddAssign, Neg, Sub};
use ts_rs::TS;

macro_rules! whole {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
        #[serde(transparent)]
        pub struct $name(#[ts(type = "number")] pub i64);
    };
}
whole!(/** US dollars in whole cents. */ Cents);
whole!(/** A rate in parts per million: 25% is 250_000. */ Ppm);
whole!(/** A quantity in thousandths: 2.3 yd is 2_300. */ Milli);
whole!(/** A length of time in whole seconds. */ Secs);

pub const MAX_CENTS: i64 = 100_000_000_000;
pub const MAX_PPM: i64 = 10_000_000;
pub const MAX_MILLI: i64 = 1_000_000_000;
pub const MAX_SECS: i64 = 1_000_000_000;
const MILLION: i128 = 1_000_000;
const HOUR: i64 = 3600;

impl Add for Cents {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self(self.0 + o.0)
    }
}
impl Sub for Cents {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self(self.0 - o.0)
    }
}
impl Neg for Cents {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
impl AddAssign for Cents {
    fn add_assign(&mut self, o: Self) {
        self.0 += o.0;
    }
}
impl Sum for Cents {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self(0), Add::add)
    }
}

/// `n / d`, half away from zero. `d` is positive.
fn div_round(n: i128, d: i128) -> i64 {
    let half = d / 2;
    let q = if n >= 0 { (n + half) / d } else { (n - half) / d };
    i64::try_from(q).expect("bounded inputs keep amounts inside i64")
}

/// Client price for one unit: cost plus markup, rounded per unit.
pub fn mark_up(unit_cost: Cents, markup: Ppm) -> Cents {
    Cents(div_round(i128::from(unit_cost.0) * (MILLION + i128::from(markup.0)), MILLION))
}

/// Unit amount times quantity, rounded once per line.
pub fn times(unit: Cents, qty: Milli) -> Cents {
    Cents(div_round(i128::from(unit.0) * i128::from(qty.0), 1000))
}

/// A share of an amount, such as tax on a document's taxable subtotal. Call it once per document.
pub fn portion(amount: Cents, rate: Ppm) -> Cents {
    Cents(div_round(i128::from(amount.0) * i128::from(rate.0), MILLION))
}

/// An hourly rate for a length of time, rounded once per invoice line.
pub fn for_time(rate: Cents, time: Secs) -> Cents {
    Cents(div_round(i128::from(rate.0) * i128::from(time.0), i128::from(HOUR)))
}

/// Splits a total across lines in proportion to their weights. The pieces always add up to the
/// total; leftover cents go to the largest remainders, ties to the earlier line. Zero weights get zero.
pub fn split(total: Cents, weights: &[Cents]) -> Vec<Cents> {
    let sum: i128 = weights.iter().map(|w| i128::from(w.0)).sum();
    if sum == 0 {
        return vec![Cents(0); weights.len()];
    }
    let (sign, size) = (total.0.signum(), i128::from(total.0.abs()));
    let share = |w: &Cents| size * i128::from(w.0);
    let mut parts: Vec<i64> = weights.iter().map(|w| i64::try_from(share(w) / sum).expect("a share is within the total")).collect();
    let left = usize::try_from(size - parts.iter().map(|p| i128::from(*p)).sum::<i128>()).expect("floors never exceed the total");
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(share(&weights[i]) % sum));
    for &i in order.iter().take(left) {
        parts[i] += 1;
    }
    parts.into_iter().map(|p| Cents(p * sign)).collect()
}

/// Whole seconds a first payment covers at an hourly rate, rounded down so it never promises more.
pub fn hours_covered(upfront: Cents, rate: Cents) -> Secs {
    Secs(if rate.0 > 0 { upfront.0 * HOUR / rate.0 } else { 0 })
}

/// Billable time: rounded up to the studio's increment.
pub fn billable(time: Secs, increment_min: u32) -> Secs {
    let step = i64::from(increment_min.max(1)) * 60;
    Secs((time.0 + step - 1).div_euclid(step) * step)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn rounds_half_away_from_zero() {
        assert_eq!(mark_up(Cents(10_250), Ppm(150_000)), Cents(11_788));
        assert_eq!(mark_up(Cents(-10_250), Ppm(150_000)), Cents(-11_788));
        assert_eq!(times(Cents(105), Milli(2_300)), Cents(242));
    }

    #[test]
    fn taxes_the_document_once() {
        assert_eq!(portion(Cents(1_080_000), Ppm(82_500)), Cents(89_100));
    }

    #[test]
    fn bills_time_rounded_up_to_the_increment() {
        assert_eq!(billable(Secs(52 * 60), 15), Secs(3600));
        assert_eq!(billable(Secs(3600), 15), Secs(3600));
        assert_eq!(billable(Secs(0), 15), Secs(0));
        assert_eq!(for_time(Cents(15_000), Secs(27_000)), Cents(112_500));
    }

    #[test]
    fn splits_to_the_cent() {
        assert_eq!(split(Cents(1000), &[Cents(1); 3]), [Cents(334), Cents(333), Cents(333)]);
        assert_eq!(split(Cents(-1000), &[Cents(1); 3]), [Cents(-334), Cents(-333), Cents(-333)]);
        assert_eq!(split(Cents(1000), &[Cents(0); 2]), [Cents(0); 2]);
    }

    #[test]
    fn a_first_payment_covers_hours() {
        assert_eq!(hours_covered(Cents(450_000), Cents(15_000)), Secs(30 * 3600));
        assert_eq!(hours_covered(Cents(450_000), Cents(0)), Secs(0));
    }

    proptest! {
        #[test]
        fn split_pieces_add_up(t in -MAX_CENTS..MAX_CENTS, w in proptest::collection::vec(0..MAX_CENTS, 1..40)) {
            let w: Vec<_> = w.into_iter().map(Cents).collect();
            prop_assume!(w.iter().any(|w| w.0 > 0));
            let parts = split(Cents(t), &w);
            prop_assert_eq!(parts.iter().copied().sum::<Cents>(), Cents(t));
            prop_assert!(parts.iter().zip(&w).all(|(p, w)| w.0 > 0 || p.0 == 0));
        }

        #[test]
        fn a_credit_cancels_its_charge(c in 0..MAX_CENTS, r in 0..MAX_PPM) {
            prop_assert_eq!(portion(Cents(-c), Ppm(r)), -portion(Cents(c), Ppm(r)));
            prop_assert_eq!(mark_up(Cents(-c), Ppm(r)), -mark_up(Cents(c), Ppm(r)));
        }

        #[test]
        fn whole_quantities_never_round(c in 0..1_000_000i64, n in 0..1000i64) {
            prop_assert_eq!(times(Cents(c), Milli(n * 1000)), Cents(c * n));
        }

        #[test]
        fn billable_time_is_never_short(s in 0..MAX_SECS, m in 1u32..=60) {
            let b = billable(Secs(s), m).0;
            prop_assert!(b >= s && b - s < i64::from(m) * 60 && b % (i64::from(m) * 60) == 0);
        }
    }
}
