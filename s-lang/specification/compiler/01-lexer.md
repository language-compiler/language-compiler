---
Title: Byngo Lexer Specification
Document ID: SL-COMP-0002
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Created: 2026-07-20
Last Updated: 2026-07-20
Related:
  - 00-compiler-overview.md
  - ../../specification/language/01-lexical-structure.md
  - ../../specification/language/02-tokens.md
  - ../../CONSTITUTION.md
---

# Byngo Lexer Specification

> "The lexer recognizes the language. It does not interpret intent."

---

# 1. Purpose

The lexer is the first stage of the canonical compilation pipeline.

Its responsibility is to transform canonical S-Lang source text into a deterministic stream of tokens suitable for parsing.

The lexer performs lexical analysis only.

It does not infer programmer intent, validate grammar, resolve symbols, evaluate types, or interpret program semantics.

Those responsibilities belong to later compiler stages.

---

# 2. Position in the Compilation Pipeline

Before lexical analysis begins, source code SHALL already have passed through:

- Intent Analysis
- Source Normalization

The lexer SHALL operate exclusively on Canonical S-Lang.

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

Token Stream


This separation ensures that the lexer remains deterministic, simple, and independent of human-friendly source variations.

---

# 3. Responsibilities

The lexer SHALL:

- decode UTF-8 source text
- validate Unicode sequences
- recognize lexical elements
- classify tokens
- preserve source locations
- ignore insignificant whitespace
- remove comments
- report lexical diagnostics

The lexer SHALL NOT:

- infer programmer intent
- normalize source expressions
- evaluate expressions
- validate syntax
- perform semantic analysis
- optimize code

---

# 4. Design Principles

The lexer is governed by the following principles:

- Determinism
- Simplicity
- Performance
- Predictability
- Specification compliance

Every valid source sequence SHALL produce exactly one token stream.

---

# 5. Inputs

The lexer accepts:

- Canonical UTF-8 source
- Source location metadata
- Compiler configuration
- Execution profile (when required)

---

# 6. Outputs

The lexer produces a Token Stream.

Every token SHALL contain:

- token kind
- lexical value
- source file
- line
- column
- byte offset
- length

This information SHALL remain available throughout compilation.

---

# 7. Token Categories

The lexer recognizes categories including:

- identifiers
- keywords
- literals
- operators
- punctuation
- delimiters
- documentation comments
- attributes

The exact definitions are provided by the language specification.

---

# 8. Whitespace

Whitespace SHALL separate tokens where required.

Insignificant whitespace SHALL NOT affect program semantics.

---

# 9. Comments

Comments SHALL be discarded before parsing.

Documentation comments MAY be preserved for tooling.

---

# 10. Unicode

The lexer SHALL support UTF-8 encoded source files.

Malformed UTF-8 SHALL produce a lexical diagnostic.

Unicode identifiers SHALL follow the language specification.

---

# 11. Error Recovery

When possible, the lexer SHOULD continue tokenization after recovering from lexical errors to improve diagnostic quality.

Recovery SHALL never invent program meaning.

---

# 12. Performance Objectives

The lexer SHOULD:

- operate in linear time
- minimize allocations
- avoid unnecessary copies
- stream large source files efficiently

---

# 13. Compiler Requirements

A conforming implementation SHALL:

- tokenize according to the language specification
- preserve source locations
- reject malformed UTF-8
- produce deterministic output
- avoid implementation-defined lexical behavior

---

# 14. Relationship to Other Components

The lexer supplies the parser with a deterministic token stream.

It has no knowledge of syntax trees, types, ownership, optimization, or code generation.

Its only responsibility is lexical recognition.

---

# Summary

The Byngo lexer provides a deterministic and specification-compliant lexical analysis stage by operating exclusively on Canonical S-Lang.

Its strict separation from Intent Analysis and Source Normalization enables a simpler architecture, predictable behavior, and a stable foundation for the remainder of the compiler pipeline.
