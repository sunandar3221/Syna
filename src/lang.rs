use std::fmt;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Lua,
    Python,
    JavaScript,
    Rust,
    Luai,
    Fasthon,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::Lua,
        Language::Python,
        Language::JavaScript,
        Language::Rust,
        Language::Luai,
        Language::Fasthon,
    ];

    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "lua" => Some(Language::Lua),
            "python" | "py" => Some(Language::Python),
            "javascript" | "js" => Some(Language::JavaScript),
            "rust" | "rs" => Some(Language::Rust),
            "luai" => Some(Language::Luai),
            "fasthon" | "fsn" => Some(Language::Fasthon),
            _ => None,
        }
    }

    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "lua" => Some(Language::Lua),
            "py" => Some(Language::Python),
            "js" => Some(Language::JavaScript),
            "rs" => Some(Language::Rust),
            "luai" => Some(Language::Luai),
            "fsn" => Some(Language::Fasthon),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Language::Lua => "Lua",
            Language::Python => "Python",
            Language::JavaScript => "JavaScript",
            Language::Rust => "Rust",
            Language::Luai => "Luai",
            Language::Fasthon => "Fasthon",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Language::Lua => "lua",
            Language::Python => "py",
            Language::JavaScript => "js",
            Language::Rust => "rs",
            Language::Luai => "luai",
            Language::Fasthon => "fsn",
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}
