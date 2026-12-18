//! 编译器驱动逻辑：加载文件、lex、parse、输出ast
use std::fs;
use std::path::Path;

use chumsky::input::{Input, Stream};
use chumsky::span::SimpleSpan;
use chumsky::Parser;

use cricket_lexer::token::tokenize;
use cricket_parser::parse::parser;
use cricket_span::source::SourceMap;

/// 读取 .term 文件，执行 lex + parse，返回 cricket_ast 或者诊断
pub fn compile_file(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    let text = fs::read_to_string(p).map_err(|e| format!("读文件失败: {}", e))?;

    let mut srcmap = SourceMap::new();
    let _fid = srcmap.add_file(p.to_path_buf(), text.clone());

    // 词法分析：token 及其源码字节范围
    let lexed = tokenize(&text);
    let (tokens, byte_ranges): (Vec<_>, Vec<_>) = lexed.into_iter().unzip();

    // 把 chumsky 的 token 下标范围映射回源码字节范围
    let text_len = text.len();
    let input = Stream::from_iter(tokens).map_span(move |s: SimpleSpan<usize>| {
        let start = byte_ranges.get(s.start).map_or(text_len, |r| r.start);
        let end = if s.end > s.start {
            byte_ranges.get(s.end - 1).map_or(text_len, |r| r.end)
        } else {
            start
        };
        SimpleSpan::new(start, end)
    });

    // 语法解析
    let ast = parser(path).parse(input).into_result().map_err(|errs| {
        errs.iter()
            .map(|e| format!("解析错误: {:?}", e))
            .collect::<Vec<_>>()
            .join("\n")
    })?;

    println!("=== 解析成功，AST ===");
    println!("{:#?}", ast);

    Ok(())
}
