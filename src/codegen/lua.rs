use crate::codegen::{escape_str, format_float};
use crate::ir::*;
use crate::lang::Language;
use crate::libs;
use std::collections::HashSet;

struct Emitter {
    out: String,
    indent: usize,
    continue_stack: Vec<usize>,
    next_label: usize,
    string_vars: HashSet<String>,
    imported_libs: HashSet<String>,
    target: Language,
}

impl Emitter {
    fn new(target: Language) -> Self {
        Self {
            out: String::new(),
            indent: 0,
            continue_stack: Vec::new(),
            next_label: 1,
            string_vars: HashSet::new(),
            imported_libs: HashSet::new(),
            target,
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
                self.out.push_str("--");
                self.out.push_str(&c.text);
            }
            CommentKind::Block => {
                self.out.push_str("--[[");
                self.out.push_str(&c.text);
                self.out.push_str("]]");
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
                self.out.push_str("--");
                self.out.push_str(&libs::format_usage_comment(&lib, self.target));
                self.out.push('\n');
            }
        }
        match &node.stmt {
            Stmt::Import { module, alias, .. } => {
                let (stmt_opt, comment) =
                    libs::format_import_emission(module, alias.as_deref(), self.target);
                self.pad();
                if let Some(stmt) = stmt_opt {
                    self.out.push_str(&stmt);
                    self.out.push(' ');
                }
                self.out.push_str("--");
                self.out.push_str(&comment);
                self.out.push('\n');
            }
            Stmt::CommentOnly(c) => {
                self.pad();
                self.emit_comment(c);
                self.out.push('\n');
            }
            Stmt::BlankLine => self.out.push('\n'),
            Stmt::VarDecl { name, ty, value, .. } => {
                if *ty == Type::String
                    || matches!(value, Expr::StringLit(_) | Expr::Binary { op: BinOp::Concat, .. })
                {
                    self.string_vars.insert(name.clone());
                }
                self.pad();
                self.out.push_str(&format!("local {} = ", name));
                self.emit_expr(value);
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::Assign { target, op, value } => {
                self.pad();
                let lhs = self.format_target(target);
                self.out.push_str(&lhs);
                self.out.push_str(" = ");
                match op {
                    AssignOp::Set => self.emit_expr(value),
                    AssignOp::AddSet => {
                        let is_str = matches!(target, AssignTarget::Ident(n) if self.string_vars.contains(n))
                            || matches!(value, Expr::StringLit(_) | Expr::Binary { op: BinOp::Concat, .. });
                        if is_str {
                            self.out.push_str(&lhs);
                            self.out.push_str(" .. ");
                            self.emit_as_string(value);
                        } else {
                            self.out.push_str(&lhs);
                            self.out.push_str(" + ");
                            self.emit_expr(value);
                        }
                    }
                    AssignOp::SubSet => {
                        self.out.push_str(&lhs);
                        self.out.push_str(" - ");
                        self.emit_expr(value);
                    }
                    AssignOp::MulSet => {
                        self.out.push_str(&lhs);
                        self.out.push_str(" * (");
                        self.emit_expr(value);
                        self.out.push(')');
                    }
                    AssignOp::DivSet => {
                        self.out.push_str(&lhs);
                        self.out.push_str(" / (");
                        self.emit_expr(value);
                        self.out.push(')');
                    }
                    AssignOp::ModSet => {
                        self.out.push_str(&lhs);
                        self.out.push_str(" % (");
                        self.emit_expr(value);
                        self.out.push(')');
                    }
                }
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::ExprStmt(expr) => {
                self.pad();
                self.emit_expr(expr);
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::If {
                cond,
                then_body,
                else_ifs,
                else_body,
            } => {
                self.pad();
                self.out.push_str("if ");
                self.emit_expr(cond);
                self.out.push_str(" then");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(then_body);
                self.indent -= 1;
                for (c, b) in else_ifs {
                    self.pad();
                    self.out.push_str("elseif ");
                    self.emit_expr(c);
                    self.out.push_str(" then\n");
                    self.indent += 1;
                    self.emit_block(b);
                    self.indent -= 1;
                }
                if let Some(eb) = else_body {
                    self.pad();
                    self.out.push_str("else\n");
                    self.indent += 1;
                    self.emit_block(eb);
                    self.indent -= 1;
                }
                self.pad();
                self.out.push_str("end\n");
            }
            Stmt::While { cond, body } => {
                let label_id = self.next_label;
                self.next_label += 1;
                let needs_continue = body_has_continue(body);
                self.pad();
                self.out.push_str("while ");
                self.emit_expr(cond);
                self.out.push_str(" do");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                if needs_continue {
                    self.continue_stack.push(label_id);
                }
                self.emit_block(body);
                if needs_continue {
                    self.continue_stack.pop();
                    self.pad();
                    self.out.push_str(&format!("::__continue_{}::\n", label_id));
                }
                self.indent -= 1;
                self.pad();
                self.out.push_str("end\n");
            }
            Stmt::ForRange {
                var,
                start,
                end,
                step,
                inclusive,
                body,
            } => {
                let label_id = self.next_label;
                self.next_label += 1;
                let needs_continue = body_has_continue(body);
                let is_neg_step = step.as_ref().map(is_negative_expr).unwrap_or(false);
                self.pad();
                self.out.push_str(&format!("for {} = ", var));
                self.emit_expr(start);
                self.out.push_str(", ");
                if *inclusive {
                    self.emit_expr(end);
                } else {
                    self.emit_adjusted_end(end, if is_neg_step { 1 } else { -1 });
                }
                if let Some(st) = step {
                    self.out.push_str(", ");
                    self.emit_expr(st);
                }
                self.out.push_str(" do");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                if needs_continue {
                    self.continue_stack.push(label_id);
                }
                self.emit_block(body);
                if needs_continue {
                    self.continue_stack.pop();
                    self.pad();
                    self.out.push_str(&format!("::__continue_{}::\n", label_id));
                }
                self.indent -= 1;
                self.pad();
                self.out.push_str("end\n");
            }
            Stmt::ForEach { var, iter, body } => {
                let label_id = self.next_label;
                self.next_label += 1;
                let needs_continue = body_has_continue(body);
                self.pad();
                self.out.push_str(&format!("for _, {} in ipairs(", var));
                self.emit_expr(iter);
                self.out.push_str(") do");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                if needs_continue {
                    self.continue_stack.push(label_id);
                }
                self.emit_block(body);
                if needs_continue {
                    self.continue_stack.pop();
                    self.pad();
                    self.out.push_str(&format!("::__continue_{}::\n", label_id));
                }
                self.indent -= 1;
                self.pad();
                self.out.push_str("end\n");
            }
            Stmt::FuncDecl {
                name, params, body, ..
            } => {
                self.pad();
                let plist: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
                self.out.push_str(&format!("function {}({})", name, plist.join(", ")));
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(body);
                self.indent -= 1;
                self.pad();
                self.out.push_str("end\n");
            }
            Stmt::Return(val) => {
                self.pad();
                self.out.push_str("return");
                if let Some(e) = val {
                    self.out.push(' ');
                    self.emit_expr(e);
                }
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::Break => {
                self.pad();
                self.out.push_str("break");
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::Continue => {
                self.pad();
                if let Some(&label_id) = self.continue_stack.last() {
                    self.out.push_str(&format!("goto __continue_{}", label_id));
                } else {
                    self.out.push_str("-- continue");
                }
                self.emit_trailing(&node.trailing_comment);
            }
        }
    }

    fn emit_adjusted_end(&mut self, end: &Expr, delta: i64) {
        if let Expr::IntLit(n) = end {
            self.out.push_str(&(n + delta).to_string());
        } else {
            self.emit_expr(end);
            if delta > 0 {
                self.out.push_str(&format!(" + {}", delta));
            } else {
                self.out.push_str(&format!(" - {}", -delta));
            }
        }
    }

    fn format_target(&mut self, target: &AssignTarget) -> String {
        let mut sub = Emitter::new(self.target);
        match target {
            AssignTarget::Ident(n) => n.clone(),
            AssignTarget::Index(obj, idx) => {
                sub.emit_expr(obj);
                sub.out.push('[');
                sub.emit_lua_index(idx);
                sub.out.push(']');
                sub.out
            }
            AssignTarget::Field(obj, f) => {
                sub.emit_expr(obj);
                sub.out.push('.');
                sub.out.push_str(f);
                sub.out
            }
        }
    }

    fn emit_lua_index(&mut self, index: &Expr) {
        match index {
            Expr::StringLit(_) => self.emit_expr(index),
            Expr::IntLit(n) => self.out.push_str(&(n + 1).to_string()),
            Expr::Binary {
                op: BinOp::Sub,
                left,
                right,
            } if matches!(right.as_ref(), Expr::IntLit(1)) => self.emit_expr(left),
            other => {
                self.emit_expr(other);
                self.out.push_str(" + 1");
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
            Expr::NullLit => self.out.push_str("nil"),
            Expr::Ident(n) => self.out.push_str(n),
            Expr::ArrayLit(items) => {
                self.out.push('{');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.emit_expr(item);
                }
                self.out.push('}');
            }
            Expr::MapLit(pairs) => {
                self.out.push('{');
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.out.push('[');
                    self.emit_expr(k);
                    self.out.push_str("] = ");
                    self.emit_expr(v);
                }
                self.out.push('}');
            }
            Expr::Unary { op, expr: inner } => match op {
                UnaryOp::Neg => {
                    self.out.push('-');
                    self.emit_expr(inner);
                }
                UnaryOp::Not => {
                    self.out.push_str("not ");
                    self.emit_expr(inner);
                }
            },
            Expr::Binary { op, left, right } => {
                if *op == BinOp::Concat {
                    self.emit_as_string(left);
                    self.out.push_str(" .. ");
                    self.emit_as_string(right);
                    return;
                }
                self.emit_expr(left);
                let sym = match op {
                    BinOp::Add => " + ",
                    BinOp::Sub => " - ",
                    BinOp::Mul => " * ",
                    BinOp::Div => " / ",
                    BinOp::FloorDiv => " // ",
                    BinOp::Mod => " % ",
                    BinOp::Pow => " ^ ",
                    BinOp::Concat => " .. ",
                    BinOp::Eq => " == ",
                    BinOp::Neq => " ~= ",
                    BinOp::Lt => " < ",
                    BinOp::Lte => " <= ",
                    BinOp::Gt => " > ",
                    BinOp::Gte => " >= ",
                    BinOp::And => " and ",
                    BinOp::Or => " or ",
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
                self.out.push(':');
                self.out.push_str(method);
                self.out.push('(');
                self.emit_args(args);
                self.out.push(')');
            }
            Expr::BuiltinCall { builtin, args } => match builtin {
                Builtin::Print => {
                    self.out.push_str("print(");
                    if args.len() == 1 {
                        self.emit_expr(&args[0]);
                    } else if args.len() > 1 {
                        for (i, a) in args.iter().enumerate() {
                            if i > 0 {
                                self.out.push_str(" .. \" \" .. ");
                            }
                            self.emit_as_string(a);
                        }
                    }
                    self.out.push(')');
                }
                Builtin::Len => {
                    self.out.push('#');
                    if let Some(a) = args.first() {
                        self.emit_expr(a);
                    }
                }
                Builtin::Push => {
                    self.out.push_str("table.insert(");
                    self.emit_args(args);
                    self.out.push(')');
                }
                Builtin::Pop => {
                    self.out.push_str("table.remove(");
                    self.emit_args(args);
                    self.out.push(')');
                }
                Builtin::Abs => { self.out.push_str("math.abs("); self.emit_args(args); self.out.push(')'); }
                Builtin::Floor => { self.out.push_str("math.floor("); self.emit_args(args); self.out.push(')'); }
                Builtin::Ceil => { self.out.push_str("math.ceil("); self.emit_args(args); self.out.push(')'); }
                Builtin::Sqrt => { self.out.push_str("math.sqrt("); self.emit_args(args); self.out.push(')'); }
                Builtin::Min => { self.out.push_str("math.min("); self.emit_args(args); self.out.push(')'); }
                Builtin::Max => { self.out.push_str("math.max("); self.emit_args(args); self.out.push(')'); }
                Builtin::ToString => { self.out.push_str("tostring("); self.emit_args(args); self.out.push(')'); }
                Builtin::ToInt => { self.out.push_str("math.floor(tonumber("); self.emit_args(args); self.out.push_str("))"); }
                Builtin::ToFloat => { self.out.push_str("tonumber("); self.emit_args(args); self.out.push(')'); }
                Builtin::Upper => { self.out.push_str("string.upper("); self.emit_args(args); self.out.push(')'); }
                Builtin::Lower => { self.out.push_str("string.lower("); self.emit_args(args); self.out.push(')'); }
                Builtin::Contains => {
                    self.out.push_str("(string.find(");
                    self.emit_args(args);
                    self.out.push_str(", 1, true) ~= nil)");
                }
            },
            Expr::Index { object, index } => {
                self.emit_expr(object);
                self.out.push('[');
                self.emit_lua_index(index);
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

    fn emit_as_string(&mut self, expr: &Expr) {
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
            self.out.push_str("tostring(");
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

fn body_has_continue(stmts: &[StmtNode]) -> bool {
    stmts.iter().any(|n| match &n.stmt {
        Stmt::Continue => true,
        Stmt::If {
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            body_has_continue(then_body)
                || else_ifs.iter().any(|(_, b)| body_has_continue(b))
                || else_body.as_ref().map(|b| body_has_continue(b)).unwrap_or(false)
        }
        _ => false,
    })
}

pub fn generate(program: &Program) -> String {
    generate_for(program, Language::Lua)
}

pub fn generate_for(program: &Program, target: Language) -> String {
    let mut emitter = Emitter::new(target);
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
        emitter.out.push_str("\nmain()\n");
    }
    emitter.out
}
