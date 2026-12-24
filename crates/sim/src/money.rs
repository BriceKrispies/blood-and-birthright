//! Whole pence. One gold is 20 silver, one silver is 12 pence.
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Money(pub i64);
impl Money {
    pub const fn gold(g: i64) -> Self {
        Money(g * 240)
    }
    /// Whole gold, rounded down.
    pub fn whole_gold(self) -> i64 {
        self.0.div_euclid(240)
    }
    /// Money as every screen and line writes it: gold, with the pence beyond whole gold spelled out.
    pub fn words(self) -> String {
        let each = Money::gold(1).0;
        let sign = if self.0 < 0 { "-" } else { "" };
        let (g, p) = (self.0.abs() / each, self.0.abs() % each);
        match (g, p) {
            (g, 0) => format!("{sign}{g} gold"),
            (0, p) => format!("{sign}{p} pence"),
            (g, p) => format!("{sign}{g} gold, {p} pence"),
        }
    }
}
impl Add for Money {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Money(self.0 + o.0)
    }
}
impl Sub for Money {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Money(self.0 - o.0)
    }
}
impl Neg for Money {
    type Output = Self;
    fn neg(self) -> Self {
        Money(-self.0)
    }
}
impl AddAssign for Money {
    fn add_assign(&mut self, o: Self) {
        self.0 += o.0
    }
}
impl SubAssign for Money {
    fn sub_assign(&mut self, o: Self) {
        self.0 -= o.0
    }
}
impl std::iter::Sum for Money {
    fn sum<I: Iterator<Item = Self>>(i: I) -> Self {
        i.fold(Money(0), Add::add)
    }
}

#[cfg(test)]
mod tests {
    use super::Money;

    #[test]
    fn money_is_written_in_gold_and_pence_the_same_way_everywhere() {
        assert_eq!(Money::gold(0).words(), "0 gold");
        assert_eq!(Money::gold(455).words(), "455 gold");
        assert_eq!(Money(132).words(), "132 pence");
        assert_eq!(Money(240 * 24 + 180).words(), "24 gold, 180 pence");
        assert_eq!(Money(-132).words(), "-132 pence");
    }
}
