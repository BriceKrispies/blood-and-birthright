//! Whole pence. One gold is 20 silver, one silver is 12 pence.
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Money(pub i64);
impl Money {
    pub const fn gold(g: i64) -> Self {
        Money(g * 240)
    }
    /// Whole gold, rounded down, as shown in the header.
    pub fn whole_gold(self) -> i64 {
        self.0.div_euclid(240)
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
