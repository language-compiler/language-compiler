
---

# Principle: Intent Before Syntax

S-Lang prioritizes programmer intent over rigid syntactic form.

A programmer MAY express the same semantic operation using any language form defined by the S-Lang specification.

Before lexical analysis, the compiler SHALL normalize accepted source forms into a single canonical representation.

---

# Principle: One Meaning Rule

Every valid source construct SHALL resolve to exactly one semantic meaning.

The compiler SHALL reject any construct whose meaning cannot be determined uniquely.

The compiler SHALL never guess programmer intent.

---

# Principle: Human-First Design

S-Lang is designed primarily for humans.

Language constructs SHOULD resemble natural human reasoning while remaining deterministic and efficient.

Human-readable syntax SHALL NOT compromise compiler correctness or runtime performance.

---

# Principle: Canonical Compilation

The compiler SHALL compile only the canonical form of the language.

All accepted language variants SHALL normalize to the canonical representation before lexical analysis.

This separation allows the language to evolve while preserving compiler simplicity.

---

# Principle: Deterministic Understanding

Compiler behavior SHALL be fully deterministic.

The same source code SHALL always normalize to the same canonical representation and produce the same compilation result.

No stage of compilation SHALL rely on probabilistic reasoning, artificial intelligence, or implementation-specific guessing.

