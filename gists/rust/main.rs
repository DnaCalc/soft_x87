//! Asks the x87 of this PC for a few logarithms, and says whether it answers as Intel or as AMD.
//!
//! cargo new whose_x87 && cd whose_x87
//! cargo add --git https://github.com/DnaCalc/soft_x87 --tag v0.1.0 soft_x87
//! (put this file in place of src/main.rs) && cargo run
use soft_x87::{F80, Model, Rounding, fyl2x};
use std::arch::asm;

/// ln 2 · log2(x) from the processor itself.
fn fyl2x_here(x: F80) -> F80 {
    let (y, x, mut result) = (F80::LN_2.to_bytes(), x.to_bytes(), [0u8; 10]);
    // SAFETY: two numbers go onto the x87's stack and come off again.
    unsafe {
        asm!(
            "fld tbyte ptr [{y}]", "fld tbyte ptr [{x}]", "fyl2x", "fstp tbyte ptr [{result}]",
            y = in(reg) &y, x = in(reg) &x, result = in(reg) &mut result,
            out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
            out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
        );
    }
    F80::from_bytes(result)
}

fn main() {
    let ask = |x, model| fyl2x(F80::LN_2, x, model, Rounding::Nearest).unwrap();
    let (mut intel, mut amd, mut neither) = (0, 0, 0);
    for x in (1..=10_000).map(|n| F80::from_f64(f64::from(n) / 100.0)) {
        let (here, as_intel, as_amd) = (fyl2x_here(x), ask(x, Model::Intel), ask(x, Model::Amd));
        if as_intel != as_amd {
            intel += u32::from(here == as_intel);
            amd += u32::from(here == as_amd);
        }
        neither += u32::from(here != as_intel && here != as_amd);
    }
    println!("Of the 10,000 logarithms, Intel and AMD differ in {} (in 80 bits).", intel + amd);
    println!("This processor answers as Intel in {intel}, as AMD in {amd}; as neither in {neither} of all.");
}
