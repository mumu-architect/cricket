use termite_span::span::Span;

#[derive(Debug)]
pub enum Expr {
    IntLit(String, Span),
    Ident(String, Span),
}
