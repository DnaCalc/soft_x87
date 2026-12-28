//! Answers read from Intel's and AMD's processors. Any machine must give the same.
use soft_x87::*;

#[path = "../examples/shared/lines.rs"]
mod lines;
use lines::{ARITHMETIC, Digest, LINES, Line, ROUNDINGS, Random, seed_of};

/// A digest over 200,000 answers of a processor for each line of `examples/compare.rs`.
#[track_caller]
fn has_the_digests(recorded: &str, lines: &[Line], model: Model) {
    let mut asked = 0;
    let mut wrong = Vec::new();
    for line in recorded.lines().filter(|line| !line.starts_with('#')) {
        let (digest, name) = line.split_once('\t').unwrap();
        let Some(at) = lines.iter().position(|line| line.name == name) else { continue };
        let (mut random, mut ours) = (Random(seed_of(87, at)), Digest::new());
        for _ in 0..50_000 {
            let (y, x) = (lines[at].draw)(&mut random);
            for rounding in ROUNDINGS {
                ours.add((lines[at].answer)(y, x, model, rounding).unwrap());
            }
        }
        asked += 1;
        if format!("{:016x}", ours.0) != digest {
            wrong.push(name);
        }
    }
    assert_eq!(asked, lines.len());
    assert_eq!(wrong, Vec::<&str>::new());
}

#[test]
fn ordinary_numbers_as_intel() {
    has_the_digests(include_str!("answers/ordinary-intel-6-207.txt"), &LINES, Model::Intel);
}

#[test]
fn arithmetic_on_any_operands() {
    has_the_digests(include_str!("answers/ordinary-intel-6-207.txt"), &ARITHMETIC, Model::Intel);
}

/// Zeros, infinities, NaNs, invalid encodings, subnormal numbers and the ends of the range, as
/// `examples/special.rs` wrote them on a processor. Returns the lines that differ.
fn misses(answers: &str, model: Model) -> Vec<&str> {
    let mut missed = Vec::new();
    for line in answers.lines().skip(1) {
        let [name, y, x, letters, first, second, _] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
        let x = hex(x);
        let y = if y == "-" { x } else { hex(y) };
        // The angle was too large, and the instruction left it where it was.
        let declined = name == "FPTAN" && second == "-" || matches!(name, "FSIN" | "FCOS" | "FSINCOS") && too_large(x);
        for letter in letters.chars() {
            let rounding = ROUNDINGS["nduz".find(letter).unwrap()];
            let one = |answer: Result<F80, NotModelled>| answer.map(|x| (x, None));
            let ours = match name {
                "F2XM1" => one(f2xm1(x, model, rounding)),
                "FYL2X" => one(fyl2x(y, x, model, rounding)),
                "FYL2XP1" => one(fyl2xp1(y, x, model, rounding)),
                "FPATAN" => one(fpatan(y, x, model, rounding)),
                "FPTAN" => one(fptan(x, model, rounding)),
                "FSIN" => one(fsin(x, model, rounding)),
                "FCOS" => one(fcos(x, model, rounding)),
                // The cosine lies on top.
                "FSINCOS" => fsincos(x, model, rounding).map(|(s, c)| (c, Some(s))),
                _ => panic!("{name}"),
            };
            let real = match name {
                _ if declined => Err(NotModelled),
                "FPTAN" => Ok((hex(second), None)),
                "FSINCOS" => Ok((hex(first), Some(hex(second)))),
                _ => Ok((hex(first), None)),
            };
            if ours != real {
                missed.push(line);
            }
        }
    }
    missed
}

fn too_large(x: F80) -> bool {
    let x = F80::from_parts(x.sign_exponent() & 0x7fff, x.significand());
    x.significand() >> 63 == 1 && (16383 + 63..0x7fff).contains(&x.sign_exponent())
}

fn hex(text: &str) -> F80 {
    let (word, significand) = text.split_once(':').unwrap();
    F80::from_parts(u16::from_str_radix(word, 16).unwrap(), u64::from_str_radix(significand, 16).unwrap())
}

#[test]
fn special_numbers_as_intel() {
    assert_eq!(misses(include_str!("answers/special-intel-6-207.tsv"), Model::Intel), Vec::<&str>::new());
}

#[test]
fn special_numbers_as_amd() {
    assert_eq!(misses(include_str!("answers/special-amd-23.tsv"), Model::Amd), Vec::<&str>::new());
}

#[test]
fn single_answers_read_on_amd() {
    let n = Rounding::Nearest;
    let x = F80::from_f64(f64::from_bits(0x3fe6_a109_1fcc_4d0b));
    assert_eq!(fyl2x(F80::LN_2, x, Model::Amd, n), Ok(hex("bffd:b168a92b97c7ebff")));
    let y = F80::from_f64(f64::from_bits(0x3fcc_72dc_cfee_1215));
    for rounding in [Rounding::Down, Rounding::Up] {
        assert_eq!(fpatan(y, F80::ONE, Model::Amd, rounding), Ok(hex("3ffc:dff30598f2dfbef7")));
    }
    assert_eq!(fptan(hex("3ffe:bd0123d818ed720f"), Model::Amd, n), Ok(hex("3ffe:e8f417691fc553a8")));
}

#[test]
fn the_makers_differ_where_the_processors_do() {
    // Reported publicly for both makers (Bochs issue 763).
    let ask = |model| f2xm1(F80::LOG2_E.scale(-1, Rounding::Nearest), model, Rounding::Nearest);
    assert_eq!(ask(Model::Intel), Ok(hex("3ffe:a61298e1e069bc98")));
    assert_eq!(ask(Model::Amd), Ok(hex("3ffe:a61298e1e069bc97")));
}

/// The lines whose answers differ from the model's, of numbers chosen because several inner
/// roundings are close at once.
fn hard_misses(answers: &str, model: Model) -> Vec<&str> {
    let differs = |line: &&str| {
        let fields: Vec<_> = line.split('\t').collect();
        let x = hex(fields[2]);
        let y = if fields[1] == "-" { x } else { hex(fields[1]) };
        ROUNDINGS.into_iter().zip(&fields[3..]).any(|(rounding, real)| {
            let ours = match fields[0] {
                "F2XM1" => f2xm1(x, model, rounding),
                "FYL2X" => fyl2x(y, x, model, rounding),
                "FYL2XP1" => fyl2xp1(y, x, model, rounding),
                "FPATAN" => fpatan(y, x, model, rounding),
                "FPTAN" => fptan(x, model, rounding),
                other => panic!("{other}"),
            };
            ours != Ok(hex(real))
        })
    };
    answers.lines().skip(1).filter(differs).collect()
}

/// Nine logarithms that earlier versions of the Intel model missed by one unit of the 80 bits.
#[test]
fn hard_numbers_as_intel() {
    assert_eq!(hard_misses(include_str!("answers/hard-intel-6.tsv"), Model::Intel), Vec::<&str>::new());
}

/// Among them 449 numbers for which earlier versions of the AMD model missed F2XM1 by one unit.
#[test]
fn hard_numbers_as_amd() {
    assert_eq!(hard_misses(include_str!("answers/hard-amd-23.tsv"), Model::Amd), Vec::<&str>::new());
}
