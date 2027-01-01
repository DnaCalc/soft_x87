# soft_x87

**The logarithms, exponentials and angles of a PC's x87, in software, with the last bits of an Intel or an AMD processor. The same on every machine.**

```python
import soft_x87

soft_x87.ln(121.78, "intel")  # 4.802216138180428
soft_x87.ln(121.78, "amd")    # 4.8022161381804285
```

Both answers are right as far as anybody promises. They are what the same program gives on two PCs, one with an Intel and one with an AMD processor. This library gives you the one you ask for, on Windows, Linux, macOS or in a browser, whatever processor is inside.

## What this is about

The **x87** is the part of a PC processor that calculates with 80-bit numbers. It dates from 1980 and is still in every 64-bit PC processor. It has single instructions for logarithms, powers of 2, tangents, arctangents, sines and cosines. Most new programs don't use it, but many older ones do, and so do some current ones, Excel for Windows among them.

A computer has to round almost every result. For `+`, `-`, `*`, `/` and square roots the rounding is fixed by a standard, so all processors agree. For the x87's logarithms and angles it is not. The manuals promise only that the result is close, and Intel's and AMD's processors sometimes end on two neighbouring numbers. The gap between neighbours is called a **ULP**, a unit in the last place.

One ULP is small, but it doesn't have to stay small. When two nearly equal numbers are subtracted, the digits they share disappear and the last ones move to the front. With the yearly growth rate `ln(121.78) - ln(100)`, one ULP in the logarithm becomes 32 in the rate:

| | Growth rate |
|---|---|
| on Intel | 0.19704595219233578 |
| on AMD | 0.19704595219233667 |

Use soft_x87 if you want to:

- **reproduce a result** that was calculated on another PC, down to the last bit;
- **test a program** that uses the x87 against recorded results, on any machine;
- **move such a program** to a processor without an x87, such as Apple's or another Arm processor, or to WebAssembly, and keep its answers;
- **find out** whether a difference between two computers comes from their processors.

If you only want good logarithms, use your language's own. They are faster, and no less accurate.

## Get it

