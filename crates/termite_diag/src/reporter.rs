use ariadne::{Color, Fmt, Label, Report, ReportKind, Source};
use termite_span::source::SourceMap;
use termite_span::span::Span;

use crate::diagnostic::{DiagKind, Diagnostic};

pub fn render(report: &Diagnostic, srcmap: &SourceMap) {
    let kind = match report.kind {
        DiagKind::Error => ReportKind::Error,
        DiagKind::Warning => ReportKind::Warning,
        DiagKind::Note => ReportKind::Note,
    };

    if let Some(span) = report.span {
        let sf = srcmap.get(span.start.file).unwrap();
        let src = Source::from(&sf.text);
        let mut rep = Report::build(kind, (), span.start.offset)
            .with_message(&report.message);

        rep.add_label(
            Label::new(span.start.offset..span.end.offset)
                .with_color(Color::Red),
        );
        for (s, msg) in &report.labels {
            rep.add_label(
                Label::new(s.start.offset..s.end.offset)
                    .with_message(msg)
                    .with_color(Color::Yellow),
            );
        }
        rep.finish().print_source(&src).unwrap();
    } else {
        eprintln!("{}", report.message);
    }
}
