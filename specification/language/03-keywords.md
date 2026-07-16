---
Title: Keywords
Document ID: SL-SPEC-0103
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Keywords

> Keywords are reserved words that have predefined meanings in the S-Lang language.

---

# 1. Purpose

This specification defines all reserved keywords in S-Lang Version 1.0.

Keywords SHALL NOT be used as identifiers unless explicitly permitted by a future language specification.

---

# 2. Scope

This specification defines:

- Reserved keywords
- Keyword categories
- Usage rules
- Future reserved keywords

---

# 3. Design Principles

The S-Lang keyword system is designed to be:

- Small
- Consistent
- Human-readable
- Easy to remember
- Stable across language versions

New keywords SHALL only be introduced when they provide significant language improvements.

---

# 4. Reserved Keywords

## 4.1 Declarations

| Keyword | Purpose |
|----------|---------|
| let | Mutable variable declaration |
| const | Immutable constant |
| fn | Function declaration |
| type | Type alias |
| struct | Structure declaration |
| enum | Enumeration declaration |
| trait | Trait declaration |
| module | Module declaration |
| import | Import another module |

---

## 4.2 Control Flow

| Keyword | Purpose |
|----------|---------|
| if | Conditional execution |
| else | Alternative branch |
| match | Pattern matching |
| for | Iteration |
| while | Conditional loop |
| loop | Infinite loop |
| break | Exit loop |
| continue | Skip current iteration |
| return | Return from function |

---

## 4.3 Error Handling

| Keyword | Purpose |
|----------|---------|
| try | Begin protected block |
| catch | Handle errors |
| throw | Raise an error |
| defer | Execute before scope exit |

---

## 4.4 Concurrency

| Keyword | Purpose |
|----------|---------|
| async | Asynchronous function |
| await | Wait for async result |
| spawn | Create concurrent task |
| sync | Synchronization point |

---

## 4.5 Memory

| Keyword | Purpose |
|----------|---------|
| move | Transfer ownership |
| borrow | Borrow value |
| copy | Explicit copy |
| unsafe | Unsafe block |

---

## 4.6 Visibility

| Keyword | Purpose |
|----------|---------|
| public | Public visibility |
| private | Private visibility |
| internal | Module visibility |

---

## 4.7 Literals

| Keyword | Purpose |
|----------|---------|
| true | Boolean true |
| false | Boolean false |
| null | Null value |

---

## 4.8 Special

| Keyword | Purpose |
|----------|---------|
| self | Current instance |
| super | Parent implementation |

---

# 5. Usage Rules

A reserved keyword SHALL NOT be used as:

- Variable name
- Function name
- Module name
- Type name
- Constant name

unless a future specification explicitly permits escaped identifiers.

---

# 6. Compiler Requirements

## SL-REQ-0103-001

The lexer SHALL recognize every reserved keyword.

## SL-REQ-0103-002

Keywords SHALL be case-sensitive.

Example:

Valid

let

Invalid

Let

LET

---

## SL-REQ-0103-003

An identifier matching a reserved keyword SHALL produce a compiler diagnostic.

Example

Invalid

fn return() {}

---

# 7. Future Reserved Keywords

The following identifiers are reserved for future language evolution:

- interface
- macro
- package
- operator
- namespace

Compilers SHALL reject their use until officially introduced.

---

# 8. Rationale

Keeping the keyword set small improves readability, reduces language complexity, and minimizes conflicts with user-defined identifiers.

---

# 9. References

- SL-SPEC-0102 Tokens
- SL-SPEC-0104 Identifiers

