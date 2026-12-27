//! The 80-bit arithmetic, rounded once as IEEE 754 defines it. Intel and AMD agree here.
//!
//! The copied operations give normal numbers only. For others the operands are moved by powers of 2
//! into the middle of the range, and [`special::scaled`] moves the result back.
use crate::{F80, Rounding, models, special};
use models::Ext80;

impl F80 {
    /// `FADD`: `self + other`, rounded once to 80 bits.
    pub fn add(self, other: F80, rounding: Rounding) -> F80 {
        self.sum(other, rounding, models::ext_add)
    }

    /// `FSUB`: `self - other`.
    pub fn sub(self, other: F80, rounding: Rounding) -> F80 {
        self.sum(other, rounding, models::ext_sub)
    }

    /// `FMUL`: `self * other`.
    pub fn mul(self, other: F80, rounding: Rounding) -> F80 {
        self.product(other, rounding, models::ext_mul, 1)
    }

    /// `FDIV`: `self / other`.
    pub fn div(self, other: F80, rounding: Rounding) -> F80 {
        self.product(other, rounding, models::ext_div, -1)
    }

    /// `FSQRT`: the square root.
    pub fn sqrt(self, rounding: Rounding) -> F80 {
        special::nan(&[self]).unwrap_or_else(|| F80(models::ext_sqrt(&Ext80(self.0), rounding.control_word()).0))
    }

    /// `FRNDINT`: the nearest integer in the direction of `rounding`.
    pub fn round_to_integer(self, rounding: Rounding) -> F80 {
        special::nan(&[self]).unwrap_or_else(|| F80(models::ext_rndint(&Ext80(self.0), rounding.control_word()).0))
    }

    /// `FSCALE` with the integer `n`: `self` times 2^`n`.
    pub fn scale(self, n: i32, rounding: Rounding) -> F80 {
        if let Some(answer) = special::nan(&[self]) {
            return answer;
        }
        if !self.is_ordinary() {
            return self;
        }
        let there = self.moved_to(0);
        special::scaled(|_| there, -(self.power() + n.clamp(-40000, 40000)), rounding)
    }

    fn sum(self, other: F80, rounding: Rounding, function: fn(&Ext80, &Ext80, u16) -> Ext80) -> F80 {
        if let Some(answer) = special::nan(&[self, other]) {
            return answer;
        }
        let up = match (self.is_ordinary(), other.is_ordinary()) {
            (true, true) => -self.power().max(other.power()),
            (true, false) if other.is_zero() => -self.power(),
            (false, true) if self.is_zero() => -other.power(),
            _ => 0,
        };
        let moved = |x: F80| if x.is_ordinary() && up != 0 { x.moved_far(x.power() + up) } else { x };
        let (a, b) = (Ext80(moved(self).0), Ext80(moved(other).0));
        let call = |rounding: Rounding| F80(function(&a, &b, rounding.control_word()).0);
        let direct = call(rounding);
        if direct.is_ordinary() { special::scaled(call, up, rounding) } else { direct }
    }

    fn product(self, other: F80, rounding: Rounding, function: fn(&Ext80, &Ext80, u16) -> Ext80, sign: i32) -> F80 {
        if let Some(answer) = special::nan(&[self, other]) {
            return answer;
        }
        if !self.is_ordinary() || !other.is_ordinary() {
            return F80(function(&Ext80(self.0), &Ext80(other.0), rounding.control_word()).0);
        }
        let (a, b) = (Ext80(self.moved_to(0).0), Ext80(other.moved_to(0).0));
        let call = |rounding: Rounding| F80(function(&a, &b, rounding.control_word()).0);
        special::scaled(call, -(self.power() + sign * other.power()), rounding)
    }

    /// As [`F80::moved_to`], and no lower than where a number only decides the rounding of a sum with 1.
    fn moved_far(self, power: i32) -> F80 {
        self.moved_to(power.max(-300))
    }
}
