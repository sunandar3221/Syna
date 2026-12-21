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
    Let,
    Const,
    Var,
    Function,
    If,
    Else,
    While,
    For,
    Of,
    Return,
    Break,
    Continue,
    True,
    False,
    Null,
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
    PlusPlus,
    MinusMinus,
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
    StarStar,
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
                '"' | '\'' | '`' => {
                    let s = self.read_string(ch)?;
                    out.push(Spanned { tok: Tok::Str(s), line, col });
                }
                '0'..='9' => {
                    let tok = self.read_number();
                    out.push(Spanned { tok, line, col });
                }
                'a'..='z' | 'A'..='Z' | '_' | '$' => {
                    let id = self.read_ident();
                    let tok = match id.as_str() {
                        "let" => Tok::Let,
                        "const" => Tok::Const,
                        "var" => Tok::Var,
                        "function" => Tok::Function,
                        "if" => Tok::If,
                        "else" => Tok::Else,
                        "while" => Tok::While,
                        "for" => Tok::For,
                        "of" => Tok::Of,
                        "return" => Tok::Return,
                        "break" => Tok::Break,
                        "continue" => Tok::Continue,
                        "true" => Tok::True,
                        "false" => Tok::False,
                        "null" | "undefined" => Tok::Null,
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
                    if self.peek() == Some('+') { self.advance(); out.push(Spanned { tok: Tok::PlusPlus, line, col }); }
                    else if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::PlusEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Plus, line, col }); }
                }
                '-' => {
                    self.advance();
                    if self.peek() == Some('-') { self.advance(); out.push(Spanned { tok: Tok::MinusMinus, line, col }); }
                    else if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::MinusEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Minus, line, col }); }
                }
                '*' => {
                    self.advance();
                    if self.peek() == Some('*') { self.advance(); out.push(Spanned { tok: Tok::StarStar, line, col }); }
                    else if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::StarEq, line, col }); }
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
                    if self.peek() == Some('=') {
                        self.advance();
                        if self.peek() == Some('=') {
                            self.advance();
                        }
                        out.push(Spanned { tok: Tok::EqEq, line, col });
                    } else {
                        out.push(Spanned { tok: Tok::Eq, line, col });
                    }
                }
                '!' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        if self.peek() == Some('=') {
                            self.advance();
                        }
                        out.push(Spanned { tok: Tok::Neq, line, col });
                    } else {
                        out.push(Spanned { tok: Tok::Bang, line, col });
                    }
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
                '&' if self.peek_at(1) == Some('&') => {
                    self.advance();
                    self.advance();
                    out.push(Spanned { tok: Tok::AndAnd, line, col });
                }
                '|' if self.peek_at(1) == Some('|') => {
                    self.advance();
                    self.advance();
                    out.push(Spanned { tok: Tok::OrOr, line, col });
                }
                other => {
                    return Err(SynaError::at(
                        format!("Unexpected character '{}' in JavaScript", other),
                        line,
                        col,
                    ));
                }
            }
        }
        out.push(Spanned { tok: Tok::Eof, line: self.line, col: self.col });
        Ok(out)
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
        Err(SynaError::at("Unterminated string literal in JavaScript", line, col))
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
            if c.is_ascii_alphanumeric() || c == '_' || c == '$' {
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
            Tok::Let | Tok::Const | Tok::Var => {
                let is_const = matches!(self.advance().tok, Tok::Const);
                let name = self.expect_ident()?;
                let value = if matches!(self.peek(), Tok::Eq) {
                    self.advance();
                    self.parse_expr()?
                } else {
                    Expr::NullLit
                };
                if let Expr::Call { callee, args } = &value {
                    if callee == "require" {
                        if let Some(Expr::StringLit(pkg)) = args.first() {
                            return Ok(StmtNode::new(Stmt::Import {
                                module: pkg.clone(),
                                alias: Some(name),
                                raw: format!("require(\"{}\")", pkg),
                            }));
                        }
                    }
                }
                Ok(StmtNode::new(Stmt::VarDecl {
                    name,
                    ty: Type::Unknown,
                    value,
                    mutable: !is_const,
                    is_const,
                }))
            }
            Tok::Function => self.parse_func_decl(),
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
                if matches!(self.peek(), Tok::PlusPlus) {
                    self.advance();
                    if let Expr::Ident(n) = expr {
                        return Ok(StmtNode::new(Stmt::Assign {
                            target: AssignTarget::Ident(n),
                            op: AssignOp::AddSet,
                            value: Expr::IntLit(1),
                        }));
                    }
                }
                if matches!(self.peek(), Tok::MinusMinus) {
                    self.advance();
                    if let Expr::Ident(n) = expr {
                        return Ok(StmtNode::new(Stmt::Assign {
                            target: AssignTarget::Ident(n),
                            op: AssignOp::SubSet,
                            value: Expr::IntLit(1),
                        }));
                    }
                }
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
                        _ => return Err(SynaError::new("Invalid assignment target in JavaScript")),
                    };
                    Ok(StmtNode::new(Stmt::Assign { target, op, value }))
                } else {
                    Ok(StmtNode::new(Stmt::ExprStmt(expr)))
                }
            }
        }
    }

    fn parse_func_decl(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::Function)?;
        let name = self.expect_ident()?;
        self.expect(&Tok::LParen)?;
        let mut params = Vec::new();
        while !matches!(self.peek(), Tok::RParen | Tok::Eof) {
            let pname = self.expect_ident()?;
            params.push(Param {
                name: pname,
                ty: Type::Unknown,
            });
            if matches!(self.peek(), Tok::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&Tok::RParen)?;
        let (trailing, body) = self.parse_block()?;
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
        self.expect(&Tok::LParen)?;
        let cond = self.parse_expr()?;
        self.expect(&Tok::RParen)?;
        let (trailing, then_body) = self.parse_block()?;
        let mut else_ifs = Vec::new();
        let mut else_body = None;
        while matches!(self.peek(), Tok::Else) {
            self.advance();
            if matches!(self.peek(), Tok::If) {
                self.advance();
                self.expect(&Tok::LParen)?;
                let c = self.parse_expr()?;
                self.expect(&Tok::RParen)?;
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
        self.expect(&Tok::LParen)?;
        let cond = self.parse_expr()?;
        self.expect(&Tok::RParen)?;
        let (trailing, body) = self.parse_block()?;
        let mut node = StmtNode::new(Stmt::While { cond, body });
        node.trailing_comment = trailing;
        Ok(node)
    }

    fn parse_for(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::For)?;
        self.expect(&Tok::LParen)?;
        if matches!(self.peek(), Tok::Let | Tok::Const | Tok::Var) {
            self.advance();
        }
        let var = self.expect_ident()?;
        if matches!(self.peek(), Tok::Of) {
            // for (const x of arr)
            self.advance();
            let iter = self.parse_expr()?;
            self.expect(&Tok::RParen)?;
            let (trailing, body) = self.parse_block()?;
            let mut node = StmtNode::new(Stmt::ForEach { var, iter, body });
            node.trailing_comment = trailing;
            return Ok(node);
        }
        // C-style for (let i = start; i < end; i += step)
        self.expect(&Tok::Eq)?;
        let start = self.parse_expr()?;
        self.expect(&Tok::Semicolon)?;
        let cond = self.parse_expr()?;
        let (end, inclusive) = match cond {
            Expr::Binary { op: BinOp::Lt, right, .. } => (*right, false),
            Expr::Binary { op: BinOp::Lte, right, .. } => (*right, true),
            Expr::Binary { op: BinOp::Gt, right, .. } => (*right, false),
            Expr::Binary { op: BinOp::Gte, right, .. } => (*right, true),
            other => (other, false),
        };
        self.expect(&Tok::Semicolon)?;
        let _step_var = self.expect_ident()?;
        let step = match self.peek() {
            Tok::PlusPlus => {
                self.advance();
                None
            }
            Tok::MinusMinus => {
                self.advance();
                Some(Expr::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(Expr::IntLit(1)),
                })
            }
            Tok::PlusEq => {
                self.advance();
                Some(self.parse_expr()?)
            }
            Tok::MinusEq => {
                self.advance();
                Some(Expr::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(self.parse_expr()?),
                })
            }
            _ => None,
        };
        self.expect(&Tok::RParen)?;
        let (trailing, body) = self.parse_block()?;
        let mut node = StmtNode::new(Stmt::ForRange {
            var,
            start,
            end,
            step,
            inclusive,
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
            _ => self.parse_pow(),
        }
    }

    fn parse_pow(&mut self) -> Result<Expr, SynaError> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Tok::StarStar) {
            self.advance();
            let exp = self.parse_unary()?;
            Ok(Expr::Binary {
                op: BinOp::Pow,
                left: Box::new(base),
                right: Box::new(exp),
            })
        } else {
            Ok(base)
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
                    if field == "length" && !matches!(self.peek(), Tok::LParen) {
                        expr = Expr::BuiltinCall {
                            builtin: Builtin::Len,
                            args: vec![expr],
                        };
                    } else {
                        expr = Expr::Field {
                            object: Box::new(expr),
                            field,
                        };
                    }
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
                    let key = match self.peek().clone() {
                        Tok::Ident(s) => {
                            self.advance();
                            Expr::StringLit(s)
                        }
                        _ => self.parse_expr()?,
                    };
                    self.expect(&Tok::Colon)?;
                    let v = self.parse_expr()?;
                    pairs.push((key, v));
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
                format!("Unexpected token {:?} in JavaScript expression", other.tok),
                other.line,
                other.col,
            )),
        }
    }
}

