//! Iced projection of caller-authored reading theme tokens.
//!
//! A reading palette is a caller-owned set of semantic roles such as `page`,
//! `ink`, and `accent`. The adapter parses the same explicit `#rrggbb` tokens
//! that `ratcore::theme_tokens` validates and exposes Iced colors by role. It
//! chooses no colors and applies no contrast level of its own.

use std::collections::BTreeMap;

use iced::Color;
use ratcore::theme_tokens::contrast::parse_authored_hex;
use ratcore::theme_tokens::{AuthoredColorToken, ThemeIssue, ThemeIssueCode};

/// Iced-owned colors for one caller-authored reading theme.
#[derive(Debug, Clone, PartialEq)]
pub struct IcedReadingPalette {
    name: String,
    colors: BTreeMap<String, Color>,
}

impl IcedReadingPalette {
    /// Parses one caller-authored token set.
    ///
    /// # Errors
    ///
    /// Returns one issue per malformed or duplicate role. No partial palette is
    /// returned.
    pub fn try_from_tokens(
        name: &str,
        tokens: &[AuthoredColorToken<'_>],
    ) -> Result<Self, Vec<ThemeIssue>> {
        let mut colors = BTreeMap::new();
        let mut issues = Vec::new();
        for token in tokens {
            if colors.contains_key(token.role) {
                issues.push(ThemeIssue {
                    code: ThemeIssueCode::DuplicateToken,
                    subject: format!("{name}/{}", token.role),
                    message: format!(
                        "token role `{}` is declared more than once in theme `{name}`",
                        token.role
                    ),
                });
                continue;
            }
            let Some(rgb) = parse_authored_hex(token.hex) else {
                issues.push(ThemeIssue {
                    code: ThemeIssueCode::InvalidColor,
                    subject: format!("{name}/{}", token.role),
                    message: format!(
                        "color `{}` for role `{}` is not an explicit six-digit sRGB token",
                        token.hex, token.role
                    ),
                });
                continue;
            };
            colors.insert(
                token.role.to_string(),
                Color::from_rgb8(rgb.red, rgb.green, rgb.blue),
            );
        }
        if issues.is_empty() {
            Ok(Self {
                name: name.to_string(),
                colors,
            })
        } else {
            Err(issues)
        }
    }

    /// Returns the caller-declared theme name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the color for `role`, when the caller declared it.
    #[must_use]
    pub fn color(&self, role: &str) -> Option<Color> {
        self.colors.get(role).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_tokens_resolve_to_iced_colors() {
        let tokens = [
            AuthoredColorToken::new("page", "#fbfaf7"),
            AuthoredColorToken::new("ink", "#1f1f1f"),
        ];
        let palette = IcedReadingPalette::try_from_tokens("Paper", &tokens).expect("palette");
        assert_eq!(palette.name(), "Paper");
        assert_eq!(
            palette.color("page"),
            Some(Color::from_rgb8(0xfb, 0xfa, 0xf7))
        );
        assert_eq!(
            palette.color("ink"),
            Some(Color::from_rgb8(0x1f, 0x1f, 0x1f))
        );
        assert_eq!(palette.color("missing"), None);
    }

    #[test]
    fn malformed_and_duplicate_tokens_fail_with_role_diagnostics() {
        let tokens = [
            AuthoredColorToken::new("page", "white"),
            AuthoredColorToken::new("ink", "#1f1f1f"),
            AuthoredColorToken::new("ink", "#1f1f1f"),
        ];
        let issues = IcedReadingPalette::try_from_tokens("Paper", &tokens).expect_err("issues");
        let codes = issues.iter().map(|issue| issue.code).collect::<Vec<_>>();
        assert!(codes.contains(&ThemeIssueCode::InvalidColor));
        assert!(codes.contains(&ThemeIssueCode::DuplicateToken));
        assert!(
            issues
                .iter()
                .all(|issue| issue.subject.starts_with("Paper/"))
        );
    }
}
