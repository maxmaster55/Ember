use std::cell::RefCell;
use std::rc::Rc;

use crate::ast::{Expression, Program, Statement};
use crate::object::{Environment, ObjectType};

const MAX_CALL_DEPTH: usize = 256;

enum EvalOutcome {
    Value(ObjectType),
    Return(ObjectType),
}

pub fn eval_program(
    program: &Program,
    env: &Rc<RefCell<Environment>>,
) -> Result<ObjectType, String> {
    let mut last = ObjectType::Null;
    for statement in &program.statements {
        match eval_statement_inner(statement, env, 0)? {
            EvalOutcome::Return(val) => return Ok(val),
            EvalOutcome::Value(val) => last = val,
        }
    }
    Ok(last)
}

pub fn eval(statement: &Statement, env: &Rc<RefCell<Environment>>) -> Result<ObjectType, String> {
    match eval_statement_inner(statement, env, 0)? {
        EvalOutcome::Value(val) | EvalOutcome::Return(val) => Ok(val),
    }
}

fn eval_block(
    statements: &[Statement],
    env: &Rc<RefCell<Environment>>,
    depth: usize,
) -> Result<EvalOutcome, String> {
    let mut last = ObjectType::Null;
    for statement in statements {
        match eval_statement_inner(statement, env, depth)? {
            EvalOutcome::Return(val) => return Ok(EvalOutcome::Return(val)),
            EvalOutcome::Value(val) => last = val,
        }
    }
    Ok(EvalOutcome::Value(last))
}

fn eval_statement_inner(
    statement: &Statement,
    env: &Rc<RefCell<Environment>>,
    depth: usize,
) -> Result<EvalOutcome, String> {
    match statement {
        Statement::Expression(expr) => match &expr.expression {
            Expression::If {
                condition,
                consequence,
                alternative,
            } => eval_if_outcome(condition, consequence, alternative.as_deref(), env, depth),
            other => Ok(EvalOutcome::Value(eval_expression(other, env, depth)?)),
        },
        Statement::Let(let_stmt) => {
            let val = eval_expression(&let_stmt.value, env, depth)?;
            env.borrow_mut().set(let_stmt.name.clone(), val);
            Ok(EvalOutcome::Value(ObjectType::Null))
        }
        Statement::Return(ret_stmt) => {
            let val = eval_expression(&ret_stmt.return_value, env, depth)?;
            Ok(EvalOutcome::Return(val))
        }
    }
}

fn eval_expression(
    expr: &Expression,
    env: &Rc<RefCell<Environment>>,
    depth: usize,
) -> Result<ObjectType, String> {
    match expr {
        Expression::Int(val) => Ok(ObjectType::Number(*val)),
        Expression::Boolean(val) => Ok(ObjectType::Boolean(*val)),
        Expression::Ident(name) => env
            .borrow()
            .get(name)
            .ok_or_else(|| format!("runtime error: identifier not found: {name}")),
        Expression::Prefix { operator, right } => {
            eval_prefix_expression(operator, right, env, depth)
        }
        Expression::Infix {
            left,
            operator,
            right,
        } => eval_infix_expression(left, operator, right, env, depth),
        Expression::If {
            condition,
            consequence,
            alternative,
        } => eval_if_expression(condition, consequence, alternative.as_deref(), env, depth),
        Expression::Function {
            name,
            parameters,
            body,
        } => {
            let func = ObjectType::Function {
                name: name.clone(),
                parameters: parameters.clone(),
                body: body.clone(),
                env: Rc::clone(env),
            };
            env.borrow_mut().set(name.clone(), func.clone());
            Ok(ObjectType::Null)
        }
        Expression::Call {
            function,
            arguments,
        } => eval_call_expression(function, arguments, env, depth),
    }
}

fn eval_if_outcome(
    condition: &Expression,
    consequence: &[Statement],
    alternative: Option<&[Statement]>,
    env: &Rc<RefCell<Environment>>,
    depth: usize,
) -> Result<EvalOutcome, String> {
    let cond = eval_expression(condition, env, depth)?;
    let cond_bool = match cond {
        ObjectType::Boolean(b) => b,
        other => {
            return Err(format!(
                "runtime error: if condition must be Boolean, got {}",
                other.type_name()
            ));
        }
    };

    let branch = if cond_bool {
        Some(consequence)
    } else {
        alternative
    };

    match branch {
        Some(stmts) => {
            let block_env = Environment::new_enclosed(Rc::clone(env));
            eval_block(stmts, &block_env, depth)
        }
        None => Ok(EvalOutcome::Value(ObjectType::Null)),
    }
}

fn eval_if_expression(
    condition: &Expression,
    consequence: &[Statement],
    alternative: Option<&[Statement]>,
    env: &Rc<RefCell<Environment>>,
    depth: usize,
) -> Result<ObjectType, String> {
    match eval_if_outcome(condition, consequence, alternative, env, depth)? {
        EvalOutcome::Value(v) | EvalOutcome::Return(v) => Ok(v),
    }
}

