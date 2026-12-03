# Byngo Examples

This directory contains small Byngo programs demonstrating language features
and compiler behavior.

## Running an example

From the repository root, run an example with:

```bash
cargo run --manifest-path byngo/Cargo.toml -- run byngo/examples/hello.s
```

Check a program without executing it:

```bash
cargo run --manifest-path byngo/Cargo.toml -- check byngo/examples/hello.s
```

Compile a program to a native executable:

```bash
cargo run --manifest-path byngo/Cargo.toml -- build byngo/examples/hello.s
```

## Numeric conversions

`numeric_conversions.s` demonstrates explicit conversion between integers
and floating-point numbers.

Byngo does not implicitly convert between these numeric types:

- `to_float(integer)` converts an integer to a floating-point value.
- `to_integer(float)` truncates the fractional part toward zero.
- Numeric operations require compatible operand types.

Run it:

```bash
cargo run --manifest-path byngo/Cargo.toml -- run byngo/examples/numeric_conversions.s
```

Expected interpreter output:

```text
42.0
3
-3
12.5
```

The conversion functions accept exactly one argument. `to_integer` rejects
non-finite values and results outside the signed 64-bit integer range.
