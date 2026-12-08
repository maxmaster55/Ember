use crate::token::{Token, TokenType};

pub struct Lexer {
    chars: Vec<char>,
    index: usize,
    next_index: usize,
    pub ch: char,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(input: String) -> Lexer {
        let mut lexer = Lexer {
            chars: input.chars().collect(),
            index: 0,
            next_index: 0,
            ch: '\0',
            line: 1,
            column: 0,
        };
        lexer.read_char();
        lexer
    }

    pub fn read_char(&mut self) {
        if self.ch == '\n' {
            self.line += 1;
            self.column = 0;
        }

        self.ch = self.chars.get(self.next_index).copied().unwrap_or('\0');
        self.index = self.next_index;
        self.next_index += 1;
        self.column += 1;
    }

    pub fn read_identifier(&mut self) -> String {
        let start = self.index;
        while Lexer::is_ident_continue(self.ch) {
            self.read_char();
        }
        self.chars[start..self.index].iter().collect()
    }

    pub fn read_number(&mut self) -> String {
        let start = self.index;
        while Lexer::is_digit(self.ch) {
            self.read_char();
        }
        self.chars[start..self.index].iter().collect()
    }

    pub fn skip_spaces(&mut self) {
        while matches!(self.ch, ' ' | '\t' | '\n' | '\r') {
            self.read_char();
        }
    }

    fn is_letter(ch: char) -> bool {
        ch.is_ascii_alphabetic() || ch == '_'
    }

    fn is_ident_continue(ch: char) -> bool {
        ch.is_ascii_alphanumeric() || ch == '_'
    }

    fn is_digit(ch: char) -> bool {
        ch.is_ascii_digit()
    }

    pub fn peek_char(&self) -> char {
        self.chars.get(self.next_index).copied().unwrap_or('\0')
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_spaces();
        let line = self.line;
        let column = self.column;

        let tok = match self.ch {
            '+' => Token::new(TokenType::Plus, "+", line, column),
            '-' => Token::new(TokenType::Minus, "-", line, column),
            '*' => Token::new(TokenType::Star, "*", line, column),
            '/' => Token::new(TokenType::Slash, "/", line, column),
            '>' => Token::new(TokenType::Gt, ">", line, column),
            '<' => Token::new(TokenType::Lt, "<", line, column),
            ',' => Token::new(TokenType::Comma, ",", line, column),
            '(' => Token::new(TokenType::LParen, "(", line, column),
            ')' => Token::new(TokenType::RParen, ")", line, column),
            '{' => Token::new(TokenType::LBrace, "{", line, column),
            '}' => Token::new(TokenType::RBrace, "}", line, column),
            ';' => Token::new(TokenType::Semicolon, ";", line, column),
            '=' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::new(TokenType::Eq, "==", line, column)
                } else {
                    Token::new(TokenType::Assign, "=", line, column)
                }
            }
            '!' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::new(TokenType::Neq, "!=", line, column)
                } else {
                    Token::new(TokenType::Bang, "!", line, column)
                }
            }
            '\0' => Token::new(TokenType::Eof, "\0", line, column),
            _ => {
                if Lexer::is_letter(self.ch) {
                    let word = self.read_identifier();
                    let tok_type = Token::lookup_identifier(&word);
                    return Token::new(tok_type, word, line, column);
                } else if Lexer::is_digit(self.ch) {
                    let num = self.read_number();
                    return Token::new(TokenType::Int, num, line, column);
                } else {
                    Token::new(TokenType::Illegal, self.ch.to_string(), line, column)
                }
            }
        };
        self.read_char();
        tok
    }
}

#[cfg(test)]
mod lexer_tests {
    use super::Lexer;
    use crate::token::TokenType;

    fn assert_tokens(input: &str, expected: &[(TokenType, &str)]) {
        let mut lex = Lexer::new(input.to_string());
        for (i, (expected_type, expected_lit)) in expected.iter().enumerate() {
            let tok = lex.next_token();
            assert_eq!(
                tok.t, *expected_type,
                "token type mismatch at index {i}: expected {expected_type:?}, got {:?}",
                tok.t
            );
            assert_eq!(
                tok.literal, *expected_lit,
                "token literal mismatch at index {i}: expected {expected_lit:?}, got {:?}",
                tok.literal
            );
        }
    }

    #[test]
    fn test_next_token() {
        assert_tokens(
            "+=(){},;",
            &[
                (TokenType::Plus, "+"),
                (TokenType::Assign, "="),
                (TokenType::LParen, "("),
                (TokenType::RParen, ")"),
                (TokenType::LBrace, "{"),
                (TokenType::RBrace, "}"),
                (TokenType::Comma, ","),
                (TokenType::Semicolon, ";"),
                (TokenType::Eof, "\0"),
            ],
        );
    }

