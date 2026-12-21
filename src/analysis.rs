use std::collections::{HashMap, HashSet};

use crate::ir::*;

#[derive(Debug, Clone, Default)]
struct FuncSig {
    params: Vec<Type>,
    ret: Type,
}

impl Default for Type {
    fn default() -> Self {
        Type::Unknown
    }
}

pub fn analyze(program: &mut Program) {
    // 1. Detect explicit main() function
    let has_main_fn = program
        .items
        .iter()
        .any(|n| matches!(&n.stmt, Stmt::FuncDecl { name, .. } if name == "main"));
    let has_main_call = program.items.iter().any(|n| {
        matches!(
            &n.stmt,
            Stmt::ExprStmt(Expr::Call { callee, args }) if callee == "main" && args.is_empty()
        )
    });
    program.has_explicit_main = has_main_fn;

    // If program has `fn main()` AND a bare top-level `main()` call, keep `has_explicit_main`
    // and let codegen handle calling it appropriately.
    let _ = has_main_call;

    // 2. Collect mutated variables across the program (by scope name, conservative)
    let mut mutated: HashSet<String> = HashSet::new();
    for node in &program.items {
        collect_mutations(&node.stmt, &mut mutated);
    }

    // 3. Collect initial function signatures
    let mut funcs: HashMap<String, FuncSig> = HashMap::new();
    for node in &program.items {
        if let Stmt::FuncDecl {
            name,
            params,
            return_type,
            ..
        } = &node.stmt
        {
            funcs.insert(
                name.clone(),
                FuncSig {
                    params: params.iter().map(|p| p.ty.clone()).collect(),
                    ret: return_type.clone(),
                },
            );
        }
    }

    // 4. Two-pass type inference & concat resolution
    let mut globals: HashMap<String, Type> = HashMap::new();
    for _ in 0..3 {
        let mut env = globals.clone();
        // First infer from top-level statements and call sites
        for node in &mut program.items {
            analyze_stmt(node, &mut env, &mut funcs, &mut mutated);
        }
        globals = env;

        // Re-apply inferred parameter and return types to FuncDecl
        for node in &mut program.items {
            if let Stmt::FuncDecl {
                name,
                params,
                return_type,
                ..
            } = &mut node.stmt
            {
                if let Some(sig) = funcs.get(name) {
                    for (p, inf) in params.iter_mut().zip(sig.params.iter()) {
                        p.ty = merge_types(&p.ty, inf);
                    }
                    *return_type = merge_types(return_type, &sig.ret);
                }
            }
        }
    }

    // 5. Apply mutability flags
    for node in &mut program.items {
        apply_mutability(node, &mutated);
    }

    // 6. Collect imported libraries and check for undefined variable references
    let mut declared: HashSet<String> = HashSet::new();
    for known in [
        "math", "table", "string", "io", "os", "console", "Math", "String", "Number",
        "HashMap", "Vec", "matematika", "tabel", "teks", "sistem", "berkas",
    ] {
        declared.insert(known.to_string());
    }
    for known in crate::libs::KNOWN_EXTERNAL_LIBS {
        declared.insert((*known).to_string());
    }
    for node in &program.items {
        match &node.stmt {
            Stmt::FuncDecl { name, .. } => {
                declared.insert(name.clone());
            }
            Stmt::Import { module, alias, .. } => {
                let base = module.split('.').next().unwrap_or(module);
                let base = base.split("::").next().unwrap_or(base);
                declared.insert(base.to_string());
                program.imported_libs.push(base.to_string());
                if let Some(a) = alias {
                    declared.insert(a.clone());
                    program.imported_libs.push(a.clone());
                }
            }
            _ => {}
        }
    }
    let mut warned: HashSet<String> = HashSet::new();
    for node in &program.items {
        check_undefined_stmt(&node.stmt, &mut declared, &mut warned, &mut program.warnings);
    }

    collapse_blank_lines(&mut program.items);
}

