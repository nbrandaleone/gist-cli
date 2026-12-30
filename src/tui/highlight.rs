use ratatui::style::{Color as RColor, Style as RStyle};
use ratatui::text::{Line, Span, Text};
use std::path::Path;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Theme, ThemeSet};
use syntect::parsing::{SyntaxReference, SyntaxSet};

pub struct HighlightingHelper {
    ps: SyntaxSet,
    ts: ThemeSet,
}

impl HighlightingHelper {
    pub fn new() -> Self {
        Self {
            ps: SyntaxSet::load_defaults_newlines(),
            ts: ThemeSet::load_defaults(),
        }
    }

    /// Returns syntax-highlighted, styled text for the given file. Like the Go
    /// version's `highlightCode`, this never panics or errors: on any failure
    /// it falls back to the raw content rendered as plain text.
    pub fn highlight_code(&self, filename: &str, language: &str, content: &str) -> Text<'static> {
        let syntax = self.pick_syntax(filename, language, content);
        let theme = match self.theme() {
            Some(t) => t,
            None => return Text::raw(content.to_string()),
        };

        let mut highlighter = HighlightLines::new(syntax, theme);
        let mut lines = Vec::new();

        for line in content.lines() {
            // Highlight expects line to end with newline or standard slice
            let line_with_nl = format!("{}\n", line);
            match highlighter.highlight_line(&line_with_nl, &self.ps) {
                Ok(ranges) => {
                    let spans: Vec<Span<'static>> = ranges
                        .into_iter()
                        .map(|(style, text)| {
                            let c = style.foreground;
                            let color = RColor::Rgb(c.r, c.g, c.b);
                            // Trim trailing newline in the span text if any
                            let t = text.strip_suffix('\n').unwrap_or(text);
                            Span::styled(t.to_string(), RStyle::default().fg(color))
                        })
                        .collect();
                    lines.push(Line::from(spans));
                }
                Err(_) => {
                    lines.push(Line::from(line.to_string()));
                }
            }
        }

        if lines.is_empty() {
            Text::raw(content.to_string())
        } else {
            Text::from(lines)
        }
    }

    /// Selects a dark theme, preferring `base16-ocean.dark` (the closest
    /// analogue to the Go version's "monokai"), with safe fallbacks.
    fn theme(&self) -> Option<&Theme> {
        self.ts
            .themes
            .get("base16-ocean.dark")
            .or_else(|| self.ts.themes.get("base16-eighties.dark"))
            .or_else(|| self.ts.themes.values().next())
    }

    /// Picks a syntax using the strongest available hint first, mirroring the
    /// Go version's `pickLexer`: (1) the filename/extension, (2) the gist's
    /// reported language, (3) content analysis (first line), then a plain-text
    /// fallback so a syntax is always returned.
    fn pick_syntax(&self, filename: &str, language: &str, content: &str) -> &SyntaxReference {
        if !filename.is_empty() {
            if let Some(ext) = Path::new(filename).extension().and_then(|e| e.to_str()) {
                if let Some(syntax) = self.ps.find_syntax_by_extension(ext) {
                    return syntax;
                }
            }
            // Handle extension-less names such as "Makefile" or "Dockerfile",
            // which syntect registers as whole-name "extensions".
            if let Some(syntax) = self.ps.find_syntax_by_extension(filename) {
                return syntax;
            }
        }

        if !language.is_empty() {
            if let Some(syntax) = self.find_syntax_by_language(language) {
                return syntax;
            }
        }

        if let Some(first_line) = content.lines().next() {
            if let Some(syntax) = self.ps.find_syntax_by_first_line(first_line) {
                return syntax;
            }
        }

        self.ps.find_syntax_plain_text()
    }

    /// Matches GitHub's reported language name (e.g. "Rust", "Shell",
    /// "JavaScript") to a syntect syntax. syntect has far fewer aliases than
    /// Go's Chroma, so we match case-insensitively against syntax names and
    /// file extensions, and map a few common GitHub language names that don't
    /// correspond directly to a syntect syntax name.
    fn find_syntax_by_language(&self, language: &str) -> Option<&SyntaxReference> {
        let lang = language.trim().to_lowercase();
        if lang.is_empty() {
            return None;
        }

        if let Some(syntax) = self.ps.syntaxes().iter().find(|s| {
            s.name.to_lowercase() == lang
                || s.file_extensions
                    .iter()
                    .any(|e| e.eq_ignore_ascii_case(&lang))
        }) {
            return Some(syntax);
        }

        // Fall back to a token (extension/name) for GitHub names that differ
        // from syntect's syntax names.
        let token = match lang.as_str() {
            "shell" | "shell script" | "sh" => "bash",
            "c++" => "cpp",
            "c#" | "csharp" => "cs",
            "objective-c" => "m",
            "batchfile" => "bat",
            "text" | "plain text" => return None,
            other => other,
        };
        self.ps.find_syntax_by_token(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distinct_colors(text: &Text<'_>) -> usize {
        let mut colors = std::collections::HashSet::new();
        for line in &text.lines {
            for span in &line.spans {
                colors.insert(format!("{:?}", span.style.fg));
            }
        }
        colors.len()
    }

    #[test]
    fn picks_syntax_by_extension() {
        let h = HighlightingHelper::new();
        assert_eq!(h.pick_syntax("main.rs", "", "fn main() {}").name, "Rust");
        assert_eq!(h.pick_syntax("app.py", "", "print(1)").name, "Python");
    }

    #[test]
    fn picks_syntax_by_language_name() {
        let h = HighlightingHelper::new();
        assert_eq!(h.pick_syntax("", "Rust", "fn main() {}").name, "Rust");
        // GitHub reports "Shell"; syntect names it differently, so this
        // exercises the alias mapping.
        assert_ne!(h.pick_syntax("", "Shell", "echo hi").name, "Plain Text");
    }

    #[test]
    fn extension_wins_over_language() {
        let h = HighlightingHelper::new();
        assert_eq!(
            h.pick_syntax("main.rs", "Python", "fn main() {}").name,
            "Rust"
        );
    }

    #[test]
    fn highlighting_produces_colors_and_never_panics() {
        let h = HighlightingHelper::new();
        let text = h.highlight_code("main.rs", "Rust", "fn main() {\n    let x = 42;\n}");
        assert!(
            distinct_colors(&text) > 1,
            "expected syntax highlighting to apply multiple colors"
        );

        // Unknown everything: must still return the content, not panic.
        let plain = h.highlight_code("", "", "just some words");
        assert!(!plain.lines.is_empty());
    }
}
