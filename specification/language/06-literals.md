---
Title: Literals
Document ID: SL-SPEC-0106
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Literals

> Literals represent fixed values written directly in source code.

---

# 1. Purpose

This specification defines all literal forms supported by S-Lang Version 1.0.

A literal SHALL evaluate to a constant value.

---

# 2. Literal Categories

S-Lang defines the following literal categories:

- Integer
- Floating-Point
- Boolean
- Character
- String
- Null

---

# 3. Integer Literals

Integer literals represent whole numbers.

Examples

```text
0
1
42
1000
```

Numeric separators MAY be used for readability.

Examples

```text
1_000
1_000_000
```

---

# 4. Floating-Point Literals

Floating-point literals represent decimal values.

Examples

```text
3.14
0.5
12.75
100.0
```

Scientific notation is supported.

Examples

```text
1.5e3
2.0E-5
```

---

# 5. Boolean Literals

Boolean literals are:

```text
true
false
```

---

# 6. Character Literals

Character literals are enclosed in single quotes.

Examples

```text
'A'
'B'
'7'
'\n'
```

A character literal SHALL represent exactly one Unicode scalar value.

---

# 7. String Literals

String literals are enclosed in double quotes.

Examples

```text
"Hello"
"S-Lang"
"Network Ready"
```

Escape sequences are permitted.

Examples

```text
"\n"
"\t"
"\""
"\\"
```

---

# 8. Null Literal

The null literal is

```text
null
```

It represents the absence of a value.

---

# 9. Compiler Requirements

## SL-REQ-0106-001

All literals SHALL have a well-defined type.

## SL-REQ-0106-002

Malformed literals SHALL produce a lexical diagnostic.

## SL-REQ-0106-003

Numeric separators SHALL NOT affect the literal value.

---

# 10. Diagnostics

Invalid

```text
12.3.4
```

Reason

Malformed floating-point literal.

---

Invalid

```text
'AB'
```

Reason

Character literals SHALL contain exactly one character.

---

Invalid

```text
"Hello
```

Reason

Unterminated string literal.

---

# 11. Rationale

Supporting a concise set of literal forms keeps the language easy to learn while covering the needs of systems programming, scripting, cloud applications, and embedded software.

---

# 12. References

- SL-SPEC-0102 Tokens
- SL-SPEC-0103 Keywords

