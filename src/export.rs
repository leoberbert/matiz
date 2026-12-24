//! Writing a [`Scheme`] in the formats of common terminals and tools.

use std::fmt::Write;

use crate::scheme::{Mode, Scheme};

const NAMES: [&str; 8] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
];

impl Scheme {
    /// JSON compatible with pywal's `colors.json` (`special` + `color0..15`).
    pub fn to_json(&self) -> String {
        let mut s = String::from("{\n");
        let _ = writeln!(
            s,
            "  \"mode\": \"{}\",",
            if self.mode == Mode::Dark {
                "dark"
            } else {
                "light"
            }
        );
        let _ = writeln!(
            s,
            "  \"special\": {{\n    \"background\": \"{}\",\n    \"foreground\": \"{}\",\n    \"cursor\": \"{}\"\n  }},",
            self.background, self.foreground, self.cursor
        );
        s.push_str("  \"colors\": {\n");
        for (i, c) in self.colors.iter().enumerate() {
            let comma = if i < 15 { "," } else { "" };
            let _ = writeln!(s, "    \"color{i}\": \"{c}\"{comma}");
        }
        s.push_str("  }\n}\n");
        s
    }

    /// Alacritty TOML (`[colors]` tables).
    pub fn to_alacritty(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "[colors.primary]\nbackground = \"{}\"\nforeground = \"{}\"\n",
            self.background, self.foreground
        );
        let _ = writeln!(
            s,
            "[colors.cursor]\ncursor = \"{}\"\ntext = \"{}\"\n",
            self.cursor, self.background
        );
        let _ = writeln!(
            s,
            "[colors.selection]\nbackground = \"{}\"\ntext = \"{}\"\n",
            self.selection_background, self.selection_foreground
        );
        for (title, offset) in [("normal", 0), ("bright", 8)] {
            let _ = writeln!(s, "[colors.{title}]");
            for (i, name) in NAMES.iter().enumerate() {
                let _ = writeln!(s, "{name} = \"{}\"", self.colors[offset + i]);
            }
            s.push('\n');
        }
        s.truncate(s.trim_end().len());
        s.push('\n');
        s
    }

    /// kitty `.conf` color settings.
    pub fn to_kitty(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "background {}", self.background);
        let _ = writeln!(s, "foreground {}", self.foreground);
        let _ = writeln!(s, "cursor {}", self.cursor);
        let _ = writeln!(s, "selection_background {}", self.selection_background);
        let _ = writeln!(s, "selection_foreground {}", self.selection_foreground);
        for (i, c) in self.colors.iter().enumerate() {
            let _ = writeln!(s, "color{i} {c}");
        }
        s
    }

    /// foot `[colors]` section (hex without `#`).
    pub fn to_foot(&self) -> String {
        let h = |c: crate::Rgb| c.to_hex()[1..].to_string();
        let mut s = String::from("[colors]\n");
        let _ = writeln!(s, "background={}", h(self.background));
        let _ = writeln!(s, "foreground={}", h(self.foreground));
        let _ = writeln!(
            s,
            "selection-background={}\nselection-foreground={}",
            h(self.selection_background),
            h(self.selection_foreground)
        );
        for (i, c) in self.colors.iter().enumerate() {
            let (kind, n) = if i < 8 {
                ("regular", i)
            } else {
                ("bright", i - 8)
            };
            let _ = writeln!(s, "{kind}{n}={}", h(*c));
        }
        s
    }

    /// CSS custom properties on `:root`.
    pub fn to_css(&self) -> String {
        let mut s = String::from(":root {\n");
        let _ = writeln!(s, "  --matiz-background: {};", self.background);
        let _ = writeln!(s, "  --matiz-foreground: {};", self.foreground);
        let _ = writeln!(s, "  --matiz-cursor: {};", self.cursor);
        let _ = writeln!(s, "  --matiz-selection: {};", self.selection_background);
        for (i, c) in self.colors.iter().enumerate() {
            let _ = writeln!(s, "  --matiz-color{i}: {c};");
        }
        s.push_str("}\n");
        s
    }

    /// WezTerm color scheme (TOML, for `~/.config/wezterm/colors/`).
    pub fn to_wezterm(&self) -> String {
        let q = |c: &crate::Rgb| format!("\"{c}\"");
        let ansi: Vec<String> = self.colors[..8].iter().map(q).collect();
        let brights: Vec<String> = self.colors[8..].iter().map(q).collect();
        format!(
            "[colors]\nbackground = \"{}\"\nforeground = \"{}\"\ncursor_bg = \"{}\"\ncursor_fg = \"{}\"\ncursor_border = \"{}\"\nselection_bg = \"{}\"\nselection_fg = \"{}\"\nansi = [{}]\nbrights = [{}]\n\n[metadata]\nname = \"matiz\"\n",
            self.background,
            self.foreground,
            self.cursor,
            self.background,
            self.cursor,
            self.selection_background,
            self.selection_foreground,
            ansi.join(", "),
            brights.join(", ")
        )
    }

    /// Ghostty theme (`~/.config/ghostty/themes/`).
    pub fn to_ghostty(&self) -> String {
        let mut s = String::new();
        for (i, c) in self.colors.iter().enumerate() {
            let _ = writeln!(s, "palette = {i}={c}");
        }
        let _ = writeln!(s, "background = {}", self.background);
        let _ = writeln!(s, "foreground = {}", self.foreground);
        let _ = writeln!(s, "cursor-color = {}", self.cursor);
        let _ = writeln!(s, "selection-background = {}", self.selection_background);
        let _ = writeln!(s, "selection-foreground = {}", self.selection_foreground);
        s
    }

    /// X resources (`~/.Xresources`), for xterm, urxvt, st and others.
    pub fn to_xresources(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "*.background: {}", self.background);
        let _ = writeln!(s, "*.foreground: {}", self.foreground);
        let _ = writeln!(s, "*.cursorColor: {}", self.cursor);
        for (i, c) in self.colors.iter().enumerate() {
            let _ = writeln!(s, "*.color{i}: {c}");
        }
        s
    }

    /// A truecolor ANSI preview for the terminal.
    pub fn to_ansi_preview(&self) -> String {
        let bg = self.background;
        let mut s = String::new();
        for (r, row) in self.colors.chunks(8).enumerate() {
            for (i, c) in row.iter().enumerate() {
                let n = r * 8 + i;
                let _ = write!(
                    s,
                    "\x1b[48;2;{};{};{}m\x1b[38;2;{};{};{}m {:>2} \x1b[0m",
                    bg.r, bg.g, bg.b, c.r, c.g, c.b, n
                );
            }
            for c in row {
                let _ = write!(s, "\x1b[48;2;{};{};{}m    \x1b[0m", c.r, c.g, c.b);
            }
            s.push('\n');
        }
        let (f, b) = (self.foreground, bg);
        let _ = writeln!(
            s,
            "\x1b[48;2;{};{};{}m\x1b[38;2;{};{};{}m  foreground on background  \x1b[0m",
            b.r, b.g, b.b, f.r, f.g, f.b
        );
        s
    }
}