fn check_undefined_stmt(
    stmt: &Stmt,
    declared: &mut HashSet<String>,
    warned: &mut HashSet<String>,
    warnings: &mut Vec<String>,
) {
    match stmt {
        Stmt::VarDecl { name, value, .. } => {
            check_undefined_expr(value, declared, warned, warnings);
            declared.insert(name.clone());
        }
        Stmt::Assign { target, value, .. } => {
            match target {
                AssignTarget::Ident(n) => {
                    if !declared.contains(n) && warned.insert(n.clone()) {
                        warnings.push(format!(
                            "Undefined variable '{}' (did you forget quotes \"{}\" or a variable declaration?)",
                            n, n
                        ));
                    }
                }
                AssignTarget::Index(obj, idx) => {
                    check_undefined_expr(obj, declared, warned, warnings);
                    check_undefined_expr(idx, declared, warned, warnings);
                }
                AssignTarget::Field(obj, _) => {
                    check_undefined_expr(obj, declared, warned, warnings);
                }
            }
            check_undefined_expr(value, declared, warned, warnings);
        }
        Stmt::ExprStmt(e) | Stmt::Return(Some(e)) => {
            check_undefined_expr(e, declared, warned, warnings);
        }
        Stmt::If { cond, then_body, else_ifs, else_body } => {
            check_undefined_expr(cond, declared, warned, warnings);
            let mut inner = declared.clone();
            for s in then_body {
                check_undefined_stmt(&s.stmt, &mut inner, warned, warnings);
            }
            for (c, b) in else_ifs {
                check_undefined_expr(c, declared, warned, warnings);
                let mut eb = declared.clone();
                for s in b {
                    check_undefined_stmt(&s.stmt, &mut eb, warned, warnings);
                }
            }
            if let Some(el) = else_body {
                let mut eb = declared.clone();
                for s in el {
                    check_undefined_stmt(&s.stmt, &mut eb, warned, warnings);
                }
            }
        }
        Stmt::While { cond, body } => {
            check_undefined_expr(cond, declared, warned, warnings);
            let mut inner = declared.clone();
            for s in body {
                check_undefined_stmt(&s.stmt, &mut inner, warned, warnings);
            }
        }
        Stmt::ForRange { var, start, end, step, body, .. } => {
            check_undefined_expr(start, declared, warned, warnings);
            check_undefined_expr(end, declared, warned, warnings);
            if let Some(st) = step {
                check_undefined_expr(st, declared, warned, warnings);
            }
            let mut inner = declared.clone();
            inner.insert(var.clone());
            for s in body {
                check_undefined_stmt(&s.stmt, &mut inner, warned, warnings);
            }
        }
        Stmt::ForEach { var, iter, body } => {
            check_undefined_expr(iter, declared, warned, warnings);
            let mut inner = declared.clone();
            inner.insert(var.clone());
            for s in body {
                check_undefined_stmt(&s.stmt, &mut inner, warned, warnings);
            }
        }
        Stmt::FuncDecl { params, body, .. } => {
            let mut inner = declared.clone();
            for p in params {
                inner.insert(p.name.clone());
            }
            for s in body {
                check_undefined_stmt(&s.stmt, &mut inner, warned, warnings);
            }
        }
        Stmt::Return(None)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Import { .. }
        | Stmt::CommentOnly(_)
        | Stmt::BlankLine => {}
    }
}

