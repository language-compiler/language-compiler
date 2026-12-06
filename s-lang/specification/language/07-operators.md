---
Title: Operators
Document ID: SL-SPEC-0107
Version: 0.2.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Operators

> Operators define computations and relationships between values.

---

# 1. Purpose

This specification defines the canonical operators of S-Lang, their
operand requirements, accepted natural-language forms, and precedence.

Natural-language forms supported by the compiler SHALL be normalized
before lexical analysis. Forms not listed as supported SHALL NOT be
assumed to be aliases.

---

# 2. Design Principles

Every operator SHALL:

- Have exactly one semantic meaning.
- Belong to one operator family.
- Use one canonical representation.
- Have defined operand requirements.
- Never rely on compiler guessing.

---

# 3. Assignment

Canonical operator

`=`

Supported forms:

- `=`
- `becomes`
- `set variable to expression` (statement form)

Examples:

```slang
age = 18
age becomes 18
set age to 18
```

The natural-language statement form `set variable to expression` is
recognized only at a statement boundary.

Assignment is not a binary arithmetic or comparison operator.

The word `assign` is not currently a supported normalization alias.

---

# 4. Equality

Canonical operator

`==`

Supported forms:

- `==`
- `equals`
- `equals to`
- `equal to`
- `is equal to`

Example:

```slang
age is equal to 18
```

Normalizes to:

```slang
age == 18
```

Equality operands MUST have matching types.

---

# 5. Inequality

Canonical operator

`!=`

Supported form:

- `!=`

Natural-language inequality phrases such as `is not equal to`,
`not equal to`, and `does not equal` are not currently supported
normalization aliases.

Inequality operands MUST have matching types.

---

# 6. Comparison Operators

Comparison operators:

| Operator | Meaning |
|---|---|
| `<` | Less than |
| `<=` | Less than or equal |
| `>` | Greater than |
| `>=` | Greater than or equal |

The currently supported natural-language forms for greater-than are:

- `greater than`
- `is greater than`

Example:

```slang
age is greater than 18
```

Normalizes to:

```slang
age > 18
```

Other natural-language comparison phrases, including `at least`,
`at most`, `less than`, and `greater than or equal to`, are not
currently supported normalization aliases.

Comparison operands MUST have matching numeric types (`Integer` or
`Float`). Comparison expressions return `Boolean`.

---

# 7. Logical Operators

| Operator | Meaning |
|---|---|
| `&&` | Logical AND |
| `||` | Logical OR |
| `!` | Logical NOT |

Logical AND and OR require Boolean operands and return Boolean values.

Logical NOT requires a Boolean operand and returns a Boolean value.

The words `and`, `or`, and `not` are not currently supported
normalization aliases. Use the canonical symbols.

Short-circuit evaluation is not specified by this version of the
language contract.

---

# 8. Arithmetic Operators

| Operator | Meaning |
|---|---|
| `+` | Addition |
| `-` | Subtraction |
| `*` | Multiplication |
| `/` | Division |
| `%` | Modulo (remainder) |

Arithmetic operators do not define natural-language aliases.

## 8.1 Operand requirements

- Addition accepts matching `Integer` operands, matching `Float`
  operands, or two `String` operands.
- Subtraction, multiplication, division, and modulo accept matching
  numeric operands (`Integer` or `Float`).
- Mixed numeric types are not implicitly converted by these operators.
- Division by zero MUST produce a runtime error.
- Modulo by zero MUST produce a runtime error.
- Integer arithmetic overflow MUST be reported as a runtime error.

Modulo is supported throughout the source-language pipeline,
including the AST, parser, semantic analyzer, SIR builder,
interpreter, and native backend.

---

# 9. Operator Precedence and Associativity

Operators are evaluated according to the following precedence levels,
from lowest to highest:

| Precedence | Operators |
|---|---|
| 1 | `||` |
| 2 | `&&` |
| 3 | `==`, `!=` |
| 4 | `<`, `<=`, `>`, `>=` |
| 5 | `+`, `-` |
| 6 | `*`, `/`, `%` |
| 7 | Unary `-`, `!` |
| 8 | Function calls and primary expressions |

Binary operators at the same precedence level are left-associative.

Parentheses MAY be used to explicitly group expressions and override
the normal precedence order.

Examples:

```slang
let result = 2 + 3 * 4
let grouped = (2 + 3) * 4
let valid = age > 18 && active == true
```

---

# 10. String Concatenation

The addition operator (`+`) SHALL concatenate two string operands.

- Both operands MUST have type `String`.
- The result MUST have type `String`.
- Concatenation SHALL preserve the left-to-right order of both operands.
- Empty strings MAY be concatenated with any string.
- UTF-8 string contents MUST be preserved.
- Mixed-type addition SHALL be rejected.
- Subtraction, multiplication, division, and modulo SHALL NOT accept
  string operands.

Example:

```slang
let greeting = "hello" + " " + "world"
println(greeting)
```

Expected output:

```text
hello world
```

---

# 11. String Length

The built-in function `len(string)` SHALL return the length of a string
as an `Integer`.

- `len` MUST receive exactly one argument.
- The argument MUST have type `String`.
- The return type MUST be `Integer`.
- The length MUST count Unicode code points (Unicode scalar values).
- The length MUST NOT count UTF-8 bytes or grapheme clusters.
- An empty string MUST have a length of zero.
- A base character followed by a combining mark MUST count as two code
  points.
- Calls with an incorrect argument count or a non-string argument MUST
  be rejected during semantic analysis.

Examples:

- `len("hello")` returns `5`.
- `len("café")` returns `4`.
- `len("こんにちは")` returns `5`.
- `len("😊")` returns `1`.
- `len("")` returns `0`.
- `len("é")` returns `2`.

---

# 12. Compound Assignment Tokens

The lexer recognizes the following compound-assignment tokens:

- `+=`
- `-=`
- `*=`
- `/=`

These tokens are not currently implemented as source-level assignment
operators throughout the parser, AST, semantic analyzer, and SIR
pipeline.

Their recognition by the lexer alone SHALL NOT be interpreted as
language-level support.

Compound assignment is reserved for a future language revision.

---

# 13. Compiler Conformance Requirements

## SL-REQ-0107-001

Every supported natural-language operator form SHALL normalize to
exactly one canonical operator representation.

## SL-REQ-0107-002

An operator SHALL belong to exactly one operator family.

## SL-REQ-0107-003

The compiler SHALL reject ambiguous operator usage.

## SL-REQ-0107-004

The parser SHALL implement the precedence and associativity defined
in this specification.

## SL-REQ-0107-005

The compiler SHALL validate operator operand types before execution.

## SL-REQ-0107-006

Every operator defined as supported by this specification SHALL be
implemented consistently in the interpreter and native backend.

---

# 14. Implementation Conformance Notes

The following implementation notes summarize current support and known gaps:

- Modulo is supported through the source-level AST, parser, semantic
  analyzer, SIR builder, interpreter, and native backend.
- Compound-assignment tokens are recognized by the lexer but are not
  implemented as source-level operators.
- Natural-language normalization supports only the forms explicitly
  listed in this specification.
- Short-circuit behavior for logical operators remains unspecified.

These notes distinguish implemented operator support from features
that remain reserved for future language revisions.

---

# 15. Rationale

Separating operator families from their canonical representations
enables expressive programming while preserving deterministic
compilation.

Explicit precedence, associativity, and operand requirements allow
the interpreter and native backend to implement consistent behavior.
