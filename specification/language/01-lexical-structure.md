---
Title: Lexical Structure
Document ID: SL-LANG-0001
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Created: 2026-07-20
Last Updated: 2026-07-20
Related:
  - 00-source-files.md
  - 02-tokens.md
  - ../../CONSTITUTION.md
---

# Lexical Structure

> "Every valid S-Lang program begins as a sequence of Unicode characters."

---

# 1. Purpose

This specification defines the lexical structure of the S-Lang Programming Language.

Lexical analysis transforms normalized source text into a deterministic stream of tokens for parsing.

The lexical rules apply after Intent Analysis and Source Normalization have completed successfully.

---

# 2. Position in the Language Pipeline

```
Source Code

↓

Intent Analysis

↓

Source Normalization

↓

Canonical Source

↓

Lexical Analysis

↓

Token Stream

↓

Parser
```

Only canonical source code SHALL be processed by the lexer.

---

# 3. Lexical Elements

The lexical structure consists of:

- identifiers
- keywords
- literals
- operators
- punctuation
- comments
- whitespace
- delimiters

Each element is specified in a dedicated chapter.

---

# 4. Character Set

Source code SHALL be interpreted as UTF-8 encoded Unicode text.

Malformed UTF-8 SHALL produce a diagnostic before lexical analysis begins.

---

# 5. Longest Match Rule

Where multiple valid lexical interpretations exist, the lexer SHALL consume the longest valid token.

This rule ensures deterministic tokenization.

---

# 6. Ignored Elements

Unless otherwise specified:

- whitespace separates tokens
- comments are ignored
- line endings are normalized

Ignored elements SHALL NOT alter program semantics except where explicitly defined.

---

# 7. Determinism

Given identical canonical source, every conforming implementation SHALL produce an identical token stream.

Lexer implementation details SHALL NOT affect observable language behavior.

---

# 8. Error Handling

Invalid lexical elements SHALL produce deterministic diagnostics.

Lexical analysis SHALL terminate upon encountering unrecoverable lexical errors.

Recoverable implementations MAY continue tokenization for diagnostic purposes.

---

# 9. Future Evolution

Future lexical features SHALL preserve deterministic tokenization and remain compatible with the language principles.

---

# Summary

The lexical structure defines how canonical Unicode source text is transformed into the deterministic token stream upon which the remainder of the language specification is built.