fn eval_call_expression(
    function: &Expression,
    arguments: &[Expression],
    env: &Rc<RefCell<Environment>>,
    depth: usize,
) -> Result<ObjectType, String> {
    if depth >= MAX_CALL_DEPTH {
        return Err("runtime error: maximum recursion depth exceeded".to_string());
    }

    let callee = eval_expression(function, env, depth)?;
    let mut evaluated_args = Vec::with_capacity(arguments.len());
    for arg in arguments {
        evaluated_args.push(eval_expression(arg, env, depth)?);
    }

    match callee {
        ObjectType::Function {
            name,
            parameters,
            body,
            env: closure_env,
        } => {
            if parameters.len() != evaluated_args.len() {
                return Err(format!(
                    "runtime error: function '{name}' expects {} argument(s), got {}",
                    parameters.len(),
                    evaluated_args.len()
                ));
            }

            let call_env = Environment::new_enclosed(closure_env);
            for (param, arg) in parameters.into_iter().zip(evaluated_args) {
                call_env.borrow_mut().set(param, arg);
            }

            match eval_block(&body, &call_env, depth + 1)? {
                EvalOutcome::Value(v) | EvalOutcome::Return(v) => Ok(v),
            }
        }
        other => Err(format!(
            "runtime error: cannot call value of type {}",
            other.type_name()
        )),
    }
}

fn eval_prefix_expression(
    operator: &str,
    right: &Expression,
    env: &Rc<RefCell<Environment>>,
    depth: usize,
) -> Result<ObjectType, String> {
    let right = eval_expression(right, env, depth)?;

    match operator {
        "-" => match right {
            ObjectType::Number(val) => val
                .checked_neg()
                .map(ObjectType::Number)
                .ok_or_else(|| "runtime error: integer overflow".to_string()),
            other => Err(format!(
                "runtime error: unsupported operand type {} for unary '-'",
                other.type_name()
            )),
        },
        "!" => match right {
            ObjectType::Boolean(val) => Ok(ObjectType::Boolean(!val)),
            other => Err(format!(
                "runtime error: unsupported operand type {} for unary '!'",
                other.type_name()
            )),
        },
        _ => Err(format!(
            "runtime error: unknown prefix operator '{operator}'"
        )),
    }
}

