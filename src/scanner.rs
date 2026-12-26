use std::str::Chars;

use crate::LoxError;

pub struct Scanner<'a> {
    chars: Chars<'a>,
    line: usize,
    pos: usize,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum TokenKind {
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Identifier,
    String,
    Number,
    Bool,
    And,
    Class,
    Else,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    Var,
    While,
    Eof,
    Nothing,
    Comment,
}

impl TokenKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            TokenKind::LeftParen => "(",
            TokenKind::RightParen => ")",
            TokenKind::LeftBrace => "{",
            TokenKind::RightBrace => "}",
            TokenKind::Comma => ",",
            TokenKind::Dot => ".",
            TokenKind::Minus => "-",
            TokenKind::Plus => "+",
            TokenKind::Semicolon => ";",
            TokenKind::Slash => "/",
            TokenKind::Star => "*",
            TokenKind::Bang => "!",
            TokenKind::BangEqual => "!=",
            TokenKind::Equal => "=",
            TokenKind::EqualEqual => "==",
            TokenKind::Greater => ">=",
            TokenKind::GreaterEqual => ">=",
            TokenKind::Less => "<",
            TokenKind::LessEqual => "<=",
            TokenKind::Identifier => "Identifier",
            TokenKind::String => "String",
            TokenKind::Number => "Number",
            TokenKind::Bool => "Bool",
            TokenKind::And => "and",
            TokenKind::Class => "class",
            TokenKind::Else => "else",
            TokenKind::Fun => "fun",
            TokenKind::For => "for",
            TokenKind::If => "if",
            TokenKind::Nil => "nil",
            TokenKind::Or => "or",
            TokenKind::Print => "print",
            TokenKind::Return => "return",
            TokenKind::Super => "super",
            TokenKind::This => "this",
            TokenKind::Var => "var",
            TokenKind::While => "while",
            TokenKind::Eof => "eof",
            TokenKind::Comment => "comment",
            TokenKind::Nothing => "Nothing",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Literal {
    String(String),
    Number(f64),
    Bool(bool),
}

#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub literal: Option<Literal>,
    pub line: usize,
    pub pos: usize,
}

