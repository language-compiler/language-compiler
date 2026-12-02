# Byngo Compiler Vision

The Byngo compiler is not merely a translator from source code to machine code.

It is the implementation of the Byngo language specification and serves as the reference implementation of the language.

The compiler is designed to be:

- Modular
- Extensible
- Platform independent
- Scientific-computing capable
- Diagnostics-first
- Incrementally compilable
- Backend agnostic

Core philosophy:

Each compiler stage has exactly one responsibility.

No compiler stage may perform work belonging to another stage.

The compiler pipeline shall remain deterministic.

Compiler stages communicate only through well-defined data structures.

Architecture is preferred over optimization.

Correctness is preferred over performance.

Performance is preferred over convenience.
