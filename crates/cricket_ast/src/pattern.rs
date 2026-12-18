use cricket_span::span::Span;

#[derive(Debug)]
pub enum Pat {
    Ident(String, Span),
}
