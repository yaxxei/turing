use crate::lexer::{Direction, Lexer, Token, TokenType, TokenValue};

#[derive(Debug, Clone)]
pub struct Command {
    pub from_state: String,
    pub read: char,
    pub action: Action,
    pub next_state: String,
}

#[derive(Debug, Clone)]
pub enum Action {
    Move(Direction),
    Write(char),
}

pub struct Parser {
    lexer: Lexer,
    cur_token: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Result<Self, Box<dyn std::error::Error>> {
        let cur_token = lexer.next_token()?;
        Ok(Self { lexer, cur_token })
    }

    fn eat(&mut self, token: TokenType) -> Result<Token, Box<dyn std::error::Error>> {
        if token == self.cur_token.typ {
            let cur_token = self.cur_token.clone();
            self.cur_token = self.lexer.next_token()?;
            Ok(cur_token)
        } else {
            Err(format!("Expected token: {:?}, got: {:?}", token, self.cur_token).into())
        }
    }

    fn skip_eols(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        while self.cur_token.typ == TokenType::Eol {
            self.eat(TokenType::Eol)?;
        }
        Ok(())
    }

    pub fn parse_cmd(&mut self) -> Result<Command, Box<dyn std::error::Error>> {
        self.skip_eols()?;

        let from_state = if let Some(TokenValue::Ident(id)) = self.eat(TokenType::State)?.value {
            id
        } else {
            return Err("No from state name".into());
        };

        let read = match &self.cur_token.typ {
            TokenType::Symbol => {
                if let Some(TokenValue::Symbol(sym)) = self.eat(TokenType::Symbol)?.value {
                    sym
                } else {
                    return Err("No read symbol".into());
                }
            }
            TokenType::Blank => {
                self.eat(TokenType::Blank)?;
                '_'
            }
            _ => return Err("No read symbol".into()),
        };

        let action = match &self.cur_token.typ {
            TokenType::Blank => {
                self.eat(TokenType::Blank)?;
                Action::Write('_')
            }
            TokenType::Symbol => {
                let write =
                    if let Some(TokenValue::Symbol(sym)) = self.eat(TokenType::Symbol)?.value {
                        sym
                    } else {
                        return Err("No write symbol".into());
                    };
                Action::Write(write)
            }
            TokenType::Direction => {
                let direction = if let Some(TokenValue::Direction(dir)) =
                    self.eat(TokenType::Direction)?.value
                {
                    dir
                } else {
                    return Err("No direction symbol".into());
                };
                Action::Move(direction)
            }
            _ => return Err("Expected symbol or direction".into()),
        };

        let next_state = if let Some(TokenValue::Ident(id)) = self.eat(TokenType::State)?.value {
            id
        } else {
            return Err("".into());
        };

        self.eat(TokenType::Eol)?;

        Ok(Command {
            from_state,
            read,
            action,
            next_state,
        })
    }

    pub fn parse(&mut self) -> Result<(String, Vec<Command>), Box<dyn std::error::Error>> {
        self.skip_eols()?;

        let input = if self.cur_token.typ == TokenType::Input {
            if let Some(TokenValue::Input(inp)) = self.eat(TokenType::Input)?.value {
                inp
            } else {
                return Err("No input provided".into());
            }
        } else {
            "_".to_string()
        };

        let mut commands = Vec::new();
        while self.eat(TokenType::Eof).is_err() {
            let cmd = self.parse_cmd()?;
            // println!("{cmd:?}");
            commands.push(cmd);
            while self.eat(TokenType::Eol).is_ok() {
                continue;
            }
        }

        Ok((input, commands))
    }
}
