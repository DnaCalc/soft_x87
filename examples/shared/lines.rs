//! The numbers that `examples/compare.rs` asks a processor and `tests/recorded.rs` asks the models.
use soft_x87::{F80, Model, NotModelled, Rounding, *};

pub const ROUNDINGS: [Rounding; 4] = [Rounding::Nearest, Rounding::Down, Rounding::Up, Rounding::TowardZero];

/// SplitMix64.
pub struct Random(pub u64);

impl Random {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number with its leading bit from 2^low to 2^high, each power equally often.
    fn between(&mut self, low: i32, high: i32, signed: bool) -> F80 {
        let exponent = low + (self.next() % (high - low + 1) as u64) as i32;
        let sign = if signed { (self.next() as u16) & 0x8000 } else { 0 };
        F80::from_parts(sign | (exponent + 16383) as u16, self.next() | 1 << 63)
    }

    /// From 7/8 to 9/8, where a logarithm is hardest.
    fn near_one(&mut self) -> F80 {
        let low = self.next();
        if low & 1 == 0 {
            F80::from_parts(0x3ffe, 0xe000_0000_0000_0000 | (low >> 3))
        } else {
            F80::from_parts(0x3fff, 0x8000_0000_0000_0000 | (low >> 4))
        }
    }

    /// Any encoding: mostly numbers, many of them at the ends of the range, and sometimes nonsense.
    fn any(&mut self) -> F80 {
        let (kind, word, bits) = (self.next() % 16, self.next() as u16, self.next());
        let sign = word & 0x8000;
        match kind {
            0 => F80::from_parts(word, bits),
            1 => F80::from_parts(sign, bits >> 1 >> (bits & 63)),
            2 => F80::from_parts(sign | 0x7fff, 1 << 63),
            3 => F80::from_parts(sign, 0),
            4 | 5 => F80::from_parts(sign | (1 + word % 100), bits | 1 << 63),
            6 | 7 => F80::from_parts(sign | (0x7ffe - word % 100), bits | 1 << 63),
            8 => F80::from_parts(sign | (16383 + word % 64), bits << 40 | 1 << 63),
            9..12 => F80::from_parts(sign | (word % 0x7fff), bits | 1 << 63),
            _ => F80::from_parts(sign | (16383 - 70 + word % 140), bits | 1 << 63),
        }
    }
}

/// `y` and `x`. The instruction finds `y` in ST(1) and `x` in ST(0).
type Draw = fn(&mut Random) -> (F80, F80);
type Answer = fn(F80, F80, Model, Rounding) -> Result<F80, NotModelled>;

pub struct Line {
    pub name: &'static str,
    #[allow(dead_code)] // the test needs no processor
    pub instruction: &'static str,
    pub draw: Draw,
    pub answer: Answer,
}

const fn line(name: &'static str, instruction: &'static str, draw: Draw, answer: Answer) -> Line {
    Line { name, instruction, draw, answer }
}

const TANGENT: Answer = |_, x, m, r| fptan(x, m, r);
const SINE: Answer = |_, x, m, r| fsin(x, m, r);
const COSINE: Answer = |_, x, m, r| fcos(x, m, r);

pub const LINES: [Line; 15] = [
    line("F2XM1, 2^-20 to 1", "f2xm1", |r| (F80::ONE, r.between(-20, -1, true)), |_, x, m, r| f2xm1(x, m, r)),
    line("FYL2X, any size", "fyl2x", |r| (r.between(-30, 30, true), r.between(-1000, 1000, false)), fyl2x),
    line("FYL2X, 7/8 to 9/8", "fyl2x", |r| (F80::ONE, r.near_one()), fyl2x),
    line("FPATAN, all quadrants", "fpatan", |r| (r.between(-10, 10, true), r.between(-10, 10, true)), fpatan),
    line("FPTAN, 2^-20 to 1", "fptan", |r| (F80::ONE, r.between(-20, -1, true)), TANGENT),
    line("FPTAN, 1 to 2^63", "fptan", |r| (F80::ONE, r.between(0, 62, true)), TANGENT),
    line("FSIN, 2^-20 to 1", "fsin", |r| (F80::ONE, r.between(-20, -1, true)), SINE),
    line("FSIN, 1 to 2^63", "fsin", |r| (F80::ONE, r.between(0, 62, true)), SINE),
    line("FCOS, 2^-20 to 1", "fcos", |r| (F80::ONE, r.between(-20, -1, true)), COSINE),
    line("FCOS, 1 to 2^63", "fcos", |r| (F80::ONE, r.between(0, 62, true)), COSINE),
    line("FSINCOS, sine", "fsincos sine", |r| (F80::ONE, r.between(-20, 62, true)), |_, x, m, r| Ok(fsincos(x, m, r)?.0)),
    line("FSINCOS, cosine", "fsincos cosine", |r| (F80::ONE, r.between(-20, 62, true)), |_, x, m, r| Ok(fsincos(x, m, r)?.1)),
    line("FYL2XP1, 2^-20 to 1/4", "fyl2xp1", |r| (r.between(-30, 30, true), r.between(-20, -3, true)), fyl2xp1),
    line("FYL2XP1, 2^-70 to 2^-20", "fyl2xp1", |r| (r.between(-30, 30, true), r.between(-70, -21, true)), fyl2xp1),
    line("FPATAN, far apart", "fpatan", |r| (r.between(-70, 70, true), r.between(-70, 70, true)), fpatan),
];

/// The arithmetic, on which the makers agree. FSCALE takes `y` as a whole number.
pub const ARITHMETIC: [Line; 7] = [
    line("FADD", "fadd", |r| (r.any(), r.any()), |y, x, _, r| Ok(y.add(x, r))),
    line("FSUB", "fsub", |r| (r.any(), r.any()), |y, x, _, r| Ok(y.sub(x, r))),
    line("FMUL", "fmul", |r| (r.any(), r.any()), |y, x, _, r| Ok(y.mul(x, r))),
    line("FDIV", "fdiv", |r| (r.any(), r.any()), |y, x, _, r| Ok(y.div(x, r))),
    line("FSQRT", "fsqrt", |r| (F80::ONE, r.any()), |_, x, _, r| Ok(x.sqrt(r))),
    line("FRNDINT", "frndint", |r| (F80::ONE, r.any()), |_, x, _, r| Ok(x.round_to_integer(r))),
    line(
        "FSCALE",
        "fscale",
        |r| {
            let (n, small) = (r.next() as i32, r.next().is_multiple_of(2));
            (F80::from_f64(f64::from(if small { n % 80 } else { n % 40000 })), r.any())
        },
        |y, x, _, r| Ok(x.scale(y.to_f64() as i32, r)),
    ),
];

pub fn seed_of(seed: u64, line: usize) -> u64 {
    seed.wrapping_mul(1_000_003).wrapping_add(line as u64)
}

/// FNV-1a over the ten bytes of each answer.
pub struct Digest(pub u64);

impl Digest {
    pub fn new() -> Digest {
        Digest(0xcbf2_9ce4_8422_2325)
    }

    pub fn add(&mut self, answer: F80) {
        for byte in answer.to_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}
