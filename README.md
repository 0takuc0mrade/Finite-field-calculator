# Finite Field CLI

Finite Field CLI is an interactive terminal calculator for modular arithmetic, written in Rust. It supports addition, subtraction, greatest common divisors, modular inverses, and fast modular exponentiation using signed 128-bit integers.

> [!NOTE]
> The calculator accepts any modulus greater than `1`. For a true finite field, use a prime modulus; with a composite modulus, not every nonzero value has an inverse.

## Features

- Add and subtract two values modulo the same modulus
- Find `gcd(value, modulus)` with the Euclidean algorithm
- Find modular multiplicative inverses with the extended Euclidean algorithm
- Compute powers efficiently with exponentiation by squaring
- Continue performing calculations in one interactive session
- Choose operations by number or name, such as `1` or `add`

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) 1.85 or later (the project uses the Rust 2024 edition)
- Cargo, installed with Rust

## Quick start

Clone the repository, enter its directory, and run the application:

```bash
git clone https://github.com/0takuc0mrade/Finite-field-calculator.git
cd Finite-field-calculator
cargo run
```

## Usage

The application presents an interactive menu:

```text
Available operations:
1. add
2. subtract
3. gcd
4. inverse
5. exp
6. exit
Choose an operation:
```

Select an operation, then enter the requested values and moduli. For operations with two inputs, both moduli must match.

For example, adding `12` and `9` modulo `17` gives `4`:

```text
Choose an operation: 1

First field element:
Enter value: 12
Enter modulus: 17

Second field element:
Enter value: 9
Enter modulus: 17
Answer: 4
```

### Operations

| Choice | Operation | Calculation | Example |
| --- | --- | --- | --- |
| `1` / `add` | Addition | `(a + b) mod m` | `12 + 9 mod 17 = 4` |
| `2` / `subtract` | Subtraction | `(a - b) mod m` | `12 - 9 mod 17 = 3` |
| `3` / `gcd` | Greatest common divisor | `gcd(a, m)` | `gcd(12, 18) = 6` |
| `4` / `inverse` | Multiplicative inverse | Find `x` where `a × x ≡ 1 (mod m)` | `5⁻¹ mod 17 = 7` |
| `5` / `exp` | Exponentiation | `aᵉ mod m` | `3⁴ mod 17 = 13` |
| `6` / `exit` | Exit | End the session | — |

Values and moduli are entered as signed 128-bit integers. A modulus must be greater than `1`, and exponents should be nonnegative.

### Errors

The CLI reports one of the following errors when an operation cannot be completed:

- `InvalidModulus`: a modulus is less than or equal to `1`.
- `ModuleMismatch`: the two inputs use different moduli.
- `NoInverse`: the value and modulus are not coprime, so no multiplicative inverse exists.

## Development

Build an optimized binary:

```bash
cargo build --release
```

The resulting executable is written to `target/release/finite_field_cli`.

Run the test suite:

```bash
cargo test
```

Check formatting without changing files:

```bash
cargo fmt -- --check
```

## Project structure

```text
src/
├── main.rs              # Interactive terminal interface
├── router.rs            # Dispatches the selected operation
└── router/
    └── operation.rs     # Modular arithmetic and error types
```
