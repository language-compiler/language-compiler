---
Title: Expressions
Document ID: SL-SPEC-0108
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Expressions

> Expressions combine values, identifiers, function calls, and operators to produce results.

---

# 1. Purpose

This specification defines expression evaluation and numeric conversion calls.

---

# 2. Expression Types

An expression SHALL have a type determined by its operands, operators, and called function.

The compiler SHALL validate expression types before execution.

---

# 3. Numeric Expressions

Numeric expressions SHALL follow the compatibility rules defined in SL-SPEC-0110.

Arithmetic operations SHALL use operands of compatible numeric types.

Implicit Integer-to-Float and Float-to-Integer conversions are not permitted.

Examples:

```text
let total = 10 + 20
let average = 10.0 / 2.0
let converted = to_float(10) + 2.5
```

The following expression is invalid:

```text
let result = 10 + 2.5
```

---

# 4. Numeric Conversion Calls

Numeric conversion built-ins are function-call expressions.

## 4.1 to_float

```text
to_float(integer_expression)
```

The argument SHALL evaluate to Integer.

The expression SHALL have type Float.

## 4.2 to_integer

```text
to_integer(float_expression)
```

The argument SHALL evaluate to Float.

The expression SHALL have type Integer.

The conversion SHALL truncate toward zero and SHALL reject non-finite or out-of-range values at runtime.

## 4.3 Argument Count

Each conversion built-in SHALL receive exactly one argument.

Calls with zero or multiple arguments SHALL be rejected during semantic analysis.

---

# 5. Runtime Type Inspection

## 5.1 typeof

The built-in function `typeof(expression)` SHALL return a `String`
describing the runtime type of its argument.

- `typeof` MUST receive exactly one argument.
- The argument MAY have any expression type.
- The result type MUST always be `String`, including when the argument
  has an unresolved static type.
- The returned type name MUST be lowercase.

| Runtime value type | `typeof` result |
|---|---|
| Integer | `integer` |
| Float | `float` |
| Boolean | `boolean` |
| Character | `character` |
| String | `string` |
| Null | `null` |

Calls with zero or multiple arguments MUST be rejected during semantic
analysis.

Example:

```text
println(typeof(42))
println(typeof(3.14))
println(typeof(true))
println(typeof("Byngo"))
```

Expected output:

```text
integer
float
boolean
string
```

# 6. Evaluation Requirements

## SL-REQ-0108-001

Every expression SHALL have a statically determined type or an explicitly permitted unresolved type.

## SL-REQ-0108-002

Numeric conversion calls SHALL preserve their declared input and output types.

## SL-REQ-0108-003

Invalid conversion argument types SHALL produce semantic diagnostics.

## SL-REQ-0108-004

Runtime conversion failures SHALL produce runtime errors rather than undefined numeric results.

---

# 7. References

- SL-SPEC-0106 Literals
- SL-SPEC-0107 Operators
- SL-SPEC-0110 Types
