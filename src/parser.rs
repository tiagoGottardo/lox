use crate::{
    LoxError,
    scanner::{Literal, Token, TokenKind},
};

#[derive(Debug, Clone)]
pub enum Declaration {
    Class(ClassDeclaration),
    Function(FunctionDeclaration),
    Variable(Variable),
    Stmt(Stmt),
}

#[derive(Debug, Clone)]
pub struct ClassDeclaration {
    name: String,
    parent: Option<String>,
    methods: Vec<FunctionDeclaration>,
}

#[derive(Debug, Clone)]
pub struct FunctionDeclaration {
    pub name: String,
    pub params: Vec<String>,
    pub block: Vec<Declaration>,
}

#[derive(Debug, Clone)]
pub struct ForStmt {
    pub initializer: Option<Box<Declaration>>,
    pub condition: Option<Expr>,
    pub increment: Option<Expr>,
    pub stmt: Box<Stmt>,
}

#[derive(Debug, Clone)]
pub struct IfStmt {
    pub expression: Box<Expr>,
    pub then_stmt: Box<Stmt>,
    pub else_stmt: Option<Box<Stmt>>,
}

#[derive(Debug, Clone)]
pub struct WhileStmt {
    pub expression: Expr,
    pub stmt: Box<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Expr(Expr),
    Print(Expr),
    For(ForStmt),
    If(IfStmt),
    Return(Option<Expr>),
    While(WhileStmt),
    Block(Vec<Declaration>),
}

#[derive(Debug, Clone)]
pub struct Variable {
    pub id: String,
    pub value: Option<Expr>,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Number(f64),
    String(String),
    Bool(bool),
    Variable(String),
    Assign {
        name: String,
        value: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        arguments: Vec<Expr>,
    },
    Get {
        object: Box<Expr>,
        name: String,
    },
    Set {
        object: Box<Expr>,
        name: String,
        value: Box<Expr>,
    },
    Nil,
    This,
    Super(String),
    Grouping(Box<Expr>),
    Unary {
        op: TokenKind,
        operand: Box<Expr>,
    },
    Binary {
        op: TokenKind,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Logical {
        op: TokenKind,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

#[derive(Debug)]
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Eof)
    }

    fn advance(&mut self) -> &Token {
        let index = self.current;

        if !self.is_at_end() {
            self.current += 1;
        }

        &self.tokens[index]
    }

    fn consume(&mut self, expected: TokenKind) -> Result<&Token, LoxError> {
        if self.peek().kind == expected {
            return Ok(self.advance());
        }

        let token = self.peek();
        Err(LoxError::Syntax(
            token.line,
            token.pos,
            format!("expected '{}' here.", expected.as_str()),
        ))
    }

    pub fn ast(&mut self) -> Result<Vec<Declaration>, LoxError> {
        let mut result = Vec::new();

        if self.tokens.len() == 0 {
            return Ok(result);
        }

        while let Some(decl) = self.declaration()? {
            result.push(decl)
        }

        Ok(result)
    }

    fn declaration(&mut self) -> Result<Option<Declaration>, LoxError> {
        Ok(Some(match self.peek().kind {
            TokenKind::Eof => return Ok(None),
            TokenKind::Class => Declaration::Class(self.class_declaration()?),
            TokenKind::Fun => Declaration::Function(self.fun_declaration()?),
            TokenKind::Var => Declaration::Variable(self.var_declaration()?),
            _ => Declaration::Stmt(self.stmt()?),
        }))
    }

    fn stmt(&mut self) -> Result<Stmt, LoxError> {
        Ok(match self.peek().kind {
            TokenKind::For => Stmt::For(self.for_stmt()?),
            TokenKind::If => Stmt::If(self.if_stmt()?),
            TokenKind::Print => Stmt::Print(self.print_stmt()?),
            TokenKind::Return => Stmt::Return(self.return_stmt()?),
            TokenKind::While => Stmt::While(self.while_stmt()?),
            TokenKind::LeftBrace => Stmt::Block(self.block()?),
            _ => {
                let expr = Stmt::Expr(self.expr()?);
                self.consume(TokenKind::Semicolon)?;
                expr
            }
        })
    }

    fn block(&mut self) -> Result<Vec<Declaration>, LoxError> {
        let mut result = Vec::new();

        self.consume(TokenKind::LeftBrace)?;

        loop {
            if let TokenKind::RightBrace = self.peek().kind {
                self.consume(TokenKind::RightBrace)?;
                break;
            }

            match self.declaration()? {
                Some(decl) => result.push(decl),
                None => {
                    let _ = self.consume(TokenKind::RightParen)?;
                }
            }
        }

        Ok(result)
    }

