use termite_span::span::Span;
use crate::stmt::Stmt;

#[derive(Debug)]
pub struct Func {
    pub name: String,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug)]
pub enum Item {
    Func(Func),
}
