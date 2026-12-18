//! 编译器驱动逻辑：加载文件、lex、parse、输出ast
use std::fs;
use std::path::Path;

use chumsky::prelude::*;
use logos::Lexer;

use termite_span::source::{FileId, SourceMap};
use termite_lexer::token::Token;
use termite_parser::parse::parser;

/// 读取 .term 文件，执行 lex + parse，返回 ast 或者诊断
pub fn compile_file(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    let text = fs::read_to_string(p).map_err(|e| format!("读文件失败: {}", e))?;

    let mut srcmap = SourceMap::new();
    let fid = srcmap.add_file(p.to_path_buf(), text.clone());

    // 词法分析
    let lex = Token::lexer(&text);
    let tokens: Vec<(Token, std::ops::Range<usize>)> = lex
        .spanned()
        .map(|(tok, span)| (tok, span))
        .collect();

    // 把带范围的 token 转为 chumsky 输入流
    let token_stream = tokens.into_iter().map(|(t, _)| t);

    // 语法解析
    let ast = parser().parse(token_stream).map_err(|errs| {
        errs.iter()
            .map(|e| format!("解析错误: {:?}", e))
            .collect::<Vec<_>>()
            .join("\n")
    })?;

    println!("=== 解析成功，AST ===");
    println!("{:#?}", ast);

    Ok(())
}
