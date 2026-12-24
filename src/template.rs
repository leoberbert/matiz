//! pywal-compatible templates.
//!
//! Placeholders use pywal's syntax, so existing pywal templates work:
//!
//! | Placeholder | Example |
//! | --- | --- |
//! | `{background}`, `{foreground}`, `{cursor}`, `{color0}` … `{color15}` | `#1a2b3c` |
//! | `{color1.strip}` | `1a2b3c` |
//! | `{color1.rgb}` | `26,43,60` |
//! | `{color1.red}`, `.green`, `.blue` | `26` |
//! | `{color1.xrgba}` | `1a/2b/3c/ff` |
//! | `{{` and `}}` | literal `{` and `}` |
//!
//! Unknown placeholders are left untouched.

use crate::color::Rgb;
use crate::scheme::Scheme;

impl Scheme {
    fn named(&self, name: &str) -> Option<Rgb> {
        Some(match name {
            "background" => self.background,
            "foreground" => self.foreground,
            "cursor" => self.cursor,
            "selection_background" => self.selection_background,
            "selection_foreground" => self.selection_foreground,
            _ => {
                let i: usize = name.strip_prefix("color")?.parse().ok()?;
                *self.colors.get(i)?
            }
        })
    }

    /// Fills a pywal-style template with this scheme's colors.
    pub fn render(&self, template: &str) -> String {
        let mut out = String::with_capacity(template.len());
        let mut rest = template;
        while let Some(pos) = rest.find(['{', '}']) {
            out.push_str(&rest[..pos]);
            rest = &rest[pos..];
            if rest.starts_with("{{") || rest.starts_with("}}") {
                out.push_str(&rest[..1]);
                rest = &rest[2..];
                continue;
            }
            if rest.starts_with('}') {
                out.push('}');
                rest = &rest[1..];
                continue;
            }
            let replaced = rest[1..].find('}').and_then(|end| {
                let key = &rest[1..1 + end];
                let (name, modifier) = key.split_once('.').unwrap_or((key, ""));
                let c = self.named(name)?;
                let v = match modifier {
                    "" => c.to_hex(),
                    "strip" => c.to_hex()[1..].to_string(),
                    "rgb" => format!("{},{},{}", c.r, c.g, c.b),
                    "red" => c.r.to_string(),
                    "green" => c.g.to_string(),
                    "blue" => c.b.to_string(),
                    "xrgba" => format!("{:02x}/{:02x}/{:02x}/ff", c.r, c.g, c.b),
                    _ => return None,
                };
                Some((v, end + 2))
            });
            match replaced {
                Some((v, len)) => {
                    out.push_str(&v);
                    rest = &rest[len..];
                }
                None => {
                    out.push('{');
                    rest = &rest[1..];
                }
            }
        }
        out.push_str(rest);
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::{Palette, Rgb, Scheme, SchemeOptions};

    fn scheme() -> Scheme {
        let mut s = Scheme::terminal16(&Palette { swatches: vec![] }, &SchemeOptions::default());
        s.background = Rgb::new(0x1a, 0x2b, 0x3c);
        s.colors[1] = Rgb::new(255, 0, 16);
        s
    }

    #[test]
    fn replaces_names_and_modifiers() {
        let s = scheme();
        assert_eq!(s.render("bg={background}"), "bg=#1a2b3c");
        assert_eq!(s.render("{color1.strip}|{color1.rgb}"), "ff0010|255,0,16");
        assert_eq!(
            s.render("{color1.red} {color1.green} {color1.blue}"),
            "255 0 16"
        );
        assert_eq!(s.render("{background.xrgba}"), "1a/2b/3c/ff");
    }

    #[test]
    fn escapes_and_unknown_placeholders() {
        let s = scheme();
        assert_eq!(s.render("a {{ b }} c"), "a { b } c");
        assert_eq!(
            s.render("{nope} {color16} {color1.bad} {"),
            "{nope} {color16} {color1.bad} {"
        );
        assert_eq!(s.render("x { y"), "x { y");
    }

    #[test]
    fn css_style_template() {
        let s = scheme();
        let out = s.render("body {{ background: {background}; color: {color1}; }}");
        assert_eq!(out, "body { background: #1a2b3c; color: #ff0010; }");
    }
}
