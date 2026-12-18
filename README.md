# cricket
自研编程cricket语言类似rust
#### 1.项目框架搭建


## 写一个测试源码 `test.term`
放在项目根目录：
```
fn main() {
    let x = 123;
    return x;
}
```
>
> 注意：当前 parser 文法很简陋，只能匹配这个简单结构，后面方案 B 再扩充表达式。

## 运行

```
cargo run -p cricket_driver -- test.term
```
正常流程：

1. 读取 `test.term`
2. logos 分词
3. chumsky 语法解析
4. 打印格式化后的 AST


```yaml
cricket/                                 # 白蚁语言项目根目录，整体 workspace
├── Cargo.toml                           # Workspace 总配置：统一管理版本、成员 crate、feature
├── README.md                            # 项目首页介绍：白蚁语言定位、构建方式、快速上手
├── CONTRIBUTING.md                      # 贡献指南：PR 规范、代码风格、测试要求
├── CODE_OF_CONDUCT.md                   # 社区行为准则
├── CHANGELOG.md                         # 版本变更日志，记录每个版本语言/编译器改动
├── docs/                                # 文档根目录，mdbook 驱动
│   ├── spec/                            # 【语言规范】正式标准文档，语言语义唯一基准
│   │   ├── summary.md                   # mdbook 目录索引
│   │   ├── syntax.md                    # 语法规范：关键字、优先级、文法
│   │   ├── types.md                     # 类型系统：基础类型、泛型、Trait、不变/协变
│   │   ├── ownership.md                # 所有权、move/copy、生命周期、outlives、NLL 借用规则
│   │   ├── modules.md                   # 模块、可见性、use、导入导出规则
│   │   ├── abi.md                       # ABI 规范：C 互操作、函数调用约定
│   │   └── stdlib.md                    # 标准库设计规范
│   └── book/                            # 【用户教程手册】面向语言使用者，不是规范
├── tests/                               # 顶层集成测试集合，编译器行为验证
│   ├── compile-fail/                    # 负向测试：代码必须编译报错（类型错误、生命周期违规、借用错误）
│   ├── run-pass/                        # 正向测试：代码编译成功、运行输出符合预期
│   ├── ui/                              # UI 快照测试：校验 ariadne 输出的报错文本、位置提示（insta）
│   └── benchmarks/                      # 性能基准：编译速度、代码生成性能（criterion）
├── crates/                              # 所有子 crate，解耦分层，独立可测试
│   ├── cricket_span/                    # 基础层：源码位置、文件缓存、Span 范围，全项目共用
│   │   ├── Cargo.toml                   # 本 crate 依赖配置
│   │   └── src/
│   │       ├── lib.rs                   # 库入口，导出对外 API
│   │       ├── source.rs                # 源文件加载、文本缓存、行号列号换算
│   │       └── cricket_span.rs                  # Span、FileId、Pos 定义，标记源码位置
│   ├── cricket_diag/                   # 诊断模块：封装 ariadne，统一错误、警告、提示输出
│   │   ├── src/
│   │       ├── lib.rs                   # 导出诊断接口
│   │       ├── diagnostic.rs           # 诊断数据结构：错误码、消息、关联 cricket_span、子提示
│   │       └── reporter.rs             # 渲染器，把诊断打印成彩色源码报错
│   ├── cricket_lexer/                  # 词法分析：logos，把源码切为 Token
│   │   ├── src/
│   │       ├── lib.rs                   # 导出 cricket_lexer 入口
│   │       └── token.rs                # Token 枚举、关键字、字面量定义
│   ├── cricket_parser/                 # 语法解析：chumsky 组合子，后续可切换手写递归下降
│   │   ├── src/
│   │       ├── lib.rs                   # 解析入口函数
│   │       ├── cricket_ast.rs                   # 旧：早期临时 AST 映射（区分独立 cricket_ast）
│   │       └── parse.rs                # 解析函数、错误恢复、文法规则
│   ├── cricket_ast/                    # 独立 AST 定义：纯粹语法树，不含类型信息
│   │   ├── src/
│   │       ├── lib.rs                   # AST 导出
│   │       ├── expr.rs                  # 表达式节点：二元运算、函数调用、字面量等
│   │       ├── stmt.rs                  # 语句节点：let、if、while、return 等
│   │       ├── item.rs                  # 顶层条目：函数、struct、enum、const、mod
│   │       └── pattern.rs               # 模式匹配：解构、let 匹配、参数模式
│   ├── cricket_hir/                    # HIR：高级中间表示，AST 脱糖、规范化
│   │   ├── src/
│   │       ├── lib.rs                   # HIR 导出
│   │       └── lower.rs                 # AST → HIR 转换，展开语法糖、消除冗余
│   ├── cricket_def/                    # 定义 ID、模块元数据基础定义
│   │   ├── src/
│   │       ├── lib.rs                   # 导出 DefId、基础定义结构
│   │       ├── def_id.rs               # DefId：全局唯一标识每一个定义（函数、类型、常量）
│   │       └── module.rs               # 模块树节点、路径结构
│   ├── cricket_name_res/               # 名字解析 + 导入解析，salsa 增量计算
│   │   ├── src/
│   │       ├── lib.rs                   # 解析任务导出
│   │       └── resolver.rs             # 符号查找、use 展开、循环导入检测、可见性校验
│   ├── cricket_typeck/                 # 类型检查、泛型、子类型、类型替换
│   │   ├── src/
│   │       ├── lib.rs                   # 类型检查入口
│   │       ├── ty.rs                   # 类型枚举：Int、Bool、Struct、Trait、泛型变量
│   │       ├── subst.rs                # 类型替换器，泛型实例化时使用
│   │       └── check.rs                # 主类型推断、统一、子类型判断逻辑
│   ├── cricket_lifetimes/              # 生命周期求解、Region、outlives 约束图（petgraph）
│   │   ├── src/
│   │       ├── lib.rs                   # 生命周期模块导出
│   │       ├── region.rs               # Region：命名生命周期、infer 区域、'static
│   │       ├── outlives_graph.rs       # 区域 outlives 图，传递闭包计算
│   │       └── constraint.rs           # 收集、规范化生命周期约束
│   ├── cricket_nll/                    # NLL 借用检查、CFG、数据流不动点（你的核心）
│   │   ├── src/
│   │       ├── lib.rs                   # 借用检查导出
│   │       ├── cfg.rs                  # 基础块、控制流图构建
│   │       ├── flow.rs                 # 数据流转移函数、join 合并逻辑
│   │       └── borrowck.rs             # 主借用检查：move、活跃区域、冲突检测
│   ├── cricket_mir/                    # MIR：底层控制流 IR，面向代码生成
│   │   ├── src/
│   │       ├── lib.rs                   # MIR 导出
│   │       └── mir.rs                  # MIR 结构：语句、terminator、局部变量、位置
│   ├── cricket_codegen_llvm/           # LLVM 后端：inkwell，生成目标文件
│   │   ├── src/
│   │       ├── lib.rs                   # LLVM 后端入口
│   │       └── gen.rs                  # MIR 转 LLVM IR、函数、全局变量生成
│   ├── cricket_codegen_wasm/           # 可选 Wasm 后端：wasm-encoder
│   │   └── src/
│   ├── cricket_std/                    # 白蚁标准库，用白蚁源码编写
│   │   ├── src/
│   │   │   ├── lib.term                # std 根模块
│   │   │   ├── mem.term                # 内存相关：copy、drop、分配
│   │   │   ├── io.term                 # 基础 IO
│   │   │   └── alloc.term              # 分配器封装
│   │   └── Cargo.toml                  # 标准库构建配置
│   ├── cricket_driver/                 # 编译器驱动 + CLI：串联全部流程，对外主程序
│   │   ├── src/
│   │       ├── lib.rs                   # 编译流程库
│   │       └── main.rs                 # cli 入口：cricket build / check / run
│   ├── cricket_lsp/                    # LSP 语言服务器：IDE 支持（tower-lsp + salsa）
│   │   ├── src/
│   │       ├── lib.rs                   # LSP 库
│   │       └── server.rs               # LSP 请求处理：悬停、跳转、补全、诊断推送
│   ├── cricket_fmt/                    # 源码格式化工具
│   │   └── src/
│   └── cricket_pkg/                    # 包管理器、依赖版本求解（pubgrub）
│       └── src/
└── scripts/                             # 辅助脚本，CI、自动化工具，不属业务源码
├── ci.sh                            # CI 流水线脚本：构建 + 测试 + 快照校验
├── update-snapshots.sh              # 更新 insta UI 快照
└── build-std.sh                     # 预编译标准库脚本

```
