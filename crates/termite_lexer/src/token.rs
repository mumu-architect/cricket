use logos::Logos;

#[derive(Debug, Clone, PartialEq, Logos)]
pub enum Token {
    #[token("fn")]
    Fn,
    #[token("let")]
    Let,
    #[token("return")]
    Return,

    #[token("{")]
    LCurly,
    #[token("}")]
    RCurly,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token(";")]
    Semi,
    #[token("=")]
    Eq,

    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Ident(String),

    #[regex(r"[0-9]+")]
    IntLit(String),

    #[error]
    Error,

    #[regex(r"\s+", logos::skip)]
    Whitespace,
}
