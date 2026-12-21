use std::collections::{HashMap, HashSet};

use crate::codegen::{escape_str, format_float};
use crate::ir::*;
use crate::lang::Language;
use crate::libs;

struct Emitter {
    out: String,
    indent: usize,
    needs_hashmap: bool,
    var_types: HashMap<String, Type>,
    current_return_type: Type,
    imported_libs: HashSet<String>,
}

impl Emitter {
    fn new() -> Self {
        Self {
            out: String::new(),
            indent: 0,
            needs_hashmap: false,
            var_types: HashMap::new(),
            current_return_type: Type::Unknown,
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

    fn rust_type(&mut self, ty: &Type) -> String {
        match ty {
            Type::Int | Type::Unknown => "i64".to_string(),
            Type::Float => "f64".to_string(),
            Type::Bool => "bool".to_string(),
            Type::String => "String".to_string(),
            Type::Void => "()".to_string(),
            Type::Array(inner) => format!("Vec<{}>", self.rust_type(inner)),
            Type::Map(k, v) => {
                self.needs_hashmap = true;
                format!("HashMap<{}, {}>", self.rust_type(k), self.rust_type(v))
            }
        }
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
                self.out.push_str(&libs::format_usage_comment(&lib, Language::Rust));
                self.out.push('\n');
            }
        }
        match &node.stmt {
            Stmt::Import { module, alias, .. } => {
                let (stmt_opt, comment) =
                    libs::format_import_emission(module, alias.as_deref(), Language::Rust);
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
                ty,
                value,
                mutable,
                ..
            } => {
                self.var_types.insert(name.clone(), ty.clone());
                self.pad();
                if *mutable {
                    self.out.push_str(&format!("let mut {} = ", name));
                } else {
                    self.out.push_str(&format!("let {} = ", name));
                }
                match value {
                    Expr::ArrayLit(items) if items.is_empty() => {
                        let inner_ty = match ty {
                            Type::Array(inner) if !matches!(inner.as_ref(), Type::Unknown) => {
                                self.rust_type(inner)
                            }
                            _ => "i64".to_string(),
                        };
                        self.out.push_str(&format!("Vec::<{}>::new()", inner_ty));
                    }
                    Expr::MapLit(pairs) if pairs.is_empty() => {
                        self.needs_hashmap = true;
                        let (kt, vt) = match ty {
                            Type::Map(k, v)
                                if !matches!(k.as_ref(), Type::Unknown)
                                    && !matches!(v.as_ref(), Type::Unknown) =>
                            {
                                (self.rust_type(k), self.rust_type(v))
                            }
                            _ => ("String".to_string(), "i64".to_string()),
                        };
                        self.out.push_str(&format!("HashMap::<{}, {}>::new()", kt, vt));
                    }
                    _ => self.emit_owned_expr(value),
                }
                self.out.push(';');
                self.emit_trailing(&node.trailing_comment);
            }
            Stmt::Assign { target, op, value } => {
                self.pad();
                if *op == AssignOp::AddSet {
                    if let AssignTarget::Ident(name) = target {
                        if matches!(self.var_types.get(name), Some(Type::String)) {
                            self.out.push_str(name);
                            match value {
                                Expr::StringLit(s) => {
                                    self.out.push_str(".push_str(\"");
                                    self.out.push_str(&escape_str(s));
                                    self.out.push_str("\");");
                                }
                                _ => {
                                    self.out.push_str(".push_str(&format!(\"{}\", ");
                                    self.emit_expr(value);
                                    self.out.push_str("));");
                                }
                            }
                            self.emit_trailing(&node.trailing_comment);
                            return;
                        }
                    }
                }
                if *op == AssignOp::Set {
                    if let AssignTarget::Index(obj, idx) = target {
                        if self.is_map_index(obj, idx) {
                            self.emit_expr(obj);
                            self.out.push_str(".insert(");
                            self.emit_owned_expr(idx);
                            self.out.push_str(", ");
                            self.emit_owned_expr(value);
                            self.out.push_str(");");
                            self.emit_trailing(&node.trailing_comment);
                            return;
                        }
                    }
                }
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
                self.emit_owned_expr(value);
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
                self.out.push_str("if ");
                self.emit_expr(cond);
                self.out.push_str(" {");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(then_body);
                self.indent -= 1;
                self.pad();
                self.out.push('}');
                for (c, b) in else_ifs {
                    self.out.push_str(" else if ");
                    self.emit_expr(c);
                    self.out.push_str(" {\n");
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
                self.out.push_str("while ");
                self.emit_expr(cond);
                self.out.push_str(" {");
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
                self.var_types.insert(var.clone(), Type::Int);
                if let Some(st) = step {
                    if let Some(step_val) = eval_int_lit(st) {
                        if step_val > 0 {
                            self.pad();
                            self.out.push_str(&format!("for {} in (", var));
                            self.emit_expr(start);
                            self.out.push_str(if *inclusive { "..=" } else { ".." });
                            self.emit_expr(end);
                            self.out.push(')');
                            if step_val > 1 {
                                self.out.push_str(&format!(".step_by({})", step_val));
                            }
                            self.out.push_str(" {");
                            self.emit_trailing(&node.trailing_comment);
                            self.indent += 1;
                            self.emit_block(body);
                            self.indent -= 1;
                            self.pad();
                            self.out.push_str("}\n");
                            return;
                        } else if step_val < 0 {
                            self.pad();
                            self.out.push_str(&format!("for {} in (", var));
                            if *inclusive {
                                self.emit_expr(end);
                            } else if let Some(ev) = eval_int_lit(end) {
                                self.out.push_str(&(ev + 1).to_string());
                            } else {
                                self.emit_expr(end);
                                self.out.push_str(" + 1");
                            }
                            self.out.push_str("..=");
                            self.emit_expr(start);
                            self.out.push_str(").rev()");
                            if step_val < -1 {
                                self.out.push_str(&format!(".step_by({})", -step_val));
                            }
                            self.out.push_str(" {");
                            self.emit_trailing(&node.trailing_comment);
                            self.indent += 1;
                            self.emit_block(body);
                            self.indent -= 1;
                            self.pad();
                            self.out.push_str("}\n");
                            return;
                        }
                    }
                    let is_neg = is_negative_expr(st);
                    let cmp = match (is_neg, inclusive) {
                        (false, false) => "<",
                        (false, true) => "<=",
                        (true, false) => ">",
                        (true, true) => ">=",
                    };
                    self.pad();
                    self.out.push_str(&format!("let mut {} = ", var));
                    self.emit_expr(start);
                    self.out.push(';');
                    self.emit_trailing(&node.trailing_comment);
                    self.pad();
                    self.out.push_str(&format!("while {} {} ", var, cmp));
                    self.emit_expr(end);
                    self.out.push_str(" {\n");
                    self.indent += 1;
                    self.emit_block(body);
                    self.pad();
                    self.out.push_str(&format!("{} += ", var));
                    self.emit_expr(st);
                    self.out.push_str(";\n");
                    self.indent -= 1;
                    self.pad();
                    self.out.push_str("}\n");
                } else {
                    self.pad();
                    self.out.push_str(&format!("for {} in ", var));
                    self.emit_expr(start);
                    self.out.push_str(if *inclusive { "..=" } else { ".." });
                    self.emit_expr(end);
                    self.out.push_str(" {");
                    self.emit_trailing(&node.trailing_comment);
                    self.indent += 1;
                    self.emit_block(body);
                    self.indent -= 1;
                    self.pad();
                    self.out.push_str("}\n");
                }
            }
            Stmt::ForEach { var, iter, body } => {
                self.pad();
                self.out.push_str(&format!("for {} in ", var));
                self.emit_expr(iter);
                self.out.push_str(".iter().cloned() {");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(body);
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
            }
            Stmt::FuncDecl {
                name,
                params,
                return_type,
                body,
            } => {
                let saved = self.var_types.clone();
                let saved_ret = self.current_return_type.clone();
                self.current_return_type = return_type.clone();
                self.pad();
                let mut plist = Vec::new();
                for p in params {
                    let rt = self.rust_type(&p.ty);
                    self.var_types.insert(p.name.clone(), p.ty.clone());
                    if body_mutates_var(body, &p.name) {
                        plist.push(format!("mut {}: {}", p.name, rt));
                    } else {
                        plist.push(format!("{}: {}", p.name, rt));
                    }
                }
                self.out.push_str(&format!("fn {}({})", name, plist.join(", ")));
                if !matches!(return_type, Type::Void | Type::Unknown) {
                    let rt = self.rust_type(return_type);
                    self.out.push_str(&format!(" -> {}", rt));
                }
                self.out.push_str(" {");
                self.emit_trailing(&node.trailing_comment);
                self.indent += 1;
                self.emit_block(body);
                self.indent -= 1;
                self.pad();
                self.out.push_str("}\n");
                self.var_types = saved;
                self.current_return_type = saved_ret;
            }
            Stmt::Return(val) => {
                self.pad();
                self.out.push_str("return");
                if let Some(e) = val {
                    self.out.push(' ');
                    if self.current_return_type == Type::Float
                        && self.infer_local_type(e) == Type::Int
                    {
                        self.out.push_str("((");
                        self.emit_expr(e);
                        self.out.push_str(") as f64)");
                    } else {
                        self.emit_owned_expr(e);
                    }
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

    fn infer_local_type(&self, expr: &Expr) -> Type {
        match expr {
            Expr::IntLit(_) => Type::Int,
            Expr::FloatLit(_) => Type::Float,
            Expr::BoolLit(_) => Type::Bool,
            Expr::StringLit(_) => Type::String,
            Expr::NullLit => Type::Unknown,
            Expr::Ident(n) => self.var_types.get(n).cloned().unwrap_or(Type::Unknown),
            Expr::ArrayLit(items) => {
                let inner = items
                    .first()
                    .map(|i| self.infer_local_type(i))
                    .unwrap_or(Type::Unknown);
                Type::Array(Box::new(inner))
            }
            Expr::MapLit(_) => Type::Map(Box::new(Type::Unknown), Box::new(Type::Unknown)),
            Expr::Unary { op: UnaryOp::Neg, expr: inner } => self.infer_local_type(inner),
            Expr::Unary { op: UnaryOp::Not, .. } => Type::Bool,
            Expr::Binary { op, left, right } => match op {
                BinOp::Concat => Type::String,
                BinOp::Div => Type::Float,
                BinOp::FloorDiv => Type::Int,
                BinOp::Eq | BinOp::Neq | BinOp::Lt | BinOp::Lte | BinOp::Gt | BinOp::Gte | BinOp::And | BinOp::Or => Type::Bool,
                _ => {
                    let lt = self.infer_local_type(left);
                    let rt = self.infer_local_type(right);
                    if lt == Type::Float || rt == Type::Float {
                        Type::Float
                    } else if lt == Type::Int || rt == Type::Int {
                        Type::Int
                    } else {
                        Type::Unknown
                    }
                }
            },
            Expr::BuiltinCall { builtin, .. } => match builtin {
                Builtin::Len | Builtin::ToInt => Type::Int,
                Builtin::ToFloat | Builtin::Floor | Builtin::Ceil | Builtin::Sqrt => Type::Float,
                Builtin::ToString | Builtin::Upper | Builtin::Lower => Type::String,
                Builtin::Contains => Type::Bool,
                _ => Type::Unknown,
            },
            Expr::Grouped(inner) => self.infer_local_type(inner),
            _ => Type::Unknown,
        }
    }

    fn is_map_index(&self, obj: &Expr, idx: &Expr) -> bool {
        if matches!(idx, Expr::StringLit(_)) {
            return true;
        }
        if let Expr::Ident(name) = obj {
            return matches!(self.var_types.get(name), Some(Type::Map(_, _)));
        }
        false
    }

    fn emit_typed_int_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::IntLit(n) => self.out.push_str(&format!("({}i64)", n)),
            Expr::Unary { op: UnaryOp::Neg, expr: inner } => {
                if let Expr::IntLit(n) = inner.as_ref() {
                    self.out.push_str(&format!("(-{}i64)", n));
                } else {
                    self.out.push('(');
                    self.emit_expr(expr);
                    self.out.push(')');
                }
            }
            _ => {
                self.out.push('(');
                self.emit_expr(expr);
                self.out.push(')');
            }
        }
    }

    fn emit_target(&mut self, target: &AssignTarget) {
        match target {
            AssignTarget::Ident(n) => self.out.push_str(n),
            AssignTarget::Index(obj, idx) => {
                self.emit_expr(obj);
                self.out.push('[');
                if self.is_map_index(obj, idx) {
                    if matches!(idx, Expr::StringLit(_)) {
                        self.emit_expr(idx);
                    } else {
                        self.out.push('&');
                        self.emit_expr(idx);
                    }
                } else {
                    self.out.push('(');
                    self.emit_expr(idx);
                    self.out.push_str(") as usize");
                }
                self.out.push(']');
            }
            AssignTarget::Field(obj, f) => {
                self.emit_expr(obj);
                self.out.push('.');
                self.out.push_str(f);
            }
        }
    }

    fn emit_owned_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::StringLit(s) => {
                self.out.push_str("String::from(\"");
                self.out.push_str(&escape_str(s));
                self.out.push_str("\")");
            }
            Expr::Ident(name) => {
                self.out.push_str(name);
                if let Some(ty) = self.var_types.get(name) {
                    if !ty.is_copy() && !matches!(ty, Type::Unknown) {
                        self.out.push_str(".clone()");
                    }
                }
            }
            Expr::Index { object, .. } => {
                let needs_clone = match object.as_ref() {
                    Expr::Ident(name) => match self.var_types.get(name) {
                        Some(Type::Array(inner)) => !inner.is_copy() && !matches!(inner.as_ref(), Type::Unknown),
                        Some(Type::Map(_, v)) => !v.is_copy() && !matches!(v.as_ref(), Type::Unknown),
                        _ => false,
                    },
                    _ => false,
                };
                self.emit_expr(expr);
                if needs_clone {
                    self.out.push_str(".clone()");
                }
            }
            _ => self.emit_expr(expr),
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
            Expr::NullLit => self.out.push_str("()"),
            Expr::Ident(n) => self.out.push_str(n),
            Expr::ArrayLit(items) => {
                self.out.push_str("vec![");
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.emit_owned_expr(item);
                }
                self.out.push(']');
            }
            Expr::MapLit(pairs) => {
                self.needs_hashmap = true;
                self.out.push_str("HashMap::from([");
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.out.push('(');
                    self.emit_owned_expr(k);
                    self.out.push_str(", ");
                    self.emit_owned_expr(v);
                    self.out.push(')');
                }
                self.out.push_str("])");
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
                if *op == BinOp::Concat {
                    self.out.push_str("format!(\"{}{}\", ");
                    self.emit_expr(left);
                    self.out.push_str(", ");
                    self.emit_expr(right);
                    self.out.push(')');
                    return;
                }
                if *op == BinOp::Div {
                    self.out.push_str("((");
                    self.emit_expr(left);
                    self.out.push_str(") as f64 / (");
                    self.emit_expr(right);
                    self.out.push_str(") as f64)");
                    return;
                }
                if *op == BinOp::Pow {
                    self.emit_typed_int_expr(left);
                    self.out.push_str(".pow((");
                    self.emit_expr(right);
                    self.out.push_str(") as u32)");
                    return;
                }
                let lt = self.infer_local_type(left);
                let rt = self.infer_local_type(right);
                let is_mixed_num = matches!(
                    op,
                    BinOp::Add
                        | BinOp::Sub
                        | BinOp::Mul
                        | BinOp::Mod
                        | BinOp::Eq
                        | BinOp::Neq
                        | BinOp::Lt
                        | BinOp::Lte
                        | BinOp::Gt
                        | BinOp::Gte
                ) && ((lt == Type::Float && rt == Type::Int)
                    || (lt == Type::Int && rt == Type::Float));
                if is_mixed_num && lt == Type::Int {
                    self.out.push_str("((");
                    self.emit_expr(left);
                    self.out.push_str(") as f64)");
                } else {
                    self.emit_expr(left);
                }
                let sym = match op {
                    BinOp::Add => " + ",
                    BinOp::Sub => " - ",
                    BinOp::Mul => " * ",
                    BinOp::Div | BinOp::FloorDiv => " / ",
                    BinOp::Mod => " % ",
                    BinOp::Pow => " ^ ",
                    BinOp::Concat => " + ",
                    BinOp::Eq => " == ",
                    BinOp::Neq => " != ",
                    BinOp::Lt => " < ",
                    BinOp::Lte => " <= ",
                    BinOp::Gt => " > ",
                    BinOp::Gte => " >= ",
                    BinOp::And => " && ",
                    BinOp::Or => " || ",
                };
                self.out.push_str(sym);
                if is_mixed_num && rt == Type::Int {
                    self.out.push_str("((");
                    self.emit_expr(right);
                    self.out.push_str(") as f64)");
                } else {
                    self.emit_expr(right);
                }
            }
            Expr::Call { callee, args } => {
                self.out.push_str(callee);
                self.out.push('(');
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.emit_owned_expr(a);
                }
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
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.emit_owned_expr(a);
                }
                self.out.push(')');
            }
            Expr::BuiltinCall { builtin, args } => match builtin {
                Builtin::Print => {
                    if args.is_empty() {
                        self.out.push_str("println!()");
                    } else {
                        let placeholders: Vec<&str> = args
                            .iter()
                            .map(|a| {
                                let t = self.infer_local_type(a);
                                if matches!(t, Type::Array(_) | Type::Map(_, _))
                                    || matches!(a, Expr::NullLit)
                                {
                                    "{:?}"
                                } else {
                                    "{}"
                                }
                            })
                            .collect();
                        self.out
                            .push_str(&format!("println!(\"{}\"", placeholders.join(" ")));
                        for a in args {
                            self.out.push_str(", ");
                            self.emit_expr(a);
                        }
                        self.out.push(')');
                    }
                }
                Builtin::Len => {
                    if let Some(a) = args.first() {
                        self.out.push('(');
                        self.emit_expr(a);
                        self.out.push_str(".len() as i64)");
                    }
                }
                Builtin::Push => {
                    if args.len() >= 2 {
                        self.emit_expr(&args[0]);
                        self.out.push_str(".push(");
                        self.emit_owned_expr(&args[1]);
                        self.out.push(')');
                    }
                }
                Builtin::Pop => {
                    if let Some(a) = args.first() {
                        self.emit_expr(a);
                        self.out.push_str(".pop().unwrap()");
                    }
                }
                Builtin::Abs => {
                    if let Some(a) = args.first() {
                        self.emit_typed_int_expr(a);
                        self.out.push_str(".abs()");
                    }
                }
                Builtin::Floor => {
                    if let Some(a) = args.first() {
                        self.out.push_str("((");
                        self.emit_expr(a);
                        self.out.push_str(") as f64).floor()");
                    }
                }
                Builtin::Ceil => {
                    if let Some(a) = args.first() {
                        self.out.push_str("((");
                        self.emit_expr(a);
                        self.out.push_str(") as f64).ceil()");
                    }
                }
                Builtin::Sqrt => {
                    if let Some(a) = args.first() {
                        self.out.push_str("((");
                        self.emit_expr(a);
                        self.out.push_str(") as f64).sqrt()");
                    }
                }
                Builtin::Min => {
                    if args.len() >= 2 {
                        self.emit_typed_int_expr(&args[0]);
                        self.out.push_str(".min(");
                        self.emit_expr(&args[1]);
                        self.out.push(')');
                    }
                }
                Builtin::Max => {
                    if args.len() >= 2 {
                        self.emit_typed_int_expr(&args[0]);
                        self.out.push_str(".max(");
                        self.emit_expr(&args[1]);
                        self.out.push(')');
                    }
                }
                Builtin::ToString => {
                    if let Some(a) = args.first() {
                        self.out.push('(');
                        self.emit_expr(a);
                        self.out.push_str(").to_string()");
                    }
                }
                Builtin::ToInt => {
                    if let Some(a) = args.first() {
                        self.out.push_str("((");
                        self.emit_expr(a);
                        self.out.push_str(") as i64)");
                    }
                }
                Builtin::ToFloat => {
                    if let Some(a) = args.first() {
                        self.out.push_str("((");
                        self.emit_expr(a);
                        self.out.push_str(") as f64)");
                    }
                }
                Builtin::Upper => {
                    if let Some(a) = args.first() {
                        self.emit_expr(a);
                        self.out.push_str(".to_uppercase()");
                    }
                }
                Builtin::Lower => {
                    if let Some(a) = args.first() {
                        self.emit_expr(a);
                        self.out.push_str(".to_lowercase()");
                    }
                }
                Builtin::Contains => {
                    if args.len() >= 2 {
                        self.emit_expr(&args[0]);
                        self.out.push_str(".contains(");
                        match &args[1] {
                            Expr::StringLit(_) => self.emit_expr(&args[1]),
                            other => {
                                self.out.push('&');
                                self.emit_expr(other);
                            }
                        }
                        self.out.push(')');
                    }
                }
            },
            Expr::Index { object, index } => {
                if self.infer_local_type(object) == Type::String {
                    self.emit_expr(object);
                    self.out.push_str(".chars().nth((");
                    self.emit_expr(index);
                    self.out.push_str(") as usize).unwrap().to_string()");
                    return;
                }
                self.emit_expr(object);
                self.out.push('[');
                if self.is_map_index(object, index) {
                    if matches!(index.as_ref(), Expr::StringLit(_)) {
                        self.emit_expr(index);
                    } else {
                        self.out.push('&');
                        self.emit_expr(index);
                    }
                } else {
                    self.out.push('(');
                    self.emit_expr(index);
                    self.out.push_str(") as usize");
                }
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
}

