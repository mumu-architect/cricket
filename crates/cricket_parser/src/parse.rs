use chumsky::input::ValueInput;
use chumsky::prelude::*;
use cricket_ast::expr::{BinOp, Expr};
use cricket_ast::item::{Func, Item};
use cricket_ast::pattern::Pat;
use cricket_ast::stmt::Stmt;
use cricket_lexer::token::Token;
use cricket_span::span::Span;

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

    // 表达式：支持标识符、整数、字符串、括号、函数/宏调用，以及 + - * / 的优先级（乘除高于加减，左结合）
    let expr = recursive(|expr| {
        // 宏调用：<ident>!(<expr>,* )
        let macro_call = select! { Token::Ident(name) => name }
            .then_ignore(just(Token::Bang))
            .then_ignore(just(Token::LParen))
            .then(
                expr.clone()
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<Expr>>(),
            )
            .then_ignore(just(Token::RParen))
            .map_with(move |(name, args), e| {
                Expr::MacroCall(name, args, to_span(file, e.span()))
            });

        // 函数调用：<ident>(<expr>,* )?，无括号时退化为普通标识符
        let call = select! { Token::Ident(name) => name }
            .then(
                just(Token::LParen)
                    .ignore_then(
                        expr.clone()
                            .separated_by(just(Token::Comma))
                            .collect::<Vec<Expr>>(),
                    )
                    .then_ignore(just(Token::RParen))
                    .or_not(),
            )
            .map_with(move |(name, args), e| match args {
                Some(args) => Expr::Call(name, args, to_span(file, e.span())),
                None => Expr::Ident(name, to_span(file, e.span())),
            });

        let literal = select! {
            Token::Int(raw) = e => Expr::IntLit(raw, to_span(file, e.span())),
            Token::Str(s) = e => Expr::StrLit(s, to_span(file, e.span())),
        };

        let atom = macro_call
            .or(call)
            .or(literal)
            .or(just(Token::LParen)
                .ignore_then(expr)
                .then_ignore(just(Token::RParen)));

        // 乘除层级：结合最紧
        let term = atom.clone().foldl_with(
            just(Token::Star)
                .to(BinOp::Mul)
                .or(just(Token::Slash).to(BinOp::Div))
                .then(atom)
                .repeated(),
            move |lhs, (op, rhs), e| {
                Expr::Binary(op, Box::new(lhs), Box::new(rhs), to_span(file, e.span()))
            },
        );

        // 加减层级：优先级低于乘除
        term.clone().foldl_with(
            just(Token::Plus)
                .to(BinOp::Add)
                .or(just(Token::Minus).to(BinOp::Sub))
                .then(term)
                .repeated(),
            move |lhs, (op, rhs), e| {
                Expr::Binary(op, Box::new(lhs), Box::new(rhs), to_span(file, e.span()))
            },
        )
    });

    // let <pat> (= <expr>)? ;
    let let_stmt = just(Token::Let)
        .ignore_then(pat)
        .then(just(Token::Eq).ignore_then(expr.clone()).or_not())
        .then_ignore(just(Token::Semicolon))
        .map_with(move |(p, e), s| Stmt::Let(p, e, to_span(file, s.span())));

    // return (<expr>)? ;
    let ret_stmt = just(Token::Return)
        .ignore_then(expr.clone().or_not())
        .then_ignore(just(Token::Semicolon))
        .map_with(move |e, s| Stmt::Return(e, to_span(file, s.span())));

    // <expr> ;
    let expr_stmt = expr
        .then_ignore(just(Token::Semicolon))
        .map_with(move |e, s| Stmt::Expr(e, to_span(file, s.span())));

    let stmt = let_stmt.or(ret_stmt).or(expr_stmt);

    // fn <name>(<pat>,* ) { <stmt>* }
    let params = pat
        .clone()
        .separated_by(just(Token::Comma))
        .collect::<Vec<Pat>>();

    let func = just(Token::Fn)
        .ignore_then(select! { Token::Ident(name) => name })
        .then_ignore(just(Token::LParen))
        .then(params)
        .then_ignore(just(Token::RParen))
        .then_ignore(just(Token::LBrace))
        .then(stmt.repeated().collect::<Vec<Stmt>>())
        .then_ignore(just(Token::RBrace))
        .map_with(move |((name, params), body), s| Func {
            name,
            params,
            body,
            span: to_span(file, s.span()),
        })
        .map(Item::Func);

    func.repeated().collect::<Vec<Item>>().then_ignore(end())
}
