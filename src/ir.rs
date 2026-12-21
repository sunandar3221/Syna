#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommentKind {
    Line,
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub kind: CommentKind,
    pub text: String,
}

impl Comment {
    pub fn line(text: impl Into<String>) -> Self {
        Self {
            kind: CommentKind::Line,
            text: text.into(),
        }
    }

    pub fn block(text: impl Into<String>) -> Self {
        Self {
            kind: CommentKind::Block,
            text: text.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Program {
    pub items: Vec<StmtNode>,
    pub has_explicit_main: bool,
    pub warnings: Vec<String>,
    pub imported_libs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct StmtNode {
    pub leading_comments: Vec<Comment>,
    pub stmt: Stmt,
    pub trailing_comment: Option<Comment>,
}

impl StmtNode {
    pub fn new(stmt: Stmt) -> Self {
        Self {
            leading_comments: Vec::new(),
            stmt,
            trailing_comment: None,
        }
    }

    pub fn comment_only(comment: Comment) -> Self {
        Self {
            leading_comments: Vec::new(),
            stmt: Stmt::CommentOnly(comment),
            trailing_comment: None,
        }
    }

    pub fn blank() -> Self {
        Self {
            leading_comments: Vec::new(),
            stmt: Stmt::BlankLine,
            trailing_comment: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Int,
    Float,
    Bool,
    String,
    Array(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Void,
    Unknown,
}

impl Type {
    pub fn is_copy(&self) -> bool {
        matches!(self, Type::Int | Type::Float | Type::Bool | Type::Void)
    }

    pub fn is_numeric(&self) -> bool {
        matches!(self, Type::Int | Type::Float)
    }
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Type,
}

#[derive(Debug, Clone)]
pub enum AssignTarget {
    Ident(String),
    Index(Expr, Expr),
    Field(Expr, String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    Set,
    AddSet,
    SubSet,
    MulSet,
    DivSet,
    ModSet,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    VarDecl {
        name: String,
        ty: Type,
        value: Expr,
        mutable: bool,
        is_const: bool,
    },
    Assign {
        target: AssignTarget,
        op: AssignOp,
        value: Expr,
    },
    ExprStmt(Expr),
    If {
        cond: Expr,
        then_body: Vec<StmtNode>,
        else_ifs: Vec<(Expr, Vec<StmtNode>)>,
        else_body: Option<Vec<StmtNode>>,
    },
    While {
        cond: Expr,
        body: Vec<StmtNode>,
    },
    ForRange {
        var: String,
        start: Expr,
        end: Expr,
        step: Option<Expr>,
        inclusive: bool,
        body: Vec<StmtNode>,
    },
    ForEach {
        var: String,
        iter: Expr,
        body: Vec<StmtNode>,
    },
    FuncDecl {
        name: String,
        params: Vec<Param>,
        return_type: Type,
        body: Vec<StmtNode>,
    },
    Return(Option<Expr>),
    Break,
    Continue,
    Import {
        module: String,
        alias: Option<String>,
        raw: String,
    },
    CommentOnly(Comment),
    BlankLine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    Concat,
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Print,
    Len,
    Push,
    Pop,
    Abs,
    Floor,
    Ceil,
    Sqrt,
    Min,
    Max,
    ToString,
    ToInt,
    ToFloat,
    Upper,
    Lower,
    Contains,
}

#[derive(Debug, Clone)]
pub enum Expr {
    IntLit(i64),
    FloatLit(f64),
    BoolLit(bool),
    StringLit(String),
    NullLit,
    Ident(String),
    ArrayLit(Vec<Expr>),
    MapLit(Vec<(Expr, Expr)>),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
    },
    MethodCall {
        object: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },
    BuiltinCall {
        builtin: Builtin,
        args: Vec<Expr>,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    Field {
        object: Box<Expr>,
        field: String,
    },
    Grouped(Box<Expr>),
}

/// Convert a 1-based Lua index expression into a canonical 0-based IR index.
pub fn lua_index_to_zero_based(index: Expr) -> Expr {
    match index {
        Expr::StringLit(_) => index,
        Expr::IntLit(n) => Expr::IntLit(n - 1),
        Expr::Binary {
            op: BinOp::Add,
            left,
            right,
        } if matches!(*right, Expr::IntLit(1)) => *left,
        other => Expr::Binary {
            op: BinOp::Sub,
            left: Box::new(other),
            right: Box::new(Expr::IntLit(1)),
        },
    }
}

/// Collapse runs of consecutive BlankLine nodes to at most one.
pub fn collapse_blank_lines(stmts: &mut Vec<StmtNode>) {
    let mut prev_blank = false;
    stmts.retain(|node| {
        if matches!(node.stmt, Stmt::BlankLine) {
            if prev_blank {
                return false;
            }
            prev_blank = true;
            true
        } else {
            prev_blank = false;
            true
        }
    });
    while matches!(stmts.first().map(|s| &s.stmt), Some(Stmt::BlankLine)) {
        stmts.remove(0);
    }
    while matches!(stmts.last().map(|s| &s.stmt), Some(Stmt::BlankLine)) {
        stmts.pop();
    }
}
