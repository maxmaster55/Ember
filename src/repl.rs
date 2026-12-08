use std::borrow::Cow;
use std::io::{BufRead, Write};

use reedline::{Prompt, PromptEditMode, PromptHistorySearch, Reedline, Signal};

use crate::evaluator;
use crate::lexer::Lexer;
use crate::object::{Environment, ObjectType};
use crate::parser::Parser;

pub fn start(reader: impl BufRead, writer: impl Write, is_file: bool) -> Result<(), String> {
    if is_file {
        start_file_eval(reader, writer)
    } else {
        start_repl(writer)
    }
}

pub fn run_source(source: &str, mut writer: impl Write) -> Result<(), String> {
    let lexer = Lexer::new(source.to_string());
    let mut parser = Parser::new(lexer);
    let program = parser.parse_program()?;
    let env = Environment::new();

    for statement in &program.statements {
        let result = evaluator::eval(statement, &env)?;
        if result != ObjectType::Null {
            writeln!(writer, "{result}").map_err(|e| format!("io error: {e}"))?;
        }
    }
    Ok(())
}

fn start_file_eval(mut reader: impl BufRead, writer: impl Write) -> Result<(), String> {
    let mut source = String::new();
    reader
        .read_to_string(&mut source)
        .map_err(|e| format!("io error: {e}"))?;
    run_source(&source, writer)
}

fn start_repl(mut writer: impl Write) -> Result<(), String> {
    let mut rl = Reedline::create();
    let prompt = EmberPrompt;
    let env = Environment::new();

    loop {
        match rl.read_line(&prompt) {
            Ok(Signal::Success(input)) => {
                let trimmed = input.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed == "exit" || trimmed == "quit" {
                    break;
                }

                let lexer = Lexer::new(input);
                let mut parser = Parser::new(lexer);
                match parser.parse_program() {
                    Ok(program) => {
                        for stmt in &program.statements {
                            match evaluator::eval(stmt, &env) {
                                Ok(ObjectType::Null) => {}
                                Ok(val) => {
                                    writeln!(writer, "{val}")
                                        .map_err(|e| format!("io error: {e}"))?;
                                }
                                Err(err) => {
                                    writeln!(writer, "{err}")
                                        .map_err(|e| format!("io error: {e}"))?;
                                }
                            }
                        }
                    }
                    Err(err) => {
                        writeln!(writer, "parse error: {err}")
                            .map_err(|e| format!("io error: {e}"))?;
                    }
                }
            }
            Ok(Signal::CtrlD) | Ok(Signal::CtrlC) => {
                writeln!(writer, "\nExiting...").map_err(|e| format!("io error: {e}"))?;
                break;
            }
            Err(err) => {
                return Err(format!("repl error: {err}"));
            }
        }
    }

    Ok(())
}

struct EmberPrompt;

impl Prompt for EmberPrompt {
    fn render_prompt_left(&self) -> Cow<'_, str> {
        "=> ".into()
    }

    fn render_prompt_right(&self) -> Cow<'_, str> {
        "".into()
    }

    fn render_prompt_indicator(&self, _prompt_mode: PromptEditMode) -> Cow<'_, str> {
        "".into()
    }

    fn render_prompt_multiline_indicator(&self) -> Cow<'_, str> {
        "...".into()
    }

    fn render_prompt_history_search_indicator(
        &self,
        _history_search: PromptHistorySearch,
    ) -> Cow<'_, str> {
        "".into()
    }
}
