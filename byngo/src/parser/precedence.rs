#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub enum Precedence {
    Lowest,
    Assignment,
    LogicalOr,
    LogicalAnd,
    Equality,
    Term,
    Factor,
    Comparison,
    Addition,
    Multiplication,
    Unary,
    Call,
    Primary,
}
