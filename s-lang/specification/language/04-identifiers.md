---
Title: Identifiers
Document ID: SL-SPEC-0104
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Category: Language Standard
---

# Identifiers

> Identifiers are user-defined names assigned to language entities.

---

# 1. Purpose

This specification defines the syntax, rules, and constraints governing identifiers in S-Lang.

Identifiers are used to name variables, functions, types, modules, constants, traits, and other language constructs.

---

# 2. Rules

An identifier SHALL:

- Begin with a letter (`A-Z` or `a-z`) or an underscore (`_`).
- Contain only letters, digits (`0-9`), or underscores after the first character.
- Be case-sensitive.
- Not match any reserved keyword.

Examples:

Valid

```
count
userName
_http
calculateTax
Point3D
```

Invalid

```
3users
my-name
total$
return
```

---

# 3. Case Sensitivity

The following identifiers are distinct:

```
user
User
USER
```

Compilers SHALL treat them as separate identifiers.

---

# 4. Unicode

S-Lang implementations MAY support Unicode identifiers.

Implementations that support Unicode SHALL normalize identifiers consistently to avoid visually identical but distinct names.

---

# 5. Reserved Prefixes

The following prefixes are reserved for compiler and standard library use:

```
__

byngo_

slang_
```

User programs SHALL NOT declare identifiers beginning with these prefixes.

---

# 6. Naming Recommendations

Although not mandatory, developers SHOULD follow these conventions:

Variables

```
userName
totalPrice
itemCount
```

Constants

```
MAX_SIZE
DEFAULT_PORT
```

Types

```
FileReader
NetworkPacket
```

Functions

```
calculateTotal()
sendMessage()
readFile()
```

---

# 7. Compiler Requirements

## SL-REQ-0104-001

Identifiers SHALL be unique within their scope.

## SL-REQ-0104-002

Reserved keywords SHALL NOT be accepted as identifiers.

## SL-REQ-0104-003

Reserved compiler prefixes SHALL generate a compiler diagnostic if used by user code.

---

# 8. Diagnostics

Example

Invalid

```
let return = 5
```

Reason

`return` is a reserved keyword.

---

Invalid

```
let 3count = 10
```

Reason

Identifiers SHALL NOT begin with a digit.

---

# 9. Rationale

A simple identifier system improves readability, portability, and compiler implementation while reducing ambiguity.

---

# 10. References

- SL-SPEC-0102 Tokens
- SL-SPEC-0103 Keywords

