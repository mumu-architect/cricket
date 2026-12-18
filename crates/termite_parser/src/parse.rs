use chumsky::prelude::*;
use termite_ast::item::{Func, Item};
use termite_ast::pattern::Pat;
use termite_ast::stmt::Stmt;
use termite_lexer::token::Token;
use termite_span::span::Span;

/// 这个版本先搭空框架，后面再逐步完善文法
pub fn parser() -> impl Parser<Token, Vec<Item>, Error = Simple<Token>> {
    let ident = select! {
        Token::Ident(name) => name,
    };

    let pat = ident.map_with_span(|n, s| Pat::Ident(n, s));

    let stmt = recursive(|stmt| {
        let let_stmt = just(Token::Let)
            .then(pat)
            .then(just(Token::Eq).ignore_then(ident.map_with_span(|n, s| {
                termite_ast::expr::Expr::Ident(n, s)
            })).or_not())
            .then(just(Token::Semi))
            .map_with_span(|((_, p, e), _), s| Stmt::Let(p, e, s));

        let ret_stmt = just(Token::Return)
            .then(ident.map_with_span(|n, s| termite_ast::expr::Expr::Ident(n, s)).or_not())
            .then(just(Token::Semi))
            .map_with_span(|((_, e), _), s| Stmt::Return(e, s));

        let_stmt.or(ret_stmt)
    });

    let func = just(Token::Fn)
        .then(ident)
        .then(just(Token::LParen))
        .then(just(Token::RParen))
        .then(just(Token::LCurly))
        .then(stmt.repeated())
        .then(just(Token::RCurly))
        .map_with_span(|((((_, name), _, _), _), body), s| Func {
            name,
            body,
            span: s,
        })
        .map(Item::Func);

    func.repeated().then_ignore(end())
}
