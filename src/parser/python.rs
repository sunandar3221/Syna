use crate::error::SynaError;
use crate::ir::*;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Int(i64),
    Float(f64),
    Str(String),
    FStr(String),
    Comment(Comment),
    Newline,
    Indent,
    Dedent,
    // Keywords
    Def,
    If,
    Elif,
    Else,
    While,
    For,
    In,
    Return,
    Break,
    Continue,
    Pass,
    Import,
    From,
    And,
    Or,
    Not,
    True,
    False,
    NoneLit,
    // Punctuation & ops
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Dot,
    Arrow,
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
    StarStar,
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
    indent_stack: Vec<usize>,
    at_line_start: bool,
    paren_depth: usize,
}

impl Lexer {
    fn new(src: &str) -> Self {
        Self {
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            indent_stack: vec![0],
            at_line_start: true,
            paren_depth: 0,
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
            if self.at_line_start && self.paren_depth == 0 {
                let line = self.line;
                let mut indent = 0usize;
                let mut save = self.pos;
                while let Some(&c) = self.chars.get(save) {
                    if c == ' ' {
                        indent += 1;
                        save += 1;
                    } else if c == '\t' {
                        indent += 4;
                        save += 1;
                    } else {
                        break;
                    }
                }
                if let Some(&next) = self.chars.get(save) {
                    if next == '\n' {
                        self.pos = save;
                        self.advance();
                        out.push(Spanned {
                            tok: Tok::Newline,
                            line,
                            col: 1,
                        });
                        continue;
                    }
                    if next == '\r' {
                        self.pos = save + 1;
                        continue;
                    }
                    if next == '#' {
                        // Emit Dedent tokens if the comment line is less indented than current block
                        let mut did_dedent = false;
                        while indent < *self.indent_stack.last().unwrap_or(&0) {
                            self.indent_stack.pop();
                            out.push(Spanned {
                                tok: Tok::Dedent,
                                line,
                                col: indent + 1,
                            });
                            did_dedent = true;
                        }
                        // Comment line: emit comment without pushing a new Indent level
                        self.pos = save;
                        self.col = indent + 1;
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
                            col: indent + 1,
                        });
                        if did_dedent {
                            self.at_line_start = true;
                        }
                        continue;
                    }
                    // Consume leading whitespace and adjust indent stack
                    while self.pos < save {
                        self.advance();
                    }
                    let top = *self.indent_stack.last().unwrap_or(&0);
                    if indent > top {
                        self.indent_stack.push(indent);
                        out.push(Spanned {
                            tok: Tok::Indent,
                            line,
                            col: indent + 1,
                        });
                    } else {
                        while indent < *self.indent_stack.last().unwrap_or(&0) {
                            self.indent_stack.pop();
                            out.push(Spanned {
                                tok: Tok::Dedent,
                                line,
                                col: indent + 1,
                            });
                        }
                    }
                    self.at_line_start = false;
                } else {
                    break;
                }
            }

