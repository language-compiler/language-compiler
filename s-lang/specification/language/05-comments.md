---
Title: Comments
Document ID: SL-SPEC-0105
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Comments

> Comments improve readability and documentation. They are ignored during program execution.

---

# 1. Purpose

This specification defines the comment syntax supported by S-Lang.

Comments are intended for documentation, explanation, and tooling. They SHALL NOT affect program semantics.

---

# 2. Comment Types

S-Lang defines three comment forms.

## 2.1 Single-line Comments

A single-line comment begins with `//` and continues to the end of the current line.

Example

```text
// Initialize the counter
let count = 0
```

---

## 2.2 Block Comments

A block comment begins with `/*` and ends with `*/`.

Example

```text
/*
Initialize the network stack.
Allocate required resources.
*/
```

Block comments MAY span multiple lines.

---

## 2.3 Documentation Comments

A documentation comment begins with `///`.

Documentation comments are associated with the declaration immediately following them.

Example

```text
/// Calculates the total price.
fn calculateTotal() { }
```

Documentation generators MAY extract these comments.

---

# 3. Nested Comments

Block comments MAY be nested.

Example

```text
/*
Outer comment

/*
Nested comment
*/

End of outer comment.
*/
```

Compilers SHALL correctly match nested comment delimiters.

---

# 4. Compiler Requirements

## SL-REQ-0105-001

Comments SHALL NOT appear in the token stream.

## SL-REQ-0105-002

Comments SHALL NOT alter program semantics.

## SL-REQ-0105-003

Documentation comments SHALL be preserved for tooling.

## SL-REQ-0105-004

Unterminated block comments SHALL produce a lexical error.

---

# 5. Diagnostics

Example

```text
/* Missing closing delimiter
```

Reason

The block comment is not terminated.

The compiler SHOULD report the source location of the opening delimiter.

---

# 6. Best Practices

Developers SHOULD:

- Document public APIs.
- Explain complex algorithms.
- Avoid redundant comments.
- Keep comments synchronized with code changes.

---

# 7. Rationale

Supporting documentation comments enables automated API documentation while keeping the language simple. Nested block comments improve developer productivity during debugging and refactoring.

---

# 8. References

- SL-SPEC-0102 Tokens
- SL-SPEC-0104 Identifiers