    fn if_stmt(&mut self) -> Result<IfStmt, LoxError> {
        self.consume(TokenKind::If)?;

        self.consume(TokenKind::LeftParen)?;

        let expression = Box::new(self.expr()?);

        self.consume(TokenKind::RightParen)?;

        let then_stmt = Box::new(self.stmt()?);

        let else_stmt = if let TokenKind::Else = self.peek().kind {
            self.consume(TokenKind::Else)?;

            Some(Box::new(self.stmt()?))
        } else {
            None
        };

        Ok(IfStmt {
            expression,
            then_stmt,
            else_stmt,
        })
    }

    fn print_stmt(&mut self) -> Result<Expr, LoxError> {
        self.consume(TokenKind::Print)?;

        let expr = self.expr()?;

        self.consume(TokenKind::Semicolon)?;

        Ok(expr)
    }

    fn return_stmt(&mut self) -> Result<Option<Expr>, LoxError> {
        self.consume(TokenKind::Return)?;

        let expr = if let TokenKind::Semicolon = self.peek().kind {
            None
        } else {
            Some(self.expr()?)
        };

        self.consume(TokenKind::Semicolon)?;

        Ok(expr)
    }

    fn while_stmt(&mut self) -> Result<WhileStmt, LoxError> {
        self.consume(TokenKind::While)?;
        self.consume(TokenKind::LeftParen)?;

        let expression = self.expr()?;

        self.consume(TokenKind::RightParen)?;

        let stmt = Box::new(self.stmt()?);

        Ok(WhileStmt { expression, stmt })
    }

    fn for_stmt(&mut self) -> Result<ForStmt, LoxError> {
        self.consume(TokenKind::For)?;

        self.consume(TokenKind::LeftParen)?;

        let initializer = match self.peek().kind {
            TokenKind::Var => Some(Box::new(Declaration::Variable(self.var_declaration()?))),
            TokenKind::Semicolon => {
                self.consume(TokenKind::Semicolon)?;
                None
            }
            _ => Some(Box::new(Declaration::Stmt(Stmt::Expr(self.expr()?)))),
        };

        let condition = match self.peek().kind {
            TokenKind::Semicolon => None,
            _ => Some(self.expr()?),
        };
        self.consume(TokenKind::Semicolon)?;

        let increment = match self.peek().kind {
            TokenKind::Semicolon => None,
            _ => Some(self.expr()?),
        };
        self.consume(TokenKind::RightParen)?;

        let stmt = Box::new(self.stmt()?);

        Ok(ForStmt {
            initializer,
            condition,
            increment,
            stmt,
        })
    }

    fn expr(&mut self) -> Result<Expr, LoxError> {
        let first = self.binary(1)?;

        return match (first, self.peek().kind) {
            (Expr::Variable(name), TokenKind::Equal) => {
                self.consume(TokenKind::Equal)?;

                return Ok(Expr::Assign {
                    name,
                    value: Box::new(self.expr()?),
                });
            }

            (Expr::Get { object, name }, TokenKind::Equal) => {
                self.consume(TokenKind::Equal)?;

                return Ok(Expr::Set {
                    object,
                    name,
                    value: Box::new(self.expr()?),
                });
            }
            (expr, _) => Ok(expr),
        };
    }

