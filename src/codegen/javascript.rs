use std::collections::HashSet;

use crate::codegen::{escape_str, format_float};
use crate::ir::*;
use crate::lang::Language;
use crate::libs;

struct Emitter {
    out: String,
    indent: usize,
    imported_libs: HashSet<String>,
}

impl Emitter {
    fn new() -> Self {
        Self {
            out: String::new(),
            indent: 0,
            imported_libs: HashSet::new(),
        }
    }

    fn pad(&mut self) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
    }

    fn emit_comment(&mut self, c: &Comment) {
        match c.kind {
            CommentKind::Line => {
                self.out.push_str("//");
                self.out.push_str(&c.text);
            }
            CommentKind::Block => {
                self.out.push_str("/*");
                self.out.push_str(&c.text);
                self.out.push_str("*/");
            }
        }
    }

    fn emit_trailing(&mut self, trailing: &Option<Comment>) {
        if let Some(c) = trailing {
            self.out.push(' ');
            self.emit_comment(c);
        }
        self.out.push('\n');
    }

    fn emit_block(&mut self, stmts: &[StmtNode]) {
        for node in stmts {
            self.emit_stmt(node);
        }
    }

    fn emit_stmt(&mut self, node: &StmtNode) {
        if matches!(node.stmt, Stmt::BlankLine) {
            self.out.push('\n');
            return;
        }
        for c in &node.leading_comments {
            self.pad();
            self.emit_comment(c);
            self.out.push('\n');
        }
        if !matches!(node.stmt, Stmt::Import { .. }) {
            for lib in libs::collect_stmt_external_libs(&node.stmt, &self.imported_libs) {
                self.pad();
                self.out.push_str("//");
                self.out.push_str(&libs::format_usage_comment(&lib, Language::JavaScript));
                self.out.push('\n');
            }
        }
        match &node.stmt {
            Stmt::Import { module, alias, .. } => {
                let (stmt_opt, comment) =
                    libs::format_import_emission(module, alias.as_deref(), Language::JavaScript);
                self.pad();
                if let Some(stmt) = stmt_opt {
                    self.out.push_str(&stmt);
                    self.out.push(' ');
                }
                self.out.push_str("//");
                self.out.push_str(&comment);
                self.out.push('\n');
            }
            Stmt::CommentOnly(c) => {
                self.pad();
                self.emit_comment(c);
                self.out.push('\n');
            }
            Stmt::BlankLine => self.out.push('\n'),
            Stmt::VarDecl {
                name,
                value,
                mutable,
                ..
            } => {
                self.pad();
                let kw = if *mutable { "let" } else { "const" };
                self.out.push_str(&format!("{} {} = ", kw, name));
                self.emit_expr(value);
                self.out.push(';');
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::Assign { target, op, value } => {
                self.pad();
                self.emit_target(target);
                let op_str = match op {
                    AssignOp::Set => " = ",
                    AssignOp::AddSet => " += ",
                    AssignOp::SubSet => " -= ",
                    AssignOp::MulSet => " *= ",
                    AssignOp::DivSet => " /= ",
                    AssignOp::ModSet => " %= ",
                };
                self.out.push_str(op_str);
                self.emit_expr(value);
                self.out.push(';');
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::ExprStmt(expr) => {
                self.pad();
                self.emit_expr(expr);
                self.out.push(';');
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::If {
                cond,
                then_body,
                else_ifs,
                else_body,
            } => {
                self.pad();
                self.out.push_str("if (");
                self.emit_expr(cond);
                self.out.push_str(") {");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(then_body);
                self.indent -= 1;
                self.pad();
                self.out.push('}');
                for (c, b) in else_ifs {
                    self.out.push_str(" else if (");
                    self.emit_expr(c);
                    self.out.push_str(") {\n");
                    self.indent += 1;
                    self.emit_block(b);
                    self.indent -= 1;
                    self.pad();
                    self.out.push('}');
                }
                if let Some(eb) = else_body {
                    self.out.push_str(" else {\n");
                    self.indent += 1;
                    self.emit_block(eb);
                    self.indent -= 1;
                    self.pad();
                    self.out.push('}');
                }
                self.out.push('\n');
            }
            Stmt::While { cond, body } => {
                self.pad();
                self.out.push_str("while (");
                self.emit_expr(cond);
                self.out.push_str(") {");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(body);
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            Stmt::ForRange {
                var,
                start,
                end,
                step,
                inclusive,
                body,
            } => {
                let is_neg = step.as_ref().map(is_negative_expr).unwrap_or(false);
                let cmp = match (is_neg, inclusive) {
                    (false, false) => "<",
                    (false, true) => "<=",
                    (true, false) => ">",
                    (true, true) => ">=",
                };
                self.pad();
                self.out.push_str(&format!("for (let {} = ", var));
                self.emit_expr(start);
                self.out.push_str(&format!("; {} {} ", var, cmp));
                self.emit_expr(end);
                self.out.push_str(&format!("; {}", var));
                if let Some(st) = step {
                    self.out.push_str(" += ");
                    self.emit_expr(st);
                } else {
                    self.out.push_str("++");
                }
                self.out.push_str(") {");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(body);
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            Stmt::ForEach { var, iter, body } => {
                self.pad();
                self.out.push_str(&format!("for (const {} of ", var));
                self.emit_expr(iter);
                self.out.push_str(") {");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(body);
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            Stmt::FuncDecl {
                name, params, body, ..
            } => {
                self.pad();
                let plist: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
                self.out.push_str(&format!("function {}({}) {{", name, plist.join(", ")));
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(body);
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            Stmt::Return(val) => {
                self.pad();
                self.out.push_str("return");
                if let Some(e) = val {
                    self.out.push(' ');
                    self.emit_expr(e);
                }
                self.out.push(';');
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::Break => {
                self.pad();
                self.out.push_str("break;");
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::Continue => {
                self.pad();
                self.out.push_str("continue;");
                self.emit_trailing(&node.trailing_comment);
            }
        }
    }

    fn emit_target(&mut self, target: &AssignTarget) {
        match target {
            AssignTarget::Ident(n) => self.out.push_str(n),
            AssignTarget::Index(obj, idx) => {
                self.emit_expr(obj);
                self.out.push('[');
                self.emit_expr(idx);
                self.out.push(']');
            }
            AssignTarget::Field(obj, f) => {
                self.emit_expr(obj);
                self.out.push('.');
                self.out.push_str(f);
            }
        }
    }

    fn emit_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::IntLit(n) => self.out.push_str(&n.to_string()),
            Expr::FloatLit(f) => self.out.push_str(&format_float(*f)),
            Expr::BoolLit(b) => self.out.push_str(if *b { "true" } else { "false" }),
            Expr::StringLit(s) => {
                self.out.push('"');
                self.out.push_str(&escape_str(s));
                self.out.push('"');
            }
            Expr::NullLit => self.out.push_str("null"),
            Expr::Ident(n) => self.out.push_str(n),
            Expr::ArrayLit(items) => {
                self.out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.emit_expr(item);
                }
                self.out.push(']');
            }
            Expr::MapLit(pairs) => {
                self.out.push_str("{ ");
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.emit_expr(k);
                    self.out.push_str(": ");
                    self.emit_expr(v);
                }
                self.out.push_str(" }");
            }
            Expr::Unary { op, expr: inner } => match op {
                UnaryOp::Neg => {
                    self.out.push('-');
                    self.emit_expr(inner);
                }
                UnaryOp::Not => {
                    self.out.push('!');
                    self.emit_expr(inner);
                }
            },
            Expr::Binary { op, left, right } => {
                if *op == BinOp::FloorDiv {
                    self.out.push_str("Math.trunc((");
                    self.emit_expr(left);
                    self.out.push_str(") / (");
                    self.emit_expr(right);
                    self.out.push_str("))");
                    return;
                }
                if *op == BinOp::Concat {
                    self.emit_as_str(left);
                    self.out.push_str(" + ");
                    self.emit_as_str(right);
                    return;
                }
                self.emit_expr(left);
                let sym = match op {
                    BinOp::Add => " + ",
                    BinOp::Sub => " - ",
                    BinOp::Mul => " * ",
                    BinOp::Div => " / ",
                    BinOp::FloorDiv => " / ",
                    BinOp::Mod => " % ",
                    BinOp::Pow => " ** ",
                    BinOp::Concat => " + ",
                    BinOp::Eq => " === ",
                    BinOp::Neq => " !== ",
                    BinOp::Lt => " < ",
                    BinOp::Lte => " <= ",
                    BinOp::Gt => " > ",
                    BinOp::Gte => " >= ",
                    BinOp::And => " && ",
                    BinOp::Or => " || ",
                };
                self.out.push_str(sym);
                self.emit_expr(right);
            }
            Expr::Call { callee, args } => {
                self.out.push_str(callee);
                self.out.push('(');
                self.emit_args(args);
                self.out.push(')');
            }
            Expr::MethodCall {
                object,
                method,
                args,
            } => {
                self.emit_expr(object);
                self.out.push('.');
                self.out.push_str(method);
                self.out.push('(');
                self.emit_args(args);
                self.out.push(')');
            }
            Expr::BuiltinCall { builtin, args } => match builtin {
                Builtin::Print => { self.out.push_str("console.log("); self.emit_args(args); self.out.push(')'); }
                Builtin::Len => {
                    if let Some(a) = args.first() {
                        self.emit_expr(a);
                        self.out.push_str(".length");
                    }
                }
                Builtin::Push => {
                    if let Some(obj) = args.first() {
                        self.emit_expr(obj);
                        self.out.push_str(".push(");
                        self.emit_args(&args[1..]);
                        self.out.push(')');
                    }
                }
                Builtin::Pop => {
                    if let Some(obj) = args.first() {
                        self.emit_expr(obj);
                        self.out.push_str(".pop()");
                    }
                }
                Builtin::Abs => { self.out.push_str("Math.abs("); self.emit_args(args); self.out.push(')'); }
                Builtin::Floor => { self.out.push_str("Math.floor("); self.emit_args(args); self.out.push(')'); }
                Builtin::Ceil => { self.out.push_str("Math.ceil("); self.emit_args(args); self.out.push(')'); }
                Builtin::Sqrt => { self.out.push_str("Math.sqrt("); self.emit_args(args); self.out.push(')'); }
                Builtin::Min => { self.out.push_str("Math.min("); self.emit_args(args); self.out.push(')'); }
                Builtin::Max => { self.out.push_str("Math.max("); self.emit_args(args); self.out.push(')'); }
                Builtin::ToString => { self.out.push_str("String("); self.emit_args(args); self.out.push(')'); }
                Builtin::ToInt => { self.out.push_str("Math.trunc(Number("); self.emit_args(args); self.out.push_str("))"); }
                Builtin::ToFloat => { self.out.push_str("Number("); self.emit_args(args); self.out.push(')'); }
                Builtin::Upper => {
                    if let Some(obj) = args.first() {
                        self.emit_expr(obj);
                        self.out.push_str(".toUpperCase()");
                    }
                }
                Builtin::Lower => {
                    if let Some(obj) = args.first() {
                        self.emit_expr(obj);
                        self.out.push_str(".toLowerCase()");
                    }
                }
                Builtin::Contains => {
                    if args.len() >= 2 {
                        self.emit_expr(&args[0]);
                        self.out.push_str(".includes(");
                        self.emit_expr(&args[1]);
                        self.out.push(')');
                    }
                }
            },
            Expr::Index { object, index } => {
                self.emit_expr(object);
                self.out.push('[');
                self.emit_expr(index);
                self.out.push(']');
            }
            Expr::Field { object, field } => {
                self.emit_expr(object);
                self.out.push('.');
                self.out.push_str(field);
            }
            Expr::Grouped(inner) => {
                self.out.push('(');
                self.emit_expr(inner);
                self.out.push(')');
            }
        }
    }

    fn emit_as_str(&mut self, expr: &Expr) {
        let already_str = matches!(
            expr,
            Expr::StringLit(_)
                | Expr::Binary { op: BinOp::Concat, .. }
                | Expr::BuiltinCall {
                    builtin: Builtin::ToString | Builtin::Upper | Builtin::Lower,
                    ..
                }
        );
        if already_str {
            self.emit_expr(expr);
        } else {
            self.out.push_str("String(");
            self.emit_expr(expr);
            self.out.push(')');
        }
    }

    fn emit_args(&mut self, args: &[Expr]) {
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.emit_expr(a);
        }
    }
}

fn is_negative_expr(expr: &Expr) -> bool {
    match expr {
        Expr::IntLit(n) => *n < 0,
        Expr::Unary { op: UnaryOp::Neg, .. } => true,
        _ => false,
    }
}

pub fn generate(program: &Program) -> String {
    let mut emitter = Emitter::new();
    for lib in &program.imported_libs {
        emitter.imported_libs.insert(lib.clone());
    }
    emitter.emit_block(&program.items);
    let has_main_call = program.items.iter().any(|n| {
        matches!(
            &n.stmt,
            Stmt::ExprStmt(Expr::Call { callee, args }) if callee == "main" && args.is_empty()
        )
    });
    if program.has_explicit_main && !has_main_call {
        emitter.out.push_str("\nmain();\n");
    }
    emitter.out
}
