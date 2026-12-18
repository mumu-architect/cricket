use chumsky::input::ValueInput;
use chumsky::prelude::*;
use termite_ast::expr::Expr;
use termite_ast::item::{Func, Item};
use termite_ast::pattern::Pat;
use termite_ast::stmt::Stmt;
use termite_lexer::token::Token;
use termite_span::span::Span;

/// 把 chumsky 的字节范围转成 AST 使用的 Span。
fn to_span(file: &str, s: SimpleSpan<usize>) -> Span {
    Span::new(file, s.start, s.end)
}

/// 这个版本先搭空框架，后面再逐步完善文法
pub fn parser<'src, I>(
    file: &'src str,
) -> impl Parser<'src, I, Vec<Item>, extra::Err<Rich<'src, Token>>> + 'src
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan<usize>> + 'src,
{
    // 模式：目前只支持单个标识符
    let pat = select! {
        Token::Ident(name) = e => Pat::Ident(name, to_span(file, e.span())),
    };

    // 表达式：目前只有标识符和整数字面量
    let expr = select! {
        Token::Ident(name) = e => Expr::Ident(name, to_span(file, e.span())),
        Token::Int(raw) = e => Expr::IntLit(raw, to_span(file, e.span())),
    };

    // let <pat> (= <expr>)? ;
    let let_stmt = just(Token::Let)
        .ignore_then(pat)
        .then(just(Token::Eq).ignore_then(expr.clone()).or_not())
        .then_ignore(just(Token::Semicolon))
        .map_with(move |(p, e), s| Stmt::Let(p, e, to_span(file, s.span())));

    // return (<expr>)? ;
    let ret_stmt = just(Token::Return)
        .ignore_then(expr.or_not())
        .then_ignore(just(Token::Semicolon))
        .map_with(move |e, s| Stmt::Return(e, to_span(file, s.span())));

    let stmt = let_stmt.or(ret_stmt);

    // fn <name>() { <stmt>* }
    let func = just(Token::Fn)
        .ignore_then(select! { Token::Ident(name) => name })
        .then_ignore(just(Token::LParen))
        .then_ignore(just(Token::RParen))
        .then_ignore(just(Token::LBrace))
        .then(stmt.repeated().collect::<Vec<Stmt>>())
        .then_ignore(just(Token::RBrace))
        .map_with(move |(name, body), s| Func {
            name,
            body,
            span: to_span(file, s.span()),
        })
        .map(Item::Func);

    func.repeated().collect::<Vec<Item>>().then_ignore(end())
}