fn check_undefined_expr(
    expr: &Expr,
    declared: &HashSet<String>,
    warned: &mut HashSet<String>,
    warnings: &mut Vec<String>,
) {
    match expr {
        Expr::Ident(n) => {
            if !declared.contains(n) && warned.insert(n.clone()) {
                warnings.push(format!(
                    "Undefined variable '{}' (did you forget quotes \"{}\" or a variable declaration?)",
                    n, n
                ));
            }
        }
        Expr::ArrayLit(items) => {
            for i in items {
                check_undefined_expr(i, declared, warned, warnings);
            }
        }
        Expr::MapLit(pairs) => {
            for (k, v) in pairs {
                check_undefined_expr(k, declared, warned, warnings);
                check_undefined_expr(v, declared, warned, warnings);
            }
        }
        Expr::Unary { expr: inner, .. } | Expr::Grouped(inner) => {
            check_undefined_expr(inner, declared, warned, warnings);
        }
        Expr::Binary { left, right, .. } => {
            check_undefined_expr(left, declared, warned, warnings);
            check_undefined_expr(right, declared, warned, warnings);
        }
        Expr::Call { args, .. } | Expr::BuiltinCall { args, .. } => {
            for a in args {
                check_undefined_expr(a, declared, warned, warnings);
            }
        }
        Expr::MethodCall { object, args, .. } => {
            check_undefined_expr(object, declared, warned, warnings);
            for a in args {
                check_undefined_expr(a, declared, warned, warnings);
            }
        }
        Expr::Index { object, index } => {
            check_undefined_expr(object, declared, warned, warnings);
            check_undefined_expr(index, declared, warned, warnings);
        }
        Expr::Field { object, .. } => {
            check_undefined_expr(object, declared, warned, warnings);
        }
        _ => {}
    }
}

fn collect_mutations(stmt: &Stmt, mutated: &mut HashSet<String>) {
    match stmt {
        Stmt::Assign { target, value, .. } => {
            match target {
                AssignTarget::Ident(name) => {
                    mutated.insert(name.clone());
                }
                AssignTarget::Index(obj, _) | AssignTarget::Field(obj, _) => {
                    if let Some(name) = root_ident(obj) {
                        mutated.insert(name);
                    }
                }
            }
            collect_expr_mutations(value, mutated);
        }
        Stmt::VarDecl { value, .. } => collect_expr_mutations(value, mutated),
        Stmt::ExprStmt(e) => collect_expr_mutations(e, mutated),
        Stmt::If {
            cond,
            then_body,
            else_ifs,
            else_body,
        } => {
            collect_expr_mutations(cond, mutated);
            for s in then_body {
                collect_mutations(&s.stmt, mutated);
            }
            for (c, b) in else_ifs {
                collect_expr_mutations(c, mutated);
                for s in b {
                    collect_mutations(&s.stmt, mutated);
                }
            }
            if let Some(eb) = else_body {
                for s in eb {
                    collect_mutations(&s.stmt, mutated);
                }
            }
        }
        Stmt::While { cond, body } => {
            collect_expr_mutations(cond, mutated);
            for s in body {
                collect_mutations(&s.stmt, mutated);
            }
        }
        Stmt::ForRange {
            start,
            end,
            step,
            body,
            ..
        } => {
            collect_expr_mutations(start, mutated);
            collect_expr_mutations(end, mutated);
            if let Some(st) = step {
                collect_expr_mutations(st, mutated);
            }
            for s in body {
                collect_mutations(&s.stmt, mutated);
            }
        }
        Stmt::ForEach { iter, body, .. } => {
            collect_expr_mutations(iter, mutated);
            for s in body {
                collect_mutations(&s.stmt, mutated);
            }
        }
        Stmt::FuncDecl { body, .. } => {
            for s in body {
                collect_mutations(&s.stmt, mutated);
            }
        }
        Stmt::Return(Some(e)) => collect_expr_mutations(e, mutated),
        _ => {}
    }
}

