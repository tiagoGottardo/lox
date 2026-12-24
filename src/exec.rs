use core::fmt;
use std::collections::HashMap;

use crate::{
    LoxError,
    parser::{Declaration, Expr, ForStmt, FunctionDeclaration, IfStmt, Stmt, Variable, WhileStmt},
    scanner::TokenKind,
};

#[derive(Debug)]
pub struct Program {
    scopes: Vec<HashMap<String, Value>>,
}

#[derive(Debug, Clone)]
pub enum Value {
    Bool(bool),
    String(String),
    Number(f64),
    Nil,
    Function(Function),
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::String(a), Self::String(b)) => a == b,
            (Self::Number(a), Self::Number(b)) => a == b,
            (Self::Nil, Self::Nil) => true,
            (Self::Function { .. }, Self::Function { .. }) => false,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Function {
    params: Vec<String>,
    block: Vec<Declaration>,
}

pub enum Flow {
    Continue,
    Return(Value),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bool(v) => write!(f, "{v}"),
            Self::String(v) => write!(f, "{v}"),
            Self::Number(v) => write!(f, "{v}"),
            Self::Nil => write!(f, "nil"),
            Self::Function { .. } => write!(f, "Function"),
        }
    }
}

impl Program {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    pub fn get_variable(&self, name: &str) -> Value {
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(name) {
                return value.clone();
            }
        }

