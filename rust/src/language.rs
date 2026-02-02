use tree_sitter::Language as TSLanguage;

pub enum Language {
    JavaScript,
    TypeScript,
    Python,
    Rust,
    Java,
    Go,
}

impl Language {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "javascript" | "js" => Some(Self::JavaScript),
            "typescript" | "ts" => Some(Self::TypeScript),
            "python" | "py" => Some(Self::Python),
            "rust" | "rs" => Some(Self::Rust),
            "java" => Some(Self::Java),
            "go" | "golang" => Some(Self::Go),
            _ => None,
        }
    }

    pub fn get_tree_sitter_language(&self) -> TSLanguage {
        unsafe {
            match self {
                Self::JavaScript => tree_sitter_javascript::language(),
                Self::TypeScript => tree_sitter_typescript::language_typescript(),
                Self::Python => tree_sitter_python::language(),
                Self::Rust => tree_sitter_rust::language(),
                Self::Java => tree_sitter_java::language(),
                Self::Go => tree_sitter_go::language(),
            }
        }
    }
}
