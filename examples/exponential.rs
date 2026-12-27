//! e^x as many programs form it on the x87: x log2 e, split into a whole number for `FSCALE` and a
//! rest for `F2XM1`. Tries 100,000 numbers and prints those on which the makers differ.
use soft_x87::{F80, Model, Rounding, f2xm1};

const N: Rounding = Rounding::Nearest;

fn exp(x: f64, model: Model) -> f64 {
    let power = F80::from_f64(x).mul(F80::LOG2_E, N);
    let whole = power.round_to_integer(N);
    let rest = power.sub(whole, N);
    let part = f2xm1(rest, model, N).expect("the rest is at most 1/2").add(F80::ONE, N);
    part.scale(whole.to_f64() as i32, N).to_f64()
}

fn main() {
    println!("{:>8}  {:<22}{:<22}", "x", "e^x as Intel", "e^x as AMD");
    for x in (1..=100_000).map(|n| f64::from(n) / 10_000.0) {
        let (intel, amd) = (exp(x, Model::Intel), exp(x, Model::Amd));
        if intel != amd {
            println!("{x:>8}  {intel:<22}{amd:<22}");
        }
    }
}