fn collect_expr_mutations(expr: &Expr, mutated: &mut HashSet<String>) {
    match expr {
        Expr::BuiltinCall {
            builtin: Builtin::Push | Builtin::Pop,
            args,
        } => {
            if let Some(first) = args.first() {
                if let Some(name) = root_ident(first) {
                    mutated.insert(name);
                }
            }
            for a in args {
                collect_expr_mutations(a, mutated);
            }
        }
        Expr::Call { args, .. } | Expr::BuiltinCall { args, .. } => {
            for a in args {
                collect_expr_mutations(a, mutated);
            }
        }
        Expr::MethodCall { object, args, .. } => {
            collect_expr_mutations(object, mutated);
            for a in args {
                collect_expr_mutations(a, mutated);
            }
        }
        Expr::Binary { left, right, .. } => {
            collect_expr_mutations(left, mutated);
            collect_expr_mutations(right, mutated);
        }
        Expr::Unary { expr: inner, .. } | Expr::Grouped(inner) => {
            collect_expr_mutations(inner, mutated);
        }
        Expr::ArrayLit(items) => {
            for i in items {
                collect_expr_mutations(i, mutated);
            }
        }
        Expr::MapLit(pairs) => {
            for (k, v) in pairs {
                collect_expr_mutations(k, mutated);
                collect_expr_mutations(v, mutated);
            }
        }
        Expr::Index { object, index } => {
            collect_expr_mutations(object, mutated);
            collect_expr_mutations(index, mutated);
        }
        Expr::Field { object, .. } => collect_expr_mutations(object, mutated),
        _ => {}
    }
}

fn root_ident(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Ident(name) => Some(name.clone()),
        Expr::Index { object, .. } | Expr::Field { object, .. } => root_ident(object),
        _ => None,
    }
}

fn apply_mutability(node: &mut StmtNode, mutated: &HashSet<String>) {
    match &mut node.stmt {
        Stmt::VarDecl { name, mutable, .. } => {
            if mutated.contains(name) {
                *mutable = true;
            }
        }
        Stmt::If {
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            for s in then_body {
                apply_mutability(s, mutated);
            }
            for (_, b) in else_ifs {
                for s in b {
                    apply_mutability(s, mutated);
                }
            }
            if let Some(eb) = else_body {
                for s in eb {
                    apply_mutability(s, mutated);
                }
            }
        }
        Stmt::While { body, .. }
        | Stmt::ForRange { body, .. }
        | Stmt::ForEach { body, .. }
        | Stmt::FuncDecl { body, .. } => {
            for s in body {
                apply_mutability(s, mutated);
            }
        }
        _ => {}
    }
}

