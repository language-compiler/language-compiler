---
Title: Byngo Parser Specification
Document ID: SL-COMP-0003
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Created: 2026-07-20
Last Updated: 2026-07-20
Related:
  - 00-compiler-overview.md
  - 01-lexer.md
  - 03-ast.md
  - ../../specification/language/02-grammar.md
  - ../../CONSTITUTION.md
---

# Byngo Parser Specification

> "The parser determines structure—not meaning."

---

# 1. Purpose

The parser is responsible for transforming the deterministic token stream produced by the lexer into a well-formed Abstract Syntax Tree (AST).

It validates grammatical structure according to the S-Lang specification and rejects syntactically invalid programs.

The parser does not infer intent, normalize source forms, perform semantic analysis, resolve symbols, or optimize programs.

Those responsibilities belong to other compiler stages.

---

# 2. Position in the Compilation Pipeline

Source Code
│
Intent Analysis
│
Source Normalization
│
Canonical S-Lang
│
Lexer
│
Token Stream
│
Parser
│
Abstract Syntax Tree


The parser SHALL receive only canonical token streams.

---

# 3. Responsibilities

The parser SHALL:

- validate grammar
- construct the Abstract Syntax Tree
- preserve source locations
- detect syntax errors
- recover from syntax errors where practical
- produce deterministic ASTs

The parser SHALL NOT:

- infer programmer intent
- normalize source text
- resolve identifiers
- perform type checking
- evaluate expressions
- generate code
- optimize programs

---

# 4. Design Principles

The parser SHALL satisfy the following principles:

- Determinism
- Canonical interpretation
- One syntax, one structure
- Predictable diagnostics
- Implementation independence

Equivalent canonical programs SHALL always produce structurally equivalent ASTs.

---

# 5. Parser Inputs

The parser receives:

- canonical token stream
- lexical metadata
- source locations

No human-friendly syntax reaches this stage.

---

# 6. Parser Output

The parser produces a complete Abstract Syntax Tree representing the grammatical structure of the program.

Every AST node SHALL retain:

- source span
- node kind
- child relationships
- relevant token information

---

# 7. Grammar Validation

The parser SHALL validate all productions defined by the S-Lang grammar.

Programs violating the grammar SHALL produce syntax diagnostics.

No parser implementation may invent alternative interpretations for invalid grammar.

---

# 8. Error Recovery

Where practical, the parser SHOULD recover after syntax errors to continue analysis and improve diagnostics.

Recovery SHALL NOT alter the meaning of valid source code.

Recovery SHALL NOT fabricate semantic information.

---

# 9. Parser Invariants

A conforming parser SHALL guarantee:

- identical input produces identical ASTs
- every AST conforms to the grammar
- node ordering reflects source ordering
- all source spans remain valid
- no malformed AST is emitted

These invariants simplify later compiler stages and improve tooling consistency.

---

# 10. Correctness Properties

The parser SHALL preserve:

- structural correctness
- source fidelity
- deterministic behavior
- grammar conformance

Meaning is intentionally excluded from parser responsibilities.

---

# 11. Complexity Goals

A conforming implementation SHOULD:

- parse in linear time for valid programs where practical
- minimize unnecessary allocations
- avoid exponential parsing behavior
- support incremental parsing for tooling

---

# 12. Diagnostics

Parser diagnostics SHALL include:

- precise source location
- expected grammar construct
- encountered construct
- recovery information when applicable

Diagnostics SHOULD help developers correct errors rather than merely report them.

---

# 13. Tooling Integration

The parser SHALL serve as the shared frontend for:

- compiler
- formatter
- language server
- documentation generator
- static analyzers
- refactoring tools

All official tooling SHALL interpret grammar consistently by relying on the same parser implementation or equivalent specification-compliant behavior.

---

# 14. Conformance Requirements

A parser claiming S-Lang conformance SHALL:

- implement the normative grammar
- preserve source locations
- emit deterministic ASTs
- reject invalid syntax
- avoid implementation-defined grammar behavior

---

# 15. Relationship to Semantic Analysis

The parser establishes structure only.

Semantic Analysis determines whether that structure represents a valid program.

This separation preserves compiler modularity and simplifies verification.

---

# Summary

The Byngo parser transforms canonical token streams into deterministic Abstract Syntax Trees while remaining entirely independent of semantics.

Its sole responsibility is grammatical correctness, providing a stable structural foundation for every subsequent compiler stage.

