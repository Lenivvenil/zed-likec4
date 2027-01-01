use zed_extension_api::{
    lsp::{Completion, CompletionKind, Symbol, SymbolKind},
    CodeLabel, CodeLabelSpan,
};

/// `None` leaves the label to Zed.
pub fn completion_label(completion: Completion) -> Option<CodeLabel> {
    let highlight = match completion.kind? {
        CompletionKind::Keyword => "keyword",
        CompletionKind::Class => "type.class",
        CompletionKind::Property => "property",
        CompletionKind::EnumMember | CompletionKind::Value | CompletionKind::Constant => "constant",
        _ => return None,
    };
    Some(label(completion.label, Some(highlight)))
}

pub fn symbol_label(symbol: Symbol) -> CodeLabel {
    let highlight = match symbol.kind {
        SymbolKind::Class | SymbolKind::Struct => Some("type.class"),
        SymbolKind::Module | SymbolKind::Namespace => Some("keyword"),
        SymbolKind::Property | SymbolKind::Field => Some("property"),
        _ => None,
    };
    label(symbol.name, highlight)
}

fn label(text: String, highlight: Option<&str>) -> CodeLabel {
    CodeLabel {
        filter_range: (0..text.len()).into(),
        spans: vec![CodeLabelSpan::literal(&text, highlight.map(str::to_string))],
        code: text,
    }
}