fn analyze_stmt(
    node: &mut StmtNode,
    env: &mut HashMap<String, Type>,
    funcs: &mut HashMap<String, FuncSig>,
    mutated: &mut HashSet<String>,
) {
    match &mut node.stmt {
        Stmt::VarDecl {
            name, ty, value, ..
        } => {
            let inferred = analyze_expr(value, env, funcs);
            *ty = merge_types(ty, &inferred);
            env.insert(name.clone(), ty.clone());
        }
        Stmt::Assign { target, value, .. } => {
            let val_ty = analyze_expr(value, env, funcs);
            match target {
                AssignTarget::Ident(name) => {
                    let prev = env.get(name).cloned().unwrap_or(Type::Unknown);
                    env.insert(name.clone(), merge_types(&prev, &val_ty));
                }
                AssignTarget::Index(obj, idx) => {
                    analyze_expr(obj, env, funcs);
                    analyze_expr(idx, env, funcs);
                }
                AssignTarget::Field(obj, _) => {
                    analyze_expr(obj, env, funcs);
                }
            }
        }
        Stmt::ExprStmt(expr) => {
            analyze_expr(expr, env, funcs);
        }
        Stmt::If {
            cond,
            then_body,
            else_ifs,
            else_body,
        } => {
            analyze_expr(cond, env, funcs);
            for s in then_body {
                analyze_stmt(s, env, funcs, mutated);
            }
            for (c, b) in else_ifs {
                analyze_expr(c, env, funcs);
                for s in b {
                    analyze_stmt(s, env, funcs, mutated);
                }
            }
            if let Some(eb) = else_body {
                for s in eb {
                    analyze_stmt(s, env, funcs, mutated);
                }
            }
        }
        Stmt::While { cond, body } => {
            analyze_expr(cond, env, funcs);
            for s in body {
                analyze_stmt(s, env, funcs, mutated);
            }
        }
        Stmt::ForRange {
            var,
            start,
            end,
            step,
            body,
            ..
        } => {
            analyze_expr(start, env, funcs);
            analyze_expr(end, env, funcs);
            if let Some(st) = step {
                analyze_expr(st, env, funcs);
            }
            let prev = env.insert(var.clone(), Type::Int);
            for s in body {
                analyze_stmt(s, env, funcs, mutated);
            }
            if let Some(p) = prev {
                env.insert(var.clone(), p);
            } else {
                env.remove(var);
            }
        }
        Stmt::ForEach { var, iter, body } => {
            let iter_ty = analyze_expr(iter, env, funcs);
            let elem_ty = match iter_ty {
                Type::Array(inner) => *inner,
                Type::String => Type::String,
                _ => Type::Unknown,
            };
            let prev = env.insert(var.clone(), elem_ty);
            for s in body {
                analyze_stmt(s, env, funcs, mutated);
            }
            if let Some(p) = prev {
                env.insert(var.clone(), p);
            } else {
                env.remove(var);
            }
        }
        Stmt::FuncDecl {
            name,
            params,
            return_type,
            body,
        } => {
            let mut local_env = env.clone();
            if let Some(sig) = funcs.get(name) {
                for (p, inf) in params.iter_mut().zip(sig.params.iter()) {
                    p.ty = merge_types(&p.ty, inf);
                }
            }
            for p in params.iter() {
                local_env.insert(p.name.clone(), p.ty.clone());
            }
            let mut inferred_ret = return_type.clone();
            for s in body.iter_mut() {
                analyze_stmt(s, &mut local_env, funcs, mutated);
                collect_return_type(&s.stmt, &local_env, funcs, &mut inferred_ret);
            }
            *return_type = merge_types(return_type, &inferred_ret);
            let sig = funcs.entry(name.clone()).or_default();
            sig.ret = merge_types(&sig.ret, return_type);
            if sig.params.len() < params.len() {
                sig.params.resize(params.len(), Type::Unknown);
            }
            for (i, p) in params.iter().enumerate() {
                sig.params[i] = merge_types(&sig.params[i], &p.ty);
            }
        }
        Stmt::Return(Some(expr)) => {
            analyze_expr(expr, env, funcs);
        }
        Stmt::Return(None)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Import { .. }
        | Stmt::CommentOnly(_)
        | Stmt::BlankLine => {}
    }
}

fn collect_return_type(
    stmt: &Stmt,
    env: &HashMap<String, Type>,
    funcs: &HashMap<String, FuncSig>,
    ret: &mut Type,
) {
    match stmt {
        Stmt::Return(Some(expr)) => {
            let t = infer_expr_type(expr, env, funcs);
            *ret = merge_types(ret, &t);
        }
        Stmt::If {
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            for s in then_body {
                collect_return_type(&s.stmt, env, funcs, ret);
            }
            for (_, b) in else_ifs {
                for s in b {
                    collect_return_type(&s.stmt, env, funcs, ret);
                }
            }
            if let Some(eb) = else_body {
                for s in eb {
                    collect_return_type(&s.stmt, env, funcs, ret);
                }
            }
        }
        Stmt::While { body, .. } | Stmt::ForRange { body, .. } | Stmt::ForEach { body, .. } => {
            for s in body {
                collect_return_type(&s.stmt, env, funcs, ret);
            }
        }
        _ => {}
    }
}

