use crate::source::location::Location;

pub struct Cursor {
    chars: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
}

impl Cursor {
    pub fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    pub fn peek_next(&self) -> Option<char> {
        self.chars.get(self.position + 1).copied()
    }

    pub fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;

        self.position += 1;

        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(ch)
    }

    pub fn rewind(&mut self) {
        if self.position == 0 {
            return;
        }

        self.position -= 1;

        if self.column > 1 {
            self.column -= 1;
        }
    }

    pub fn location(&self) -> Location {
        Location::new(self.line, self.column)
    }

    pub fn is_eof(&self) -> bool {
        self.position >= self.chars.len()
    }
}
