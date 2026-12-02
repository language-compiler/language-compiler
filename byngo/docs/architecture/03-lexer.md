# Lexer Architecture

## Purpose

The lexer transforms a stream of Unicode source characters into a
stream of lexical units.

The lexer performs no parsing.

The lexer performs no semantic analysis.

The lexer never infers meaning.

Its only responsibility is lexical recognition.

---

# Pipeline

Source
    ↓
Cursor
    ↓
Scanner Dispatcher
    ↓
Specialized Scanners
    ↓
Lexeme
    ↓
Token Builder
    ↓
Token Stream

---

# Responsibilities

The lexer is responsible for:

- Unicode traversal
- lexical recognition
- source locations
- spans
- diagnostics for lexical errors
- token production

The lexer is NOT responsible for:

- precedence
- grammar
- types
- scopes
- symbol lookup
- semantic validation

---

# Components

Cursor

Provides navigation over source characters.

Owns:

- current position
- line
- column

Provides:

peek()

peek_next()

advance()

rewind()

location()

EOF()
cat >> docs/architecture/03-lexer.md << 'EOF'

---

Scanner Dispatcher

Responsible only for selecting which scanner should process the next
lexical construct.

It contains no recognition logic.

---

Scanners

Each scanner recognizes exactly one lexical category.

IdentifierScanner

NumberScanner

StringScanner

OperatorScanner

DelimiterScanner

CommentScanner

PunctuationScanner

Future scanners may be added without modifying existing scanners.

---

Lexeme

A Lexeme is raw lexical recognition.

It consists of:

kind

text

span

A Lexeme is NOT a Token.

---

Token Builder

Transforms Lexemes into Tokens.

Responsibilities:

attach spans

normalize token data

create diagnostics

future token interning

All Tokens must be created through TokenBuilder.

Scanners never construct Tokens directly.

---

Tokens

Tokens are immutable.

A Token contains:

kind

lexeme

span

metadata


---

Design Principles

Single Responsibility

Each scanner performs one task.

Open for Extension

New scanners are added without modifying existing ones.

Immutable Data

Every stage produces immutable output.

Deterministic

The same source must always produce the same token stream.

Diagnostic Friendly

Every token knows where it came from.

Future Ready

The lexer must support:

Unicode

scientific notation

language extensions

macros

DSLs

embedded languages

incremental compilation

without architectural redesign.