            let line = self.line;
            let col = self.col;
            match self.peek() {
                None => break,
                Some(' ') | Some('\t') | Some('\r') => {
                    self.advance();
                }
                Some('\n') => {
                    self.advance();
                    if self.paren_depth == 0 {
                        out.push(Spanned {
                            tok: Tok::Newline,
                            line,
                            col,
                        });
                        self.at_line_start = true;
                    }
                }
                Some('#') => {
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
                Some('f') if matches!(self.peek_at(1), Some('"') | Some('\'')) => {
                    self.advance();
                    let q = self.peek().unwrap();
                    let s = self.read_string(q)?;
                    out.push(Spanned {
                        tok: Tok::FStr(s),
                        line,
                        col,
                    });
                }
                Some('"') | Some('\'') => {
                    let q = self.peek().unwrap();
                    let s = self.read_string(q)?;
                    out.push(Spanned {
                        tok: Tok::Str(s),
                        line,
                        col,
                    });
                }
                Some('0'..='9') => {
                    let tok = self.read_number();
                    out.push(Spanned { tok, line, col });
                }
                Some('a'..='z' | 'A'..='Z' | '_') => {
                    let id = self.read_ident();
                    let tok = match id.as_str() {
                        "def" => Tok::Def,
                        "if" => Tok::If,
                        "elif" => Tok::Elif,
                        "else" => Tok::Else,
                        "while" => Tok::While,
                        "for" => Tok::For,
                        "in" => Tok::In,
                        "return" => Tok::Return,
                        "break" => Tok::Break,
                        "continue" => Tok::Continue,
                        "pass" => Tok::Pass,
                        "import" => Tok::Import,
                        "from" => Tok::From,
                        "and" => Tok::And,
                        "or" => Tok::Or,
                        "not" => Tok::Not,
                        "True" => Tok::True,
                        "False" => Tok::False,
                        "None" => Tok::NoneLit,
                        _ => Tok::Ident(id),
                    };
                    out.push(Spanned { tok, line, col });
                }
                Some('(') => { self.advance(); self.paren_depth += 1; out.push(Spanned { tok: Tok::LParen, line, col }); }
                Some(')') => { self.advance(); self.paren_depth = self.paren_depth.saturating_sub(1); out.push(Spanned { tok: Tok::RParen, line, col }); }
                Some('[') => { self.advance(); self.paren_depth += 1; out.push(Spanned { tok: Tok::LBracket, line, col }); }
                Some(']') => { self.advance(); self.paren_depth = self.paren_depth.saturating_sub(1); out.push(Spanned { tok: Tok::RBracket, line, col }); }
                Some('{') => { self.advance(); self.paren_depth += 1; out.push(Spanned { tok: Tok::LBrace, line, col }); }
                Some('}') => { self.advance(); self.paren_depth = self.paren_depth.saturating_sub(1); out.push(Spanned { tok: Tok::RBrace, line, col }); }
                Some(',') => { self.advance(); out.push(Spanned { tok: Tok::Comma, line, col }); }
                Some(':') => { self.advance(); out.push(Spanned { tok: Tok::Colon, line, col }); }
                Some('.') => { self.advance(); out.push(Spanned { tok: Tok::Dot, line, col }); }
                Some('+') => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::PlusEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Plus, line, col }); }
                }
                Some('-') => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::MinusEq, line, col }); }
                    else if self.peek() == Some('>') { self.advance(); out.push(Spanned { tok: Tok::Arrow, line, col }); }
                    else { out.push(Spanned { tok: Tok::Minus, line, col }); }
                }
                Some('*') => {
                    self.advance();
                    if self.peek() == Some('*') { self.advance(); out.push(Spanned { tok: Tok::StarStar, line, col }); }
                    else if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::StarEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Star, line, col }); }
                }
                Some('/') => {
                    self.advance();
                    if self.peek() == Some('/') { self.advance(); out.push(Spanned { tok: Tok::SlashSlash, line, col }); }
                    else if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::SlashEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Slash, line, col }); }
                }
                Some('%') => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::PercentEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Percent, line, col }); }
                }
                Some('=') => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::EqEq, line, col }); }
                    else { out.push(Spanned { tok: Tok::Eq, line, col }); }
                }
                Some('!') => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::Neq, line, col }); }
                    else { return Err(SynaError::at("Unexpected '!' in Python", line, col)); }
                }
                Some('<') => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::Lte, line, col }); }
                    else { out.push(Spanned { tok: Tok::Lt, line, col }); }
                }
                Some('>') => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Spanned { tok: Tok::Gte, line, col }); }
                    else { out.push(Spanned { tok: Tok::Gt, line, col }); }
                }
                Some(other) => {
                    return Err(SynaError::at(
                        format!("Unexpected character '{}' in Python", other),
                        line,
                        col,
                    ));
                }
            }
            let _ = ch;
        }
        while self.indent_stack.len() > 1 {
            self.indent_stack.pop();
            out.push(Spanned {
                tok: Tok::Dedent,
                line: self.line,
                col: self.col,
            });
        }
        out.push(Spanned {
            tok: Tok::Eof,
            line: self.line,
            col: self.col,
        });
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
        Err(SynaError::at("Unterminated string literal in Python", line, col))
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
    declared: std::collections::HashSet<String>,
}

