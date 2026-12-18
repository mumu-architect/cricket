use cricket_span::span::Span;
use crate::pattern::Pat;
use crate::stmt::Stmt;

#[derive(Debug)]
pub struct Func {
    pub name: String,
    pub params: Vec<Pat>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug)]
pub enum Item {
    Func(Func),
}
