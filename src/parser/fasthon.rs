use std::collections::HashSet;

use crate::error::SynaError;
use crate::ir::*;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Int(i64),
    Float(f64),
    Str(String),
    InterpStr(String),
    Comment(Comment),
    Newline,
    // Keywords
    Var,
    Let,
    Fn,
    If,
    Then,
    Elseif,
    Else,
    While,
    For,
    To,
    Step,
    In,
    Do,
    End,
    Return,
    Break,
    Continue,
    Use,
    Import,
    And,
    Or,
    Not,
    True,
    False,
    Null,
    Print,
    // Punctuation & ops
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Semicolon,
    Colon,
    Dot,
    Eq,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    EqEq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
    Plus,
    Minus,
    Star,
    Slash,
    SlashSlash,
    Percent,
    Eof,
}

#[derive(Debug, Clone)]
struct Spanned {
    tok: Tok,
    line: usize,
    col: usize,
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    fn new(src: &str) -> Self {
        Self {
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn tokenize(&mut self) -> Result<Vec<Spanned>, SynaError> {
        let mut out = Vec::new();
        while let Some(ch) = self.peek() {
            let line = self.line;
            let col = self.col;
            match ch {
                ' ' | '\t' | '\r' => {
                    self.advance();
                }
                '\n' => {
                    self.advance();
                    out.push(Spanned { tok: Tok::Newline, line, col });
                }
                '#' => {
                    self.advance();
                    let text = self.read_line_comment();
                    out.push(Spanned { tok: Tok::Comment(Comment::line(text)), line, col });
                }
                '/' if self.peek_at(1) == Some('/') => {
                    self.advance();
                    self.advance();
                    if self.peek() == Some(' ') || self.peek() == Some('\n') || self.peek().is_none() {
                        let text = self.read_line_comment();
                        out.push(Spanned { tok: Tok::Comment(Comment::line(text)), line, col });
                    } else {
                        // Could be comment without space; treat `//` as comment in Fasthon
                        let text = self.read_line_comment();
                        out.push(Spanned { tok: Tok::Comment(Comment::line(text)), line, col });
                    }
                }
                '/' if self.peek_at(1) == Some('*') => {
                    self.advance();
                    self.advance();
                    let mut text = String::new();
                    while let Some(c) = self.peek() {
                        if c == '*' && self.peek_at(1) == Some('/') {
                            self.advance();
                            self.advance();
                            break;
                        }
                        text.push(c);
                        self.advance();
                    }
                    out.push(Spanned { tok: Tok::Comment(Comment::block(text)), line, col });
                }
                '-' if self.peek_at(1) == Some('-') => {
                    self.advance();
                    self.advance();
                    if self.peek() == Some('[') && self.peek_at(1) == Some('[') {
                        self.advance();
                        self.advance();
                        let mut text = String::new();
                        while let Some(c) = self.peek() {
                            if c == ']' && self.peek_at(1) == Some(']') {
                                self.advance();
                                self.advance();
                                break;
                            }
                            text.push(c);
                            self.advance();
                        }
                        out.push(Spanned { tok: Tok::Comment(Comment::block(text)), line, col });
                    } else {
                        let text = self.read_line_comment();
                        out.push(Spanned { tok: Tok::Comment(Comment::line(text)), line, col });
                    }
                }
                '"' | '\'' => {
                    let s = self.read_string(ch)?;
                    if has_fasthon_interp(&s) {
                        out.push(Spanned { tok: Tok::InterpStr(s), line, col });
                    } else {
                        out.push(Spanned { tok: Tok::Str(s), line, col });
                    }
                }
                '0'..='9' => {
                    let tok = self.read_number();
                    out.push(Spanned { tok, line, col });
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    let id = self.read_ident();
                    let tok = match id.as_str() {
                        "var" => Tok::Var,
                        "let" => Tok::Let,
                        "fn" | "def" | "func" | "function" => Tok::Fn,
                        "if" => Tok::If,
                        "then" => Tok::Then,
                        "elseif" | "elif" => Tok::Elseif,
                        "else" => Tok::Else,
                        "while" => Tok::While,
                        "for" => Tok::For,
                        "to" => Tok::To,
                        "step" => Tok::Step,
                        "in" => Tok::In,
                        "do" => Tok::Do,
                        "end" => Tok::End,
                        "return" => Tok::Return,
                        "break" => Tok::Break,
                        "continue" => Tok::Continue,
                        "use" => Tok::Use,
                        "import" => Tok::Import,
                        "and" => Tok::And,
                        "or" => Tok::Or,
                        "not" => Tok::Not,
                        "true" => Tok::True,
                        "false" => Tok::False,
                        "null" | "nil" | "none" => Tok::Null,
                        "print" => Tok::Print,
                        _ => Tok::Ident(id),
                    };
                    out.push(Spanned { tok, line, col });
                }
                '(' => { self.advance(); out.push(Spanned { tok: Tok::LParen, line, col }); }
                ')' => { self.advance(); out.push(Spanned { tok: Tok::RParen, line, col }); }
                '[' => { self.advance(); out.push(Spanned { tok: Tok::LBracket, line, col }); }
                ']' => { self.advance(); out.push(Spanned { tok: Tok::RBracket, line, col }); }
                '{' => { self.advance(); out.push(Spanned { tok: Tok::LBrace, line, col }); }
                '}' => { self.advance(); out.push(Spanned { tok: Tok::RBrace, line, col }); }
                ',' => { self.advance(); out.push(Spanned { tok: Tok::Comma, line, col }); }
                ';' => { self.advance(); out.push(Spanned { tok: Tok::Semicolon, line, col }); }
                ':' => { self.advance(); out.push(Spanned { tok: Tok::Colon, line, col }); }
                '.' => { self.advance(); out.push(Spanned { tok: Tok::Dot, line, col }); }
                '+' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::PlusEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Plus, line, col }); }
                }
                '-' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::MinusEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Minus, line, col }); }
                }
                '*' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::StarEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Star, line, col }); }
                }
                '/' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::SlashEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Slash, line, col }); }
                }
                '%' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::PercentEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Percent, line, col }); }
                }
                '=' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::EqEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Eq, line, col }); }
                }
                '!' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::Neq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Not, line, col }); }
                }
                '<' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::Lte, line, col }); }
                    else { out.push(Spanned { tok: Tok::Lt, line, col }); }
                }
                '>' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::Gte, line, col }); }
                    else { out.push(Spanned { tok: Tok::Gt, line, col }); }
                }
                other => {
                    return Err(SynaError::at(
                        format!("Unexpected character '{}' in Fasthon", other),
                        line,
                        col,
                    ));
                }
            }
        }
        out.push(Spanned { tok: Tok::Eof, line: self.line, col: self.col });
        Ok(out)
    }

    fn read_line_comment(&mut self) -> String {
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            text.push(c);
            self.advance();
        }
        text
    }

    fn read_string(&mut self, quote: char) -> Result<String, SynaError> {
        let line = self.line;
        let col = self.col;
        self.advance();
        let mut s = String::new();
        while let Some(c) = self.advance() {
            if c == quote {
                return Ok(s);
            }
            if c == '\\' {
                match self.advance() {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some('\\') => s.push('\\'),
                    Some('"') => s.push('"'),
                    Some('\'') => s.push('\''),
                    Some(x) => { s.push('\\'); s.push(x); }
                    None => break,
                }
            } else {
                s.push(c);
            }
        }
        Err(SynaError::at("Unterminated string literal in Fasthon", line, col))
    }

    fn read_number(&mut self) -> Tok {
        let mut s = String::new();
        let mut is_float = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                s.push(c);
                self.advance();
            } else if c == '.' && !is_float && self.peek_at(1).map(|n| n.is_ascii_digit()).unwrap_or(false) {
                is_float = true;
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        if is_float {
            Tok::Float(s.parse().unwrap_or(0.0))
        } else {
            Tok::Int(s.parse().unwrap_or(0))
        }
    }

    fn read_ident(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        s
    }
}

