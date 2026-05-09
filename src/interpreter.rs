use crate::semantic::CommandTable;

pub struct TuringMachine {
    pub tape: Vec<char>,
    pub cur_state: String,
    pub head_pos: usize,
    pub commands: CommandTable,
}

impl TuringMachine {
    pub fn new(src: &str, commands: CommandTable) -> Result<Self, Box<dyn std::error::Error>> {
        let cur_state = match commands.table.first() {
            Some(cr) => cr.0.0.clone(),
            None => return Err("State not found".into()),
        };

        Ok(Self {
            tape: src.chars().collect(),
            cur_state,
            head_pos: 0,
            commands,
        })
    }

    pub fn step(&mut self) -> bool {
        let cur_symbol = self.tape[self.head_pos];

        let key = (self.cur_state.clone(), cur_symbol);
        let cmd = match self.commands.table.get(&key) {
            Some(cmd) => cmd,
            None => return false,
        };

        match cmd.0.clone() {
            crate::parser::Action::Move(direction) => match direction {
                crate::lexer::Direction::Right => {
                    self.head_pos += 1;
                    if self.tape.len() == self.head_pos {
                        self.tape.push('_');
                    }
                }
                crate::lexer::Direction::Left => {
                    if self.head_pos == 0 {
                        self.tape.insert(0, '_');
                    } else {
                        self.head_pos -= 1;
                    }
                }
                crate::lexer::Direction::Stay => (),
            },
            crate::parser::Action::Write(c) => {
                self.tape[self.head_pos] = c;
            }
        }

        self.cur_state = cmd.1.clone();
        true
    }

    pub fn run(&mut self) {
        while self.step() {
            // println!("{:?}", self.tape);
            continue;
        }
    }
}
