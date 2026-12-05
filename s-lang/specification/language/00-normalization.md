---
Title: Source Normalization
Document ID: SL-SPEC-0100
Version: 0.2.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Source Normalization

> S-Lang supports a defined set of human-friendly syntax variants that are
> converted into canonical syntax before lexical analysis.

---

# 1. Purpose

Every S-Lang source file SHALL pass through the Source Normalizer before
lexical analysis.

The Source Normalizer converts supported human-friendly expressions into
canonical S-Lang syntax.

The lexer, parser, semantic analyzer, optimizer and code generator SHALL
operate on the normalized source representation.

Normalization SHALL be deterministic and SHALL NOT change the intended
semantics of a supported expression.

---

# 2. Design Goals

The normalization system exists to:

- Support a defined set of natural-language-inspired syntax variants.
- Keep the compiler deterministic.
- Keep the parser focused on canonical syntax.
- Reject ambiguous expressions instead of guessing their meaning.
- Preserve useful source locations for diagnostics.

Normalization is rule-based. It SHALL NOT depend on artificial intelligence,
probabilistic interpretation, or runtime guesses about programmer intent.

---

# 3. Core Principle

Many supported expressions.

One meaning.

One canonical representation.

The normalizer SHALL implement only explicitly supported language forms.
It SHALL NOT treat arbitrary natural-language sentences as valid S-Lang.

---

# 4. Compilation Pipeline

The source compilation pipeline SHALL follow this order:

Source Code

↓

Source Normalization and Ambiguity Validation

↓

Canonical S-Lang

↓

Lexical Analysis

↓

Parsing

↓

AST

↓

Semantic Analysis

↓

Optimization

↓

Code Generation

The ambiguity checks described in this specification are performed by the
Source Normalizer. They are not a separate compiler stage in the current
implementation.

Normalization SHALL run for the root program and every imported module
before that source file is passed to the lexer.

---

# 5. Supported Canonical Forms

The following sections define the syntax variants currently supported by
Byngo's Source Normalizer.

## 5.1 Equality

The following forms SHALL normalize to the equality operator `==`:

| Accepted source form | Canonical form |
|---|---|
| `age equals 18` | `age == 18` |
| `age equals to 18` | `age == 18` |
| `age equal to 18` | `age == 18` |
| `age is equal to 18` | `age == 18` |
| `age == 18` | `age == 18` |

The natural-language forms SHALL be recognized only when they occur between
valid expression-shaped operands.

## 5.2 Greater Than

The following forms SHALL normalize to the greater-than operator `>`:

| Accepted source form | Canonical form |
|---|---|
| `age greater than 18` | `age > 18` |
| `age is greater than 18` | `age > 18` |
| `age > 18` | `age > 18` |

## 5.3 Assignment

The following forms SHALL normalize to the assignment operator `=`:

| Accepted source form | Canonical form |
|---|---|
| `user becomes admin` | `user = admin` |
| `user = admin` | `user = admin` |

The statement form:

`set user to admin`

SHALL normalize to:

`user = admin`

The `set ... to ...` form is recognized only at a statement boundary, such
as the beginning of a source line or immediately after an opening block
brace, subject to the normalizer's expression-context checks.

The word `assign` is not a supported normalization keyword in this version.

---

# 6. Matching Rules

The current implementation follows these rules:

1. Natural-language keywords are case-sensitive and use lowercase spelling.
2. Words within a multi-word normalization phrase must be separated by
   horizontal whitespace (spaces or tabs).
3. A recognized operator phrase must occur in an expression-shaped context.
4. Qualified function names SHALL NOT be rewritten.
5. Function declarations and ordinary identifiers SHALL NOT be rewritten.
6. Text inside double-quoted strings SHALL NOT be rewritten.
7. Text inside line comments and block comments SHALL NOT be rewritten.
8. Existing canonical operators SHALL remain unchanged.

The normalizer recognizes the supported forms defined in Section 5. It does
not perform general natural-language parsing.

---

# 7. Ambiguity Handling

A source expression is ambiguous when its intended operation cannot be
determined from the supported syntax rules.

For example:

`user is admin`

This form is ambiguous because `is` does not identify a single supported
operation in this context.

The normalizer SHALL reject this expression rather than infer equality,
assignment, membership, or another meaning.

The diagnostic SHALL identify the ambiguous expression and report its
source line and column.

The compiler reports an error. It does not interactively request clarification
from the programmer.

Explicit forms such as:

`user equals admin`

or:

`user == admin`

SHALL be used when equality is intended.

---

# 8. Source Position Preservation

The current normalizer SHALL preserve source byte length and newline
positions when applying supported replacements.

This allows later compiler stages and diagnostics to retain useful
correspondence with the original source positions.

Normalization diagnostics SHALL calculate line and column information from
the original source text.

---

# 9. Compiler Requirements

## SL-REQ-0100-001

Normalization SHALL occur before lexical analysis.

## SL-REQ-0100-002

Normalization SHALL NOT change the intended semantics of supported source
expressions.

## SL-REQ-0100-003

Every accepted normalization form SHALL map to exactly one canonical form.

## SL-REQ-0100-004

Ambiguous expressions SHALL be rejected rather than guessed.

## SL-REQ-0100-005

Strings, comments, identifiers, and qualified function names SHALL be
preserved during normalization.

## SL-REQ-0100-006

Normalization SHALL be deterministic and SHALL NOT depend on
probabilistic interpretation.

## SL-REQ-0100-007

The normalizer SHALL preserve source byte length and newline positions for
the currently supported replacements.

## SL-REQ-0100-008

Normalization SHALL be applied consistently to the root source file and
all imported module source files.

---

# 10. Implementation Scope

This specification documents the normalization forms implemented in the
current Byngo compiler.

Adding a new natural-language form requires:

1. Defining its exact canonical meaning.
2. Defining the contexts in which it is valid.
3. Ensuring it cannot rewrite strings, comments, identifiers, or qualified
   names unintentionally.
4. Defining how ambiguous uses are handled.
5. Adding unit tests for accepted forms, rejected forms, and preservation
   behavior.
6. Updating this specification to document the new form.

No unsupported syntax SHALL be considered part of the language merely
because it appears in an example or proposal.

---

# 11. Rationale

Separating supported human-friendly syntax from canonical compiler syntax
allows S-Lang to offer expressive source forms without increasing parser
complexity.

The normalizer owns the conversion rules and ambiguity checks. The lexer
and parser receive canonical source syntax and do not need to understand
the human-friendly variants.
