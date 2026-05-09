use clap::{
    Parser,
    builder::{Styles, styling::AnsiColor},
};

const HELP_STYLES: Styles = Styles::styled()
    .header(AnsiColor::Magenta.on_default().bold())
    .usage(AnsiColor::Magenta.on_default().bold())
    .literal(AnsiColor::White.on_default())
    .placeholder(AnsiColor::Green.on_default());

#[derive(Parser)]
#[command(
    name = "Turing Machine Interpreter",
    version = "0.1",
    author = "yaxxei",
    styles = HELP_STYLES,
)]
pub struct Cli {
    pub src: String,

    #[arg(short, long, help = "Input")]
    pub input: Option<String>,

    #[arg(short, long, help = "Visualize each step")]
    pub visualize: Option<bool>,

    #[arg(short, long, help = "Print debug info")]
    pub debug: Option<bool>,
}
