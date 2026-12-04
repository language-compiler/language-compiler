use crate::sir::Value;

#[derive(Debug, Clone)]
pub enum Instruction {
    // ===========================
    // Constants
    // ===========================
    LoadConst {
        destination: String,
        value: Value,
    },

    // ===========================
    // Variables
    // ===========================
    LoadVariable {
        destination: String,
        name: String,
    },

    StoreVariable {
        name: String,
        source: String,
    },

    // ===========================
    // Arithmetic
    // ===========================
    Add {
        destination: String,
        left: String,
        right: String,
    },

    Subtract {
        destination: String,
        left: String,
        right: String,
    },

    Multiply {
        destination: String,
        left: String,
        right: String,
    },

    Divide {
        destination: String,
        left: String,
        right: String,
    },

    Modulo {
        destination: String,
        left: String,
        right: String,
    },

    // ===========================
    // Comparisons
    // ===========================
    Equal {
        destination: String,
        left: String,
        right: String,
    },

    NotEqual {
        destination: String,
        left: String,
        right: String,
    },

    Less {
        destination: String,
        left: String,
        right: String,
    },

    LessEqual {
        destination: String,
        left: String,
        right: String,
    },

    Greater {
        destination: String,
        left: String,
        right: String,
    },

    GreaterEqual {
        destination: String,
        left: String,
        right: String,
    },

    // ===========================
    // Logical
    // ===========================
    And {
        destination: String,
        left: String,
        right: String,
    },

    Or {
        destination: String,
        left: String,
        right: String,
    },

    Not {
        destination: String,
        operand: String,
    },

    Negate {
        destination: String,
        operand: String,
    },

    ConvertToFloat {
        destination: String,
        operand: String,
    },

    ConvertToInteger {
        destination: String,
        operand: String,
    },

    StringLength {
        destination: String,
        operand: String,
    },

    TypeOf {
        destination: String,
        operand: String,
    },

    // ===========================
    // Function Calls
    // ===========================
    Call {
        destination: Option<String>,
        callee: String,
        arguments: Vec<String>,
    },

    // ===========================
    // Control Flow
    // ===========================
    Jump {
        target: String,
    },

    Branch {
        condition: String,
        then_block: String,
        else_block: String,
    },

    Return {
        value: Option<String>,
    },
}
