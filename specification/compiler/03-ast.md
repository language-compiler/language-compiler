---
Title: Byngo Abstract Syntax Tree Specification
Document ID: SL-COMP-0004
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Created: 2026-07-20
Last Updated: 2026-07-20
Related:
  - 02-parser.md
  - 04-semantic-analysis.md
  - 05-sir.md
---

# Byngo Abstract Syntax Tree (AST)

> "The AST represents grammatical structure, not semantic truth."

---

# 1. Purpose

The Abstract Syntax Tree (AST) is the canonical structural representation of a syntactically valid S-Lang program.

It is produced exclusively by the parser and serves as the input to Semantic Analysis.

The AST captures grammatical structure while intentionally excluding semantic interpretation.

---

# 2. Position in the Compilation Pipeline

```
Canonical Source

↓

Lexer

↓

Token Stream

↓

Parser

↓

AST

↓

Semantic Analysis

↓

SIR
```

The AST is produced only after successful parsing.

Semantic Analysis SHALL consume the AST without modifying its structural meaning.

---

# 3. Design Goals

The AST SHALL:

- represent grammar exactly
- preserve source structure
- remain deterministic
- be implementation independent
- support tooling
- support incremental compilation
- preserve source locations

The AST SHALL NOT:

- resolve names
- infer types
- optimize programs
- generate code
- encode backend-specific information

---

# 4. Core Principles

## Structural Fidelity

Every AST node SHALL correspond to a grammatical construct defined by the language specification.

---

## Semantic Independence

The AST SHALL describe what was written.

It SHALL NOT determine whether the program is meaningful.

---

## Determinism

Equivalent canonical programs SHALL always produce structurally equivalent ASTs.

---

## Source Preservation

Every node SHALL retain sufficient source information for diagnostics and tooling.

---

# 5. AST Nodes

Every node SHALL contain:

- node kind
- source span
- parent relationship
- child nodes
- optional attributes

Implementations MAY include internal metadata provided that observable behavior remains unchanged.

---

# 6. Tree Invariants

A valid AST SHALL satisfy:

- exactly one root node
- acyclic structure
- deterministic child ordering
- complete source coverage
- grammar conformance

Malformed trees SHALL never be exposed outside the parser.

---

# 7. Ownership

The parser owns AST construction.

Semantic Analysis SHALL treat the AST as immutable.

Later compiler stages MAY construct derived representations but SHALL preserve the original structure.

---

# 8. Tooling

The AST serves as the shared structural model for:

- compiler
- formatter
- language server
- documentation tools
- static analysis
- refactoring
- visualization

Every official tool SHALL interpret the AST consistently.

---

# 9. Relationship to Semantic Analysis

The AST answers:

"What grammatical structure exists?"

Semantic Analysis answers:

"What does that structure mean?"

Separating these responsibilities simplifies verification, testing, and compiler maintenance.

---

# 10. Relationship to SIR

The AST is language syntax.

SIR is validated computational meaning.

Semantic Analysis transforms one into the other.

No backend SHALL operate directly upon the AST.

---

# 11. Correctness Requirements

A conforming implementation SHALL ensure:

- deterministic construction
- grammar fidelity
- source preservation
- structural validity
- implementation-independent observable behavior

---

# 12. Future Evolution

Future language features MAY introduce additional node kinds.

New node types SHALL preserve backward compatibility wherever practical.

No language feature SHALL require redefining existing AST semantics without formal specification.

---

# Summary

The AST provides the deterministic structural representation of canonical S-Lang programs.

It forms the boundary between grammar and meaning, enabling the compiler to separate syntactic correctness from semantic understanding while supporting reliable tooling, diagnostics, and long-term language evolution.

