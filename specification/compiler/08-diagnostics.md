---
Title: Byngo Diagnostics Specification
Document ID: SL-COMP-0009
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
Created: 2026-07-20
Last Updated: 2026-07-20
Related:
  - 01-intent-analysis.md
  - 02-parser.md
  - 04-semantic-analysis.md
  - ../../CONSTITUTION.md
---

# Byngo Diagnostics Specification

> "Every diagnostic should increase the programmer's understanding."

---

# 1. Purpose

Diagnostics communicate violations of the S-Lang specification to the programmer.

A diagnostic SHALL identify the problem, explain its cause, reference the applicable language rule where appropriate, and assist the programmer in producing a correct program.

Diagnostics are part of the language experience and SHALL be designed with the same emphasis on clarity, determinism, and precision as the language itself.

---

# 2. Objectives

Diagnostics SHALL:

- be precise
- be deterministic
- be actionable
- preserve source context
- educate where practical
- avoid unnecessary technical jargon

---

# 3. Diagnostic Categories

The compiler MAY emit diagnostics in the following categories:

- Error
- Warning
- Note
- Help
- Information

Errors SHALL prevent successful compilation.

Warnings SHALL indicate constructs that are valid but potentially undesirable.

Notes SHALL provide additional context.

Help messages SHOULD suggest deterministic corrections.

Information messages MAY provide supplementary details.

---

# 4. Diagnostic Structure

Every diagnostic SHOULD contain:

- severity
- diagnostic identifier
- source location
- concise summary
- detailed explanation
- relevant specification reference
- suggested correction when deterministic

---

# 5. Source Locations

Diagnostics SHALL identify:

- filename
- line number
- column number

Where practical, diagnostics SHOULD highlight the relevant source span.

---

# 6. Diagnostic Identifiers

Every compiler diagnostic SHALL have a stable identifier.

Example:

```
BYNGO-E1024
```

Identifiers SHALL remain stable across compatible compiler versions whenever practical.

---

# 7. Language Rule References

Where applicable, diagnostics SHOULD reference the relevant specification requirement.

Example:

```
Violation of SL-REQ-0100-003
```

This enables developers to consult the formal language specification.

---

# 8. Suggestions

When exactly one deterministic correction exists, the compiler SHOULD provide it.

The compiler SHALL NOT guess programmer intent.

If multiple valid corrections exist, the compiler SHALL explain the ambiguity rather than choosing one.

---

# 9. Clarity

Diagnostics SHOULD explain:

- what happened
- why it is invalid
- which rule was violated
- how to correct the issue

Messages SHOULD prioritize human comprehension over implementation details.

---

# 10. Consistency

Equivalent errors SHALL produce equivalent diagnostics.

Compiler implementations SHALL avoid inconsistent wording for identical language violations.

---

# 11. Tooling

Diagnostics SHALL be available to:

- command-line compilation
- language server
- IDE integrations
- automated analysis tools
- continuous integration systems

Machine-readable diagnostic formats MAY be provided.

---

# 12. Localization

Compiler implementations MAY provide translated diagnostic messages.

Diagnostic identifiers SHALL remain language-independent.

Specification requirement identifiers SHALL remain unchanged.

---

# 13. Future Evolution

New diagnostics MAY be introduced as the language evolves.

Existing diagnostic identifiers SHOULD remain stable whenever practical.

---

# Summary

Diagnostics are a fundamental component of the S-Lang development experience.

They exist not only to report errors, but to help programmers understand the language, apply its rules correctly, and write reliable software with confidence.