impl Parser {
    fn new(tokens: Vec<Spanned>) -> Self {
        Self {
            tokens,
            pos: 0,
            declared: std::collections::HashSet::new(),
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
        let items = self.parse_block(false)?;
        Ok(Program {
            items,
            has_explicit_main: false,
            warnings: Vec::new(),
            imported_libs: Vec::new(),
        })
    }

    fn parse_block(&mut self, stop_on_dedent: bool) -> Result<Vec<StmtNode>, SynaError> {
        let mut stmts = Vec::new();
        let mut pending_comments: Vec<Comment> = Vec::new();
        let mut blank_count = 0usize;

        while !matches!(self.peek(), Tok::Eof) {
            if stop_on_dedent && matches!(self.peek(), Tok::Dedent) {
                self.advance();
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
                Tok::Import | Tok::From => {
                    let is_from = matches!(self.advance().tok, Tok::From);
                    let module = if let Tok::Ident(m) = self.peek().clone() {
                        self.advance();
                        let mut full = m;
                        while matches!(self.peek(), Tok::Dot) {
                            self.advance();
                            if let Tok::Ident(sub) = self.peek().clone() {
                                self.advance();
                                full.push('.');
                                full.push_str(&sub);
                            } else {
                                break;
                            }
                        }
                        full
                    } else {
                        String::new()
                    };
                    let mut alias: Option<String> = None;
                    if is_from {
                        // Consume `import ...` part
                        while !matches!(self.peek(), Tok::Newline | Tok::Comment(_) | Tok::Eof) {
                            self.advance();
                        }
                    } else if matches!(self.peek(), Tok::Ident(s) if s == "as") {
                        self.advance();
                        if let Tok::Ident(a) = self.peek().clone() {
                            self.advance();
                            alias = Some(a);
                        }
                    } else {
                        while !matches!(self.peek(), Tok::Newline | Tok::Comment(_) | Tok::Eof) {
                            self.advance();
                        }
                    }
                    let trailing = self.consume_line_end();
                    if !module.is_empty() && !crate::libs::is_natively_handled_import(&module) {
                        let mut node = StmtNode::new(Stmt::Import {
                            raw: module.clone(),
                            module,
                            alias,
                        });
                        if !pending_comments.is_empty() {
                            node.leading_comments = std::mem::take(&mut pending_comments);
                        }
                        node.trailing_comment = trailing;
                        stmts.push(node);
                    }
                }
                Tok::Pass => {
                    self.advance();
                    self.consume_line_end();
                }
                Tok::Dedent => {
                    self.advance();
                }
                Tok::Def => {
                    blank_count = 0;
                    let mut node = self.parse_def()?;
                    if !pending_comments.is_empty() {
                        node.leading_comments = std::mem::take(&mut pending_comments);
                    }
                    stmts.push(node);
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
                    if is_py_main_guard(&node.stmt) {
                        for c in node.leading_comments {
                            stmts.push(StmtNode::comment_only(c));
                        }
                        if let Stmt::If { then_body, .. } = node.stmt {
                            stmts.extend(then_body);
                        }
                    } else {
                        stmts.push(node);
                    }
                }
            }
        }

        for c in pending_comments {
            stmts.push(StmtNode::comment_only(c));
        }

        Ok(stmts)
    }

    fn parse_suite(&mut self) -> Result<(Option<Comment>, Vec<StmtNode>), SynaError> {
        let trailing = self.consume_line_end();
        if matches!(self.peek(), Tok::Indent) {
            self.advance();
            let body = self.parse_block(true)?;
            Ok((trailing, body))
        } else {
            let single = self.parse_stmt()?;
            Ok((trailing, vec![single]))
        }
    }

    fn parse_type_hint(&mut self) -> Type {
        if let Tok::Ident(name) = self.peek().clone() {
            self.advance();
            if matches!(self.peek(), Tok::LBracket) {
                self.advance();
                let inner = self.parse_type_hint();
                if matches!(self.peek(), Tok::Comma) {
                    self.advance();
                    let val = self.parse_type_hint();
                    let _ = self.expect(&Tok::RBracket);
                    return Type::Map(Box::new(inner), Box::new(val));
                }
                let _ = self.expect(&Tok::RBracket);
                return Type::Array(Box::new(inner));
            }
            match name.as_str() {
                "int" => Type::Int,
                "float" => Type::Float,
                "bool" => Type::Bool,
                "str" => Type::String,
                "None" => Type::Void,
                "list" => Type::Array(Box::new(Type::Unknown)),
                "dict" => Type::Map(Box::new(Type::Unknown), Box::new(Type::Unknown)),
                _ => Type::Unknown,
            }
        } else if matches!(self.peek(), Tok::NoneLit) {
            self.advance();
            Type::Void
        } else {
            Type::Unknown
        }
    }

    fn parse_stmt(&mut self) -> Result<StmtNode, SynaError> {
        match self.peek().clone() {
            Tok::Def => self.parse_def(),
            Tok::If => self.parse_if(),
            Tok::While => self.parse_while(),
            Tok::For => self.parse_for(),
            Tok::Return => {
                self.advance();
                let val = if matches!(self.peek(), Tok::Newline | Tok::Comment(_) | Tok::Eof) {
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
                // Annotated assignment: x: int = 5
                if matches!(self.peek(), Tok::Colon) {
                    if let Expr::Ident(name) = expr {
                        self.advance();
                        let ty = self.parse_type_hint();
                        self.expect(&Tok::Eq)?;
                        let value = self.parse_expr()?;
                        self.declared.insert(name.clone());
                        return Ok(StmtNode::new(Stmt::VarDecl {
                            name,
                            ty,
                            value,
                            mutable: false,
                            is_const: false,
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
                        _ => return Err(SynaError::new("Invalid assignment target in Python")),
                    };
                    Ok(StmtNode::new(Stmt::Assign { target, op, value }))
                } else {
                    Ok(StmtNode::new(Stmt::ExprStmt(expr)))
                }
            }
        }
    }

    fn parse_def(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::Def)?;
        let name = self.expect_ident()?;
        self.expect(&Tok::LParen)?;
        let mut params = Vec::new();
        while !matches!(self.peek(), Tok::RParen | Tok::Eof) {
            let pname = self.expect_ident()?;
            let ty = if matches!(self.peek(), Tok::Colon) {
                self.advance();
                self.parse_type_hint()
            } else {
                Type::Unknown
            };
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
            self.parse_type_hint()
        } else {
            Type::Unknown
        };
        self.expect(&Tok::Colon)?;
        let saved_declared = self.declared.clone();
        for p in &params {
            self.declared.insert(p.name.clone());
        }
        let (trailing, body) = self.parse_suite()?;
        self.declared = saved_declared;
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
        self.expect(&Tok::Colon)?;
        let (trailing, then_body) = self.parse_suite()?;
        let mut else_ifs = Vec::new();
        while matches!(self.peek(), Tok::Elif) {
            self.advance();
            let c = self.parse_expr()?;
            self.expect(&Tok::Colon)?;
            let (_, b) = self.parse_suite()?;
            else_ifs.push((c, b));
        }
        let else_body = if matches!(self.peek(), Tok::Else) {
            self.advance();
            self.expect(&Tok::Colon)?;
            let (_, b) = self.parse_suite()?;
            Some(b)
        } else {
            None
        };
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
        self.expect(&Tok::Colon)?;
        let (trailing, body) = self.parse_suite()?;
        let mut node = StmtNode::new(Stmt::While { cond, body });
        node.trailing_comment = trailing;
        Ok(node)
    }

    fn parse_for(&mut self) -> Result<StmtNode, SynaError> {
        self.expect(&Tok::For)?;
        let var = self.expect_ident()?;
        self.expect(&Tok::In)?;
        let iter = self.parse_expr()?;
        self.expect(&Tok::Colon)?;
        self.declared.insert(var.clone());
        let (trailing, body) = self.parse_suite()?;
        if let Expr::Call { callee, mut args } = iter {
            if callee == "range" {
                let (start, end, step) = match args.len() {
                    1 => (Expr::IntLit(0), args.remove(0), None),
                    2 => {
                        let s = args.remove(0);
                        let e = args.remove(0);
                        (s, e, None)
                    }
                    3 => {
                        let s = args.remove(0);
                        let e = args.remove(0);
                        let st = args.remove(0);
                        (s, e, Some(st))
                    }
                    _ => return Err(SynaError::new("range() expects 1, 2, or 3 arguments")),
                };
                let mut node = StmtNode::new(Stmt::ForRange {
                    var,
                    start,
                    end,
                    step,
                    inclusive: false,
                    body,
                });
                node.trailing_comment = trailing;
                return Ok(node);
            }
            let mut node = StmtNode::new(Stmt::ForEach {
                var,
                iter: Expr::Call { callee, args },
                body,
            });
            node.trailing_comment = trailing;
            return Ok(node);
        }
        let mut node = StmtNode::new(Stmt::ForEach { var, iter, body });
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
        while matches!(self.peek(), Tok::And) {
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
                Tok::In => {
                    self.advance();
                    let right = self.parse_add()?;
                    left = Expr::BuiltinCall {
                        builtin: Builtin::Contains,
                        args: vec![right, left],
                    };
                    continue;
                }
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
                Tok::SlashSlash => BinOp::FloorDiv,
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
            Tok::Not => {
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
                    expr = Expr::Field {
                        object: Box::new(expr),
                        field,
                    };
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
            Spanned { tok: Tok::FStr(s), .. } => desugar_fstring(&s),
            Spanned { tok: Tok::True, .. } => Ok(Expr::BoolLit(true)),
            Spanned { tok: Tok::False, .. } => Ok(Expr::BoolLit(false)),
            Spanned { tok: Tok::NoneLit, .. } => Ok(Expr::NullLit),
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
                format!("Unexpected token {:?} in Python expression", other.tok),
                other.line,
                other.col,
            )),
        }
    }
}

fn desugar_fstring(raw: &str) -> Result<Expr, SynaError> {
    let mut parts: Vec<Expr> = Vec::new();
    let mut buf = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' {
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
        } else {
            buf.push(c);
        }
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
            "print" => Expr::BuiltinCall { builtin: Builtin::Print, args },
            "len" => Expr::BuiltinCall { builtin: Builtin::Len, args },
            "abs" => Expr::BuiltinCall { builtin: Builtin::Abs, args },
            "min" => Expr::BuiltinCall { builtin: Builtin::Min, args },
            "max" => Expr::BuiltinCall { builtin: Builtin::Max, args },
            "str" => Expr::BuiltinCall { builtin: Builtin::ToString, args },
            "int" => Expr::BuiltinCall { builtin: Builtin::ToInt, args },
            "float" => Expr::BuiltinCall { builtin: Builtin::ToFloat, args },
            _ => Expr::Call { callee: name, args },
        },
        Expr::Field { object, field } => {
            if let Expr::Ident(mod_name) = &*object {
                if mod_name == "math" {
                    let builtin = match field.as_str() {
                        "floor" => Some(Builtin::Floor),
                        "ceil" => Some(Builtin::Ceil),
                        "sqrt" => Some(Builtin::Sqrt),
                        _ => None,
                    };
                    if let Some(b) = builtin {
                        return Expr::BuiltinCall { builtin: b, args };
                    }
                }
            }
            match field.as_str() {
                "append" => {
                    let mut full = vec![*object];
                    full.extend(args);
                    Expr::BuiltinCall { builtin: Builtin::Push, args: full }
                }
                "pop" => {
                    let mut full = vec![*object];
                    full.extend(args);
                    Expr::BuiltinCall { builtin: Builtin::Pop, args: full }
                }
                "upper" => Expr::BuiltinCall { builtin: Builtin::Upper, args: vec![*object] },
                "lower" => Expr::BuiltinCall { builtin: Builtin::Lower, args: vec![*object] },
                _ => Expr::MethodCall { object, method: field, args },
            }
        }
        _ => Expr::Call {
            callee: String::from("_call"),
            args,
        },
    }
}

fn is_py_main_guard(stmt: &Stmt) -> bool {
    if let Stmt::If {
        cond: Expr::Binary { op: BinOp::Eq, left, right },
        else_ifs,
        else_body,
        ..
    } = stmt
    {
        if !else_ifs.is_empty() || else_body.is_some() {
            return false;
        }
        return matches!(
            (left.as_ref(), right.as_ref()),
            (Expr::Ident(a), Expr::StringLit(b)) if a == "__name__" && b == "__main__"
        ) || matches!(
            (left.as_ref(), right.as_ref()),
            (Expr::StringLit(a), Expr::Ident(b)) if a == "__main__" && b == "__name__"
        );
    }
    false
}

pub fn parse(source: &str) -> Result<Program, SynaError> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}