fn analyze_expr(
    expr: &mut Expr,
    env: &HashMap<String, Type>,
    funcs: &mut HashMap<String, FuncSig>,
) -> Type {
    match expr {
        Expr::IntLit(_) => Type::Int,
        Expr::FloatLit(_) => Type::Float,
        Expr::BoolLit(_) => Type::Bool,
        Expr::StringLit(_) => Type::String,
        Expr::NullLit => Type::Unknown,
        Expr::Ident(name) => env.get(name).cloned().unwrap_or(Type::Unknown),
        Expr::ArrayLit(items) => {
            let mut elem = Type::Unknown;
            for item in items {
                let t = analyze_expr(item, env, funcs);
                elem = merge_types(&elem, &t);
            }
            Type::Array(Box::new(elem))
        }
        Expr::MapLit(pairs) => {
            let mut kt = Type::Unknown;
            let mut vt = Type::Unknown;
            for (k, v) in pairs {
                kt = merge_types(&kt, &analyze_expr(k, env, funcs));
                vt = merge_types(&vt, &analyze_expr(v, env, funcs));
            }
            Type::Map(Box::new(kt), Box::new(vt))
        }
        Expr::Unary { op, expr: inner } => {
            let t = analyze_expr(inner, env, funcs);
            match op {
                UnaryOp::Neg => t,
                UnaryOp::Not => Type::Bool,
            }
        }
        Expr::Binary { op, left, right } => {
            let lt = analyze_expr(left, env, funcs);
            let rt = analyze_expr(right, env, funcs);
            if *op == BinOp::Add && (lt == Type::String || rt == Type::String) {
                *op = BinOp::Concat;
                return Type::String;
            }
            match op {
                BinOp::Concat => Type::String,
                BinOp::Eq
                | BinOp::Neq
                | BinOp::Lt
                | BinOp::Lte
                | BinOp::Gt
                | BinOp::Gte
                | BinOp::And
                | BinOp::Or => Type::Bool,
                BinOp::Div => Type::Float,
                BinOp::FloorDiv => Type::Int,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Mod | BinOp::Pow => {
                    if lt == Type::Float || rt == Type::Float {
                        Type::Float
                    } else if lt == Type::Int || rt == Type::Int {
                        Type::Int
                    } else {
                        Type::Unknown
                    }
                }
            }
        }
        Expr::Call { callee, args } => {
            let mut arg_types = Vec::new();
            for a in args.iter_mut() {
                arg_types.push(analyze_expr(a, env, funcs));
            }
            if let Some(sig) = funcs.get_mut(callee) {
                if sig.params.len() < arg_types.len() {
                    sig.params.resize(arg_types.len(), Type::Unknown);
                }
                for (i, at) in arg_types.iter().enumerate() {
                    sig.params[i] = merge_types(&sig.params[i], at);
                }
                sig.ret.clone()
            } else {
                Type::Unknown
            }
        }
        Expr::MethodCall { object, args, .. } => {
            analyze_expr(object, env, funcs);
            for a in args {
                analyze_expr(a, env, funcs);
            }
            Type::Unknown
        }
        Expr::BuiltinCall { builtin, args } => {
            for a in args.iter_mut() {
                analyze_expr(a, env, funcs);
            }
            match builtin {
                Builtin::Print | Builtin::Push => Type::Void,
                Builtin::Len | Builtin::ToInt => Type::Int,
                Builtin::ToFloat | Builtin::Floor | Builtin::Ceil | Builtin::Sqrt => Type::Float,
                Builtin::ToString | Builtin::Upper | Builtin::Lower => Type::String,
                Builtin::Contains => Type::Bool,
                Builtin::Pop => {
                    if let Some(first) = args.first() {
                        match infer_expr_type(first, env, funcs) {
                            Type::Array(inner) => *inner,
                            _ => Type::Unknown,
                        }
                    } else {
                        Type::Unknown
                    }
                }
                Builtin::Abs | Builtin::Min | Builtin::Max => {
                    if let Some(first) = args.first() {
                        infer_expr_type(first, env, funcs)
                    } else {
                        Type::Int
                    }
                }
            }
        }
        Expr::Index { object, index } => {
            let ot = analyze_expr(object, env, funcs);
            analyze_expr(index, env, funcs);
            match ot {
                Type::Array(inner) => *inner,
                Type::Map(_, v) => *v,
                Type::String => Type::String,
                _ => Type::Unknown,
            }
        }
        Expr::Field { object, .. } => {
            analyze_expr(object, env, funcs);
            Type::Unknown
        }
        Expr::Grouped(inner) => analyze_expr(inner, env, funcs),
    }
}

