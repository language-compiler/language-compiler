---
Title: Source Normalization
Document ID: SL-SPEC-0100
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Source Normalization

> S-Lang accepts expressive human-friendly syntax while compiling a single canonical language.

---

# 1. Purpose

Before lexical analysis begins, every S-Lang source file SHALL pass through the Source Normalizer.

The Source Normalizer converts every valid language variant into one canonical representation.

The lexer, parser, semantic analyzer, optimizer and code generator SHALL operate only on canonical S-Lang.

---

# 2. Design Goals

The normalization system exists to:

- Make programming feel natural.
- Reduce typing.
- Allow spoken-style programming.
- Keep the compiler deterministic.
- Eliminate ambiguity.

---

# 3. Core Principle

Many expressions.

One meaning.

One canonical representation.

---

# 4. Compilation Pipeline

Source Code

↓

Source Normalizer

↓

Canonical S-Lang

↓

Lexer

↓

Parser

↓

AST

↓

Semantic Analysis

↓

Optimization

↓

Code Generation

---

# 5. Canonical Representation

Every language feature SHALL have exactly one canonical representation.

Example

Accepted

age equals 18

age is equal to 18

age equal to 18

age == 18

Canonical

age == 18

---

Accepted

user becomes admin

set user to admin

user = admin

Canonical

user = admin

---

# 6. Language Families

A language family is a collection of equivalent source expressions that normalize to one canonical operation.

Examples

Assignment Family

=

becomes

set to

assign

↓

=

Equality Family

==

equals

equals to

equal to

is equal to

↓

==

Greater Than Family

>

greater than

is greater than

↓

>

---

# 7. Compiler Requirements

## SL-REQ-0100-001

Normalization SHALL occur before lexical analysis.

## SL-REQ-0100-002

Normalization SHALL NOT change program semantics.

## SL-REQ-0100-003

Every accepted expression SHALL normalize into exactly one canonical form.

## SL-REQ-0100-004

Compilers SHALL reject ambiguous source expressions.

---

# 8. Rationale

Separating human syntax from compiler syntax allows S-Lang to remain expressive without increasing parser complexity.

The parser only understands one language.

The programmer may write several equivalent forms.


---

# 9. Intent Analysis

Before normalization begins, the compiler SHALL perform Intent Analysis.

Intent Analysis determines whether a source construct expresses one and only one valid semantic meaning.

If multiple interpretations are possible, compilation SHALL fail.

Intent Analysis SHALL be deterministic.

Intent Analysis SHALL NOT rely on probabilistic systems, artificial intelligence, or implementation-specific heuristics.

---

# 10. Intent Ambiguity

A source construct is ambiguous when more than one valid interpretation exists.

Example

Invalid

user is admin

Possible meanings

- Equality comparison
- Assignment
- Role membership
- Type relationship

Because the intent is ambiguous, the compiler SHALL reject the source and request clarification.

---

# 11. Compilation Pipeline

Source Code

↓

Intent Analysis

↓

Source Normalization

↓

Canonical S-Lang

↓

Lexer

↓

Parser

↓

AST

↓

Semantic Analysis

↓

Optimization

↓

Code Generation

