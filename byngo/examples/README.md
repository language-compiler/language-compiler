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
42
3
-3
12.5
```

The conversion functions accept exactly one argument. `to_integer` rejects
non-finite values and results outside the signed 64-bit integer range.

## Runtime type inspection

`type_of.s` demonstrates the built-in `typeof(expression)` function.

It returns the lowercase runtime type name as a string. It accepts exactly
one argument of any type and always returns a string. Supported runtime type
names are `integer`, `float`, `boolean`, `character`, `string`, and `null`.

Run it:

```bash
cargo run --manifest-path byngo/Cargo.toml -- run byngo/examples/type_of.s
```

Expected interpreter output:

```text
integer
float
boolean
string
This function has no explicit return value.
null
```

The example uses a function without an explicit return value to demonstrate
the `null` runtime type.

## String length

`string_length.s` demonstrates the built-in `len(string)` function.

It returns the number of Unicode code points in a string, rather than its
UTF-8 byte count or grapheme-cluster count.

Run it:

```bash
cargo run --manifest-path byngo/Cargo.toml -- run byngo/examples/string_length.s
```

Expected output:

```text
5
4
5
1
0
2
```

The function accepts exactly one string argument and returns an integer.
