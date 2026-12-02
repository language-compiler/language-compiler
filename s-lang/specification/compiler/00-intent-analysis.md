---
Title: Intent Analysis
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
  - ../language/00-normalization.md
  - ../language/00-language-principles.md
  - ../core/02-philosophy.md
  - ../../CONSTITUTION.md
---

# Intent Analysis

> "Before a program can be compiled, its intent must be understood."

---

# 1. Purpose

This specification defines Intent Analysis, the first stage of the Byngo compilation pipeline.

Intent Analysis determines whether a source program expresses one and only one computational intent before any lexical analysis, parsing, or semantic analysis occurs.

Intent Analysis is a defining characteristic of the Byngo compiler and distinguishes S-Lang from traditional programming language implementations.

---

# 2. Motivation

Most programming languages begin compilation by interpreting characters as tokens.

Byngo begins earlier.

It first determines whether the programmer has expressed a unique computational intent.

Only after intent has been shown to be deterministic may the source proceed to normalization and subsequent compiler stages.

This approach prioritizes meaning before syntax while preserving deterministic compilation.

---

# 3. Definition of Intent

For the purposes of this specification, **intent** is the unambiguous computational objective expressed by a programmer.

Intent describes *what* the programmer requires the program to accomplish.

Intent does not describe:

- lexical structure
- grammatical form
- optimization strategy
- target architecture
- implementation details

Those concerns are addressed by later stages of compilation.

---

# 4. Intent and Syntax

Intent and syntax are distinct concepts.

Syntax defines how a program is written.

Intent defines what a program means.

Multiple approved source forms MAY express the same intent.

When this occurs, all accepted forms SHALL normalize into one canonical representation before lexical analysis.

Intent therefore exists independently of any particular source form.

---

# 5. Goals of Intent Analysis

Intent Analysis SHALL:

- identify the computational objective expressed by the source program
- determine whether exactly one interpretation exists
- reject ambiguous intent
- preserve programmer meaning
- enable deterministic normalization

Intent Analysis SHALL NOT:

- perform optimization
- infer missing programmer decisions
- guess unspecified behavior
- modify observable semantics

---

# 6. Deterministic Intent

An intent is deterministic when exactly one valid interpretation exists according to the S-Lang Specification.

If multiple valid interpretations are possible, the intent is ambiguous.

Ambiguous intent SHALL be rejected before normalization.

---

# 7. Intent Equivalence

Two source programs are intent-equivalent when they express the same computational objective.

Intent-equivalent programs SHALL normalize into the same canonical S-Lang representation.

Differences in wording, readability, or approved surface syntax SHALL NOT alter program meaning.

---

# 8. Intent Ambiguity

Intent is ambiguous whenever more than one valid interpretation exists.

Examples include:

- assignment versus comparison
- type relationship versus value relationship
- multiple valid ownership interpretations
- conflicting execution requirements

When ambiguity exists, the compiler SHALL reject the source and produce an Intent Diagnostic.

---

# 9. Intent Preservation

Once validated, programmer intent SHALL remain unchanged throughout the remainder of compilation.

Normalization, parsing, optimization, and code generation SHALL preserve the validated intent.

Compiler optimizations may improve execution efficiency but SHALL NOT alter computational meaning.

---

# 10. Relationship to Source Normalization

Intent Analysis precedes Source Normalization.

Intent Analysis determines whether normalization is possible.

Source Normalization transforms validated intent into canonical S-Lang.

Normalization SHALL NOT attempt to resolve ambiguous intent.

---

# 11. Relationship to Lexical Analysis

Lexical Analysis operates only on canonical S-Lang.

The lexer SHALL NOT receive source that has failed Intent Analysis.

Consequently, lexical analysis is responsible only for canonical source representation and not for interpreting programmer intent.

---

# 12. Compiler Requirements

A conforming implementation of Byngo SHALL satisfy the following requirements.

## SL-COMP-0002-001

Intent Analysis SHALL occur before lexical analysis.

## SL-COMP-0002-002

Intent Analysis SHALL be deterministic.

## SL-COMP-0002-003

Intent Analysis SHALL reject ambiguous computational intent.

## SL-COMP-0002-004

Intent Analysis SHALL NOT rely upon probabilistic reasoning, artificial intelligence, machine learning, or implementation-specific heuristics.

## SL-COMP-0002-005

Intent Analysis SHALL preserve validated programmer intent throughout compilation.

## SL-COMP-0002-006

Intent Analysis SHALL produce sufficient information for Source Normalization to generate canonical S-Lang.

---

# 13. Engineering Rationale

Separating intent from syntax provides several engineering benefits.

It enables expressive human-friendly source forms without increasing parser complexity.

It ensures deterministic compilation by rejecting ambiguity before grammar processing.

It allows compiler components to operate on one canonical language while permitting multiple approved source representations.

This separation also improves diagnostics by distinguishing ambiguity of meaning from grammatical error.

---

# 14. Future Evolution

Future specifications may define:

- formal intent models
- intent categories
- intent equivalence rules
- intent constraints
- intent contracts
- intent verification

Such additions SHALL remain compatible with the principles defined in this specification.

---

# Summary

Intent Analysis is the first stage of the Byngo compiler.

Its responsibility is to determine whether a program expresses one unique computational intent.

Only validated intent may proceed to Source Normalization and the remaining stages of compilation.

By separating intent from syntax, S-Lang enables expressive human-oriented programming while preserving deterministic compiler behavior.
