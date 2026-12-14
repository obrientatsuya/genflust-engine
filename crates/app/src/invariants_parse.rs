//! Tokenizer/parser descendente recursivo da linguagem de invariantes.

use crate::invariants_expr::{BinOp, Expr};

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Str(String),
    Ident(String),
    Op(&'static str),
    LParen,
    RParen,
    Comma,
    Dot,
    End,
}

pub fn parse(text: &str) -> Result<Expr, String> {
    if text.len() > 240 {
        return Err("expressão longa demais (máx 240 caracteres)".into());
    }
    let tokens = tokenize(text)?;
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.expr()?;
    if parser.peek() != &Token::End {
        return Err("sobra de tokens na expressão".into());
    }
    Ok(expr)
}

fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let n: f64 = s.parse().map_err(|_| format!("número inválido: {s}"))?;
            out.push(Token::Num(n));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            out.push(match word.as_str() {
                "and" => Token::Op("and"),
                "or" => Token::Op("or"),
                "not" => Token::Op("not"),
                "true" => Token::Ident("true".into()),
                "false" => Token::Ident("false".into()),
                _ => Token::Ident(word),
            });
            continue;
        }
        if c == '\'' || c == '"' {
            let quote = c;
            i += 1;
            let start = i;
            while i < chars.len() && chars[i] != quote {
                i += 1;
            }
            if i >= chars.len() {
                return Err("texto sem fechamento de aspas".into());
            }
            out.push(Token::Str(chars[start..i].iter().collect()));
            i += 1;
            continue;
        }
        let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        if let Some(op) = ["==", "!=", ">=", "<="].iter().find(|op| **op == two) {
            out.push(Token::Op(op));
            i += 2;
            continue;
        }
        let one = match c {
            '+' => Some("+"),
            '-' => Some("-"),
            '*' => Some("*"),
            '/' => Some("/"),
            '>' => Some(">"),
            '<' => Some("<"),
            _ => None,
        };
        if let Some(op) = one {
            out.push(Token::Op(op));
            i += 1;
            continue;
        }
        match c {
            '(' => out.push(Token::LParen),
            ')' => out.push(Token::RParen),
            ',' => out.push(Token::Comma),
            '.' => out.push(Token::Dot),
            other => return Err(format!("caractere não permitido na invariante: {other}")),
        }
        i += 1;
    }
    out.push(Token::End);
    Ok(out)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn next(&mut self) -> Token {
        let t = self.peek().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn expr(&mut self) -> Result<Expr, String> {
        self.or()
    }

    fn or(&mut self) -> Result<Expr, String> {
        let mut left = self.and()?;
        while self.peek() == &Token::Op("or") {
            self.next();
            let right = self.and()?;
            left = Expr::Binary(BinOp::Or, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Expr, String> {
        let mut left = self.cmp()?;
        while self.peek() == &Token::Op("and") {
            self.next();
            let right = self.cmp()?;
            left = Expr::Binary(BinOp::And, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn cmp(&mut self) -> Result<Expr, String> {
        let left = self.add()?;
        let op = match self.peek() {
            Token::Op("==") => Some(BinOp::Eq),
            Token::Op("!=") => Some(BinOp::Ne),
            Token::Op("<") => Some(BinOp::Lt),
            Token::Op("<=") => Some(BinOp::Le),
            Token::Op(">") => Some(BinOp::Gt),
            Token::Op(">=") => Some(BinOp::Ge),
            _ => None,
        };
        if let Some(op) = op {
            self.next();
            let right = self.add()?;
            return Ok(Expr::Binary(op, Box::new(left), Box::new(right)));
        }
        Ok(left)
    }

    fn add(&mut self) -> Result<Expr, String> {
        let mut left = self.mul()?;
        loop {
            let op = match self.peek() {
                Token::Op("+") => BinOp::Add,
                Token::Op("-") => BinOp::Sub,
                _ => break,
            };
            self.next();
            let right = self.mul()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn mul(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        loop {
            let op = match self.peek() {
                Token::Op("*") => BinOp::Mul,
                Token::Op("/") => BinOp::Div,
                _ => break,
            };
            self.next();
            let right = self.unary()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Token::Op("not") => {
                self.next();
                Ok(Expr::Not(Box::new(self.unary()?)))
            }
            Token::Op("-") => {
                self.next();
                Ok(Expr::Neg(Box::new(self.unary()?)))
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.next() {
            Token::Num(v) => Ok(Expr::Num(v)),
            Token::Str(v) => Ok(Expr::Str(v)),
            Token::Ident(name) => self.ident(name),
            Token::LParen => {
                let inner = self.expr()?;
                if self.next() != Token::RParen {
                    return Err("falta ')' na invariante".into());
                }
                Ok(inner)
            }
            other => Err(format!("token inesperado na invariante: {other:?}")),
        }
    }

    fn ident(&mut self, name: String) -> Result<Expr, String> {
        if name == "true" {
            return Ok(Expr::Bool(true));
        }
        if name == "false" {
            return Ok(Expr::Bool(false));
        }
        let mut path = vec![name];
        while self.peek() == &Token::Dot {
            self.next();
            match self.next() {
                Token::Ident(part) => path.push(part),
                _ => return Err("caminho com ponto incompleto".into()),
            }
        }
        if self.peek() == &Token::LParen {
            self.next();
            let name = path.join(".");
            if name != "ent.count" && name != "count" {
                return Err(format!("função não permitida na invariante: {name}"));
            }
            let Token::Str(tag) = self.next() else {
                return Err("ent.count exige uma tag entre aspas".into());
            };
            if self.next() != Token::RParen {
                return Err("ent.count exige um único argumento".into());
            }
            return Ok(Expr::Count(tag));
        }
        Ok(Expr::Path(path))
    }
}
