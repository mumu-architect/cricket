use ariadne::{Color, Label, Report, ReportKind, Source};

use crate::diagnostic::{DiagKind, Diagnostic};

pub fn report_diagnostic(diag: &Diagnostic, source_name: &str, source_text: &str) {
    let kind = match diag.kind {
        DiagKind::Error => ReportKind::Error,
        DiagKind::Warning => ReportKind::Warning,
        DiagKind::Note => ReportKind::Advice,
    };

    let span = diag.span.clone().unwrap_or_else(|| {
        termite_span::span::Span::new(source_name, 0, 0)
    });

    let mut builder = Report::build(kind, span.clone())
        .with_message(diag.message.clone());

    builder = builder.with_label(
        Label::new(span.clone())
            .with_message("这里发生了问题")
            .with_color(Color::Red),
    );

    for note in &diag.notes {
        builder = builder.with_note(note.clone());
    }

    let report = builder.finish();

    let cache = (span.file.clone(), Source::from(source_text));
    let _ = report.eprint(cache);
}

