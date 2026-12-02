# Compiler Pipeline

Source File
    ↓
Source Manager
    ↓
Cursor
    ↓
Lexer
    ↓
Lexemes
    ↓
Token Builder
    ↓
Tokens
    ↓
Parser
    ↓
AST
    ↓
Semantic Analysis
    ↓
HIR
    ↓
MIR
    ↓
Optimizer
    ↓
Backend IR
    ↓
Code Generator
    ↓
Executable

Each stage owns its own data.

Each stage receives immutable input.

Each stage produces immutable output.

No stage modifies data produced by previous stages.
