#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    //=========================================
    // Literals
    //=========================================
    Identifier,
    Integer,
    Float,
    String,

    //=========================================
    // S-Lang Keywords
    //=========================================
    Program,
    Module,
    Function,

    Let,
    Return,

    If,
    Else,

    While,
    For,
    Loop,

    Break,
    Continue,

    Match,

    Struct,
    Enum,
    Interface,

    Import,

    Public,
    Private,

    Constant,

    Async,
    Await,

    True,
    False,

    //=========================================
    // Arithmetic Operators
    //=========================================
    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,

    //=========================================
    // Assignment & Comparison
    //=========================================
    Equal,
    EqualEqual,

    Bang,
    BangEqual,

    Less,
    LessEqual,

    Greater,
    GreaterEqual,

    //=========================================
    // Logical
    //=========================================
    And,
    Or,

    //=========================================
    // Arrows
    //=========================================
    Arrow,
    FatArrow,

    //=========================================
    // Delimiters
    //=========================================
    LeftParen,
    RightParen,

    LeftBrace,
    RightBrace,

    LeftBracket,
    RightBracket,

    //=========================================
    // Punctuation
    //=========================================
    Comma,
    Colon,
    Semicolon,

    Dot,
    DotDot,
    DotDotDot,

    //=========================================
    // Comments
    //=========================================
    Comment,

    //=========================================
    // Special
    //=========================================
    EOF,
    Unknown,
}