fn infer_expr_type(expr: &Expr, env: &HashMap<String, Type>, funcs: &HashMap<String, FuncSig>) -> Type {
    match expr {
        Expr::IntLit(_) => Type::Int,
        Expr::FloatLit(_) => Type::Float,
        Expr::BoolLit(_) => Type::Bool,
        Expr::StringLit(_) => Type::String,
        Expr::NullLit => Type::Unknown,
        Expr::Ident(n) => env.get(n).cloned().unwrap_or(Type::Unknown),
        Expr::ArrayLit(items) => {
            let mut elem = Type::Unknown;
            for i in items {
                elem = merge_types(&elem, &infer_expr_type(i, env, funcs));
            }
            Type::Array(Box::new(elem))
        }
        Expr::MapLit(pairs) => {
            let mut kt = Type::Unknown;
            let mut vt = Type::Unknown;
            for (k, v) in pairs {
                kt = merge_types(&kt, &infer_expr_type(k, env, funcs));
                vt = merge_types(&vt, &infer_expr_type(v, env, funcs));
            }
            Type::Map(Box::new(kt), Box::new(vt))
        }
        Expr::Unary { op, expr: inner } => match op {
            UnaryOp::Neg => infer_expr_type(inner, env, funcs),
            UnaryOp::Not => Type::Bool,
        },
        Expr::Binary { op, left, right } => match op {
            BinOp::Concat => Type::String,
            BinOp::Eq
            | BinOp::Neq
            | BinOp::Lt
            | BinOp::Lte
            | BinOp::Gt
            | BinOp::Gte
            | BinOp::And
            | BinOp::Or => Type::Bool,
            BinOp::Div => Type::Float,
            BinOp::FloorDiv => Type::Int,
            _ => {
                let lt = infer_expr_type(left, env, funcs);
                let rt = infer_expr_type(right, env, funcs);
                if lt == Type::Float || rt == Type::Float {
                    Type::Float
                } else if lt == Type::Int || rt == Type::Int {
                    Type::Int
                } else {
                    Type::Unknown
                }
            }
        },
        Expr::Call { callee, .. } => funcs.get(callee).map(|s| s.ret.clone()).unwrap_or(Type::Unknown),
        Expr::BuiltinCall { builtin, args } => match builtin {
            Builtin::Print | Builtin::Push => Type::Void,
            Builtin::Len | Builtin::ToInt => Type::Int,
            Builtin::ToFloat | Builtin::Floor | Builtin::Ceil | Builtin::Sqrt => Type::Float,
            Builtin::ToString | Builtin::Upper | Builtin::Lower => Type::String,
            Builtin::Contains => Type::Bool,
            Builtin::Pop => args
                .first()
                .map(|a| match infer_expr_type(a, env, funcs) {
                    Type::Array(inner) => *inner,
                    _ => Type::Unknown,
                })
                .unwrap_or(Type::Unknown),
            Builtin::Abs | Builtin::Min | Builtin::Max => args
                .first()
                .map(|a| infer_expr_type(a, env, funcs))
                .unwrap_or(Type::Int),
        },
        Expr::Index { object, .. } => match infer_expr_type(object, env, funcs) {
            Type::Array(inner) => *inner,
            Type::Map(_, v) => *v,
            Type::String => Type::String,
            _ => Type::Unknown,
        },
        Expr::Grouped(inner) => infer_expr_type(inner, env, funcs),
        Expr::MethodCall { .. } | Expr::Field { .. } => Type::Unknown,
    }
}

pub fn merge_types(a: &Type, b: &Type) -> Type {
    match (a, b) {
        (Type::Unknown, other) | (other, Type::Unknown) => other.clone(),
        (Type::Int, Type::Float) | (Type::Float, Type::Int) => Type::Float,
        (Type::Array(x), Type::Array(y)) => Type::Array(Box::new(merge_types(x, y))),
        (Type::Map(k1, v1), Type::Map(k2, v2)) => {
            Type::Map(Box::new(merge_types(k1, k2)), Box::new(merge_types(v1, v2)))
        }
        (x, _) => x.clone(),
    }
}