#[cfg(test)]
mod tests {
    use crate::{Palette, Scheme, SchemeOptions};

    fn scheme() -> Scheme {
        Scheme::terminal16(&Palette { swatches: vec![] }, &SchemeOptions::default())
    }

    #[test]
    fn json_has_all_colors() {
        let j = scheme().to_json();
        for i in 0..16 {
            assert!(j.contains(&format!("\"color{i}\": \"#")));
        }
        assert!(j.contains("\"background\": \"#"));
        assert_eq!(j.matches('{').count(), j.matches('}').count());
    }

    #[test]
    fn alacritty_has_both_tables() {
        let a = scheme().to_alacritty();
        assert!(a.contains("[colors.primary]"));
        assert!(a.contains("[colors.normal]") && a.contains("[colors.bright]"));
        assert_eq!(a.matches("magenta = ").count(), 2);
    }

    #[test]
    fn wezterm_ghostty_and_xresources() {
        let s = scheme();
        let w = s.to_wezterm();
        assert!(w.contains("[colors]") && w.contains("ansi = [\"#"));
        assert_eq!(w.matches('#').count(), 7 + 16);
        assert_eq!(s.to_ghostty().matches("palette = ").count(), 16);
        assert_eq!(s.to_xresources().matches("*.color").count(), 16);
    }

    #[test]
    fn kitty_foot_and_css_list_16_colors() {
        let s = scheme();
        assert_eq!(
            s.to_kitty()
                .lines()
                .filter(|l| l.starts_with("color"))
                .count(),
            16
        );
        let foot = s.to_foot();
        assert_eq!(foot.matches("regular").count(), 8);
        assert!(!foot.contains('#'));
        assert_eq!(s.to_css().matches("--matiz-color").count(), 16);
    }
}