fn eval_infix_expression(
    left: &Expression,
    operator: &str,
    right: &Expression,
    env: &Rc<RefCell<Environment>>,
    depth: usize,
) -> Result<ObjectType, String> {
    let left = eval_expression(left, env, depth)?;
    let right = eval_expression(right, env, depth)?;

    match operator {
        "+" => match (left, right) {
            (ObjectType::Number(l), ObjectType::Number(r)) => l
                .checked_add(r)
                .map(ObjectType::Number)
                .ok_or_else(|| "runtime error: integer overflow".to_string()),
            (ObjectType::Boolean(l), ObjectType::Boolean(r)) => Ok(ObjectType::Boolean(l || r)),
            (ObjectType::Boolean(l), ObjectType::Number(r)) => {
                Ok(ObjectType::Boolean(l || (r != 0)))
            }
            (ObjectType::Number(l), ObjectType::Boolean(r)) => {
                Ok(ObjectType::Boolean((l != 0) || r))
            }
            (l, r) => Err(format!(
                "runtime error: unsupported types {} and {} for '+'",
                l.type_name(),
                r.type_name()
            )),
        },
        "-" => match (left, right) {
            (ObjectType::Number(l), ObjectType::Number(r)) => l
                .checked_sub(r)
                .map(ObjectType::Number)
                .ok_or_else(|| "runtime error: integer overflow".to_string()),
            (l, r) => Err(format!(
                "runtime error: unsupported types {} and {} for '-'",
                l.type_name(),
                r.type_name()
            )),
        },
        "*" => match (left, right) {
            (ObjectType::Number(l), ObjectType::Number(r)) => l
                .checked_mul(r)
                .map(ObjectType::Number)
                .ok_or_else(|| "runtime error: integer overflow".to_string()),
            (l, r) => Err(format!(
                "runtime error: unsupported types {} and {} for '*'",
                l.type_name(),
                r.type_name()
            )),
        },
        "/" => match (left, right) {
            (ObjectType::Number(_), ObjectType::Number(0)) => {
                Err("runtime error: division by zero".to_string())
            }
            (ObjectType::Number(l), ObjectType::Number(r)) => l
                .checked_div(r)
                .map(ObjectType::Number)
                .ok_or_else(|| "runtime error: integer overflow".to_string()),
            (l, r) => Err(format!(
                "runtime error: unsupported types {} and {} for '/'",
                l.type_name(),
                r.type_name()
            )),
        },
        "==" => match (left, right) {
            (ObjectType::Number(l), ObjectType::Number(r)) => Ok(ObjectType::Boolean(l == r)),
            (ObjectType::Boolean(l), ObjectType::Boolean(r)) => Ok(ObjectType::Boolean(l == r)),
            (ObjectType::Null, ObjectType::Null) => Ok(ObjectType::Boolean(true)),
            (ObjectType::Boolean(l), ObjectType::Null) => Ok(ObjectType::Boolean(!l)),
            (ObjectType::Null, ObjectType::Boolean(r)) => Ok(ObjectType::Boolean(!r)),
            (l, r) => Err(format!(
                "runtime error: unsupported types {} and {} for '=='",
                l.type_name(),
                r.type_name()
            )),
        },
        "!=" => match (left, right) {
            (ObjectType::Number(l), ObjectType::Number(r)) => Ok(ObjectType::Boolean(l != r)),
            (ObjectType::Boolean(l), ObjectType::Boolean(r)) => Ok(ObjectType::Boolean(l != r)),
            (ObjectType::Null, ObjectType::Null) => Ok(ObjectType::Boolean(false)),
            (ObjectType::Boolean(l), ObjectType::Null) => Ok(ObjectType::Boolean(l)),
            (ObjectType::Null, ObjectType::Boolean(r)) => Ok(ObjectType::Boolean(r)),
            (l, r) => Err(format!(
                "runtime error: unsupported types {} and {} for '!='",
                l.type_name(),
                r.type_name()
            )),
        },
        "<" => match (left, right) {
            (ObjectType::Number(l), ObjectType::Number(r)) => Ok(ObjectType::Boolean(l < r)),
            (l, r) => Err(format!(
                "runtime error: unsupported types {} and {} for '<'",
                l.type_name(),
                r.type_name()
            )),
        },
        ">" => match (left, right) {
            (ObjectType::Number(l), ObjectType::Number(r)) => Ok(ObjectType::Boolean(l > r)),
            (l, r) => Err(format!(
                "runtime error: unsupported types {} and {} for '>'",
                l.type_name(),
                r.type_name()
            )),
        },
        _ => Err(format!("runtime error: unknown operator '{operator}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn eval_input(input: &str) -> Result<ObjectType, String> {
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        let program = parser.parse_program()?;
        let env = Environment::new();
        eval_program(&program, &env)
    }

    #[test]
    fn test_arithmetic_and_precedence() {
        assert_eq!(eval_input("5 + 10 * 2;"), Ok(ObjectType::Number(25)));
        assert_eq!(eval_input("(5 + 10) * 2;"), Ok(ObjectType::Number(30)));
        assert_eq!(eval_input("10 - 3 - 2;"), Ok(ObjectType::Number(5)));
        assert_eq!(eval_input("-5 + 10;"), Ok(ObjectType::Number(5)));
        assert_eq!(eval_input("20 / 4;"), Ok(ObjectType::Number(5)));
    }

    #[test]
    fn test_booleans_and_comparisons() {
        assert_eq!(eval_input("!true;"), Ok(ObjectType::Boolean(false)));
        assert_eq!(eval_input("!!false;"), Ok(ObjectType::Boolean(false)));
        assert_eq!(eval_input("5 < 10;"), Ok(ObjectType::Boolean(true)));
        assert_eq!(eval_input("5 > 10;"), Ok(ObjectType::Boolean(false)));
        assert_eq!(eval_input("5 == 5;"), Ok(ObjectType::Boolean(true)));
        assert_eq!(eval_input("5 != 6;"), Ok(ObjectType::Boolean(true)));
    }

    #[test]
    fn test_let_and_if_else() {
        let src = "let x = 10; if x > 5 { x * 2; } else { x - 2; }";
        assert_eq!(eval_input(src), Ok(ObjectType::Number(20)));

        let src = "let x = 3; if x > 5 { x * 2; } else { x - 2; }";
        assert_eq!(eval_input(src), Ok(ObjectType::Number(1)));
    }

    #[test]
    fn test_functions_and_recursion() {
        let src = "
            fun fact(n) {
                if n < 2 {
                    ret 1;
                } else {
                    ret n * fact(n - 1);
                }
            }
            fact(5);
        ";
        assert_eq!(eval_input(src), Ok(ObjectType::Number(120)));
    }

    #[test]
    fn test_early_return_inside_if() {
        let src = "
            fun abs(n) {
                if n < 0 {
                    ret -n;
                }
                ret n;
            }
            abs(-7) + abs(3);
        ";
        assert_eq!(eval_input(src), Ok(ObjectType::Number(10)));
    }

    #[test]
    fn test_runtime_errors_do_not_panic() {
        assert!(
            eval_input("10 / 0;")
                .unwrap_err()
                .contains("division by zero")
        );
        assert!(
            eval_input("-true;")
                .unwrap_err()
                .contains("unsupported operand")
        );
        assert!(
            eval_input("!5;")
                .unwrap_err()
                .contains("unsupported operand")
        );
        assert!(
            eval_input("true - 1;")
                .unwrap_err()
                .contains("unsupported types")
        );
        assert!(
            eval_input("unknown_var;")
                .unwrap_err()
                .contains("identifier not found")
        );
        assert!(
            eval_input("fun f(x) { ret x; } f(1, 2);")
                .unwrap_err()
                .contains("expects 1 argument")
        );
        assert!(
            eval_input("if 5 { 1; }")
                .unwrap_err()
                .contains("must be Boolean")
        );
    }
}
