//! Bounded formula tokenizer.

const UNKNOWN_SKIP_EXTRA_TOKENS: usize = 1;
const FIRST_INDEX: usize = 0;
const SECOND_INDEX: usize = 1;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Token {
    Number(f64),
    CellRef(crate::cell::CellAddr),
    Operator(super::ast::Op),
    LeftParen,
    RightParen,
    Comma,
    Colon,
    Function(String),
    Eof,
}

pub(super) struct Tokenizer {
    input: Vec<char>,
    pos: usize,
}

impl Tokenizer {
    pub(super) fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            pos: FIRST_INDEX,
        }
    }

    pub(super) fn token_bound(&self) -> usize {
        self.input.len().saturating_add(UNKNOWN_SKIP_EXTRA_TOKENS)
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek();
        if ch.is_some() {
            self.pos = self.pos.saturating_add(SECOND_INDEX);
        }
        ch
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_number(&mut self) -> f64 {
        let start_index = self.pos;
        let mut has_dot = false;

        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                self.advance();
            } else if ch == '.' && !has_dot {
                has_dot = true;
                self.advance();
            } else {
                break;
            }
        }

        let number_text: String = self.input[start_index..self.pos].iter().collect();
        match number_text.parse() {
            Ok(value) => value,
            Err(_) => f64::default(),
        }
    }

    fn read_identifier(&mut self) -> String {
        let start_index = self.pos;

        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() {
                self.advance();
            } else {
                break;
            }
        }

        self.input[start_index..self.pos].iter().collect()
    }

    fn is_cell_reference(candidate: &str) -> bool {
        if candidate.is_empty() {
            return false;
        }

        let mut letter_count = 0usize;
        let mut digit_count = 0usize;
        for ch in candidate.chars() {
            if ch.is_ascii_alphabetic() && digit_count == 0 {
                letter_count = letter_count.saturating_add(SECOND_INDEX);
            } else if ch.is_ascii_digit() && letter_count > 0 {
                digit_count = digit_count.saturating_add(SECOND_INDEX);
            } else {
                return false;
            }
        }

        letter_count > 0 && digit_count > 0
    }

    pub(super) fn next_token(&mut self) -> Token {
        let skip_bound = self
            .input
            .len()
            .saturating_sub(self.pos)
            .saturating_add(UNKNOWN_SKIP_EXTRA_TOKENS);
        for _ in FIRST_INDEX..skip_bound {
            self.skip_whitespace();
            let Some(ch) = self.peek() else {
                return Token::Eof;
            };
            if let Some(token) = self.punctuation_or_operator(ch) {
                return token;
            }
            if ch.is_ascii_digit() {
                return Token::Number(self.read_number());
            }
            if ch.is_ascii_alphabetic() {
                return self.identifier_token();
            }
            self.advance();
        }
        Token::Eof
    }

    fn punctuation_or_operator(&mut self, ch: char) -> Option<Token> {
        match ch {
            '(' => Some(self.consume_token(Token::LeftParen)),
            ')' => Some(self.consume_token(Token::RightParen)),
            ',' => Some(self.consume_token(Token::Comma)),
            ':' => Some(self.consume_token(Token::Colon)),
            '+' => Some(self.consume_token(Token::Operator(super::ast::Op::Add))),
            '-' => Some(self.consume_token(Token::Operator(super::ast::Op::Sub))),
            '*' => Some(self.consume_token(Token::Operator(super::ast::Op::Mul))),
            '/' => Some(self.consume_token(Token::Operator(super::ast::Op::Div))),
            '%' => Some(self.consume_token(Token::Operator(super::ast::Op::Mod))),
            '>' => Some(self.greater_token()),
            '<' => Some(self.less_token()),
            '=' => Some(self.consume_token(Token::Operator(super::ast::Op::Eq))),
            _ => None,
        }
    }

    fn consume_token(&mut self, token: Token) -> Token {
        self.advance();
        token
    }

    fn greater_token(&mut self) -> Token {
        self.advance();
        if self.peek() == Some('=') {
            self.advance();
            Token::Operator(super::ast::Op::Gte)
        } else {
            Token::Operator(super::ast::Op::Gt)
        }
    }

    fn less_token(&mut self) -> Token {
        self.advance();
        if self.peek() == Some('=') {
            self.advance();
            Token::Operator(super::ast::Op::Lte)
        } else if self.peek() == Some('>') {
            self.advance();
            Token::Operator(super::ast::Op::Neq)
        } else {
            Token::Operator(super::ast::Op::Lt)
        }
    }

    fn identifier_token(&mut self) -> Token {
        let identifier = self.read_identifier();
        self.skip_whitespace();
        if self.peek() == Some('(') {
            Token::Function(identifier.to_uppercase())
        } else if Self::is_cell_reference(&identifier) {
            match identifier.parse() {
                Ok(addr) => Token::CellRef(addr),
                Err(_) => Token::Eof,
            }
        } else {
            Token::Eof
        }
    }
}
