//! CLI 入口
use std::env;
use cricket_driver::compile_file;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("用法: cricket-cricket_driver xxx.term");
        std::process::exit(1);
    }
    let file = &args[1];
    if !file.ends_with(".term") {
        eprintln!("只支持后缀 .term 的源码文件");
        std::process::exit(1);
    }

    if let Err(e) = compile_file(file) {
        eprintln!("错误：{}", e);
        std::process::exit(1);
    }
}
