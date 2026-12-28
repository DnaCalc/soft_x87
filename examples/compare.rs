//! Asks this computer's own processor and counts how often each model gives another answer.
//! `cargo run --release --example compare [numbers per line, default 1000000] [seed]`
//!
//! `cargo run --release --example compare record` prints this processor's digests for
//! `tests/answers`, over the numbers that `tests/recorded.rs` asks.

#[cfg(target_arch = "x86_64")]
#[path = "shared/lines.rs"]
mod lines;

#[cfg(target_arch = "x86_64")]
fn main() {
    let mut args = std::env::args().skip(1);
    let count = args.next();
    if count.as_deref() == Some("record") {
        return compare::record();
    }
    let count = count.map_or(1_000_000, |text| text.parse().expect("how many numbers"));
    let seed = args.next().map_or(1, |text| text.parse().expect("a seed"));
    compare::all(count, seed);
}

#[cfg(not(target_arch = "x86_64"))]
fn main() {
    eprintln!("Only an x86-64 processor has these instructions to compare with.");
}

#[cfg(target_arch = "x86_64")]
mod compare {
    use crate::lines::{ARITHMETIC, Digest, LINES, Line, ROUNDINGS, Random, seed_of};
    use soft_x87::{F80, Model, Rounding};
    use std::arch::asm;

    const MODELS: [Model; 3] = [Model::Intel, Model::Amd, Model::Rounded];

    macro_rules! instructions {
        ($($name:literal: $($code:literal),+;)+) => {
            /// `y` goes to ST(1) and `x` to ST(0).
            fn ask(instruction: &str, y: F80, x: F80, rounding: Rounding) -> F80 {
                let (y, x, mut result) = (y.to_bytes(), x.to_bytes(), [0u8; 10]);
                let control = 0x033f_u16 | (rounding as u16) << 10;
                let mut saved = 0_u16;
                match instruction {
                    $($name =>
                        // SAFETY: the stack is empty before and after, and the control word is put back.
                        unsafe {
                            asm!(
                                "fnstcw word ptr [{saved}]", "fninit", "fldcw word ptr [{control}]",
                                "fld tbyte ptr [{y}]", "fld tbyte ptr [{x}]",
                                $($code,)+
                                "fstp tbyte ptr [{result}]", "fninit", "fldcw word ptr [{saved}]",
                                saved = in(reg) &mut saved, control = in(reg) &control,
                                y = in(reg) &y, x = in(reg) &x, result = in(reg) &mut result,
                                out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
                                out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
                            );
                        },)+
                    _ => unreachable!("{instruction}"),
                }
                F80::from_bytes(result)
            }
        };
    }
    instructions! {
        "f2xm1": "f2xm1";
        "fyl2x": "fyl2x";
        "fyl2xp1": "fyl2xp1";
        "fpatan": "fpatan";
        "fptan": "fptan", "fstp st(0)";
        "fsin": "fsin";
        "fcos": "fcos";
        "fsincos cosine": "fsincos";
        "fsincos sine": "fsincos", "fstp st(0)";
        "fadd": "faddp st(1), st(0)";
        "fsub": "fsubp st(1), st(0)";
        "fmul": "fmulp st(1), st(0)";
        "fdiv": "fdivp st(1), st(0)";
        "fsqrt": "fsqrt";
        "frndint": "frndint";
        "fscale": "fscale";
    }

    pub fn all(count: u64, seed: u64) {
        println!("{}", processor());
        println!("Results that differ from this processor, of {} each ({count} numbers, four roundings)", count * 4);
        println!("{:<26}{:>12}{:>12}{:>12}", "", "Intel", "AMD", "Rounded");
        for (first, lines) in [(0, &LINES[..]), (LINES.len(), &ARITHMETIC[..])] {
            let counted = each(lines, |at, line| misses(line, count, seed_of(seed, first + at)));
            for (line, counts) in lines.iter().zip(counted) {
                let text = counts.map(|count| count.map_or("none".into(), |count| count.to_string()));
                println!("{:<26}{:>12}{:>12}{:>12}", line.name, text[0], text[1], text[2]);
            }
        }
        hard_numbers();
    }