struct Parser {
    tokens: Vec<Spanned>,
    pos: usize,
    declared: HashSet<String>,
}

impl Parser {
    fn new(tokens: Vec<Spanned>) -> Self {
        Self {
            tokens,
            pos: 0,
            declared: HashSet::new(),
        }
    }

    fn peek(&self) -> &Tok {
        self.tokens.get(self.pos).map(|s| &s.tok).unwrap_or(&Tok::Eof)
    }

    fn peek_spanned(&self) -> &Spanned {
        self.tokens.get(self.pos).unwrap_or(self.tokens.last().unwrap())
    }

    fn advance(&mut self) -> Spanned {
        let s = self.tokens.get(self.pos).cloned().unwrap_or(Spanned {
            tok: Tok::Eof,
            line: 0,
            col: 0,
        });
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        s
    }

    fn expect(&mut self, expected: &Tok) -> Result<Spanned, SynaError> {
        if self.peek() == expected {
            Ok(self.advance())
        } else {
            let sp = self.peek_spanned();
            Err(SynaError::at(
                format!("Expected {:?}, found {:?}", expected, sp.tok),
                sp.line,
                sp.col,
            ))
        }
    }

    fn expect_ident(&mut self) -> Result<String, SynaError> {
        match self.advance() {
            Spanned { tok: Tok::Ident(s), .. } => Ok(s),
            other => Err(SynaError::at(
                format!("Expected identifier, found {:?}", other.tok),
                other.line,
                other.col,
            )),
        }
    }

