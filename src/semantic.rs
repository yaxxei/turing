use indexmap::IndexMap;

use crate::parser::{Action, Command};

#[derive(Debug)]
pub struct CommandTable {
    pub table: IndexMap<(String, char), (Action, String)>,
}

impl CommandTable {
    pub fn new() -> Self {
        Self {
            table: IndexMap::default(),
        }
    }

    pub fn insert(&mut self, cmd: Command) -> Result<(), Box<dyn std::error::Error>> {
        let from = (cmd.from_state, cmd.read);
        if self.table.contains_key(&from) {
            Err(format!("This state already exists: {:?}", from).into())
        } else {
            self.table.insert(from, (cmd.action, cmd.next_state));
            Ok(())
        }
    }
}

pub struct SemanticAnalyzer;

impl SemanticAnalyzer {
    pub fn analyze(
        cmds: Vec<Command>,
        table: &mut CommandTable,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for cmd in cmds.clone() {
            table.insert(cmd)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod test {
    use crate::{lexer::Lexer, parser::Parser};

    use super::*;

    #[test]
    fn test_semantic() {
        let src = "q0 '1' R q1\nq0 '0' '1' q1\n";
        let mut table = CommandTable::new();
        let cmds = Parser::new(Lexer::new(src)).unwrap().parse().unwrap();
        assert!(SemanticAnalyzer::analyze(cmds.1, &mut table).is_ok());
        println!("{table:?}");
    }
}
