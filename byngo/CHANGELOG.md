# Changelog

## Unreleased

### Added

- Explicit `to_float(Integer)` conversion to Float.
- Explicit `to_integer(Float)` conversion to Integer, truncating toward zero.
- Semantic validation of numeric conversion argument types and arity.
- Runtime checks for non-finite and out-of-range Float-to-Integer conversions.
- Interpreter and native C backend support for numeric conversion instructions.

## v0.0.2-alpha

### Added

- Program parser
- Function parser
- Block parser
- Variable declarations
- Integer literal expressions
- Operator scanner
- Complete AST generation for simple programs

Example supported:

```slang
program Hello

function main() {

    let number = 42

}
```
