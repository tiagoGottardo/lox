use std::str::Chars;

use crate::LoxError;

pub struct Scanner<'a> {
    chars: Chars<'a>,
    line: usize,
    pos: usize,
}

#[derive(Debug)]
pub enum Token {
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
    Identifier(String),
    String(String),
    Number(f64),
    Bool(bool),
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
    // TODO: Create // and /* comments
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
        let (token, chars_scanned) = match self.first() {
            '(' => (Token::LeftParen, 1),
            ')' => (Token::RightParen, 1),
            '{' => (Token::LeftBrace, 1),
            '}' => (Token::RightBrace, 1),
            ',' => (Token::Comma, 1),
            '-' if let '.' | '0'..='9' = self.second() => self.scan_number()?,
            '.' if let '0'..='9' = self.second() => self.scan_number()?,
            '0'..='9' => self.scan_number()?,
            '"' => self.scan_string()?,
            '.' => (Token::Dot, 1),
            '-' => (Token::Minus, 1),
            '+' => (Token::Plus, 1),
            ';' => (Token::Semicolon, 1),
            '/' => (Token::Slash, 1),
            '*' => (Token::Star, 1),
            '!' if self.starts_with("!=") => (Token::BangEqual, 2),
            '!' => (Token::Bang, 1),
            '=' if self.starts_with("==") => (Token::EqualEqual, 2),
            '=' => (Token::Equal, 1),
            '>' if self.starts_with(">=") => (Token::GreaterEqual, 2),
            '>' => (Token::Greater, 1),
            '<' if self.starts_with("<=") => (Token::LessEqual, 2),
            '<' => (Token::Less, 1),
            'a' if self.starts_with("and ") => (Token::And, 3),
            'e' if self.starts_with("else ") => (Token::Else, 4),
            'f' if self.starts_with("fun ") => (Token::Fun, 3),
            'f' if self.starts_with("for ") => (Token::For, 3),
            'c' if self.starts_with("class ") => (Token::Class, 5),
            'i' if self.starts_with("if ") => (Token::If, 2),
            'o' if self.starts_with("or ") => (Token::Or, 2),
            'p' if self.starts_with("print ") => (Token::Print, 5),
            'r' if self.starts_with("return ") => (Token::Return, 6),
            'v' if self.starts_with("var ") => (Token::Var, 3),
            'w' if self.starts_with("while ") => (Token::While, 5),
            '_' | 'a'..='z' | 'A'..='Z' => match self.scan_identifier()? {
                (Token::Identifier(name), n) if name == "false" => (Token::Bool(false), n),
                (Token::Identifier(name), n) if name == "nil" => (Token::Nil, n),
                (Token::Identifier(name), n) if name == "super" => (Token::Super, n),
                (Token::Identifier(name), n) if name == "this" => (Token::This, n),
                (Token::Identifier(name), n) if name == "true" => (Token::Bool(true), n),
                token => token,
            },
            ' ' => (Token::Nothing, 1),
            '\n' => {
                self.line += 1;
                self.pos = 0;
                (Token::Nothing, 1)
            }
            '\0' => (Token::Eof, 0),
            u => {
                return Err(LoxError::Syntax(
                    self.line,
                    self.pos,
                    format!("unexpected char '{u}'."),
                ));
            }
        };

        self.skip(chars_scanned);
        self.pos += chars_scanned;

        Ok(token)
    }

    pub fn scan_tokens(&mut self) -> Result<Vec<Token>, LoxError> {
        let mut result = Vec::new();

        loop {
            match self.advance_token()? {
                Token::Nothing => {}
                Token::Eof => {
                    result.push(Token::Eof);
                    break;
                }
                token => result.push(token),
            }
        }

        Ok(result)
    }

    fn scan_number(&mut self) -> Result<(Token, usize), LoxError> {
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

        Ok((
            Token::Number(result.parse::<f64>().map_err(|_| {
                LoxError::Syntax(
                    self.line,
                    self.pos,
                    format!("'{result}' is not a valid number!"),
                )
            })?),
            result.len(),
        ))
    }

    fn scan_string(&mut self) -> Result<(Token, usize), LoxError> {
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
                    let len = result.len() + 2;
                    return Ok((Token::String(result), len));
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

    fn scan_identifier(&mut self) -> Result<(Token, usize), LoxError> {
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

        let len = result.len();

        Ok((Token::Identifier(result), len))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn scan_number() {
        let mut scanner = Scanner::new("2");

        let (number, size) = scanner.scan_number().unwrap();

        assert_matches!(number, Token::Number(2f64));
        assert_eq!(size, 1);
    }

    #[test]
    fn scan_assignment() {
        let mut scanner = Scanner::new("var variable = 2 + 3;");

        let tokens = scanner.scan_tokens().unwrap();

        assert_matches!(
            tokens.as_slice(),
            [
                Token::Var,
                Token::Identifier(id),
                Token::Equal,
                Token::Number(2f64),
                Token::Plus,
                Token::Number(3f64),
                Token::Semicolon,
                Token::Eof,
            ] if id == "variable"
        );
    }
}
