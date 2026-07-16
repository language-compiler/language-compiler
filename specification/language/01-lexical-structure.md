---
Title: Lexical Structure
Document ID: SL-SPEC-0101
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
---

# Lexical Structure

> "Every S-Lang program begins as a sequence of Unicode characters."

---

# 1. Purpose

This specification defines how source text is transformed into lexical tokens.

All conforming compilers SHALL implement the rules defined in this document.

---

# 2. Scope

This specification defines:

- character encoding
- source normalization
- whitespace
- newlines
- tabs
- Unicode
- comments
- token boundaries
- reserved characters

Grammar is specified separately.

---

# 3. Character Encoding

## SL-REQ-0101-001

Source files MUST be encoded using UTF-8.

---

## SL-REQ-0101-002

Malformed UTF-8 SHALL produce a compiler diagnostic.

---

## SL-REQ-0101-003

The compiler SHALL process Unicode code points rather than raw bytes after decoding.

---

# 4. Source Normalization

## SL-REQ-0101-004

The compiler SHALL normalize line endings internally.

Supported inputs:

- LF
- CRLF

---

## SL-REQ-0101-005

Compilers MUST preserve original source locations for diagnostics.

---

# 5. Whitespace

Whitespace separates tokens where necessary.

Whitespace SHALL NOT affect program semantics except where required to distinguish adjacent tokens.

Accepted whitespace includes:

- Space (U+0020)
- Horizontal Tab (U+0009)
- New Line
- Carriage Return

---

# 6. Tabs

Tabs are permitted.

The official formatter SHOULD convert indentation to spaces.

Compilers SHALL NOT assign semantic meaning to indentation.

---

# 7. Newlines

A newline MAY terminate a statement.

Whether a newline terminates a statement depends on the grammar.

Newlines inside grouping constructs do not terminate statements.

Examples:

(
[
{

---

# 8. Unicode

UTF-8 source files MAY contain Unicode characters.

Keyword spelling SHALL remain ASCII.

Unicode identifiers are specified separately.

---

# 9. Comments

The language supports:

- single-line comments
- block comments
- nested block comments
- documentation comments

Comment syntax is defined in a dedicated specification.

Comments SHALL NOT affect program semantics.

---

# 10. Reserved Characters

The following characters are reserved:

@

#

$

`

~

^

Reserved characters SHALL NOT appear outside contexts defined by future specifications.

---

# 11. Token Separation

Tokens SHALL be separated whenever adjacent characters could produce ambiguity.

Example:

Valid

let age = 20

Invalid

letage=20

---

# 12. Canonical Formatting

Official tooling SHALL produce one canonical formatting style.

Formatting SHALL NOT change program semantics.

---

# 13. Compiler Requirements

A conforming compiler SHALL:

- decode UTF-8
- normalize line endings
- preserve source locations
- ignore insignificant whitespace
- recognize comments
- identify lexical boundaries

---

# 14. Rationale

The lexical structure minimizes ambiguity while remaining portable across operating systems and development environments.

---

# 15. Future Specifications

The following specifications extend this document:

- Tokens
- Keywords
- Identifiers
- Comments
- Literals
- Operators

