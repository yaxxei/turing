#[derive(Debug, Clone)]
pub struct Token {
    pub typ: TokenType,
    pub value: Option<TokenValue>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TokenValue {
    Ident(String),
    Symbol(char),
    Direction(Direction),
    Input(String),
}

#[derive(Debug, Clone)]
pub struct Span {
    row: usize,
    col: usize,
    start: usize,
    end: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Input,
    State,
    Symbol,
    Direction,
    Blank,
    Eol,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Direction {
    Right,
    Left,
    Stay,
}

pub struct Lexer {
    src: String,
    pos: usize,
    row: usize,
    col: usize,
}

impl Lexer {
    pub fn new(src: &str) -> Self {
        Self {
            src: src.to_owned(),
            pos: 0,
            row: 1,
            col: 1,
        }
    }

    pub fn cur_char(&self) -> Option<char> {
        self.src.chars().nth(self.pos)
    }

    pub fn advance(&mut self) {
        if let Some(c) = self.cur_char() {
            if c == '\n' {
                self.row += 1;
                self.col = 1;
            } else if c == '\r' {
                self.col = 1;
            } else {
                self.col += 1;
            }
            self.pos += 1;
        }
    }

    pub fn peek_word(&mut self) -> &str {
        let word_start = self.pos;
        while let Some(c) = self.cur_char() {
            if !c.is_alphanumeric() && c != '_' {
                break;
            }
            self.advance();
        }
        &self.src[word_start..self.pos]
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.cur_char() {
            match c {
                ' ' | '\t' => {
                    self.advance();
                }
                '#' => {
                    while let Some(next_c) = self.cur_char() {
                        if next_c == '\n' || next_c == '\r' {
                            break;
                        }
                        self.advance();
                    }
                }
                _ => break,
            }
        }
    }

    pub fn next_token(&mut self) -> Result<Token, Box<dyn std::error::Error>> {
        self.skip_whitespace();

        let start = self.pos;
        let start_row = self.row;
        let start_col = self.col;

        if self.pos >= self.src.len() {
            return self.build_token(TokenType::Eof, None, start, start_row, start_col);
        }

        match self.cur_char() {
            Some('\n') | Some('\r') => {
                self.advance();
                self.build_token(TokenType::Eol, None, start, start_row, start_col)
            }
            Some('_') => {
                self.advance();
                self.build_token(TokenType::Blank, None, start, start_row, start_col)
            }
            Some('R') => {
                self.advance();
                self.build_token(
                    TokenType::Direction,
                    Some(TokenValue::Direction(Direction::Right)),
                    start,
                    start_row,
                    start_col,
                )
            }
            Some('L') => {
                self.advance();
                self.build_token(
                    TokenType::Direction,
                    Some(TokenValue::Direction(Direction::Left)),
                    start,
                    start_row,
                    start_col,
                )
            }
            Some('S') => {
                self.advance();
                self.build_token(
                    TokenType::Direction,
                    Some(TokenValue::Direction(Direction::Stay)),
                    start,
                    start_row,
                    start_col,
                )
            }
            Some('i') if self.peek_word() == "input" => {
                self.skip_whitespace();
                let word = self.peek_word().to_string();
                let value = if word.is_empty() {
                    None
                } else {
                    Some(TokenValue::Input(word))
                };
                self.build_token(TokenType::Input, value, start, start_row, start_col)
            }
            Some('q') => self.parse_state(start, start_row, start_col),
            Some('\'') => self.parse_symbol(start, start_row, start_col),
            Some(c) => {
                self.advance();
                self.build_token(
                    TokenType::Symbol,
                    Some(TokenValue::Symbol(c)),
                    start,
                    start_row,
                    start_col,
                )
            }
            _ => Err(format!("Unexpected token row: {}, col: {}", self.row, self.col).into()),
        }
    }

    pub fn build_token(
        &self,
        typ: TokenType,
        value: Option<TokenValue>,
        start: usize,
        start_row: usize,
        start_col: usize,
    ) -> Result<Token, Box<dyn std::error::Error>> {
        Ok(Token {
            typ,
            value,
            span: Span {
                row: start_row,
                col: start_col,
                start,
                end: self.pos,
            },
        })
    }

    pub fn parse_state(
        &mut self,
        start: usize,
        start_row: usize,
        start_col: usize,
    ) -> Result<Token, Box<dyn std::error::Error>> {
        self.advance(); // exclude "q"
        let word_start = self.pos;
        while let Some(c) = self.cur_char() {
            if !c.is_alphanumeric() && c != '_' {
                break;
            }
            self.advance();
        }

        if word_start == self.pos {
            return Err(format!(
                "State identifier not found row: {}, col: {}",
                self.row, self.col
            )
            .into());
        }
        let word = &self.src[word_start..self.pos];
        self.build_token(
            TokenType::State,
            Some(TokenValue::Ident(word.to_string())),
            start,
            start_row,
            start_col,
        )
    }

    pub fn parse_symbol(
        &mut self,
        start: usize,
        start_row: usize,
        start_col: usize,
    ) -> Result<Token, Box<dyn std::error::Error>> {
        self.advance(); // exclude quote
        let char = match self.cur_char() {
            Some(c) => c,
            None => return Err("Char not found".into()),
        };
        self.advance();

        match self.cur_char() {
            Some('\'') => self.advance(), // exclude quote
            _ => return Err("Expected closing quote".into()),
        }
        self.build_token(
            TokenType::Symbol,
            Some(TokenValue::Symbol(char)),
            start,
            start_row,
            start_col,
        )
    }
}

// TODO: add more tests
#[cfg(test)]
mod test {
    use super::*;

    fn test_token(actual: &Token, expected_type: TokenType, expected_value: Option<TokenValue>) {
        assert_eq!(actual.typ, expected_type);
    }

    #[test]
    fn test_multiple_tokens() {
        let src = "q0 a 'R' R _\n";

        let mut lexer = Lexer::new(src);

        let token = lexer.next_token().unwrap();
        test_token(
            &token,
            TokenType::State,
            Some(TokenValue::Ident("0".to_string())),
        );

        let token = lexer.next_token().unwrap();
        test_token(&token, TokenType::Symbol, Some(TokenValue::Symbol('a')));

        let token = lexer.next_token().unwrap();
        test_token(&token, TokenType::Symbol, Some(TokenValue::Symbol('R')));

        let token = lexer.next_token().unwrap();
        test_token(
            &token,
            TokenType::Direction,
            Some(TokenValue::Direction(Direction::Right)),
        );

        let token = lexer.next_token().unwrap();
        test_token(&token, TokenType::Blank, None);

        let token = lexer.next_token().unwrap();
        test_token(&token, TokenType::Eol, None);

        let token = lexer.next_token().unwrap();
        test_token(&token, TokenType::Eof, None);
    }
}
