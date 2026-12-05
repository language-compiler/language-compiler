---
Title: Modules
Document ID: SL-SPEC-1313
Version: 0.1.0
Status: Draft
Repository: language-compiler/s-lang
Project: S-Lang Programming Language
Compiler: Byngo
---

# Modules

> "A module is a named unit of reusable S-Lang declarations."

---

# 1. Purpose

This specification defines the S-Lang module system.

It establishes how source files declare modules, import other modules, access imported declarations, and participate in compilation.

---

# 2. Scope

This specification defines:

- module declarations
- module identity
- imports
- qualified function access
- source-file resolution
- duplicate imports
- circular dependency handling
- module compilation requirements

This specification does not define:

- package management
- remote dependencies
- module registries
- wildcard imports
- selective imports
- cyclic module initialization
- visibility modifiers

---

# 3. Terminology

## 3.1 Module

A named unit of S-Lang source code that provides declarations to other source files.

## 3.2 Module Declaration

A declaration that establishes the identity of a module.

## 3.3 Import

A declaration that makes another module available to the importing source file.

## 3.4 Qualified Name

A name that identifies a declaration through its containing module.

Example:

math.add

## 3.5 Program Source File

The source file containing the program declaration and entry point.

## 3.6 Module Source File

A source file containing a module declaration and its module declarations.

---

# 4. Module Declaration

## SL-REQ-1300

Every module source file MUST contain exactly one module declaration.

## SL-REQ-1301

A module declaration MUST appear before imports and other declarations.

## SL-REQ-1302

A module declaration MUST define an explicit module name.

The compiler MUST NOT derive the module name from the source filename.

## SL-REQ-1303

Module names MUST use valid S-Lang identifiers.

## SL-REQ-1304

A module name MAY contain multiple identifier components separated by dots.

Example:

module geometry.vector

## SL-REQ-1305

A module source file MUST NOT contain a program declaration.

---

# 5. Program Source Files

## SL-REQ-1306

A program source file MUST contain exactly one program declaration.

## SL-REQ-1307

A program source file MAY import modules.

## SL-REQ-1308

A program source file MUST NOT contain a module declaration.

## SL-REQ-1309

The program source file is the root of a compilation.

Imported modules MUST NOT become independent program entry points.

---

# 6. Import Declarations

## SL-REQ-1310

A source file MAY import zero or more modules.

## SL-REQ-1311

An import declaration MUST identify a module by its declared module name.

Example:

import math

## SL-REQ-1312

An import declaration MUST appear after the program or module declaration and before other declarations.

## SL-REQ-1313

A source file MAY import another module using a dotted module name.

Example:

import geometry.vector

## SL-REQ-1314

Wildcard imports MUST NOT be supported in Module System v1.

## SL-REQ-1315

Selective imports MUST NOT be supported in Module System v1.

## SL-REQ-1316

Import aliases MUST NOT be supported in Module System v1.

---

# 7. Qualified Access

## SL-REQ-1317

Declarations from an imported module MUST be accessed using qualified names.

Example:

math.add(10, 20)

## SL-REQ-1318

A qualified name MUST identify the module and the declaration.

## SL-REQ-1319

An imported module's declarations MUST NOT be inserted into the importing module's unqualified namespace.

## SL-REQ-1320

A compiler MUST report an error when a qualified name references an unknown module or declaration.

## SL-REQ-1321

Module System v1 exposes top-level functions declared in an imported module.

Visibility modifiers are reserved for a future specification.

---

# 8. Source File Resolution

## SL-REQ-1322

Module imports MUST resolve to local `.s` source files in Module System v1.

## SL-REQ-1323

A module import MUST be resolved relative to the directory of the source file containing the import.

## SL-REQ-1324

A single-component module name MUST resolve to a source file with the matching name.

Example:

import math

Resolves to:

math.s

## SL-REQ-1325

A dotted module name MUST resolve by mapping its components to directories and a final source filename.

Example:

import geometry.vector

Resolves to:

geometry/vector.s

## SL-REQ-1326

The declared module name MUST match the module name requested by the import.

## SL-REQ-1327

The compiler MUST report a diagnostic when an imported source file cannot be found.

## SL-REQ-1328

The compiler MUST report a diagnostic when a resolved source file declares a different module name.

## SL-REQ-1329

Module resolution MUST NOT silently search unrelated directories.

---

# 9. Duplicate Imports

## SL-REQ-1330

Importing the same module more than once within a compilation MUST NOT cause the module to be compiled or registered more than once.

## SL-REQ-1331

The compiler MAY emit a warning for duplicate import declarations.

A duplicate import MUST NOT cause a compilation failure by itself.

---

# 10. Circular Dependencies

## SL-REQ-1332

Module System v1 MUST reject circular module dependencies.

## SL-REQ-1333

The compiler MUST detect circular dependencies during module resolution.

## SL-REQ-1334

A circular dependency diagnostic SHOULD identify the modules involved in the cycle.

---

# 11. Compilation

## SL-REQ-1335

The compiler MUST process each source file independently before resolving its imports.

## SL-REQ-1336

The compiler MUST resolve all imported modules before semantic analysis of the complete program.

## SL-REQ-1337

The compiler MUST make imported module declarations available to semantic analysis through their qualified names.

## SL-REQ-1338

The compiler MUST include all reachable imported module functions in the final compilation unit.

## SL-REQ-1339

Imported functions MUST be callable by the interpreter and native compilation backends.

## SL-REQ-1340

A module imported multiple times MUST have one logical identity within a compilation.

---

# 12. Example

## 12.1 Module source file

File: math.s

module math

function add(a, b) {
    return a + b
}

function subtract(a, b) {
    return a - b
}

## 12.2 Program source file

File: main.s

program Main

import math

function main() {
    let total = math.add(10, 20)
    let difference = math.subtract(30, 5)

    println(total)
    println(difference)
}

Expected output:

30
25

---

# 13. Diagnostics

A conforming compiler MUST provide useful diagnostics for:

- missing module source files
- invalid module declarations
- mismatched module names
- duplicate module identities
- unknown qualified module names
- unknown declarations within imported modules
- circular dependencies
- invalid import placement

Diagnostics SHOULD identify the source file and relevant source location.

---

# 14. Future Extensions

Future specifications may define:

- public and private declarations
- module aliases
- selective imports
- wildcard imports
- package-based module resolution
- remote module dependencies
- cyclic dependency support
- module initialization semantics