    fn consume_line_end(&mut self) -> Option<Comment> {
        if matches!(self.peek(), Tok::Semicolon) {
            self.advance();
        }
        let trailing = if let Tok::Comment(c) = self.peek().clone() {
            self.advance();
            Some(c)
        } else {
            None
        };
        while matches!(self.peek(), Tok::Newline) {
            self.advance();
        }
        trailing
    }

    fn parse_program(&mut self) -> Result<Program, SynaError> {
        let items = self.parse_block(&[])?;
        Ok(Program {
            items,
            has_explicit_main: false,
            warnings: Vec::new(),
            imported_libs: Vec::new(),
        })
    }

    fn parse_block(&mut self, terminators: &[Tok]) -> Result<Vec<StmtNode>, SynaError> {
        let mut stmts = Vec::new();
        let mut pending_comments: Vec<Comment> = Vec::new();
        let mut blank_count = 0usize;

        while !matches!(self.peek(), Tok::Eof) {
            if terminators.iter().any(|t| t == self.peek()) {
                break;
            }
            match self.peek().clone() {
                Tok::Newline => {
                    self.advance();
                    blank_count += 1;
                    if blank_count >= 2 {
                        for c in pending_comments.drain(..) {
                            stmts.push(StmtNode::comment_only(c));
                        }
                        stmts.push(StmtNode::blank());
                    }
                }
                Tok::Comment(c) => {
                    self.advance();
                    blank_count = 0;
                    pending_comments.push(c);
                    if matches!(self.peek(), Tok::Newline) {
                        self.advance();
                    }
                }
                Tok::Semicolon => {
                    self.advance();
                }
                Tok::Use | Tok::Import => {
                    self.advance();
                    let module = if let Tok::Ident(m) = self.peek().clone() {
                        self.advance();
                        m
                    } else {
                        String::new()
                    };
                    while !matches!(self.peek(), Tok::Newline | Tok::Semicolon | Tok::Comment(_) | Tok::Eof) {
                        self.advance();
                    }
                    let trailing = self.consume_line_end();
                    if !module.is_empty() && !crate::libs::is_natively_handled_import(&module) {
                        let mut node = StmtNode::new(Stmt::Import {
                            raw: module.clone(),
                            module,
                            alias: None,
                        });
                        if !pending_comments.is_empty() {
                            node.leading_comments = std::mem::take(&mut pending_comments);
                        }
                        node.trailing_comment = trailing;
                        stmts.push(node);
                    }
                }
                _ => {
                    blank_count = 0;
                    let mut node = self.parse_stmt()?;
                    if !pending_comments.is_empty() {
                        node.leading_comments = std::mem::take(&mut pending_comments);
                    }
                    if node.trailing_comment.is_none() {
                        node.trailing_comment = self.consume_line_end();
                    }
                    stmts.push(node);
                }
            }
        }

        for c in pending_comments {
            stmts.push(StmtNode::comment_only(c));
        }

        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<StmtNode, SynaError> {
        match self.peek().clone() {
            Tok::Var | Tok::Let => {
                self.advance();
                let name = self.expect_ident()?;
                self.expect(&Tok::Eq)?;
                let value = self.parse_expr()?;
                self.declared.insert(name.clone());
                Ok(StmtNode::new(Stmt::VarDecl {
                    name,
                    ty: Type::Unknown,
                    value,
                    mutable: false,
                    is_const: false,
                }))
            }
            Tok::Fn => self.parse_fn(),
            Tok::If => self.parse_if(),
            Tok::While => self.parse_while(),
            Tok::For => self.parse_for(),
            Tok::Return => {
                self.advance();
                let val = if matches!(
                    self.peek(),
                    Tok::Newline | Tok::Semicolon | Tok::Comment(_) | Tok::End | Tok::Else | Tok::Elseif | Tok::Eof
                ) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                Ok(StmtNode::new(Stmt::Return(val)))
            }
            Tok::Break => {
                self.advance();
                Ok(StmtNode::new(Stmt::Break))
            }
            Tok::Continue => {
                self.advance();
                Ok(StmtNode::new(Stmt::Continue))
            }
            Tok::Print => {
                self.advance();
                let args = if matches!(self.peek(), Tok::LParen) {
                    self.parse_args()?
                } else {
                    let mut list = Vec::new();
                    if !matches!(self.peek(), Tok::Newline | Tok::Semicolon | Tok::Comment(_) | Tok::Eof) {
                        list.push(self.parse_expr()?);
                        while matches!(self.peek(), Tok::Comma) {
                            self.advance();
                            list.push(self.parse_expr()?);
                        }
                    }
                    list
                };
                Ok(StmtNode::new(Stmt::ExprStmt(Expr::BuiltinCall {
                    builtin: Builtin::Print,
                    args,
                })))
            }
            _ => {
                let expr = self.parse_expr()?;
                let assign_op = match self.peek() {
                    Tok::Eq => Some(AssignOp::Set),
                    Tok::PlusEq => Some(AssignOp::AddSet),
                    Tok::MinusEq => Some(AssignOp::SubSet),
                    Tok::StarEq => Some(AssignOp::MulSet),
                    Tok::SlashEq => Some(AssignOp::DivSet),
                    Tok::PercentEq => Some(AssignOp::ModSet),
                    _ => None,
                };
                if let Some(op) = assign_op {
                    self.advance();
                    let value = self.parse_expr()?;
                    if op == AssignOp::Set {
                        if let Expr::Ident(name) = &expr {
                            if !self.declared.contains(name) {
                                self.declared.insert(name.clone());
                                return Ok(StmtNode::new(Stmt::VarDecl {
                                    name: name.clone(),
                                    ty: Type::Unknown,
                                    value,
                                    mutable: false,
                                    is_const: false,
                                }));
                            }
                        }
                    }
                    let target = match expr {
                        Expr::Ident(n) => AssignTarget::Ident(n),
                        Expr::Index { object, index } => AssignTarget::Index(*object, *index),
                        Expr::Field { object, field } => AssignTarget::Field(*object, field),
                        _ => return Err(SynaError::new("Invalid assignment target in Fasthon")),
                    };
                    Ok(StmtNode::new(Stmt::Assign { target, op, value }))
                } else {
                    Ok(StmtNode::new(Stmt::ExprStmt(expr)))
                }
            }
        }
    }

    fn parse_fn(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::Fn)?;
        let name = self.expect_ident()?;
        let mut params = Vec::new();
        if matches!(self.peek(), Tok::LParen) {
            self.advance();
            while !matches!(self.peek(), Tok::RParen | Tok::Eof) {
                let pname = self.expect_ident()?;
                params.push(Param { name: pname, ty: Type::Unknown });
                if matches!(self.peek(), Tok::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&Tok::RParen)?;
        } else {
            while let Tok::Ident(pname) = self.peek().clone() {
                self.advance();
                params.push(Param { name: pname, ty: Type::Unknown });
            }
        }
        let trailing = self.consume_line_end();
        let saved = self.declared.clone();
        for p in &params {
            self.declared.insert(p.name.clone());
        }
        let mut body = self.parse_block(&[Tok::End])?;
        self.declared = saved;
        self.expect(&Tok::End)?;
        // Support Fasthon implicit return on the last expression statement
        if let Some(last) = body
            .iter_mut()
            .rev()
            .find(|n| !matches!(n.stmt, Stmt::CommentOnly(_) | Stmt::BlankLine))
        {
            if let Stmt::ExprStmt(expr) = &last.stmt {
                let is_void = matches!(
                    expr,
                    Expr::BuiltinCall { builtin: Builtin::Print | Builtin::Push, .. }
                );
                if !is_void {
                    let ret_expr = expr.clone();
                    last.stmt = Stmt::Return(Some(ret_expr));
                }
            }
        }
        let mut node = StmtNode::new(Stmt::FuncDecl {
            name,
            params,
            return_type: Type::Unknown,
            body,
        });
        node.trailing_comment = trailing;
        Ok(node)
    }

    fn parse_if(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::If)?;
        let cond = self.parse_expr()?;
        if matches!(self.peek(), Tok::Then) {
            self.advance();
        }
        let trailing = self.consume_line_end();
        let then_body = self.parse_block(&[Tok::Elseif, Tok::Else, Tok::End])?;
        let mut else_ifs = Vec::new();
        while matches!(self.peek(), Tok::Elseif) {
            self.advance();
            let c = self.parse_expr()?;
            if matches!(self.peek(), Tok::Then) {
                self.advance();
            }
            self.consume_line_end();
            let b = self.parse_block(&[Tok::Elseif, Tok::Else, Tok::End])?;
            else_ifs.push((c, b));
        }
        let else_body = if matches!(self.peek(), Tok::Else) {
            self.advance();
            self.consume_line_end();
            Some(self.parse_block(&[Tok::End])?)
        } else {
            None
        };
        self.expect(&Tok::End)?;
        let mut node = StmtNode::new(Stmt::If {
            cond,
            then_body,
            else_ifs,
            else_body,
        });
        node.trailing_comment = trailing;
        Ok(node)
    }

