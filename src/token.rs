#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum TokenType {
    Illegal,
    Eof,

    Ident,
    Int,

    // Operators
    Assign,
    Plus,
    Minus,
    Bang,
    Star,
    Slash,
    Gt,
    Lt,

    // Delimiters
    Comma,
    Semicolon,
    LParen,
    RParen,
    LBrace,
    RBrace,

    // Comparisons
    Eq,
    Neq,

    // Keywords
    Function,
    Let,
    True,
    False,
    If,
    Else,
    Return,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub t: TokenType,
    pub literal: String,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(t: TokenType, literal: impl Into<String>, line: usize, column: usize) -> Self {
        Self {
            t,
            literal: literal.into(),
            line,
            column,
        }
    }

    pub fn lookup_identifier(s: &str) -> TokenType {
        match s {
            "let" => TokenType::Let,
            "fun" => TokenType::Function,
            "true" => TokenType::True,
            "false" => TokenType::False,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "ret" => TokenType::Return,
            _ => TokenType::Ident,
        }
    }
}