const EOF: char = '\0';

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            chars: source.chars(),
            line: 1,
            pos: 1,
        }
    }

    fn new_token(&self, kind: TokenKind, lexeme: &str, literal: Option<Literal>) -> Token {
        Token {
            kind,
            lexeme: lexeme.to_owned(),
            literal,
            line: self.line,
            pos: self.pos,
        }
    }

    fn first(&self) -> char {
        self.chars.clone().next().unwrap_or(EOF)
    }

    fn second(&self) -> char {
        let mut chars = self.chars.clone();
        chars.next();
        self.chars.clone().next().unwrap_or(EOF)
    }

    fn starts_with(&self, input: &str) -> bool {
        self.chars.clone().take(input.len()).eq(input.chars())
    }

    fn skip(&mut self, n: usize) {
        self.chars.by_ref().take(n).for_each(drop);
    }

    fn advance_token(&mut self) -> Result<Token, LoxError> {
        let token = match self.first() {
            '(' => self.new_token(TokenKind::LeftParen, "(", None),
            ')' => self.new_token(TokenKind::RightParen, ")", None),
            '{' => self.new_token(TokenKind::LeftBrace, "{", None),
            '}' => self.new_token(TokenKind::RightBrace, "}", None),
            ',' => self.new_token(TokenKind::Comma, ",", None),
            '-' if let '.' | '0'..='9' = self.second() => self.scan_number()?,
            '.' if let '0'..='9' = self.second() => self.scan_number()?,
            '0'..='9' => self.scan_number()?,
            '"' => self.scan_string()?,
            '.' => self.new_token(TokenKind::Dot, ".", None),
            '-' => self.new_token(TokenKind::Minus, "-", None),
            '+' => self.new_token(TokenKind::Plus, "+", None),
            ';' => self.new_token(TokenKind::Semicolon, ";", None),
            '/' if self.starts_with("//") || self.starts_with("/*") => self.scan_comment()?,
            '/' => self.new_token(TokenKind::Slash, "/", None),
            '*' => self.new_token(TokenKind::Star, "*", None),
            '!' if self.starts_with("!=") => self.new_token(TokenKind::BangEqual, "!=", None),
            '!' => self.new_token(TokenKind::Bang, "!", None),
            '=' if self.starts_with("==") => self.new_token(TokenKind::EqualEqual, "==", None),
            '=' => self.new_token(TokenKind::Equal, "=", None),
            '>' if self.starts_with(">=") => self.new_token(TokenKind::GreaterEqual, ">=", None),
            '>' => self.new_token(TokenKind::Greater, ">", None),
            '<' if self.starts_with("<=") => self.new_token(TokenKind::LessEqual, "<=", None),
            '<' => self.new_token(TokenKind::Less, "<", None),
            'a' if self.starts_with("and ") => self.new_token(TokenKind::And, "and", None),
            'e' if self.starts_with("else ") => self.new_token(TokenKind::Else, "else", None),
            'f' if self.starts_with("fun ") => self.new_token(TokenKind::Fun, "fun", None),
            'f' if self.starts_with("for ") => self.new_token(TokenKind::For, "for", None),
            'c' if self.starts_with("class ") => self.new_token(TokenKind::Class, "class", None),
            'i' if self.starts_with("if ") => self.new_token(TokenKind::If, "if", None),
            'o' if self.starts_with("or ") => self.new_token(TokenKind::Or, "or", None),
            'p' if self.starts_with("print ") => self.new_token(TokenKind::Print, "print", None),
            'r' if self.starts_with("return ") => self.new_token(TokenKind::Return, "return", None),
            'v' if self.starts_with("var ") => self.new_token(TokenKind::Var, "var", None),
            'w' if self.starts_with("while ") => self.new_token(TokenKind::While, "while", None),
            '_' | 'a'..='z' | 'A'..='Z' => self.scan_identifier()?,
            ' ' => self.new_token(TokenKind::Nothing, " ", None),
            '\n' => {
                self.line += 1;
                self.pos = 0;
                self.new_token(TokenKind::Nothing, "\n", None)
            }
            '\0' => self.new_token(TokenKind::Eof, "\0", None),
            u => {
                return Err(LoxError::Syntax(
                    self.line,
                    self.pos,
                    format!("unexpected char '{u}'."),
                ));
            }
        };

        self.skip(token.lexeme.len());
        self.pos += token.lexeme.len();

        Ok(token)
    }

    pub fn scan_tokens(&mut self) -> Result<Vec<Token>, LoxError> {
        let mut result = Vec::new();

        loop {
            match self.advance_token()? {
                token if let TokenKind::Nothing | TokenKind::Comment = token.kind => {}
                token if let TokenKind::Eof = token.kind => {
                    result.push(token);
                    break;
                }
                token => result.push(token),
            }
        }

        Ok(result)
    }

    fn scan_comment(&self) -> Result<Token, LoxError> {
        let source = self.chars.as_str();

        let end = if source.starts_with("//") {
            source.find(['\n', '\0']).unwrap_or(source.len())
        } else if let Some(body) = source.strip_prefix("/*") {
            let closing = body.find("*/").ok_or_else(|| {
                LoxError::Syntax(
                    self.line,
                    self.pos,
                    "Unterminated block comment.".to_owned(),
                )
            })?;

            2 + closing + 2
        } else {
            return Err(LoxError::Syntax(
                self.line,
                self.pos,
                "Expected a comment.".to_owned(),
            ));
        };

        Ok(self.new_token(TokenKind::Comment, &source[..end], None))
    }

    fn scan_number(&mut self) -> Result<Token, LoxError> {
        let mut result = String::new();

        let mut chars = self.chars.clone();
        let mut actual: Option<char> = chars.next();

        if let Some('-') = actual {
            result.push('-');
            actual = chars.next();
        }

        while let Some(n @ '0'..='9') = actual {
            result.push(n);
            actual = chars.next();
        }

        if let Some('.') = actual {
            result.push('.');

            actual = chars.next();
            while let Some(n @ '0'..='9') = actual {
                result.push(n);
                actual = chars.next();
            }
        }

        let number = result.parse::<f64>().map_err(|_| {
            LoxError::Syntax(
                self.line,
                self.pos,
                format!("'{result}' is not a valid number!"),
            )
        })?;

        Ok(self.new_token(
            TokenKind::Number,
            result.as_str(),
            Some(Literal::Number(number)),
        ))
    }

    fn scan_string(&mut self) -> Result<Token, LoxError> {
        let mut result = String::new();

        let mut chars = self.chars.clone();

        if chars.next() != Some('"') {
            return Err(LoxError::Syntax(
                self.line,
                self.pos,
                "'\"' is expected.".to_owned(),
            ));
        }

        loop {
            match chars.next() {
                Some('"') => {
                    return Ok(self.new_token(
                        TokenKind::String,
                        format!("\"{result}\"").as_str(),
                        Some(Literal::String(result)),
                    ));
                }
                Some(c) => result.push(c),
                None => {
                    return Err(LoxError::Syntax(
                        self.line,
                        self.pos,
                        "unexpected EOF.".to_owned(),
                    ));
                }
            }
        }
    }

    fn scan_identifier(&mut self) -> Result<Token, LoxError> {
        let mut result = String::new();
        let mut chars = self.chars.clone();

        if let Some(c @ ('_' | 'a'..='z' | 'A'..='Z')) = chars.next() {
            result.push(c);
        } else {
            return Err(LoxError::Syntax(
                self.line,
                self.pos,
                "letter or underline is expected.".to_owned(),
            ));
        }

        while let Some(c @ ('_' | 'a'..='z' | 'A'..='Z' | '0'..='9')) = chars.next() {
            result.push(c);
        }

        Ok(match result.as_str() {
            "false" => self.new_token(TokenKind::Bool, &result, Some(Literal::Bool(false))),
            "true" => self.new_token(TokenKind::Bool, &result, Some(Literal::Bool(true))),
            "nil" => self.new_token(TokenKind::Nil, &result, None),
            "super" => self.new_token(TokenKind::Super, &result, None),
            "this" => self.new_token(TokenKind::This, &result, None),
            _ => self.new_token(TokenKind::Identifier, &result, None),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn scan_number() {
        let mut scanner = Scanner::new("2");

        let token = scanner.scan_number().unwrap();

        assert_matches!(token.kind, TokenKind::Number);
        assert_matches!(token.literal, Some(Literal::Number(2f64)));
    }

    #[test]
    fn scan_assignment() {
        let mut scanner = Scanner::new("var variable = 2 + 3;");

        let tokens = scanner
            .scan_tokens()
            .unwrap()
            .into_iter()
            .map(|token| token.kind)
            .collect::<Vec<TokenKind>>();

        assert_matches!(
            tokens.as_slice(),
            [
                TokenKind::Var,
                TokenKind::Identifier,
                TokenKind::Equal,
                TokenKind::Number,
                TokenKind::Plus,
                TokenKind::Number,
                TokenKind::Semicolon,
                TokenKind::Eof,
            ]
        );
    }
}
