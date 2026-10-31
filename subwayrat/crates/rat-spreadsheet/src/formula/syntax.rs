//! Bounded recursive-descent parser over token streams.

const FIRST_INDEX: usize = 0;
const EOF_TOKEN_COUNT: usize = 1;

/// Deepest nesting of parentheses and function arguments. The parser recurses once per level, so
/// this is what keeps a hostile draft (they may be a mebibyte long) from overflowing the stack.
const MAX_NESTING_DEPTH: usize = 64;

/// Most tokens a formula may hold. Every operator adds a level to the parsed tree and dropping the
/// tree recurses through it, so this bounds that too (the evaluator stops at 4096 frames anyway).
const MAX_FORMULA_TOKENS: usize = 8_192;

struct Parser {
    tokens: Vec<super::scan::Token>,
    pos: usize,
    /// Levels of parentheses and function arguments the parser is currently inside.
    depth: usize,
    /// The input held more than `MAX_FORMULA_TOKENS` tokens, so `tokens` ends before its `Eof`.
    truncated: bool,
}

impl Parser {
    fn new(input: &str) -> Self {
        let mut tokenizer = super::scan::Tokenizer::new(input);
        let token_bound = tokenizer
            .token_bound()
            .saturating_add(EOF_TOKEN_COUNT)
            .min(MAX_FORMULA_TOKENS + EOF_TOKEN_COUNT);
        let mut tokens = Vec::with_capacity(token_bound);

        for _ in FIRST_INDEX..token_bound {
            let token = tokenizer.next_token();
            let is_eof = matches!(token, super::scan::Token::Eof);
            tokens.push(token);
            if is_eof {
                break;
            }
        }

        Self {
            truncated: !matches!(tokens.last(), Some(super::scan::Token::Eof)),
            tokens,
            pos: FIRST_INDEX,
            depth: FIRST_INDEX,
        }
    }

    fn peek(&self) -> &super::scan::Token {
        self.tokens
            .get(self.pos)
            .unwrap_or(&super::scan::Token::Eof)
    }

    fn advance(&mut self) -> &super::scan::Token {
        if self.pos < self.tokens.len() {
            self.pos = self.pos.saturating_add(EOF_TOKEN_COUNT);
        }
        self.peek()
    }

    fn expect(&mut self, expected: super::scan::Token) -> Result<(), crate::cell::CellError> {
        if std::mem::discriminant(self.peek()) == std::mem::discriminant(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(crate::cell::CellError::ParseError)
        }
    }

    /// Runs `parse` one nesting level deeper, failing instead of recursing past the bound.
    fn nested<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> Result<T, crate::cell::CellError>,
    ) -> Result<T, crate::cell::CellError> {
        if self.depth >= MAX_NESTING_DEPTH {
            return Err(crate::cell::CellError::ParseError);
        }
        self.depth += 1;
        let parsed = parse(self);
        self.depth -= 1;
        parsed
    }

    fn parse_expression(&mut self) -> Result<super::ast::Expr, crate::cell::CellError> {
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<super::ast::Expr, crate::cell::CellError> {
        let mut left = self.parse_additive()?;

        while let super::scan::Token::Operator(op) = self.peek() {
            match op {
                super::ast::Op::Gt
                | super::ast::Op::Lt
                | super::ast::Op::Gte
                | super::ast::Op::Lte
                | super::ast::Op::Eq
                | super::ast::Op::Neq => {
                    let op = op.clone();
                    self.advance();
                    let right = self.parse_additive()?;
                    left = super::ast::Expr::BinaryOp {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<super::ast::Expr, crate::cell::CellError> {
        let mut left = self.parse_multiplicative()?;

        while let super::scan::Token::Operator(op) = self.peek() {
            match op {
                super::ast::Op::Add | super::ast::Op::Sub => {
                    let op = op.clone();
                    self.advance();
                    let right = self.parse_multiplicative()?;
                    left = super::ast::Expr::BinaryOp {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<super::ast::Expr, crate::cell::CellError> {
        let mut left = self.parse_atom()?;

        while let super::scan::Token::Operator(op) = self.peek() {
            match op {
                super::ast::Op::Mul | super::ast::Op::Div | super::ast::Op::Mod => {
                    let op = op.clone();
                    self.advance();
                    let right = self.parse_atom()?;
                    left = super::ast::Expr::BinaryOp {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_atom(&mut self) -> Result<super::ast::Expr, crate::cell::CellError> {
        match self.peek() {
            super::scan::Token::Number(n) => {
                let n = *n;
                self.advance();
                Ok(super::ast::Expr::Number(n))
            }
            super::scan::Token::CellRef(addr) => self.parse_cell_ref(*addr),
            super::scan::Token::Function(name) => self.parse_function_call(name.clone()),
            super::scan::Token::LeftParen => {
                self.advance();
                let expr = self.nested(Self::parse_expression)?;
                self.expect(super::scan::Token::RightParen)?;
                Ok(expr)
            }
            _ => Err(crate::cell::CellError::ParseError),
        }
    }

    fn parse_cell_ref(
        &mut self,
        addr: crate::cell::CellAddr,
    ) -> Result<super::ast::Expr, crate::cell::CellError> {
        self.advance();
        if !matches!(self.peek(), super::scan::Token::Colon) {
            return Ok(super::ast::Expr::CellRef(addr));
        }

        self.advance();
        if let super::scan::Token::CellRef(end_addr) = self.peek() {
            let end_addr = *end_addr;
            self.advance();
            Ok(super::ast::Expr::Range(addr, end_addr))
        } else {
            Err(crate::cell::CellError::ParseError)
        }
    }

    fn parse_function_call(
        &mut self,
        name: String,
    ) -> Result<super::ast::Expr, crate::cell::CellError> {
        self.advance();
        self.expect(super::scan::Token::LeftParen)?;
        let mut args = Vec::with_capacity(self.remaining_tokens());
        if !matches!(self.peek(), super::scan::Token::RightParen) {
            args.push(self.nested(Self::parse_expression)?);
            while matches!(self.peek(), super::scan::Token::Comma) {
                self.advance();
                args.push(self.nested(Self::parse_expression)?);
            }
        }

        self.expect(super::scan::Token::RightParen)?;
        Ok(super::ast::Expr::FunctionCall { name, args })
    }

    fn remaining_tokens(&self) -> usize {
        self.tokens.len().saturating_sub(self.pos)
    }
}

pub fn parse(input: &str) -> Result<super::ast::Expr, crate::cell::CellError> {
    let mut parser = Parser::new(input);
    if parser.truncated {
        return Err(crate::cell::CellError::ParseError);
    }
    let expr = parser.parse_expression()?;

    if !matches!(parser.peek(), super::scan::Token::Eof) {
        return Err(crate::cell::CellError::ParseError);
    }

    Ok(expr)
}
