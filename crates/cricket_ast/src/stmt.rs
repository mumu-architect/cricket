use cricket_span::span::Span;
use crate::expr::Expr;
use crate::pattern::Pat;

#[derive(Debug)]
pub enum Stmt {
    Let(Pat, Option<Expr>, Span),
    Return(Option<Expr>, Span),
    Expr(Expr, Span),
}
