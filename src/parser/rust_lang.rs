use crate::error::SynaError;
use crate::ir::*;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Int(i64),
    Float(f64),
    Str(String),
    Comment(Comment),
    Newline,
    // Keywords
    Fn,
    Let,
    Mut,
    If,
    Else,
    While,
    For,
    In,
    Return,
    Break,
    Continue,
    Use,
    As,
    True,
    False,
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
    ColonColon,
    Dot,
    DotDot,
    DotDotEq,
    Arrow,
    Amp,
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
    AndAnd,
    OrOr,
    Bang,
    Plus,
    Minus,
    Star,
    Slash,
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
                '/' if self.peek_at(1) == Some('/') => {
                    self.advance();
                    self.advance();
                    let mut text = String::new();
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        text.push(c);
                        self.advance();
                    }
                    out.push(Spanned {
                        tok: Tok::Comment(Comment::line(text)),
                        line,
                        col,
                    });
                }
                '#' if self.peek_at(1) == Some('!') || self.peek_at(1) == Some('[') => {
                    // Skip Rust attributes like `#![allow(...)]`
                    while let Some(c) = self.peek() {
                        self.advance();
                        if c == ']' || c == '\n' {
                            break;
                        }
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
                    out.push(Spanned {
                        tok: Tok::Comment(Comment::block(text)),
                        line,
                        col,
                    });
                }
                '"' => {
                    let s = self.read_string()?;
                    out.push(Spanned { tok: Tok::Str(s), line, col });
                }
                '0'..='9' => {
                    let tok = self.read_number();
                    out.push(Spanned { tok, line, col });
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    let id = self.read_ident();
                    let tok = match id.as_str() {
                        "fn" => Tok::Fn,
                        "let" => Tok::Let,
                        "mut" => Tok::Mut,
                        "if" => Tok::If,
                        "else" => Tok::Else,
                        "while" => Tok::While,
                        "for" => Tok::For,
                        "in" => Tok::In,
                        "return" => Tok::Return,
                        "break" => Tok::Break,
                        "continue" => Tok::Continue,
                        "use" => Tok::Use,
                        "as" => Tok::As,
                        "true" => Tok::True,
                        "false" => Tok::False,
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
                ':' => {
                    self.advance();
                    if self.peek() == Some(':') { self.advance(); out.push(Spanned { tok: Tok::ColonColon, line, col }); }
                    else { out.push(Spanned { tok: Tok::Colon, line, col }); }
                }
                '.' => {
                    self.advance();
                    if self.peek() == Some('.') {
                        self.advance();
                        if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::DotDotEq, line, col }); }
                        else { out.push(Spanned { tok: Tok::DotDot, line, col }); }
                    } else {
                        out.push(Spanned { tok: Tok::Dot, line, col });
                    }
                }
                '+' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::PlusEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Plus, line, col }); }
                }
                '-' => {
                    self.advance();
                    if self.peek() == Some('>') { self.advance(); out.push(Spanned { tok: Tok::Arrow, line, col }); }
                    else if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::MinusEq, line, col }); }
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
                    else { out.push(Spanned { tok: Tok::Bang, line, col }); }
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
                '&' => {
                    self.advance();
                    if self.peek() == Some('&') { self.advance(); out.push(Spanned { tok: Tok::AndAnd, line, col }); }
                    else { out.push(Spanned { tok: Tok::Amp, line, col }); }
                }
                '|' if self.peek_at(1) == Some('|') => {
                    self.advance();
                    self.advance();
                    out.push(Spanned { tok: Tok::OrOr, line, col });
                }
                other => {
                    return Err(SynaError::at(
                        format!("Unexpected character '{}' in Rust", other),
                        line,
                        col,
                    ));
                }
            }
        }
        out.push(Spanned { tok: Tok::Eof, line: self.line, col: self.col });
        Ok(out)
    }

    fn read_string(&mut self) -> Result<String, SynaError> {
        let line = self.line;
        let col = self.col;
        self.advance();
        let mut s = String::new();
        while let Some(c) = self.advance() {
            if c == '"' {
                return Ok(s);
            }
            if c == '\\' {
                match self.advance() {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some('\\') => s.push('\\'),
                    Some('"') => s.push('"'),
                    Some(x) => { s.push('\\'); s.push(x); }
                    None => break,
                }
            } else {
                s.push(c);
            }
        }
        Err(SynaError::at("Unterminated string literal in Rust", line, col))
    }

    fn read_number(&mut self) -> Tok {
        let mut s = String::new();
        let mut is_float = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                s.push(c);
                self.advance();
            } else if c == '_' {
                self.advance();
            } else if c == '.' && !is_float && self.peek_at(1).map(|n| n.is_ascii_digit()).unwrap_or(false) {
                is_float = true;
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        // Skip optional numeric type suffix (i64, f64, usize, u32)
        if matches!(self.peek(), Some('i' | 'u' | 'f')) {
            while let Some(c) = self.peek() {
                if c.is_ascii_alphanumeric() {
                    self.advance();
                } else {
                    break;
                }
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
}

impl Parser {
    fn new(tokens: Vec<Spanned>) -> Self {
        Self { tokens, pos: 0 }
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
        let items = self.parse_stmts(false)?;
        Ok(Program {
            items,
            has_explicit_main: false,
            warnings: Vec::new(),
            imported_libs: Vec::new(),
        })
    }

    fn parse_block(&mut self) -> Result<(Option<Comment>, Vec<StmtNode>), SynaError> {
        self.expect(&Tok::LBrace)?;
        let trailing = self.consume_line_end();
        let stmts = self.parse_stmts(true)?;
        self.expect(&Tok::RBrace)?;
        Ok((trailing, stmts))
    }

    fn parse_stmts(&mut self, stop_on_rbrace: bool) -> Result<Vec<StmtNode>, SynaError> {
        let mut stmts = Vec::new();
        let mut pending_comments: Vec<Comment> = Vec::new();
        let mut blank_count = 0usize;

        while !matches!(self.peek(), Tok::Eof) {
            if stop_on_rbrace && matches!(self.peek(), Tok::RBrace) {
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
                Tok::Use => {
                    self.advance();
                    let mut path = String::new();
                    while !matches!(self.peek(), Tok::Semicolon | Tok::Newline | Tok::Comment(_) | Tok::Eof) {
                        match self.advance().tok {
                            Tok::Ident(s) => path.push_str(&s),
                            Tok::ColonColon => path.push_str("::"),
                            Tok::Star => path.push('*'),
                            _ => {}
                        }
                    }
                    let trailing = self.consume_line_end();
                    if !path.is_empty() && !crate::libs::is_natively_handled_import(&path) {
                        let mut node = StmtNode::new(Stmt::Import {
                            raw: path.clone(),
                            module: path,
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

    fn parse_type(&mut self) -> Type {
        if matches!(self.peek(), Tok::Amp) {
            self.advance();
        }
        if let Tok::Ident(name) = self.peek().clone() {
            self.advance();
            match name.as_str() {
                "i64" | "i32" | "isize" | "usize" | "u32" | "u64" => Type::Int,
                "f64" | "f32" => Type::Float,
                "bool" => Type::Bool,
                "String" | "str" => Type::String,
                "Vec" => {
                    if matches!(self.peek(), Tok::Lt) {
                        self.advance();
                        let inner = self.parse_type();
                        let _ = self.expect(&Tok::Gt);
                        Type::Array(Box::new(inner))
                    } else {
                        Type::Array(Box::new(Type::Unknown))
                    }
                }
                "HashMap" => {
                    if matches!(self.peek(), Tok::Lt) {
                        self.advance();
                        let k = self.parse_type();
                        let _ = self.expect(&Tok::Comma);
                        let v = self.parse_type();
                        let _ = self.expect(&Tok::Gt);
                        Type::Map(Box::new(k), Box::new(v))
                    } else {
                        Type::Map(Box::new(Type::Unknown), Box::new(Type::Unknown))
                    }
                }
                _ => Type::Unknown,
            }
        } else {
            Type::Unknown
        }
    }

    fn parse_stmt(&mut self) -> Result<StmtNode, SynaError> {
        match self.peek().clone() {
            Tok::Fn => self.parse_fn(),
            Tok::Let => {
                self.advance();
                let mutable = if matches!(self.peek(), Tok::Mut) {
                    self.advance();
                    true
                } else {
                    false
                };
                let name = self.expect_ident()?;
                let ty = if matches!(self.peek(), Tok::Colon) {
                    self.advance();
                    self.parse_type()
                } else {
                    Type::Unknown
                };
                self.expect(&Tok::Eq)?;
                let value = self.parse_expr()?;
                Ok(StmtNode::new(Stmt::VarDecl {
                    name,
                    ty,
                    value,
                    mutable,
                    is_const: !mutable,
                }))
            }
            Tok::If => self.parse_if(),
            Tok::While => self.parse_while(),
            Tok::For => self.parse_for(),
            Tok::Return => {
                self.advance();
                let val = if matches!(
                    self.peek(),
                    Tok::Semicolon | Tok::Newline | Tok::Comment(_) | Tok::RBrace | Tok::Eof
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
                    let target = match expr {
                        Expr::Ident(n) => AssignTarget::Ident(n),
                        Expr::Index { object, index } => AssignTarget::Index(*object, *index),
                        Expr::Field { object, field } => AssignTarget::Field(*object, field),
                        _ => return Err(SynaError::new("Invalid assignment target in Rust")),
                    };
                    Ok(StmtNode::new(Stmt::Assign { target, op, value }))
                } else if let Expr::MethodCall { object, method, mut args } = expr {
                    if method == "insert" && args.len() == 2 {
                        let key = args.remove(0);
                        let val = args.remove(0);
                        Ok(StmtNode::new(Stmt::Assign {
                            target: AssignTarget::Index(*object, key),
                            op: AssignOp::Set,
                            value: val,
                        }))
                    } else {
                        Ok(StmtNode::new(Stmt::ExprStmt(Expr::MethodCall {
                            object,
                            method,
                            args,
                        })))
                    }
                } else {
                    Ok(StmtNode::new(Stmt::ExprStmt(expr)))
                }
            }
        }
    }

    fn parse_fn(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::Fn)?;
        let name = self.expect_ident()?;
        self.expect(&Tok::LParen)?;
        let mut params = Vec::new();
        while !matches!(self.peek(), Tok::RParen | Tok::Eof) {
            let pname = self.expect_ident()?;
            self.expect(&Tok::Colon)?;
            let ty = self.parse_type();
            params.push(Param { name: pname, ty });
            if matches!(self.peek(), Tok::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&Tok::RParen)?;
        let return_type = if matches!(self.peek(), Tok::Arrow) {
            self.advance();
            self.parse_type()
        } else {
            Type::Void
        };
        let (trailing, body) = self.parse_block()?;
        let mut node = StmtNode::new(Stmt::FuncDecl {
            name,
            params,
            return_type,
            body,
        });
        node.trailing_comment = trailing;
        Ok(node)
    }

    fn parse_if(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::If)?;
        let cond = self.parse_expr()?;
        let (trailing, then_body) = self.parse_block()?;
        let mut else_ifs = Vec::new();
        let mut else_body = None;
        while matches!(self.peek(), Tok::Else) {
            self.advance();
            if matches!(self.peek(), Tok::If) {
                self.advance();
                let c = self.parse_expr()?;
                let (_, b) = self.parse_block()?;
                else_ifs.push((c, b));
            } else {
                let (_, b) = self.parse_block()?;
                else_body = Some(b);
                break;
            }
        }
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
        let (trailing, body) = self.parse_block()?;
        let mut node = StmtNode::new(Stmt::While { cond, body });
        node.trailing_comment = trailing;
        Ok(node)
    }

    fn parse_for(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::For)?;
        let var = self.expect_ident()?;
        self.expect(&Tok::In)?;
        // Handle parenthesized range with .rev() / .step_by(s)
        if matches!(self.peek(), Tok::LParen) {
            let save = self.pos;
            self.advance();
            if let Ok(r_start) = self.parse_expr() {
                if matches!(self.peek(), Tok::DotDot | Tok::DotDotEq) {
                    let inclusive = matches!(self.advance().tok, Tok::DotDotEq);
                    let r_end = self.parse_expr()?;
                    self.expect(&Tok::RParen)?;
                    let mut is_rev = false;
                    let mut step_val: Option<Expr> = None;
                    while matches!(self.peek(), Tok::Dot) {
                        self.advance();
                        let method = self.expect_ident()?;
                        let args = self.parse_args()?;
                        if method == "rev" {
                            is_rev = true;
                        } else if method == "step_by" {
                            if let Some(s) = args.into_iter().next() {
                                step_val = Some(s);
                            }
                        }
                    }
                    let (start, end, step, inc) = if is_rev {
                        let neg_step = match step_val {
                            Some(Expr::IntLit(n)) => Expr::Unary {
                                op: UnaryOp::Neg,
                                expr: Box::new(Expr::IntLit(n)),
                            },
                            _ => Expr::Unary {
                                op: UnaryOp::Neg,
                                expr: Box::new(Expr::IntLit(1)),
                            },
                        };
                        (r_end, r_start, Some(neg_step), inclusive)
                    } else {
                        (r_start, r_end, step_val, inclusive)
                    };
                    let (trailing, body) = self.parse_block()?;
                    let mut node = StmtNode::new(Stmt::ForRange {
                        var,
                        start,
                        end,
                        step,
                        inclusive: inc,
                        body,
                    });
                    node.trailing_comment = trailing;
                    return Ok(node);
                }
            }
            self.pos = save;
        }
        let start = self.parse_expr()?;
        if matches!(self.peek(), Tok::DotDot | Tok::DotDotEq) {
            let inclusive = matches!(self.advance().tok, Tok::DotDotEq);
            let end = self.parse_expr()?;
            let (trailing, body) = self.parse_block()?;
            let mut node = StmtNode::new(Stmt::ForRange {
                var,
                start,
                end,
                step: None,
                inclusive,
                body,
            });
            node.trailing_comment = trailing;
            Ok(node)
        } else {
            let (trailing, body) = self.parse_block()?;
            let mut node = StmtNode::new(Stmt::ForEach {
                var,
                iter: start,
                body,
            });
            node.trailing_comment = trailing;
            Ok(node)
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, SynaError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, SynaError> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Tok::OrOr) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary {
                op: BinOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, SynaError> {
        let mut left = self.parse_cmp()?;
        while matches!(self.peek(), Tok::AndAnd) {
            self.advance();
            let right = self.parse_cmp()?;
            left = Expr::Binary {
                op: BinOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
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
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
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
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, SynaError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, SynaError> {
        match self.peek() {
            Tok::Minus => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(expr),
                })
            }
            Tok::Bang => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Not,
                    expr: Box::new(expr),
                })
            }
            Tok::Amp => {
                self.advance();
                if matches!(self.peek(), Tok::Mut) {
                    self.advance();
                }
                self.parse_unary()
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
                    expr = Expr::Index {
                        object: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                Tok::Dot => {
                    self.advance();
                    let field = self.expect_ident()?;
                    if matches!(field.as_str(), "clone" | "unwrap" | "cloned" | "iter")
                        && matches!(self.peek(), Tok::LParen)
                    {
                        let _ = self.parse_args()?;
                        continue;
                    }
                    expr = Expr::Field {
                        object: Box::new(expr),
                        field,
                    };
                }
                Tok::As => {
                    self.advance();
                    let _ty = self.parse_type();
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
            Spanned { tok: Tok::True, .. } => Ok(Expr::BoolLit(true)),
            Spanned { tok: Tok::False, .. } => Ok(Expr::BoolLit(false)),
            Spanned { tok: Tok::Ident(s), .. } => {
                // Handle macros: println!, vec!, format!
                if matches!(self.peek(), Tok::Bang) {
                    self.advance();
                    if s == "println" {
                        let args = self.parse_args()?;
                        return Ok(parse_println_args(args));
                    }
                    if s == "vec" {
                        self.expect(&Tok::LBracket)?;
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
                        return Ok(Expr::ArrayLit(items));
                    }
                    if s == "format" {
                        let mut args = self.parse_args()?;
                        if args.is_empty() {
                            return Ok(Expr::StringLit(String::new()));
                        }
                        if args.len() == 1 {
                            return Ok(args.remove(0));
                        }
                        // Strip format template, concat remaining args
                        args.remove(0);
                        let mut iter = args.into_iter();
                        let mut acc = iter.next().unwrap();
                        for a in iter {
                            acc = Expr::Binary {
                                op: BinOp::Concat,
                                left: Box::new(acc),
                                right: Box::new(a),
                            };
                        }
                        return Ok(acc);
                    }
                }
                // Handle paths: String::from("..."), HashMap::from([...]), Vec::<T>::new(), HashMap::<K, V>::new()
                if matches!(self.peek(), Tok::ColonColon) {
                    self.advance();
                    // Handle turbofish `::<...>::new()`
                    if matches!(self.peek(), Tok::Lt) {
                        let mut depth = 1usize;
                        self.advance();
                        while depth > 0 && !matches!(self.peek(), Tok::Eof) {
                            match self.peek() {
                                Tok::Lt => depth += 1,
                                Tok::Gt => depth -= 1,
                                _ => {}
                            }
                            self.advance();
                        }
                        if matches!(self.peek(), Tok::ColonColon) {
                            self.advance();
                        }
                    }
                    let sub = self.expect_ident()?;
                    if s == "Vec" && sub == "new" {
                        let _ = self.parse_args()?;
                        return Ok(Expr::ArrayLit(Vec::new()));
                    }
                    if s == "HashMap" && sub == "new" {
                        let _ = self.parse_args()?;
                        return Ok(Expr::MapLit(Vec::new()));
                    }
                    if s == "String" && sub == "from" {
                        let mut args = self.parse_args()?;
                        return Ok(args.pop().unwrap_or(Expr::StringLit(String::new())));
                    }
                    if s == "HashMap" && sub == "from" {
                        self.expect(&Tok::LParen)?;
                        self.expect(&Tok::LBracket)?;
                        let mut pairs = Vec::new();
                        while !matches!(self.peek(), Tok::RBracket | Tok::Eof) {
                            self.expect(&Tok::LParen)?;
                            let k = self.parse_expr()?;
                            self.expect(&Tok::Comma)?;
                            let v = self.parse_expr()?;
                            self.expect(&Tok::RParen)?;
                            pairs.push((k, v));
                            if matches!(self.peek(), Tok::Comma) {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                        self.expect(&Tok::RBracket)?;
                        self.expect(&Tok::RParen)?;
                        return Ok(Expr::MapLit(pairs));
                    }
                    return Ok(Expr::Ident(format!("{}::{}", s, sub)));
                }
                Ok(Expr::Ident(s))
            }
            Spanned { tok: Tok::LParen, .. } => {
                let inner = self.parse_expr()?;
                self.expect(&Tok::RParen)?;
                Ok(Expr::Grouped(Box::new(inner)))
            }
            other => Err(SynaError::at(
                format!("Unexpected token {:?} in Rust expression", other.tok),
                other.line,
                other.col,
            )),
        }
    }
}

fn parse_println_args(mut args: Vec<Expr>) -> Expr {
    if args.is_empty() {
        return Expr::BuiltinCall {
            builtin: Builtin::Print,
            args: vec![],
        };
    }
    if args.len() == 1 {
        return Expr::BuiltinCall {
            builtin: Builtin::Print,
            args,
        };
    }
    // Format string + args: drop template if it's purely "{}" placeholders separated by spaces
    if let Expr::StringLit(fmt) = &args[0] {
        let stripped = fmt.replace("{}", "").trim().to_string();
        if stripped.is_empty() {
            args.remove(0);
            return Expr::BuiltinCall {
                builtin: Builtin::Print,
                args,
            };
        }
    }
    Expr::BuiltinCall {
        builtin: Builtin::Print,
        args,
    }
}

fn normalize_call(callee: Expr, args: Vec<Expr>) -> Expr {
    match callee {
        Expr::Field { object, field } => match field.as_str() {
            "len" => Expr::BuiltinCall { builtin: Builtin::Len, args: vec![*object] },
            "push" => {
                let mut full = vec![*object];
                full.extend(args);
                Expr::BuiltinCall { builtin: Builtin::Push, args: full }
            }
            "pop" => {
                let mut full = vec![*object];
                full.extend(args);
                Expr::BuiltinCall { builtin: Builtin::Pop, args: full }
            }
            "abs" => Expr::BuiltinCall { builtin: Builtin::Abs, args: vec![*object] },
            "floor" => Expr::BuiltinCall { builtin: Builtin::Floor, args: vec![*object] },
            "ceil" => Expr::BuiltinCall { builtin: Builtin::Ceil, args: vec![*object] },
            "sqrt" => Expr::BuiltinCall { builtin: Builtin::Sqrt, args: vec![*object] },
            "min" => {
                let mut full = vec![*object];
                full.extend(args);
                Expr::BuiltinCall { builtin: Builtin::Min, args: full }
            }
            "max" => {
                let mut full = vec![*object];
                full.extend(args);
                Expr::BuiltinCall { builtin: Builtin::Max, args: full }
            }
            "to_string" => Expr::BuiltinCall { builtin: Builtin::ToString, args: vec![*object] },
            "to_uppercase" => Expr::BuiltinCall { builtin: Builtin::Upper, args: vec![*object] },
            "to_lowercase" => Expr::BuiltinCall { builtin: Builtin::Lower, args: vec![*object] },
            "contains" => {
                let mut full = vec![*object];
                full.extend(args);
                Expr::BuiltinCall { builtin: Builtin::Contains, args: full }
            }
            _ => Expr::MethodCall { object, method: field, args },
        },
        Expr::Ident(name) => Expr::Call { callee: name, args },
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
