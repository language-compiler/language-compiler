---
Title: Source Files
Document ID: SL-SPEC-0100
Version: 0.2.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
---

# Source Files

> "A source file is the smallest independently processed unit of S-Lang source code."

---

# 1. Purpose

This specification defines the requirements for S-Lang source files.

It establishes the contract between source code and every conforming compiler.

---

# 2. Scope

This document specifies:

- source file encoding
- source file extension
- file validity
- line endings
- Unicode support
- source location preservation
- compiler requirements

It does not define lexical grammar or syntax.

---

# 3. Requirements

## SL-REQ-0100

S-Lang source files MUST use the `.s` file extension.

Examples:

main.s

math.s

network.s

## SL-REQ-0101

Source files MUST be encoded using UTF-8.

No other encoding is considered valid.

## SL-REQ-0102

Compilers MUST reject malformed UTF-8.

The diagnostic MUST identify the file and byte position where decoding failed.

## SL-REQ-0103

Compilers MUST accept both LF and CRLF line endings.

Internally, compilers SHOULD normalize line endings.

## SL-REQ-0104

Source files MAY contain Unicode characters.

The lexical specification defines where Unicode is permitted.

## SL-REQ-0105

Source files MUST contain only valid S-Lang lexical elements.

Invalid bytes or malformed sequences SHALL produce a diagnostic.

## SL-REQ-0106

Every source file SHALL be processed independently before module resolution.

## SL-REQ-0107

Compilers MUST preserve source locations.

Every token SHALL retain:

- filename
- line number
- column number

This information is required for diagnostics.

## SL-REQ-0108

A source file MAY be empty.

An empty file is considered syntactically valid but defines no declarations.

## SL-REQ-0109

Compilers MUST NOT infer module declarations from file names.

The contents of the source file define its module identity.

---

# 4. File Organization

A source file may contain:

- a program declaration
- a module declaration
- imports
- declarations
- executable code, where permitted

A program source file defines the program entry point.

A module source file defines a reusable module.

The exact declaration ordering and syntax are defined by the module and program specifications.

---

# 5. Compiler Requirements

A conforming compiler SHALL:

- decode UTF-8
- preserve source locations
- report invalid encodings
- normalize supported line endings
- tokenize source text according to the lexical specification
- preserve the identity of each source file during compilation

---

# 6. Examples

Valid source filenames:

main.s

math.s

network.s

Invalid source filenames:

main.txt

program.c

script.py

---

# 7. Rationale

Using one standard encoding improves portability and simplifies tooling.

Using one official extension allows editors, build systems, and package managers to recognize S-Lang source code consistently.

Explicit module declarations prevent compilers from relying on filenames to determine program semantics.

---

# 8. Future Extensions

Future specifications may define:

- package layout
- module discovery
- generated source files
- documentation files
- build manifests

These extensions SHALL NOT alter the definition of a source file.
