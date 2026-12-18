use std::ops::Range;

use logos::Logos;

#[derive(Logos, Debug, Clone, PartialEq)]
pub enum TokenKind {
    #[regex(r"[ \t\r\n]+", logos::skip)]
    Whitespace,

    #[regex(r"//[^\n]*")]
    LineComment,

    #[regex(r"[A-Za-z_][A-Za-z0-9_]*")]
    Ident,

    #[regex(r"[0-9]+")]
    Int,

    #[regex(r#""[^"]*""#)]
    Str,

    #[token("fn")]
    Fn,

    #[token("let")]
    Let,

    #[token("return")]
    Return,

    #[token("{")]
    LBrace,

    #[token("}")]
    RBrace,

    #[token("(")]
    LParen,

    #[token(")")]
    RParen,

    #[token(";")]
    Semicolon,

    #[token(",")]
    Comma,

    #[token("=")]
    Eq,

    #[token("!")]
    Bang,

    #[token("+")]
    Plus,

    #[token("-")]
    Minus,

    #[token("*")]
    Star,

    #[token("/")]
    Slash,

    /// 无法识别的字符。
    Error,
}

/// 供 cricket_parser 使用的 token，标识符等携带原始文本。
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Ident(String),
    Int(String),
    Str(String),
    Fn,
    Let,
    Return,
    LBrace,
    RBrace,
    LParen,
    RParen,
    Semicolon,
    Comma,
    Eq,
    Bang,
    Plus,
    Minus,
    Star,
    Slash,
}

impl TokenKind {
    /// 把 token 种类和对应源码片段合成为带负载的 Token，忽略空白、注释和错误字符。
    pub fn to_token(&self, lexeme: &str) -> Option<Token> {
        Some(match self {
            TokenKind::Ident => Token::Ident(lexeme.to_string()),
            TokenKind::Int => Token::Int(lexeme.to_string()),
            TokenKind::Str => Token::Str(lexeme[1..lexeme.len() - 1].to_string()),
            TokenKind::Fn => Token::Fn,
            TokenKind::Let => Token::Let,
            TokenKind::Return => Token::Return,
            TokenKind::LBrace => Token::LBrace,
            TokenKind::RBrace => Token::RBrace,
            TokenKind::LParen => Token::LParen,
            TokenKind::RParen => Token::RParen,
            TokenKind::Semicolon => Token::Semicolon,
            TokenKind::Comma => Token::Comma,
            TokenKind::Eq => Token::Eq,
            TokenKind::Bang => Token::Bang,
            TokenKind::Plus => Token::Plus,
            TokenKind::Minus => Token::Minus,
            TokenKind::Star => Token::Star,
            TokenKind::Slash => Token::Slash,
            TokenKind::Whitespace | TokenKind::LineComment | TokenKind::Error => return None,
        })
    }
}

/// 词法分析：返回 token 及其在源码中的字节范围。
pub fn tokenize(text: &str) -> Vec<(Token, Range<usize>)> {
    let mut out = Vec::new();
    let mut lexer = TokenKind::lexer(text);
    while let Some(kind) = lexer.next() {
        let span = lexer.span();
        if let Ok(kind) = kind {
            if let Some(tok) = kind.to_token(&text[span.clone()]) {
                out.push((tok, span));
            }
        }
    }
    out
}