    fn parse_while(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::While)?;
        let cond = self.parse_expr()?;
        if matches!(self.peek(), Tok::Do) {
            self.advance();
        }
        let trailing = self.consume_line_end();
        let body = self.parse_block(&[Tok::End])?;
        self.expect(&Tok::End)?;
        let mut node = StmtNode::new(Stmt::While { cond, body });
        node.trailing_comment = trailing;
        Ok(node)
    }

    fn parse_for(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::For)?;
        let var = self.expect_ident()?;
        if matches!(self.peek(), Tok::In) {
            self.advance();
            let iter = self.parse_expr()?;
            if matches!(self.peek(), Tok::Do) {
                self.advance();
            }
            let trailing = self.consume_line_end();
            self.declared.insert(var.clone());
            let body = self.parse_block(&[Tok::End])?;
            self.expect(&Tok::End)?;
            let mut node = StmtNode::new(Stmt::ForEach { var, iter, body });
            node.trailing_comment = trailing;
            return Ok(node);
        }
        self.expect(&Tok::Eq)?;
        let start = self.parse_expr()?;
        let (end, step) = if matches!(self.peek(), Tok::To) {
            self.advance();
            let e = self.parse_expr()?;
            let st = if matches!(self.peek(), Tok::Step) {
                self.advance();
                Some(self.parse_expr()?)
            } else {
                None
            };
            (e, st)
        } else {
            self.expect(&Tok::Comma)?;
            let e = self.parse_expr()?;
            let st = if matches!(self.peek(), Tok::Comma) {
                self.advance();
                Some(self.parse_expr()?)
            } else {
                None
            };
            (e, st)
        };
        if matches!(self.peek(), Tok::Do) {
            self.advance();
        }
        let trailing = self.consume_line_end();
        self.declared.insert(var.clone());
        let body = self.parse_block(&[Tok::End])?;
        self.expect(&Tok::End)?;
        let mut node = StmtNode::new(Stmt::ForRange {
            var,
            start,
            end,
            step,
            inclusive: true,
            body,
        });
        node.trailing_comment = trailing;
        Ok(node)
    }

    fn parse_expr(&mut self) -> Result<Expr, SynaError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, SynaError> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Tok::Or) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary { op: BinOp::Or, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, SynaError> {
        let mut left = self.parse_cmp()?;
        while matches!(self.peek(), Tok::And) {
            self.advance();
            let right = self.parse_cmp()?;
            left = Expr::Binary { op: BinOp::And, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_cmp(&mut self) -> Result<Expr, SynaError> {
        let mut left = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Tok::EqEq => BinOp::Eq,
                Tok::Neq => BinOp::Neq,
                Tok::Lt => BinOp::Lt,
                Tok::Lte => BinOp::Lte,
                Tok::Gt => BinOp::Gt,
                Tok::Gte => BinOp::Gte,
                _ => break,
            };
            self.advance();
            let right = self.parse_add()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr, SynaError> {
        let mut left = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_mul()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, SynaError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::SlashSlash => BinOp::FloorDiv,
                Tok::Percent => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, SynaError> {
        match self.peek() {
            Tok::Minus => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary { op: UnaryOp::Neg, expr: Box::new(expr) })
            }
            Tok::Not => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary { op: UnaryOp::Not, expr: Box::new(expr) })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, SynaError> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek() {
                Tok::LParen => {
                    let args = self.parse_args()?;
                    expr = normalize_call(expr, args);
                }
                Tok::LBracket => {
                    self.advance();
                    let index = self.parse_expr()?;
                    self.expect(&Tok::RBracket)?;
                    expr = Expr::Index { object: Box::new(expr), index: Box::new(index) };
                }
                Tok::Dot => {
                    self.advance();
                    let field = self.expect_ident()?;
                    expr = Expr::Field { object: Box::new(expr), field };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>, SynaError> {
        self.expect(&Tok::LParen)?;
        let mut args = Vec::new();
        while !matches!(self.peek(), Tok::RParen | Tok::Eof) {
            args.push(self.parse_expr()?);
            if matches!(self.peek(), Tok::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&Tok::RParen)?;
        Ok(args)
    }

    fn parse_primary(&mut self) -> Result<Expr, SynaError> {
        match self.advance() {
            Spanned { tok: Tok::Int(n), .. } => Ok(Expr::IntLit(n)),
            Spanned { tok: Tok::Float(f), .. } => Ok(Expr::FloatLit(f)),
            Spanned { tok: Tok::Str(s), .. } => Ok(Expr::StringLit(s)),
            Spanned { tok: Tok::InterpStr(s), .. } => desugar_interp(&s),
            Spanned { tok: Tok::True, .. } => Ok(Expr::BoolLit(true)),
            Spanned { tok: Tok::False, .. } => Ok(Expr::BoolLit(false)),
            Spanned { tok: Tok::Null, .. } => Ok(Expr::NullLit),
            Spanned { tok: Tok::Ident(s), .. } => Ok(Expr::Ident(s)),
            Spanned { tok: Tok::LParen, .. } => {
                let inner = self.parse_expr()?;
                self.expect(&Tok::RParen)?;
                Ok(Expr::Grouped(Box::new(inner)))
            }
            Spanned { tok: Tok::LBracket, .. } => {
                let mut items = Vec::new();
                while !matches!(self.peek(), Tok::RBracket | Tok::Eof) {
                    items.push(self.parse_expr()?);
                    if matches!(self.peek(), Tok::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect(&Tok::RBracket)?;
                Ok(Expr::ArrayLit(items))
            }
            Spanned { tok: Tok::LBrace, .. } => {
                let mut pairs = Vec::new();
                while !matches!(self.peek(), Tok::RBrace | Tok::Eof) {
                    let k = self.parse_expr()?;
                    self.expect(&Tok::Colon)?;
                    let v = self.parse_expr()?;
                    pairs.push((k, v));
                    if matches!(self.peek(), Tok::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect(&Tok::RBrace)?;
                Ok(Expr::MapLit(pairs))
            }
            other => Err(SynaError::at(
                format!("Unexpected token {:?} in Fasthon expression", other.tok),
                other.line,
                other.col,
            )),
        }
    }
}

fn has_fasthon_interp(raw: &str) -> bool {
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' {
            if let Some(&next) = chars.peek() {
                if next == '{' || next.is_ascii_alphabetic() || next == '_' {
                    return true;
                }
            }
        }
    }
    false
}

fn desugar_interp(raw: &str) -> Result<Expr, SynaError> {
    let mut parts: Vec<Expr> = Vec::new();
    let mut buf = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' {
            if chars.peek() == Some(&'{') {
                chars.next();
                if !buf.is_empty() {
                    parts.push(Expr::StringLit(std::mem::take(&mut buf)));
                }
                let mut inner = String::new();
                for ic in chars.by_ref() {
                    if ic == '}' {
                        break;
                    }
                    inner.push(ic);
                }
                let trimmed = inner.trim();
                if !trimmed.is_empty() {
                    let mut lex = Lexer::new(trimmed);
                    let toks = lex.tokenize()?;
                    let mut p = Parser::new(toks);
                    parts.push(p.parse_expr()?);
                }
                continue;
            } else if chars
                .peek()
                .map(|n| n.is_ascii_alphabetic() || *n == '_')
                .unwrap_or(false)
            {
                if !buf.is_empty() {
                    parts.push(Expr::StringLit(std::mem::take(&mut buf)));
                }
                let mut ident = String::new();
                while let Some(&ic) = chars.peek() {
                    if ic.is_ascii_alphanumeric() || ic == '_' {
                        ident.push(ic);
                        chars.next();
                    } else {
                        break;
                    }
                }
                parts.push(Expr::Ident(ident));
                continue;
            }
        }
        buf.push(c);
    }
    if !buf.is_empty() || parts.is_empty() {
        parts.push(Expr::StringLit(buf));
    }
    let mut iter = parts.into_iter();
    let mut acc = iter.next().unwrap();
    for part in iter {
        acc = Expr::Binary {
            op: BinOp::Concat,
            left: Box::new(acc),
            right: Box::new(part),
        };
    }
    Ok(acc)
}

fn normalize_call(callee: Expr, args: Vec<Expr>) -> Expr {
    match callee {
        Expr::Ident(name) => match name.as_str() {
            "len" => Expr::BuiltinCall { builtin: Builtin::Len, args },
            "push" => Expr::BuiltinCall { builtin: Builtin::Push, args },
            "pop" => Expr::BuiltinCall { builtin: Builtin::Pop, args },
            "str" => Expr::BuiltinCall { builtin: Builtin::ToString, args },
            "int" => Expr::BuiltinCall { builtin: Builtin::ToInt, args },
            "float" => Expr::BuiltinCall { builtin: Builtin::ToFloat, args },
            "abs" => Expr::BuiltinCall { builtin: Builtin::Abs, args },
            "min" => Expr::BuiltinCall { builtin: Builtin::Min, args },
            "max" => Expr::BuiltinCall { builtin: Builtin::Max, args },
            _ => Expr::Call { callee: name, args },
        },
        Expr::Field { object, field } => {
            if let Expr::Ident(mod_name) = &*object {
                if mod_name == "math" {
                    let b = match field.as_str() {
                        "floor" => Some(Builtin::Floor),
                        "ceil" => Some(Builtin::Ceil),
                        "sqrt" => Some(Builtin::Sqrt),
                        "abs" => Some(Builtin::Abs),
                        "min" => Some(Builtin::Min),
                        "max" => Some(Builtin::Max),
                        _ => None,
                    };
                    if let Some(builtin) = b {
                        return Expr::BuiltinCall { builtin, args };
                    }
                }
            }
            match field.as_str() {
                "upper" => Expr::BuiltinCall { builtin: Builtin::Upper, args: vec![*object] },
                "lower" => Expr::BuiltinCall { builtin: Builtin::Lower, args: vec![*object] },
                "contains" => {
                    let mut full = vec![*object];
                    full.extend(args);
                    Expr::BuiltinCall { builtin: Builtin::Contains, args: full }
                }
                _ => Expr::MethodCall { object, method: field, args },
            }
        }
        _ => Expr::Call {
            callee: String::from("_call"),
            args,
        },
    }
}

pub fn parse(source: &str) -> Result<Program, SynaError> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}