fn normalize_call(callee: Expr, args: Vec<Expr>) -> Expr {
    match callee {
        Expr::Ident(name) => match name.as_str() {
            "String" => Expr::BuiltinCall { builtin: Builtin::ToString, args },
            "Number" => Expr::BuiltinCall { builtin: Builtin::ToFloat, args },
            _ => Expr::Call { callee: name, args },
        },
        Expr::Field { object, field } => {
            if let Expr::Ident(obj_name) = &*object {
                if obj_name == "console" && field == "log" {
                    return Expr::BuiltinCall { builtin: Builtin::Print, args };
                }
                if obj_name == "Math" {
                    let builtin = match field.as_str() {
                        "abs" => Some(Builtin::Abs),
                        "floor" => Some(Builtin::Floor),
                        "ceil" => Some(Builtin::Ceil),
                        "sqrt" => Some(Builtin::Sqrt),
                        "min" => Some(Builtin::Min),
                        "max" => Some(Builtin::Max),
                        _ => None,
                    };
                    if let Some(b) = builtin {
                        return Expr::BuiltinCall { builtin: b, args };
                    }
                }
            }
            match field.as_str() {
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
                "toUpperCase" => Expr::BuiltinCall { builtin: Builtin::Upper, args: vec![*object] },
                "toLowerCase" => Expr::BuiltinCall { builtin: Builtin::Lower, args: vec![*object] },
                "includes" => {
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
