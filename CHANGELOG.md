# Changes

## 0.1.0

The first version: the x87's logarithms, exponentials and angles in software, with the last bits of an Intel or an AMD processor.

- Intel: all eight instructions, with no known difference from the processors.
- AMD: F2XM1, FYL2X, FPATAN and FPTAN, very close, with differences on the hardest numbers.
- None of this is a proof. The README says what was compared.
- Packages for Python, JavaScript, .NET and C, for Windows, Linux and macOS on x64 and arm64. Rust takes it from the repository.
- Values only, no status flags.
