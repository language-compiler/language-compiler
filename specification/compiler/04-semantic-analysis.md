---
Title: Byngo Semantic Analysis Specification
Document ID: SL-COMP-0005
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Created: 2026-07-20
Last Updated: 2026-07-20
Related:
  - 03-ast.md
  - 05-sir.md
  - ../../specification/language/10-types.md
  - ../../specification/language/17-ownership.md
  - ../../CONSTITUTION.md
---

# Byngo Semantic Analysis Specification

> "The parser proves that a program is well-formed. Semantic Analysis proves that it is meaningful."

---

# 1. Purpose

Semantic Analysis is responsible for validating the meaning of a syntactically
correct S-Lang program.

It consumes the Abstract Syntax Tree (AST), verifies every semantic rule
defined by the language specification, and produces the Semantic Intent
Representation (SIR).

Semantic Analysis is the boundary between language structure and computational
meaning.

---

# 2. Position in the Compilation Pipeline

Source Code

↓

Intent Analysis

↓

Source Normalization

↓

Lexer

↓

Parser

↓

AST

↓

Semantic Analysis

↓

SIR

↓

Optimization


Semantic Analysis SHALL execute only after successful parsing.

No compiler backend SHALL consume an AST directly.

---

# 3. Responsibilities

Semantic Analysis SHALL:

- resolve identifiers
- resolve scopes
- validate declarations
- validate visibility rules
- resolve modules
- resolve packages
- perform type checking
- validate ownership rules
- validate lifetime rules
- validate capability rules
- evaluate compile-time constants
- verify generic constraints
- validate attributes
- construct SIR
- report semantic diagnostics

---

# 4. Non-Responsibilities

Semantic Analysis SHALL NOT:

- parse source code
- tokenize source code
- normalize source text
- optimize programs
- generate machine code
- select compiler backends

---

# 5. Design Principles

Semantic Analysis SHALL satisfy the following principles:

- Determinism
- Correctness
- Explicitness
- Specification Compliance
- Implementation Independence

A conforming implementation SHALL never infer meaning that is not explicitly
defined by the language specification.

---

# 6. Semantic Validation

Semantic Analysis SHALL validate:

- identifier visibility
- duplicate declarations
- type compatibility
- ownership transfers
- move semantics
- borrow rules
- module accessibility
- package accessibility
- constant evaluation
- generic substitutions
- attribute correctness
- execution profile restrictions

Any violation SHALL produce a semantic diagnostic.

---

# 7. Symbol Resolution

Every identifier SHALL resolve to exactly one declaration.

Unresolved references SHALL produce diagnostics.

Ambiguous references SHALL be rejected.

---

# 8. Type System Validation

Semantic Analysis SHALL verify:

- assignment compatibility
- function signatures
- return types
- operator legality
- generic instantiation
- pattern compatibility

No implicit conversion that changes observable semantics SHALL be introduced.

---

# 9. Ownership Validation

Ownership SHALL be verified according to the Ownership Specification.

Semantic Analysis SHALL reject:

- invalid moves
- illegal borrows
- lifetime violations
- ownership conflicts

Safe code SHALL remain memory-safe without requiring runtime ownership checks.

---

# 10. Compile-Time Evaluation

Expressions designated for compile-time evaluation SHALL be executed during
Semantic Analysis.

Evaluation SHALL be deterministic.

Compile-time evaluation SHALL preserve observable program semantics.

---

# 11. Diagnostics

Semantic diagnostics SHALL include:

- precise source location
- violated rule
- explanation
- related source locations when applicable
- suggested correction when deterministic

Diagnostics SHOULD educate as well as report.

---

# 12. Producing SIR

After successful validation, Semantic Analysis SHALL transform the AST into the
Semantic Intent Representation (SIR).

SIR SHALL preserve computational meaning while removing purely syntactic
structure.

Every valid S-Lang program SHALL produce one deterministic SIR.

---

# 13. Correctness Invariants

A conforming implementation SHALL guarantee:

- identical semantic input produces identical SIR
- no invalid program produces SIR
- semantic validation preserves program meaning
- diagnostics are deterministic
- no backend-specific information is introduced

---

# 14. Performance Objectives

Semantic Analysis SHOULD:

- operate efficiently on large projects
- support incremental compilation
- minimize repeated analysis
- expose reusable semantic APIs for tooling

Observable behaviour SHALL remain independent of optimization strategies.

---

# 15. Tooling Integration

Semantic Analysis SHALL provide semantic information to:

- language server
- formatter
- documentation generator
- static analyzers
- refactoring tools
- debugger
- package manager

All official tooling SHALL observe identical semantic rules.

---

# 16. Future Evolution

Future specifications MAY extend Semantic Analysis through additional semantic
rules.

Every new rule SHALL preserve deterministic compilation and remain consistent
with the Constitution.

---

# Summary

Semantic Analysis establishes the semantic correctness of S-Lang programs by
transforming syntactically valid ASTs into validated Semantic Intent
Representations.

It forms the foundation upon which optimization, code generation, tooling, and
future compiler capabilities are built.

