---
Title: Operators
Document ID: SL-SPEC-0107
Version: 0.1.0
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

This specification defines the canonical operators of S-Lang together with their accepted language families.

Before lexical analysis, all accepted operator forms SHALL normalize to their canonical operator.

---

# 2. Design Principles

Every operator SHALL:

- Have exactly one semantic meaning.
- Belong to one operator family.
- Normalize to one canonical representation.
- Never rely on compiler guessing.

---

# 3. Assignment Family

Canonical

=

Accepted forms

=
becomes
set to
assign

Example

age becomes 18

↓

age = 18

---

# 4. Equality Family

Canonical

==

Accepted forms

==
equals
equals to
equal to
is equal to

Example

age is equal to 18

↓

age == 18

---

# 5. Inequality Family

Canonical

!=

Accepted forms

!=
is not equal to
not equal to
does not equal

---

# 6. Comparison Families

Greater Than

>

Accepted

>
greater than
is greater than

---

Less Than

<

Accepted

<
less than
is less than

---

Greater Than Or Equal

>=

Accepted

>=
greater than or equal to
is greater than or equal to
at least

---

Less Than Or Equal

<=

Accepted

<=
less than or equal to
is less than or equal to
at most

---

# 7. Logical Families

AND

Canonical

&&

Accepted

&&
and

---

OR

Canonical

||

Accepted

||
or

---

NOT

Canonical

!

Accepted

!
not

---

# 8. Arithmetic Operators

Canonical

+
-
*
/
%

Arithmetic operators SHALL NOT define natural-language aliases.

# 9. String Concatenation

The addition operator (`+`) SHALL concatenate two string operands.

- Both operands MUST have type `String`.
- The result MUST have type `String`.
- Concatenation SHALL preserve the left-to-right order of both operands.
- Empty strings MAY be concatenated with any string.
- UTF-8 string contents MUST be preserved.
- Mixed-type addition SHALL be rejected.
- The subtraction, multiplication, division, and modulo operators SHALL NOT
  accept string operands.

Example

    let greeting = "hello" + " " + "world"
    println(greeting)

Expected output

    hello world


---

# 10. String Length

The built-in function `len(string)` SHALL return the length of a string
as an `Integer`.

- `len` MUST receive exactly one argument.
- The argument MUST have type `String`.
- The return type MUST be `Integer`.
- The length MUST count Unicode code points (Unicode scalar values).
- The length MUST NOT count UTF-8 bytes or grapheme clusters.
- An empty string MUST have a length of zero.
- A base character followed by a combining mark MUST count as two code points.
- Calls with an incorrect argument count or a non-string argument MUST be
  rejected during semantic analysis.

Examples:

- `len("hello")` returns `5`.
- `len("café")` returns `4`.
- `len("こんにちは")` returns `5`.
- `len("😊")` returns `1`.
- `len("")` returns `0`.
- `len("é")` returns `2`.

# 11. Compiler Requirements

## SL-REQ-0107-001

Every accepted operator SHALL normalize to exactly one canonical operator.

## SL-REQ-0107-002

An operator SHALL belong to exactly one operator family.

## SL-REQ-0107-003

The compiler SHALL reject ambiguous operator usage.

---

# 12. Rationale

Separating operator families from their canonical representation enables expressive programming while preserving deterministic compilation.

