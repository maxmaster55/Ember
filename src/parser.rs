use crate::ast::{
    Expression, ExpressionStatement, LetStatement, Program, ReturnStatement, Statement,
};
use crate::lexer::Lexer;
use crate::token::{Token, TokenType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
    Lowest,
    Equals,      // ==, !=
    LessGreater, // <, >
    Sum,         // +, -
    Product,     // *, /
    Prefix,      // -x, !x
    Call,        // fn(x)
}

impl Precedence {
    fn from_token(t: TokenType) -> Self {
        match t {
            TokenType::Eq | TokenType::Neq => Self::Equals,
            TokenType::Lt | TokenType::Gt => Self::LessGreater,
            TokenType::Plus | TokenType::Minus => Self::Sum,
            TokenType::Star | TokenType::Slash => Self::Product,
            TokenType::LParen => Self::Call,
            _ => Self::Lowest,
        }
    }
}

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
    peek_token: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let current_token = lexer.next_token();
        let peek_token = lexer.next_token();
        Self {
            lexer,
            current_token,
            peek_token,
        }
    }

    fn next_token(&mut self) {
        self.current_token = std::mem::replace(&mut self.peek_token, self.lexer.next_token());
    }

    fn error_at(tok: &Token, msg: impl AsRef<str>) -> String {
        format!("line {}:{}: {}", tok.line, tok.column, msg.as_ref())
    }

    fn describe_token(tok: &Token) -> String {
        match tok.t {
            TokenType::Eof => "end of input".to_string(),
            _ => format!("'{}'", tok.literal),
        }
    }

    fn expect_peek(&mut self, expected: TokenType, expected_desc: &str) -> Result<(), String> {
        if self.peek_token.t == expected {
            self.next_token();
            Ok(())
        } else {
            Err(Self::error_at(
                &self.peek_token,
                format!(
                    "expected {expected_desc}, found {}",
                    Self::describe_token(&self.peek_token)
                ),
            ))
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut statements = Vec::new();

        while self.current_token.t != TokenType::Eof {
            if self.current_token.t == TokenType::Semicolon {
                self.next_token();
                continue;
            }
            let stmt = self.parse_statement()?;
            statements.push(stmt);
            self.next_token();
        }

        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        match self.current_token.t {
            TokenType::Let => self.parse_let_statement(),
            TokenType::Return => self.parse_return_statement(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, String> {
        let expression = self.parse_expression(Precedence::Lowest)?;
        if self.peek_token.t == TokenType::Semicolon {
            self.next_token();
        }
        Ok(Statement::Expression(ExpressionStatement { expression }))
    }

    fn parse_let_statement(&mut self) -> Result<Statement, String> {
        self.expect_peek(TokenType::Ident, "identifier")?;
        let name = self.current_token.literal.clone();

        self.expect_peek(TokenType::Assign, "'='")?;
        self.next_token();

        let value = self.parse_expression(Precedence::Lowest)?;
        if self.peek_token.t == TokenType::Semicolon {
            self.next_token();
        }

        Ok(Statement::Let(LetStatement { name, value }))
    }

    fn parse_return_statement(&mut self) -> Result<Statement, String> {
        self.next_token();
        let return_value = self.parse_expression(Precedence::Lowest)?;
        if self.peek_token.t == TokenType::Semicolon {
            self.next_token();
        }

        Ok(Statement::Return(ReturnStatement { return_value }))
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>, String> {
        // Caller guarantees current_token is '{'.
        self.next_token();
        let mut statements = Vec::new();

        while self.current_token.t != TokenType::RBrace && self.current_token.t != TokenType::Eof {
            if self.current_token.t == TokenType::Semicolon {
                self.next_token();
                continue;
            }
            let stmt = self.parse_statement()?;
            statements.push(stmt);
            self.next_token();
        }

        if self.current_token.t != TokenType::RBrace {
            return Err(Self::error_at(
                &self.current_token,
                format!(
                    "expected '}}', found {}",
                    Self::describe_token(&self.current_token)
                ),
            ));
        }

        Ok(statements)
    }

    fn parse_function_expression(&mut self) -> Result<Expression, String> {
        self.expect_peek(TokenType::Ident, "function name")?;
        let name = self.current_token.literal.clone();

        self.expect_peek(TokenType::LParen, "'('")?;
        let parameters = self.parse_function_parameters()?;

        self.expect_peek(TokenType::LBrace, "'{'")?;
        let body = self.parse_block()?;

        Ok(Expression::Function {
            name,
            parameters,
            body,
        })
    }

    fn parse_function_parameters(&mut self) -> Result<Vec<String>, String> {
        let mut parameters = Vec::new();

        if self.peek_token.t == TokenType::RParen {
            self.next_token();
            return Ok(parameters);
        }

        self.expect_peek(TokenType::Ident, "parameter name")?;
        parameters.push(self.current_token.literal.clone());

        while self.peek_token.t == TokenType::Comma {
            self.next_token();
            self.expect_peek(TokenType::Ident, "parameter name")?;
            parameters.push(self.current_token.literal.clone());
        }

        self.expect_peek(TokenType::RParen, "')'")?;
        Ok(parameters)
    }

    fn parse_if_expression(&mut self) -> Result<Expression, String> {
        self.next_token();
        let condition = self.parse_expression(Precedence::Lowest)?;

        self.expect_peek(TokenType::LBrace, "'{' after if condition")?;
        let consequence = self.parse_block()?;

        let alternative = if self.peek_token.t == TokenType::Else {
            self.next_token();
            self.expect_peek(TokenType::LBrace, "'{' after 'else'")?;
            Some(self.parse_block()?)
        } else {
            None
        };

        Ok(Expression::If {
            condition: Box::new(condition),
            consequence,
            alternative,
        })
    }

    fn parse_expression(&mut self, precedence: Precedence) -> Result<Expression, String> {
        let mut left = self.parse_primary_expression()?;

        while self.peek_token.t != TokenType::Semicolon
            && precedence < Precedence::from_token(self.peek_token.t)
        {
            match self.peek_token.t {
                TokenType::Plus
                | TokenType::Minus
                | TokenType::Star
                | TokenType::Slash
                | TokenType::Gt
                | TokenType::Lt
                | TokenType::Eq
                | TokenType::Neq => {
                    self.next_token();
                    left = self.parse_infix_expression(left)?;
                }
                TokenType::LParen => {
                    self.next_token();
                    left = self.parse_call_expression(left)?;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_infix_expression(&mut self, left: Expression) -> Result<Expression, String> {
        let operator = self.current_token.literal.clone();
        let precedence = Precedence::from_token(self.current_token.t);
        self.next_token();
        let right = self.parse_expression(precedence)?;

        Ok(Expression::Infix {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        })
    }

    fn parse_call_expression(&mut self, function: Expression) -> Result<Expression, String> {
        let arguments = self.parse_call_arguments()?;
        Ok(Expression::Call {
            function: Box::new(function),
            arguments,
        })
    }

    fn parse_call_arguments(&mut self) -> Result<Vec<Expression>, String> {
        let mut args = Vec::new();

        if self.peek_token.t == TokenType::RParen {
            self.next_token();
            return Ok(args);
        }

        self.next_token();
        args.push(self.parse_expression(Precedence::Lowest)?);

        while self.peek_token.t == TokenType::Comma {
            self.next_token();
            self.next_token();
            args.push(self.parse_expression(Precedence::Lowest)?);
        }

        self.expect_peek(TokenType::RParen, "')'")?;
        Ok(args)
    }

    fn parse_primary_expression(&mut self) -> Result<Expression, String> {
        match self.current_token.t {
            TokenType::If => self.parse_if_expression(),
            TokenType::Function => self.parse_function_expression(),
            TokenType::Int => self.parse_integer_literal(),
            TokenType::True | TokenType::False => self.parse_boolean_literal(),
            TokenType::Bang | TokenType::Minus => self.parse_prefix_expression(),
            TokenType::LParen => self.parse_grouped_expression(),
            TokenType::Ident => Ok(Expression::Ident(self.current_token.literal.clone())),
            TokenType::Illegal => Err(Self::error_at(
                &self.current_token,
                format!("illegal character '{}'", self.current_token.literal),
            )),
            _ => Err(Self::error_at(
                &self.current_token,
                format!(
                    "unexpected {} in expression",
                    Self::describe_token(&self.current_token)
                ),
            )),
        }
    }

    fn parse_grouped_expression(&mut self) -> Result<Expression, String> {
        self.next_token();
        let expr = self.parse_expression(Precedence::Lowest)?;
        self.expect_peek(TokenType::RParen, "')'")?;
        Ok(expr)
    }

    fn parse_integer_literal(&mut self) -> Result<Expression, String> {
        let value = self.current_token.literal.parse::<i64>().map_err(|_| {
            Self::error_at(
                &self.current_token,
                format!("invalid integer literal '{}'", self.current_token.literal),
            )
        })?;

        Ok(Expression::Int(value))
    }

    fn parse_boolean_literal(&mut self) -> Result<Expression, String> {
        match self.current_token.t {
            TokenType::True => Ok(Expression::Boolean(true)),
            TokenType::False => Ok(Expression::Boolean(false)),
            _ => Err(Self::error_at(
                &self.current_token,
                "expected boolean literal",
            )),
        }
    }

    fn parse_prefix_expression(&mut self) -> Result<Expression, String> {
        let operator = self.current_token.literal.clone();
        self.next_token();
        let right = self.parse_expression(Precedence::Prefix)?;

        Ok(Expression::Prefix {
            operator,
            right: Box::new(right),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_parser(input: &str) -> Parser {
        let lexer = Lexer::new(input.to_string());
        Parser::new(lexer)
    }

    #[test]
    fn test_parse_let_statement() {
        let mut parser = setup_parser("let x = 5;");
        let program = parser.parse_program().unwrap();
        assert_eq!(program.statements.len(), 1);

        assert_eq!(
            program.statements[0],
            Statement::Let(LetStatement {
                name: "x".to_string(),
                value: Expression::Int(5),
            })
        );
    }

    #[test]
    fn test_parse_return_statement() {
        let mut parser = setup_parser("ret 10;");
        let program = parser.parse_program().unwrap();
        assert_eq!(program.statements.len(), 1);

        assert_eq!(
            program.statements[0],
            Statement::Return(ReturnStatement {
                return_value: Expression::Int(10),
            })
        );
    }

    #[test]
    fn test_parse_if_expression() {
        let mut parser = setup_parser("if x < 10 { let y = 5; } else { ret 20; }");
        let program = parser.parse_program().unwrap();
        assert_eq!(program.statements.len(), 1);

        if let Statement::Expression(expr_stmt) = &program.statements[0] {
            if let Expression::If {
                condition,
                consequence,
                alternative,
            } = &expr_stmt.expression
            {
                assert!(matches!(
                    condition.as_ref(),
                    Expression::Infix { operator, .. } if operator == "<"
                ));
                assert_eq!(consequence.len(), 1);
                assert!(matches!(
                    &consequence[0],
                    Statement::Let(LetStatement { name, .. }) if name == "y"
                ));
                let alt = alternative.as_ref().expect("expected else branch");
                assert_eq!(alt.len(), 1);
                assert_eq!(
                    alt[0],
                    Statement::Return(ReturnStatement {
                        return_value: Expression::Int(20),
                    })
                );
            } else {
                panic!("expected if expression");
            }
        } else {
            panic!("expected expression statement");
        }
    }

    #[test]
    fn test_parse_infix_precedence() {
        // 5 + 10 * 2 => 5 + (10 * 2)
        let mut parser = setup_parser("5 + 10 * 2;");
        let program = parser.parse_program().unwrap();
        assert_eq!(
            program.statements[0],
            Statement::Expression(ExpressionStatement {
                expression: Expression::Infix {
                    left: Box::new(Expression::Int(5)),
                    operator: "+".to_string(),
                    right: Box::new(Expression::Infix {
                        left: Box::new(Expression::Int(10)),
                        operator: "*".to_string(),
                        right: Box::new(Expression::Int(2)),
                    }),
                },
            })
        );

        // 2 * 3 + 4 => (2 * 3) + 4
        let mut parser = setup_parser("2 * 3 + 4;");
        let program = parser.parse_program().unwrap();
        assert_eq!(
            program.statements[0],
            Statement::Expression(ExpressionStatement {
                expression: Expression::Infix {
                    left: Box::new(Expression::Infix {
                        left: Box::new(Expression::Int(2)),
                        operator: "*".to_string(),
                        right: Box::new(Expression::Int(3)),
                    }),
                    operator: "+".to_string(),
                    right: Box::new(Expression::Int(4)),
                },
            })
        );

        // 10 - 3 - 2 => (10 - 3) - 2 (left-associative)
        let mut parser = setup_parser("10 - 3 - 2;");
        let program = parser.parse_program().unwrap();
        assert_eq!(
            program.statements[0],
            Statement::Expression(ExpressionStatement {
                expression: Expression::Infix {
                    left: Box::new(Expression::Infix {
                        left: Box::new(Expression::Int(10)),
                        operator: "-".to_string(),
                        right: Box::new(Expression::Int(3)),
                    }),
                    operator: "-".to_string(),
                    right: Box::new(Expression::Int(2)),
                },
            })
        );
    }

    #[test]
    fn test_parse_boolean_literal() {
        let mut parser = setup_parser("true;");
        let program = parser.parse_program().unwrap();
        assert_eq!(
            program.statements[0],
            Statement::Expression(ExpressionStatement {
                expression: Expression::Boolean(true),
            })
        );
    }

    #[test]
    fn test_parse_grouped_expression() {
        let mut parser = setup_parser("(5 + 5) * 2;");
        let program = parser.parse_program().unwrap();
        assert_eq!(
            program.statements[0],
            Statement::Expression(ExpressionStatement {
                expression: Expression::Infix {
                    left: Box::new(Expression::Infix {
                        left: Box::new(Expression::Int(5)),
                        operator: "+".to_string(),
                        right: Box::new(Expression::Int(5)),
                    }),
                    operator: "*".to_string(),
                    right: Box::new(Expression::Int(2)),
                },
            })
        );
    }

    #[test]
    fn test_parse_function_expression() {
        let mut parser = setup_parser("fun myFunc(x, y) { x + y; }");
        let program = parser.parse_program().unwrap();
        assert_eq!(program.statements.len(), 1);

        if let Statement::Expression(expr_stmt) = &program.statements[0] {
            if let Expression::Function {
                name,
                parameters,
                body,
            } = &expr_stmt.expression
            {
                assert_eq!(name, "myFunc");
                assert_eq!(parameters, &["x", "y"]);
                assert_eq!(body.len(), 1);
            } else {
                panic!("expected function expression");
            }
        } else {
            panic!("expected expression statement");
        }
    }

    #[test]
    fn test_parse_call_expression() {
        let mut parser = setup_parser("add(1, 2 * 3);");
        let program = parser.parse_program().unwrap();
        assert_eq!(program.statements.len(), 1);

        if let Statement::Expression(expr_stmt) = &program.statements[0] {
            if let Expression::Call {
                function,
                arguments,
            } = &expr_stmt.expression
            {
                assert_eq!(*function.as_ref(), Expression::Ident("add".to_string()));
                assert_eq!(arguments.len(), 2);
            } else {
                panic!("expected call expression");
            }
        } else {
            panic!("expected expression statement");
        }
    }

    #[test]
    fn test_parse_errors_include_location() {
        let err = setup_parser("let = 5;").parse_program().unwrap_err();
        assert!(err.contains("line 1:5"), "unexpected error: {err}");

        let err = setup_parser("(5 + 5").parse_program().unwrap_err();
        assert!(err.contains("expected ')'"), "unexpected error: {err}");

        let err = setup_parser("if true { 1;").parse_program().unwrap_err();
        assert!(err.contains("expected '}'"), "unexpected error: {err}");

        let err = setup_parser("fun f(x { ret x; }")
            .parse_program()
            .unwrap_err();
        assert!(err.contains("expected ')'"), "unexpected error: {err}");

        let err = setup_parser("99999999999999999999999999;")
            .parse_program()
            .unwrap_err();
        assert!(
            err.contains("invalid integer literal"),
            "unexpected error: {err}"
        );

        let err = setup_parser("let x = 1;\n@").parse_program().unwrap_err();
        assert!(err.contains("line 2:1"), "unexpected error: {err}");
    }
}