        Value::Nil
    }

    pub fn set_variable(&mut self, name: &str, value: Value) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(existing) = scope.get_mut(name) {
                *existing = value;
                break;
            }
        }
    }

    pub fn new_variable(&mut self, name: &str, value: Value) {
        self.scopes
            .last_mut()
            .map(|scope| scope.insert(name.to_owned(), value));
    }

    pub fn interpret(&mut self, ast: &Vec<Declaration>) -> Result<(), LoxError> {
        for decl in ast.iter() {
            self.execute_declaration(decl)?;
        }

        Ok(())
    }

    pub fn interpret_function(&mut self, ast: &Vec<Declaration>) -> Result<Flow, LoxError> {
        for decl in ast.iter() {
            match self.execute_declaration(decl)? {
                Flow::Continue => {}
                ret @ Flow::Return(_) => return Ok(ret),
            }
        }

        Ok(Flow::Return(Value::Nil))
    }

    fn execute_declaration(&mut self, declaration: &Declaration) -> Result<Flow, LoxError> {
        match declaration {
            Declaration::Variable(Variable { id, value }) => {
                let value = if let Some(expr) = value {
                    self.eval_expr(&expr)?
                } else {
                    Value::Nil
                };

                self.new_variable(id, value.clone());
            }
            Declaration::Stmt(stmt) => match self.execute_stmt(stmt)? {
                Flow::Continue => {}
                ret @ Flow::Return(_) => return Ok(ret),
            },
            Declaration::Function(FunctionDeclaration {
                name,
                params,
                block,
            }) => {
                self.new_variable(
                    name,
                    Value::Function(Function {
                        params: params.clone(),
                        block: block.clone(),
                    }),
                );
            }
            _ => {}
        }

        Ok(Flow::Continue)
    }

    fn execute_stmt(&mut self, stmt: &Stmt) -> Result<Flow, LoxError> {
        match stmt {
            Stmt::Expr(expr) => {
                self.eval_expr(expr)?;
            }
            Stmt::Print(expr) => println!("{}", self.eval_expr(expr)?),
            Stmt::For(ForStmt {
                initializer,
                condition,
                increment,
                stmt,
            }) => {
                self.scopes.push(HashMap::new());

                if let Some(decl) = initializer {
                    self.execute_declaration(decl)?;
                }

                loop {
                    let condition = if let Some(condition) = condition
                        && let Value::Bool(c) = self.eval_expr(condition)?
                    {
                        c
                    } else {
                        true
                    };

                    if condition {
                        if let ret @ Flow::Return(_) = self.execute_stmt(stmt)? {
                            return Ok(ret);
                        }
                    } else {
                        break;
                    }

                    if let Some(increment) = increment {
                        self.eval_expr(increment)?;
                    }
                }

                self.scopes.pop();
            }
            Stmt::If(IfStmt {
                expression,
                then_stmt,
                else_stmt,
            }) => {
                let condition = if let Value::Bool(c) = self.eval_expr(expression)? {
                    c
                } else {
                    true
                };

                if condition {
                    if let ret @ Flow::Return(_) = self.execute_stmt(then_stmt)? {
                        return Ok(ret);
                    }
                } else if let Some(else_stmt) = else_stmt {
                    if let ret @ Flow::Return(_) = self.execute_stmt(else_stmt)? {
                        return Ok(ret);
                    }
                }
            }
            Stmt::Return(expr) => {
                return match expr {
                    Some(expr) => Ok(Flow::Return(self.eval_expr(expr)?)),
                    None => Ok(Flow::Return(Value::Nil)),
                };
            }
            Stmt::While(WhileStmt { expression, stmt }) => loop {
                let condition = if let Value::Bool(c) = self.eval_expr(expression)? {
                    c
                } else {
                    true
                };

                if !condition {
                    break;
                }

                if let ret @ Flow::Return(_) = self.execute_stmt(stmt)? {
                    return Ok(ret);
                }
            },
            Stmt::Block(decls) => {
                self.scopes.push(HashMap::new());

                let result = (|| {
                    for decl in decls {
                        if let ret @ Flow::Return(_) = self.execute_declaration(decl)? {
                            return Ok(ret);
                        }
                    }
                    Ok(Flow::Continue)
                })();

                self.scopes.pop();

                return result;
            }
        }

        Ok(Flow::Continue)
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, LoxError> {
        Ok(match expr {
            Expr::Number(v) => Value::Number(*v),
            Expr::String(v) => Value::String(v.clone()),
            Expr::Bool(v) => Value::Bool(*v),
            Expr::Variable(name) => self.get_variable(name),
            Expr::Assign { name, value } => {
                let value = self.eval_expr(value)?;
                self.set_variable(name, value.clone());
                value
            }
            Expr::Call { callee, arguments } => {
                if let Value::Function(fun) = self.eval_expr(callee)? {
                    self.scopes.push(HashMap::new());

                    assert_eq!(fun.params.len(), arguments.len());

                    for (param, arg) in fun.params.iter().zip(arguments.iter()) {
                        let value = self.eval_expr(arg)?;
                        self.new_variable(param, value);
                    }

                    let value = match self.interpret_function(&fun.block)? {
                        Flow::Continue => Value::Nil,
                        Flow::Return(val) => val,
                    };

                    self.scopes.pop();

                    value
                } else {
                    return Err(LoxError::Runtime(
                        "You call a non function value!".to_owned(),
                    ));
                }
            }
            Expr::Get { .. } | Expr::This | Expr::Super(_) => Value::Nil, // TODO:Implement these evaluations
            Expr::Set { value, .. } => self.eval_expr(value)?,
            Expr::Nil => Value::Nil,
            Expr::Grouping(expr) => self.eval_expr(expr)?,
            Expr::Unary { op, operand } => {
                let value = self.eval_expr(operand)?;
                match (op, value) {
                    (TokenKind::Bang, Value::Bool(v)) => Value::Bool(!v),
                    (TokenKind::Bang, Value::Nil) => Value::Bool(true),
                    (TokenKind::Minus, Value::Number(v)) => Value::Number(-v),
                    (op, value) => {
                        return Err(LoxError::Runtime(format!(
                            "The unary operator '{}' doesn't make sense with operand '{:?}'.",
                            op.as_str(),
                            value
                        )));
                    }
                }
            }
            Expr::Binary { op, left, right } => {
                let left = self.eval_expr(left)?;
                let right = self.eval_expr(right)?;

                match (op, left, right) {
                    (TokenKind::EqualEqual, l, r) => Value::Bool(l == r),
                    (TokenKind::BangEqual, l, r) => Value::Bool(l != r),
                    (TokenKind::Less, Value::Number(l), Value::Number(r)) => Value::Bool(l < r),
                    (TokenKind::LessEqual, Value::Number(l), Value::Number(r)) => {
                        Value::Bool(l <= r)
                    }
                    (TokenKind::Greater, Value::Number(l), Value::Number(r)) => Value::Bool(l > r),
                    (TokenKind::GreaterEqual, Value::Number(l), Value::Number(r)) => {
                        Value::Bool(l >= r)
                    }
                    (TokenKind::Plus, Value::Number(l), Value::Number(r)) => Value::Number(l + r),
                    (TokenKind::Minus, Value::Number(l), Value::Number(r)) => Value::Number(l - r),
                    (TokenKind::Star, Value::Number(l), Value::Number(r)) => Value::Number(l * r),
                    (TokenKind::Slash, Value::Number(l), Value::Number(r)) => Value::Number(l / r),
                    (op, l, r) => {
                        return Err(LoxError::Runtime(format!(
                            "The unary operator '{}' doesn't make sense with operands '{:?}' and '{:?}'.",
                            op.as_str(),
                            l,
                            r
                        )));
                    }
                }
            }
            Expr::Logical { op, left, right } => {
                let left = self.eval_expr(left)?;
                let right = self.eval_expr(right)?;

                match (op, left, right) {
                    (TokenKind::And, Value::Bool(l), Value::Bool(r)) => Value::Bool(l && r),
                    (TokenKind::Or, Value::Bool(l), Value::Bool(r)) => Value::Bool(l || r),
                    (op, l, r) => {
                        return Err(LoxError::Runtime(format!(
                            "The unary operator '{}' doesn't make sense with operands '{:?}' and '{:?}'.",
                            op.as_str(),
                            l,
                            r
                        )));
                    }
                }
            }
        })
    }
}