    fn binary(&mut self, min_prec: u8) -> Result<Expr, LoxError> {
        let mut left = self.unary()?;

        loop {
            let op = self.peek().kind;

            let prec = match op {
                TokenKind::Or => 1,
                TokenKind::And => 2,
                TokenKind::EqualEqual | TokenKind::BangEqual => 3,
                TokenKind::Greater
                | TokenKind::GreaterEqual
                | TokenKind::Less
                | TokenKind::LessEqual => 4,
                TokenKind::Plus | TokenKind::Minus => 5,
                TokenKind::Star | TokenKind::Slash => 6,
                _ => break,
            };

            if prec < min_prec {
                break;
            }

            self.consume(op)?;

            let right = self.binary(prec + 1)?;

            left = match op {
                TokenKind::Or | TokenKind::And => Expr::Logical {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                _ => Expr::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
            }
        }

        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, LoxError> {
        let mut result = Vec::new();

        while let t @ (TokenKind::Bang | TokenKind::Minus) = self.peek().kind {
            self.consume(t)?;
            result.push(t);
        }

        let mut call = self.call()?;

        while result.len() > 0 {
            call = Expr::Unary {
                op: result.remove(0),
                operand: Box::new(call),
            }
        }

        Ok(call)
    }

    fn call(&mut self) -> Result<Expr, LoxError> {
        let mut result = self.primary()?;

        loop {
            match self.peek().kind {
                TokenKind::LeftParen => {
                    self.consume(TokenKind::LeftParen)?;
                    let mut args = Vec::new();

                    if self.peek().kind != TokenKind::RightParen {
                        args.push(self.expr()?);
                        while let TokenKind::Comma = self.peek().kind {
                            self.consume(TokenKind::Comma)?;
                            args.push(self.expr()?);
                        }
                    }
                    self.consume(TokenKind::RightParen)?;

                    result = Expr::Call {
                        callee: Box::new(result),
                        arguments: args,
                    }
                }
                TokenKind::Dot => {
                    self.consume(TokenKind::Dot)?;

                    let name = self.consume(TokenKind::Identifier)?.lexeme.to_owned();

                    result = Expr::Get {
                        object: Box::new(result),
                        name,
                    }
                }
                _ => break,
            }
        }

        Ok(result)
    }

    fn primary(&mut self) -> Result<Expr, LoxError> {
        let t = self.advance();
        Ok(match (t.kind, t.literal.clone()) {
            (TokenKind::Bool, Some(Literal::Bool(v))) => Expr::Bool(v),
            (TokenKind::Nil, _) => Expr::Nil,
            (TokenKind::This, _) => Expr::This,
            (TokenKind::Number, Some(Literal::Number(v))) => Expr::Number(v),
            (TokenKind::String, Some(Literal::String(v))) => Expr::String(v),
            (TokenKind::Identifier, _) => Expr::Variable(t.lexeme.to_owned()),
            (TokenKind::LeftParen, _) => {
                let expr = self.expr()?;
                self.consume(TokenKind::RightParen)?;
                Expr::Grouping(Box::new(expr))
            }
            (TokenKind::Super, _) => {
                self.consume(TokenKind::Dot)?;
                Expr::Super(self.consume(TokenKind::Identifier)?.lexeme.to_owned())
            }
            _ => {
                return Err(LoxError::Syntax(
                    t.line,
                    t.pos,
                    "Expression expected here.".to_owned(),
                ));
            }
        })
    }

    fn var_declaration(&mut self) -> Result<Variable, LoxError> {
        self.consume(TokenKind::Var)?;

        let id = self.consume(TokenKind::Identifier)?.lexeme.to_owned();

        let value = if let TokenKind::Equal = self.peek().kind {
            self.consume(TokenKind::Equal)?;

            Some(self.expr()?)
        } else {
            None
        };

        self.consume(TokenKind::Semicolon)?;

        Ok(Variable { id, value })
    }

    fn fun_declaration(&mut self) -> Result<FunctionDeclaration, LoxError> {
        self.consume(TokenKind::Fun)?;

        let name = self.consume(TokenKind::Identifier)?.lexeme.to_owned();

        self.consume(TokenKind::LeftParen)?;

        let params: Vec<String> = if let TokenKind::RightParen = self.peek().kind {
            Vec::new()
        } else {
            let mut params = Vec::new();

            params.push(self.consume(TokenKind::Identifier)?.lexeme.to_owned());

            while let TokenKind::Comma = self.peek().kind {
                self.consume(TokenKind::Comma)?;

                params.push(self.consume(TokenKind::Identifier)?.lexeme.to_owned());
            }

            params
        };

        self.consume(TokenKind::RightParen)?;

        self.consume(TokenKind::LeftBrace)?;

        let mut block = Vec::new();

        while !matches!(self.peek().kind, TokenKind::RightBrace)
            && let Some(decl) = self.declaration()?
        {
            block.push(decl)
        }

        self.consume(TokenKind::RightBrace)?;

        Ok(FunctionDeclaration {
            name,
            params,
            block,
        })
    }

    fn class_declaration(&mut self) -> Result<ClassDeclaration, LoxError> {
        self.consume(TokenKind::Class)?;

        let name = self.consume(TokenKind::Identifier)?.lexeme.to_owned();

        let parent = if let TokenKind::Less = self.peek().kind {
            self.consume(TokenKind::Less)?;

            Some(self.consume(TokenKind::Identifier)?.lexeme.to_owned())
        } else {
            None
        };

        self.consume(TokenKind::LeftBrace)?;

        let mut methods = Vec::new();

        while let TokenKind::Identifier = self.peek().kind {
            methods.push(self.fun_declaration()?)
        }

        self.consume(TokenKind::RightBrace)?;

        Ok(ClassDeclaration {
            name,
            parent,
            methods,
        })
    }
}
