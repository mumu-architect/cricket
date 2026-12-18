//! 编译器诊断数据结构。
//!
//! 这里只保存诊断信息，不负责终端渲染。
use cricket_span::span::Span;
/// 诊断严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagKind {
    /// 编译错误。
    Error,
    /// 警告。
    Warning,
    /// 普通提示。
    Note,
}

/// 一条编译器诊断。
#[derive(Debug, Clone)]
pub struct Diagnostic {
    /// 诊断级别。
    pub kind: DiagKind,
    /// 诊断主消息。
    pub message: String,
    /// 主错误位置。
    pub span: Option<Span>,
    /// 附加说明。
    pub notes: Vec<String>,
}

impl Diagnostic {
    /// 创建一条错误诊断。
    pub fn error(message: impl Into<String>, span: Option<Span>) -> Self {
        Self {
            kind: DiagKind::Error,
            message: message.into(),
            span,
            notes: Vec::new(),
        }
    }

    /// 创建一条警告诊断。
    pub fn warning(message: impl Into<String>, span: Option<Span>) -> Self {
        Self {
            kind: DiagKind::Warning,
            message: message.into(),
            span,
            notes: Vec::new(),
        }
    }

    /// 添加附加说明。
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }
}