fn body_mutates_var(stmts: &[StmtNode], target_name: &str) -> bool {
    stmts.iter().any(|n| match &n.stmt {
        Stmt::Assign { target, .. } => match target {
            AssignTarget::Ident(name) => name == target_name,
            AssignTarget::Index(obj, _) | AssignTarget::Field(obj, _) => {
                matches!(obj, Expr::Ident(name) if name == target_name)
            }
        },
        Stmt::ExprStmt(Expr::BuiltinCall {
            builtin: Builtin::Push | Builtin::Pop,
            args,
        }) => matches!(args.first(), Some(Expr::Ident(name)) if name == target_name),
        Stmt::If { then_body, else_ifs, else_body, .. } => {
            body_mutates_var(then_body, target_name)
                || else_ifs.iter().any(|(_, b)| body_mutates_var(b, target_name))
                || else_body.as_ref().map(|b| body_mutates_var(b, target_name)).unwrap_or(false)
        }
        Stmt::While { body, .. } | Stmt::ForRange { body, .. } | Stmt::ForEach { body, .. } => {
            body_mutates_var(body, target_name)
        }
        _ => false,
    })
}

fn eval_int_lit(expr: &Expr) -> Option<i64> {
    match expr {
        Expr::IntLit(n) => Some(*n),
        Expr::Unary { op: UnaryOp::Neg, expr: inner } => {
            if let Expr::IntLit(n) = inner.as_ref() {
                Some(-n)
            } else {
                None
            }
        }
        _ => None,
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

    // Separate top-level imports and functions from executable statements
    let mut imports = Vec::new();
    let mut funcs = Vec::new();
    let mut body = Vec::new();
    for node in &program.items {
        if matches!(node.stmt, Stmt::Import { .. }) {
            imports.push(node.clone());
        } else if matches!(node.stmt, Stmt::FuncDecl { .. }) {
            funcs.push(node.clone());
        } else if program.has_explicit_main
            && matches!(
                &node.stmt,
                Stmt::ExprStmt(Expr::Call { callee, args }) if callee == "main" && args.is_empty()
            )
        {
            // Omit bare top-level `main()` call in Rust
        } else {
            body.push(node.clone());
        }
    }

    for imp in &imports {
        emitter.emit_stmt(imp);
    }
    if !imports.is_empty() {
        emitter.out.push('\n');
    }

    for f in &funcs {
        emitter.emit_stmt(f);
        emitter.out.push('\n');
    }

    if !program.has_explicit_main {
        emitter.out.push_str("fn main() {\n");
        emitter.indent = 1;
        emitter.emit_block(&body);
        emitter.indent = 0;
        emitter.out.push_str("}\n");
    }

    let header = "#![allow(non_snake_case, unused_variables, unused_mut, dead_code, unused_parens)]\n";
    if emitter.needs_hashmap {
        format!("{}use std::collections::HashMap;\n\n{}", header, emitter.out)
    } else {
        format!("{}\n{}", header, emitter.out)
    }
}