The [releases](https://github.com/DnaCalc/soft_x87/releases) have a package for each language. They are not on PyPI, npm, NuGet or crates.io yet.

| Language | Install | Runs on |
|---|---|---|
| Python 3.9 or later | `pip install` with the `.whl` file for your system | Windows, Linux, macOS |
| JavaScript, TypeScript | `npm install` with the `soft_x87-0.1.0.tgz` file | Node, browsers |
| C# and other .NET languages | `dotnet add package soft_x87 --source FOLDER`, where the `.nupkg` file is in that folder | .NET 8 or later on Windows, Linux, macOS |
| C, C++ | unpack `soft_x87-0.1.0-SYSTEM`: a header, a static and a shared library | Windows, Linux, macOS |
| Rust 1.88 or later | `cargo add --git https://github.com/DnaCalc/soft_x87 --tag v0.1.0 soft_x87` | everywhere |

Windows, Linux and macOS packages are for 64-bit systems, with an Intel or AMD processor (`x64`) or an Arm one (`arm64`). The library needs no other package.

On Linux the Python, .NET and shared C libraries need glibc 2.34 or later and `libgcc_s.so.1`. Ubuntu 22.04, Debian 12 and Red Hat Enterprise Linux 9 have both. On an older system, build the library from the source with `cargo build --release`. Alpine Linux has musl in the place of glibc, so these packages do not run there.

## Use it

Each language has the same functions, in two groups.

**For ordinary numbers** (64-bit floats): `ln`, `log2`, `log10`, `atan`, `atan2`, `tan`, `sin`, `cos`. They do what a program does that uses one x87 instruction and then stores the result.

**The instructions themselves,** on 80-bit numbers and with the x87's four ways of rounding:

| Function | Calculates | Intel | AMD |
|---|---|:-:|:-:|
| `f2xm1(x)` | 2^x - 1, for x from -1 to 1 | ✓ | ✓ |
| `fyl2x(y, x)` | y · log2(x) | ✓ | ✓ |
| `fpatan(y, x)` | the angle of the point (x, y) | ✓ | ✓ |
| `fptan(x)` | tan x | ✓ | ✓ |
| `fsin(x)`, `fcos(x)`, `fsincos(x)` | sine and cosine of x | ✓ | not yet |
| `fyl2xp1(y, x)` | y · log2(x + 1), for x near 0 | ✓ | not yet |

There is an 80-bit number type, `F80`, with `+`, `-`, `*`, `/`, square root, rounding to an integer and scaling by powers of 2, so that you can rebuild a longer calculation. There the two makers agree.

There is a third choice beside `intel` and `amd`: `rounded` is the mathematical value rounded once. No processor promises it. It is there for comparison.

Where no answer is known, you get an error and never a guess. That holds for the four sines, cosines and logarithms that are not modelled for AMD, and for angles from 2^63 on, which the processors refuse as well.

### Rust

```rust
use soft_x87::{F80, Model, Rounding, double, fyl2x};

assert_eq!(double::ln(121.78, Model::Amd), 4.8022161381804285);

// The same in single steps: ln x is ln 2 times log2(x).
let answer = fyl2x(F80::LN_2, F80::from_f64(121.78), Model::Amd, Rounding::Nearest)?;
assert_eq!(answer.to_string(), "4001:99abc12db9de0c00");
assert_eq!(answer.to_f64(), 4.8022161381804285);
# Ok::<(), soft_x87::NotModelled>(())
```

### C

```c
#include "soft_x87.h"

double answer;
if (soft_x87_ln(121.78, SOFT_X87_AMD, &answer) == SOFT_X87_OK)
    printf("%.17g\n", answer);
```

### C#

```csharp
using SoftX87;

Console.WriteLine(X87.Ln(121.78, Model.Amd)); // 4.8022161381804285
```

### JavaScript

```js
import { ln } from "soft_x87";

console.log(ln(121.78, "amd")); // 4.8022161381804285
```

### Complete examples

Five small programs that run by themselves, each as a Gist. The same files are in the folder [gists](https://github.com/DnaCalc/soft_x87/tree/main/gists) of the source, and not in the packages.

| | |
|---|---|
| [Python](https://gist.github.com/govert/abb3c87454fbc5c99e116ad2b2e8a908) | Which maker's processor calculated these saved logarithms? |
| [JavaScript](https://gist.github.com/govert/79ad3390bace275415f06c410f2c451b) | Which amounts from 0.01 to 1000.00 have a logarithm that depends on the PC? (Six of 100,000.) |
| [C#](https://gist.github.com/govert/20ef04370101bf201981bc6c3b200039) | A test with a recorded result, which passes on every machine |
| [C](https://gist.github.com/govert/11c16a6c2f4de48a057bcee7ee938dfd) | e^x with the x87's steps, on a machine without one |
| [Rust](https://gist.github.com/govert/50b8d694b5178a9c2f611f814b17c60c) | Does the x87 of this PC answer as Intel or as AMD? |

## How close it is

We compare the models with real processors, on numbers that were not used to build them.

**Intel: no known difference.** On an Intel processor of family 6, model 207, 36,000,000 random numbers over the eight instructions gave no difference. Random numbers rarely hit the hardest places, so we also searched for numbers where several inner roundings are close at once. That search had found differences in earlier versions, which are repaired. On this version it gave none on 132,974 such numbers. A few of the innermost steps it could not reach; those rest on answers recorded earlier.

The table is a further run, on another Intel processor (family 6, model 106): results that differ, of 4,000,000 on each line, a million random numbers each rounded in four ways. The other two columns show how much the choice of model matters. A shorter run on a Core i7-8700B, in an Intel Mac, found no difference either.

<!-- counts -->
| Instruction and numbers | Intel model | AMD model | Correctly rounded |
|---|---:|---:|---:|
| F2XM1, 2^-20 to 1 | 0 | 365,830 | 376,986 |
| FYL2X, any size | 0 | 251,410 | 251,344 |
| FYL2X, 7/8 to 9/8 | 0 | 699,322 | 672,300 |
| FPATAN, all quadrants | 0 | 68,207 | 108,702 |
| FPATAN, far apart | 0 | 61,161 | 96,726 |
| FPTAN, 2^-20 to 1 | 0 | 211,050 | 191,918 |
| FPTAN, 1 to 2^63 | 0 | 221,463 | 3,838,343 |
| FSIN, 2^-20 to 1 | 0 | | 19,793 |
| FSIN, 1 to 2^63 | 0 | | |
| FCOS, 2^-20 to 1 | 0 | | 13,925 |
| FCOS, 1 to 2^63 | 0 | | |
| FSINCOS, sine and cosine, 2^-20 to 2^63 | 0 and 0 | | |
| FYL2XP1, 2^-20 to 1/4 | 0 | | 520,394 |
| FYL2XP1, 2^-70 to 2^-20 | 0 | | 365,972 |
<!-- end of counts -->

**AMD: no known difference.** On random numbers: 75,497,472 comparisons each for F2XM1, FPATAN and FPTAN, and 12,582,912 for FYL2X, without a difference. On the hardest numbers, chosen because several inner roundings are close at once: 98,982 numbers in four roundings, also without a difference. That search had found 449 numbers on which an earlier version of F2XM1 was wrong, always by one unit in the last place of the 80 bits. It is repaired. All this was on processors of family 23. Newer ones answer the same, as far as we asked: families 25 and 26, with random numbers and with 4,602 of the hardest.

**Special numbers: no known difference.** Zeros, infinities, NaNs, encodings that are no longer valid, subnormal numbers and the ends of the range were asked one by one and in pairs, on an Intel processor (family 6, model 207) and on two AMD processors of family 23. The answers are in [tests/answers](https://github.com/DnaCalc/soft_x87/tree/main/tests/answers) in the source, and the tests compare with them on every machine.

You can repeat the comparison with your own PC. It takes about 20 seconds, and if your processor gives another answer, please [tell us](https://github.com/DnaCalc/soft_x87/issues):

```sh
cargo run --release --example compare 200000
```

None of this is a proof. There are far more numbers than anybody can try, and we have tried a few processors, not all.

**What it leaves out.** It gives values only, not the status flags, and the models of FSIN, FCOS, FSINCOS and FYL2XP1 are for Intel only. It always works with the x87's full 64-bit precision. Large angles are reduced with the short value of pi that the processors use, so `tan(1e15)` is as far from the true tangent as theirs is. That is on purpose.

**Speed.** One function takes about half a microsecond to 3 microseconds, 25 to 90 times as long as the processor's own instruction.

## How the models were found

We asked the processors. Programs ran each instruction on many millions of numbers and recorded the answers. From where the errors jump and how they repeat, we worked out what kind of calculation leaves such traces, wrote it down, and tested it on numbers it had not seen. The makers' public manuals and papers gave ideas to test. We never extracted or decoded microcode, and never read a processor's internal tables.

So this is a reconstruction. The processors may reach the same answers by other steps. [The x87: where Intel and AMD differ](https://handbook.dnacalc.com/x87/) tells the story, names our sources, and has a box to try numbers in.

## Build and test it

```sh
cargo test --release            # against the recorded answers of both makers
python tools/pack.py native     # the C and Python packages for this system
python tools/pack.py portable   # the JavaScript and .NET packages
```

The code is Rust, compiled to one small library that the other languages call. `src/models.rs` holds the models. It is a copy: they are developed in the [DnaCalc](https://github.com/DnaCalc/DnaCalc) repository, `src/models.commit` names the version, and `tools/sync` copies it. Please report a problem in the models here all the same.

## Licence

MIT, see [LICENSE](LICENSE). Intel and AMD are trademarks of their owners, who have nothing to do with this project.

[DNA Calc](https://dnacalc.com/), a spreadsheet, uses these models to give Excel's answers.
