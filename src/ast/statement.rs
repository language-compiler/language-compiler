use crate::ast::{Block, Expression};

#[derive(Debug, Clone)]
pub enum Statement {
    Let {
        name: String,
        value: Expression,
    },

    Assign {
        name: String,
        value: Expression,
    },

    Return(Expression),

    Expression(Expression),

    If {
        condition: Expression,
        then_block: Block,
        else_block: Option<Block>,
    },

    While {
        condition: Expression,
        body: Block,
    },

    Loop {
        body: Block,
    },

    Break,

    Continue,
}
