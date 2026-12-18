use ariadne::{Color, Label, Report, ReportKind};
use termite_span::span::Span;

#[derive(Debug)]
pub enum DiagKind {
    Error,
    Warning,
    Note,
}

#[derive(Debug)]
pub struct Diagnostic {
    pub kind: DiagKind,
    pub message: String,
    pub span: Option<Span>,
    pub labels: Vec<(Span, String)>,
}