    #[test]
    fn test_lookup_identifier() {
        assert_tokens(
            "let    x ==    5",
            &[
                (TokenType::Let, "let"),
                (TokenType::Ident, "x"),
                (TokenType::Eq, "=="),
                (TokenType::Int, "5"),
                (TokenType::Eof, "\0"),
            ],
        );
    }

    #[test]
    fn test_arithmetic_operators() {
        assert_tokens(
            "+-*/",
            &[
                (TokenType::Plus, "+"),
                (TokenType::Minus, "-"),
                (TokenType::Star, "*"),
                (TokenType::Slash, "/"),
                (TokenType::Eof, "\0"),
            ],
        );
    }

    #[test]
    fn test_comparison_operators() {
        assert_tokens(
            ">= <= != ==",
            &[
                (TokenType::Gt, ">"),
                (TokenType::Assign, "="),
                (TokenType::Lt, "<"),
                (TokenType::Assign, "="),
                (TokenType::Neq, "!="),
                (TokenType::Eq, "=="),
                (TokenType::Eof, "\0"),
            ],
        );
    }

    #[test]
    fn test_identifiers_and_keywords() {
        assert_tokens(
            "let five = 5;;;;",
            &[
                (TokenType::Let, "let"),
                (TokenType::Ident, "five"),
                (TokenType::Assign, "="),
                (TokenType::Int, "5"),
                (TokenType::Semicolon, ";"),
                (TokenType::Semicolon, ";"),
                (TokenType::Semicolon, ";"),
                (TokenType::Semicolon, ";"),
                (TokenType::Eof, "\0"),
            ],
        );
    }

    #[test]
    fn test_all_keywords_and_alphanumeric_identifiers() {
        assert_tokens(
            "fun add_2(x1, y2) { if true { ret x1; } else { ret false; } }",
            &[
                (TokenType::Function, "fun"),
                (TokenType::Ident, "add_2"),
                (TokenType::LParen, "("),
                (TokenType::Ident, "x1"),
                (TokenType::Comma, ","),
                (TokenType::Ident, "y2"),
                (TokenType::RParen, ")"),
                (TokenType::LBrace, "{"),
                (TokenType::If, "if"),
                (TokenType::True, "true"),
                (TokenType::LBrace, "{"),
                (TokenType::Return, "ret"),
                (TokenType::Ident, "x1"),
                (TokenType::Semicolon, ";"),
                (TokenType::RBrace, "}"),
                (TokenType::Else, "else"),
                (TokenType::LBrace, "{"),
                (TokenType::Return, "ret"),
                (TokenType::False, "false"),
                (TokenType::Semicolon, ";"),
                (TokenType::RBrace, "}"),
                (TokenType::RBrace, "}"),
                (TokenType::Eof, "\0"),
            ],
        );
    }

    #[test]
    fn test_illegal_characters_and_multibyte_utf8() {
        // Multi-byte UTF-8 characters must produce Illegal tokens without panicking.
        assert_tokens(
            "@#$éx = 42",
            &[
                (TokenType::Illegal, "@"),
                (TokenType::Illegal, "#"),
                (TokenType::Illegal, "$"),
                (TokenType::Illegal, "é"),
                (TokenType::Ident, "x"),
                (TokenType::Assign, "="),
                (TokenType::Int, "42"),
                (TokenType::Eof, "\0"),
            ],
        );
    }

    #[test]
    fn test_line_and_column_tracking() {
        let mut lex = Lexer::new("let x = 1;\r\n  y + 2".to_string());
        let tokens: Vec<_> = std::iter::from_fn(|| {
            let tok = lex.next_token();
            (tok.t != TokenType::Eof).then_some(tok)
        })
        .collect();

        assert_eq!((tokens[0].line, tokens[0].column), (1, 1)); // let
        assert_eq!((tokens[1].line, tokens[1].column), (1, 5)); // x
        assert_eq!((tokens[2].line, tokens[2].column), (1, 7)); // =
        assert_eq!((tokens[3].line, tokens[3].column), (1, 9)); // 1
        assert_eq!((tokens[4].line, tokens[4].column), (1, 10)); // ;
        assert_eq!((tokens[5].line, tokens[5].column), (2, 3)); // y
        assert_eq!((tokens[6].line, tokens[6].column), (2, 5)); // +
        assert_eq!((tokens[7].line, tokens[7].column), (2, 7)); // 2
    }
}
