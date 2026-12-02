pub(crate) enum PubItemKind {
    Struct,
    Enum,
    Fn,
    Macro,
}

impl PubItemKind {
    pub(crate) fn kind_str(&self) -> &'static str {
        match self {
            PubItemKind::Struct => "struct",
            PubItemKind::Enum => "enum",
            PubItemKind::Fn => "fn",
            PubItemKind::Macro => "macro",
        }
    }
}

// no test_usage necessary
