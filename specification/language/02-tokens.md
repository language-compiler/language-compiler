---
Title: Tokens
Document ID: SL-SPEC-0102
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Tokens

> "A token is the smallest meaningful unit recognized by the lexical analyzer."

## 1. Purpose

This specification defines the token model used by the S-Lang programming language.

It specifies how source code is transformed into a sequence of lexical tokens before parsing.

Every conforming implementation of S-Lang SHALL follow this specification.

## 2. Scope

This specification defines:

- Token model
- Token categories
- Lexemes
- Token boundaries
- End-of-file handling
- Invalid tokens

This specification does NOT define:

- Grammar
- Parsing
- Semantic analysis
- Type checking

These topics are specified separately.