    /// Asks this processor for the numbers that were hardest to get right for its maker.
    fn hard_numbers() {
        let recorded = match processor().split_once(',').unwrap().0 {
            "GenuineIntel" => include_str!("../tests/answers/hard-intel-6.tsv"),
            "AuthenticAMD" => include_str!("../tests/answers/hard-amd-23.tsv"),
            _ => return,
        };
        let (mut asked, mut different) = (0, 0);
        for line in recorded.lines().skip(1) {
            let fields: Vec<_> = line.split('\t').collect();
            let y = if fields[1] == "-" { F80::from_f64(1.0) } else { hex(fields[1]) };
            for (rounding, answer) in ROUNDINGS.into_iter().zip(&fields[3..]) {
                asked += 1;
                if ask(&fields[0].to_lowercase(), y, hex(fields[2]), rounding) != hex(answer) {
                    different += 1;
                    println!("{line}: another answer with {rounding:?}");
                }
            }
        }
        println!("\nHard numbers for this maker: {different} of {asked} answers differ from the recorded ones");
    }

    fn hex(text: &str) -> F80 {
        let (word, significand) = text.split_once(':').unwrap();
        F80::from_parts(u16::from_str_radix(word, 16).unwrap(), u64::from_str_radix(significand, 16).unwrap())
    }

    /// Four at a time, or as many as there are cores.
    fn each<T: Send>(lines: &[Line], work: impl Fn(usize, &Line) -> T + Sync) -> Vec<T> {
        let cores = std::thread::available_parallelism().map_or(4, usize::from);
        let mut done = Vec::new();
        for (part, some) in lines.chunks(cores).enumerate() {
            std::thread::scope(|scope| {
                let work = &work;
                let running: Vec<_> =
                    some.iter().enumerate().map(|(at, line)| scope.spawn(move || work(part * cores + at, line))).collect();
                done.extend(running.into_iter().map(|thread| thread.join().unwrap()));
            });
        }
        done
    }

    /// For each model, how many results differ; none where it has no answers.
    fn misses(line: &Line, count: u64, seed: u64) -> [Option<u64>; 3] {
        let mut random = Random(seed);
        let mut missed = [Some(0); 3];
        for _ in 0..count {
            let (y, x) = (line.draw)(&mut random);
            for rounding in ROUNDINGS {
                let real = ask(line.instruction, y, x, rounding);
                for (missed, model) in missed.iter_mut().zip(MODELS) {
                    let Some(so_far) = *missed else { continue };
                    *missed = (line.answer)(y, x, model, rounding).ok().map(|ours| so_far + u64::from(ours != real));
                }
            }
        }
        missed
    }

    pub fn record() {
        println!("# {}: digests of its own answers", processor());
        for lines in [&LINES[..], &ARITHMETIC[..]] {
            digests_of(lines);
        }
    }

    fn digests_of(lines: &[Line]) {
        let digests = each(lines, |at, line| {
            let (mut random, mut digest) = (Random(seed_of(87, at)), Digest::new());
            for _ in 0..50_000 {
                let (y, x) = (line.draw)(&mut random);
                for rounding in ROUNDINGS {
                    digest.add(ask(line.instruction, y, x, rounding));
                }
            }
            digest.0
        });
        for (line, digest) in lines.iter().zip(digests) {
            println!("{digest:016x}\t{}", line.name);
        }
    }

    fn processor() -> String {
        let id = std::arch::x86_64::__cpuid(0);
        let maker: Vec<u8> = [id.ebx, id.edx, id.ecx].iter().flat_map(|part| part.to_le_bytes()).collect();
        let version = std::arch::x86_64::__cpuid(1).eax;
        let base = (version >> 8) & 15;
        let family = base + if base == 15 { (version >> 20) & 255 } else { 0 };
        let model = ((version >> 4) & 15) | ((version >> 16) & 15) << 4;
        // A virtual machine can give another family and model than the processor has. The name helps then.
        let name = if std::arch::x86_64::__cpuid(0x8000_0000).eax < 0x8000_0004 {
            String::new()
        } else {
            let parts = (0x8000_0002..=0x8000_0004).map(|leaf| std::arch::x86_64::__cpuid(leaf));
            let bytes: Vec<u8> = parts.flat_map(|p| [p.eax, p.ebx, p.ecx, p.edx]).flat_map(u32::to_le_bytes).collect();
            format!(", {}", String::from_utf8_lossy(&bytes).trim_matches(['\0', ' ']))
        };
        format!("{}, family {family}, model {model}{name}", String::from_utf8_lossy(&maker))
    }
}
