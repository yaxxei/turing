use clap::Parser as _;

use crate::{
    cli::Cli,
    interpreter::TuringMachine,
    lexer::Lexer,
    parser::Parser,
    semantic::{CommandTable, SemanticAnalyzer},
};

mod cli;
mod interpreter;
mod lexer;
mod parser;
mod semantic;

// let alg = r#"
//     input 1111

//     q0 _ 0 q_stop
//     q0 1 R q1

//     q1 _ L q_stop
//     q1 1 2 q1
//     q1 2 L q2

//     q2 1 _ q2
//     q2 _ R q2
//     q2 2 R q3

//     q3 _ L q_stop
//     q3 1 3 q3
//     q3 3 L q3
//     q3 2 _ q4

//     q4 _ R q4
//     q4 3 R q5

//     q5 _ L q_stop
//     q5 1 4 q5
//     q5 4 L q5
//     q5 3 _ q6

//     q6 _ R q6
//     q6 4 R q7

//     q7 _ L q_stop
//     q7 1 5 q7
//     q7 5 L q7
//     q7 4 _ q_stop
// "#;
fn main() {
    let cli = Cli::parse();
    let alg = std::fs::read_to_string(&cli.src).unwrap();
    let lexer = Lexer::new(&alg);

    let mut parser = Parser::new(lexer).unwrap();
    let cmds = parser.parse().unwrap();

    let mut table = CommandTable::new();
    SemanticAnalyzer::analyze(cmds.1, &mut table).unwrap();

    let mut tm = TuringMachine::new(&cmds.0, table).unwrap();
    tm.run();

    println!(
        "{}",
        tm.tape.iter().filter(|s| **s != '_').collect::<String>()
    );
}
