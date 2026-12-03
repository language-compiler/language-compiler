---
Title: Types
Document ID: SL-SPEC-0110
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Types

> Types define the values a program can represent and the operations permitted on those values.

---

# 1. Purpose

This specification defines primitive numeric types and their conversion rules.

A value SHALL have a well-defined type. Numeric operations SHALL follow explicit type rules and SHALL NOT depend on implicit compiler conversions.

---

# 2. Numeric Types

## 2.1 Integer

Integer represents signed 64-bit whole numbers.

Its range is -2^63 through 2^63 - 1.

## 2.2 Float

Float represents IEEE-754 binary64 floating-point values.

Floating-point values support fractional and scientific-notation representations.

---

# 3. Numeric Type Compatibility

Integer and Float are distinct types.

The compiler SHALL NOT implicitly convert between them.

The following operations require matching numeric types:

- Addition
- Subtraction
- Multiplication
- Division
- Numeric comparison
- Numeric equality

Examples:

```text
10 + 20       // Integer
1.5 + 2.5     // Float
10 + 2.5      // Invalid: mixed numeric types
10 == 10.0    // Invalid: mixed numeric types
```

A programmer SHALL use an explicit conversion when an operation requires different numeric types.

---

# 4. Explicit Numeric Conversions

## 4.1 Integer to Float

Signature:

```text
to_float(value: Integer) -> Float
```

The conversion SHALL convert Integer to IEEE-754 binary64.

Large Integer values MAY lose precision because binary64 cannot represent every signed 64-bit integer exactly.

Example:

```text
let whole = 42
let decimal = to_float(whole)
```

## 4.2 Float to Integer

Signature:

```text
to_integer(value: Float) -> Integer
```

The conversion SHALL truncate the fractional component toward zero.

Examples:

```text
to_integer(3.9)    // 3
to_integer(-3.9)   // -3
to_integer(8.0)    // 8
```

The conversion SHALL reject:

- NaN
- Positive infinity
- Negative infinity
- Values whose truncated result is outside the signed 64-bit Integer range

The valid conversion range is:

```text
-2^63 <= truncated_value < 2^63
```

A rejected conversion SHALL produce a runtime error.

---

# 5. Conversion Requirements

## SL-REQ-0110-001

Integer and Float SHALL be distinct numeric types.

## SL-REQ-0110-002

The compiler SHALL reject implicit conversions between Integer and Float.

## SL-REQ-0110-003

to_float SHALL accept exactly one Integer argument and return Float.

## SL-REQ-0110-004

to_integer SHALL accept exactly one Float argument and return Integer.

## SL-REQ-0110-005

to_integer SHALL truncate toward zero.

## SL-REQ-0110-006

to_integer SHALL reject non-finite and out-of-range values.

---

# 6. Diagnostics

Invalid:

```text
to_float(3.5)
```

Reason: to_float requires an Integer argument.

Invalid:

```text
to_integer(42)
```

Reason: to_integer requires a Float argument.

Invalid:

```text
10 + 2.5
```

Reason: mixed numeric arithmetic requires explicit conversion.

Invalid at runtime:

```text
to_integer(9223372036854775808.0)
```

Reason: the truncated result is outside the signed 64-bit Integer range.

---

# 7. Rationale

Keeping Integer and Float distinct makes numeric behavior predictable.

Explicit conversions ensure that precision loss and fractional truncation are visible in source code rather than hidden inside compiler decisions.

---

# 8. References

- SL-SPEC-0106 Literals
- SL-SPEC-0107 Operators
- SL-SPEC-0108 Expressions
