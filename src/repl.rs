use std::io::{Write, BufRead};
use reedline::{DefaultPrompt, Prompt, Reedline, Signal};
use crate::{evaluator, lexer::Lexer, object::Object, parser::Parser};

pub fn start(reader: impl BufRead, writer: impl Write, is_file: bool) {
    match is_file {
        true => start_file_eval(reader, writer),
        false => start_repl(writer),    
    }
}

fn start_file_eval(reader: impl BufRead, mut writer: impl Write) {
    for line in reader.lines() {
            let line = line.unwrap();
            let lexer = Lexer::new(line.clone());
            let mut parser = Parser::new(lexer);
            let program = parser.parse_program().expect("Error parsing program");
            for statement in program.statements {
                // println!("{:?}", statement);
                let result = evaluator::eval(statement);
                writeln!(writer, "{}", result.inspect()).unwrap();
            }
            if line == "exit" {
                break;
            }
        }
}

fn start_repl(mut writer: impl Write) {
    let mut rl = Reedline::create();
    let prompt = EmberPrompt;

    loop {
        match rl.read_line(&prompt) {
            Ok(Signal::Success(input)) => {
                if input.trim().is_empty() {
                    continue;
                }

                let lexer = Lexer::new(input.clone());
                let mut parser = Parser::new(lexer);
                let program = parser.parse_program().unwrap();

                for stmnt in program.statements {
                    writeln!(writer, "{:?}", evaluator::eval(stmnt).to_string()).expect("Error writing output");
                }
            }
            Ok(Signal::CtrlD) | Ok(Signal::CtrlC) => {
                writeln!(writer, "\nExiting...").unwrap();
                break;
            }
            Err(err) => {
                writeln!(writer, "Error: {:?}", err).unwrap();
                break;
            }
        }
    }
}


struct EmberPrompt;

impl Prompt for EmberPrompt {
    fn render_prompt_left(&self) -> std::borrow::Cow<str> {
        return "=> ".into();
    }
    
    fn render_prompt_right(&self) -> std::borrow::Cow<str> {
        return "".into();
    }
    
    fn render_prompt_indicator(&self, prompt_mode: reedline::PromptEditMode) -> std::borrow::Cow<str> {
        return "".into();
    }
    
    fn render_prompt_multiline_indicator(&self) -> std::borrow::Cow<str> {
        return "...".into();
    }
    
    fn render_prompt_history_search_indicator(
        &self,
        history_search: reedline::PromptHistorySearch,
    ) -> std::borrow::Cow<str> {
        return "".into();
    }
}
