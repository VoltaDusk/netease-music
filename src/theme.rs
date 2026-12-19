use gpui::{Hsla, Rgba, rgba};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub mode: ThemeMode,
    pub cover_tint: Option<Hsla>,
    pub app_bg: Hsla,
    pub sidebar_bg: Hsla,
    pub card_bg: Hsla,
    pub card_hover: Hsla,
    pub card_active: Hsla,
    pub elevated_bg: Hsla,
    pub popover_bg: Hsla,

    pub border: Hsla,
    pub border_subtle: Hsla,
    pub border_hover: Hsla,

    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub text_subtle: Hsla,

    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_text: Hsla,
    pub accent_soft: Hsla,
    pub accent_border: Hsla,

    pub heart: Hsla,
    pub player_bg: Hsla,
    pub player_border: Hsla,
    pub modal_overlay: Hsla,
    pub scrollbar_thumb: Hsla,
}

impl Theme {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }

    pub fn for_mode(mode: ThemeMode, cover_color: Option<Hsla>, adaptive_light: bool) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => {
                if adaptive_light {
                    if let Some(seed) = cover_color {
                        return Self::light_with_cover(seed);
                    }
                }
                Self::light()
            }
        }
    }

    /// Studio Obsidian — Deep Velvet Monochrome + Fresh Coral-Crimson
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            cover_tint: None,
            app_bg: rgba(0x0c0c0fff).into(),
            sidebar_bg: rgba(0x111116ff).into(),
            card_bg: rgba(0x17171eff).into(),
            card_hover: rgba(0x202029ff).into(),
            card_active: rgba(0x282834ff).into(),
            elevated_bg: rgba(0x1c1c24ff).into(),
            popover_bg: rgba(0x191921ff).into(),

            border: rgba(0xffffff14).into(),
            border_subtle: rgba(0xffffff0b).into(),
            border_hover: rgba(0xffffff26).into(),

            text_primary: rgba(0xf5f5f7ff).into(),
            text_secondary: rgba(0xa5a6b2ff).into(),
            text_muted: rgba(0x747684ff).into(),
            text_subtle: rgba(0x525460ff).into(),

            accent: rgba(0xf04d52ff).into(),
            accent_hover: rgba(0xff5f64ff).into(),
            accent_text: rgba(0xffffffff).into(),
            accent_soft: rgba(0xf04d5221).into(),
            accent_border: rgba(0xf04d524d).into(),

            heart: rgba(0xf04d52ff).into(),
            player_bg: rgba(0x111116fa).into(),
            player_border: rgba(0xffffff13).into(),
            modal_overlay: rgba(0x000000ad).into(),
            scrollbar_thumb: rgba(0xffffff22).into(),
        }
    }

    /// Clean Paper — Airy Porcelain + Fresh Coral-Crimson
    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            cover_tint: None,
            app_bg: rgba(0xf8f9fbff).into(),
            sidebar_bg: rgba(0xf1f3f7ff).into(),
            card_bg: rgba(0xffffffff).into(),
            card_hover: rgba(0xedeff4ff).into(),
            card_active: rgba(0xe3e6eeff).into(),
            elevated_bg: rgba(0xffffffff).into(),
            popover_bg: rgba(0xffffffff).into(),

            border: rgba(0x0f172a12).into(),
            border_subtle: rgba(0x0f172a0a).into(),
            border_hover: rgba(0x0f172a24).into(),

            text_primary: rgba(0x14151aff).into(),
            text_secondary: rgba(0x4b505cff).into(),
            text_muted: rgba(0x767c8cff).into(),
            text_subtle: rgba(0xa0a6b5ff).into(),

            accent: rgba(0xe64348ff).into(),
            accent_hover: rgba(0xd4353aff).into(),
            accent_text: rgba(0xffffffff).into(),
            accent_soft: rgba(0xe6434816).into(),
            accent_border: rgba(0xe643483b).into(),

            heart: rgba(0xe64348ff).into(),
            player_bg: rgba(0xfffffffa).into(),
            player_border: rgba(0x0f172a12).into(),
            modal_overlay: rgba(0x0f172a54).into(),
            scrollbar_thumb: rgba(0x0f172a22).into(),
        }
    }

    /// Ambient Paper — Rich pastel light palette adapted to the playing album cover's dominant color
    pub fn light_with_cover(seed: Hsla) -> Self {
        let h = seed.h.rem_euclid(1.0);
        // Normalize cover seed into a clean, vivid mid-tone base color before mixing with white
        // in sRGB space so the tint is clearly visible across all hues without washing out.
        let yellow_green = h > 0.13 && h < 0.38;
        let base_s = if yellow_green {
            (seed.s * 1.05).clamp(0.38, 0.72)
        } else {
            (seed.s * 1.15).clamp(0.45, 0.86)
        };
        let base_l = if yellow_green { 0.48 } else { 0.50 };
        let base = Hsla {
            h,
            s: base_s,
            l: base_l,
            a: 1.0,
        };

        let white: Hsla = rgba(0xffffffff).into();
        let tint = |amount: f32, alpha: f32| -> Hsla {
            let mut c = lerp_hsla_rgba(white, base, amount);
            c.a = alpha;
            c
        };

        let cover_tint = Hsla {
            h,
            s: base_s.clamp(0.45, 0.85),
            l: 0.54,
            a: 1.0,
        };

        let ink_s = (base_s * 0.28).clamp(0.10, 0.22);
        let border_s = (base_s * 0.65).clamp(0.22, 0.50);

        Self {
            mode: ThemeMode::Light,
            cover_tint: Some(cover_tint),
            app_bg: tint(0.23, 1.0),
            sidebar_bg: tint(0.31, 1.0),
            card_bg: tint(0.11, 1.0),
            card_hover: tint(0.27, 1.0),
            card_active: tint(0.36, 1.0),
            elevated_bg: tint(0.09, 1.0),
            popover_bg: tint(0.08, 0.985),

            border: Hsla { h, s: border_s, l: 0.24, a: 0.13 },
            border_subtle: Hsla { h, s: border_s, l: 0.24, a: 0.08 },
            border_hover: Hsla { h, s: border_s, l: 0.24, a: 0.24 },

            text_primary: Hsla { h, s: ink_s, l: 0.11, a: 1.0 },
            text_secondary: Hsla { h, s: ink_s, l: 0.29, a: 1.0 },
            text_muted: Hsla { h, s: ink_s * 0.85, l: 0.43, a: 1.0 },
            text_subtle: Hsla { h, s: ink_s * 0.70, l: 0.56, a: 1.0 },

            accent: rgba(0xe64348ff).into(),
            accent_hover: rgba(0xd4353aff).into(),
            accent_text: rgba(0xffffffff).into(),
            accent_soft: rgba(0xe643481e).into(),
            accent_border: rgba(0xe6434848).into(),

            heart: rgba(0xe64348ff).into(),
            player_bg: tint(0.20, 0.985),
            player_border: Hsla { h, s: border_s, l: 0.24, a: 0.13 },
            modal_overlay: Hsla { h, s: border_s * 0.7, l: 0.12, a: 0.34 },
            scrollbar_thumb: Hsla { h, s: border_s, l: 0.24, a: 0.20 },
        }
    }

    /// Smoothly blends two themes in RGBA space so transitions between opposite cover hues
    /// stay soft and natural without rainbow hue sweeps.
    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.0 {
            return from;
        }
        if t >= 1.0 {
            return to;
        }

        let cover_tint = match (from.cover_tint, to.cover_tint) {
            (Some(a), Some(b)) => Some(lerp_hsla_rgba(a, b, t)),
            (None, Some(b)) => Some(Hsla { a: b.a * t, ..b }),
            (Some(a), None) => Some(Hsla { a: a.a * (1.0 - t), ..a }),
            (None, None) => None,
        };

        Self {
            mode: to.mode,
            cover_tint,
            app_bg: lerp_hsla_rgba(from.app_bg, to.app_bg, t),
            sidebar_bg: lerp_hsla_rgba(from.sidebar_bg, to.sidebar_bg, t),
            card_bg: lerp_hsla_rgba(from.card_bg, to.card_bg, t),
            card_hover: lerp_hsla_rgba(from.card_hover, to.card_hover, t),
            card_active: lerp_hsla_rgba(from.card_active, to.card_active, t),
            elevated_bg: lerp_hsla_rgba(from.elevated_bg, to.elevated_bg, t),
            popover_bg: lerp_hsla_rgba(from.popover_bg, to.popover_bg, t),
            border: lerp_hsla_rgba(from.border, to.border, t),
            border_subtle: lerp_hsla_rgba(from.border_subtle, to.border_subtle, t),
            border_hover: lerp_hsla_rgba(from.border_hover, to.border_hover, t),
            text_primary: lerp_hsla_rgba(from.text_primary, to.text_primary, t),
            text_secondary: lerp_hsla_rgba(from.text_secondary, to.text_secondary, t),
            text_muted: lerp_hsla_rgba(from.text_muted, to.text_muted, t),
            text_subtle: lerp_hsla_rgba(from.text_subtle, to.text_subtle, t),
            accent: lerp_hsla_rgba(from.accent, to.accent, t),
            accent_hover: lerp_hsla_rgba(from.accent_hover, to.accent_hover, t),
            accent_text: lerp_hsla_rgba(from.accent_text, to.accent_text, t),
            accent_soft: lerp_hsla_rgba(from.accent_soft, to.accent_soft, t),
            accent_border: lerp_hsla_rgba(from.accent_border, to.accent_border, t),
            heart: lerp_hsla_rgba(from.heart, to.heart, t),
            player_bg: lerp_hsla_rgba(from.player_bg, to.player_bg, t),
            player_border: lerp_hsla_rgba(from.player_border, to.player_border, t),
            modal_overlay: lerp_hsla_rgba(from.modal_overlay, to.modal_overlay, t),
            scrollbar_thumb: lerp_hsla_rgba(from.scrollbar_thumb, to.scrollbar_thumb, t),
        }
    }

    pub fn is_dark(&self) -> bool {
        self.mode == ThemeMode::Dark
    }
}

fn lerp_hsla_rgba(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let ca = Rgba::from(a);
    let cb = Rgba::from(b);
    let inv = 1.0 - t;
    Hsla::from(Rgba {
        r: ca.r * inv + cb.r * t,
        g: ca.g * inv + cb.g * t,
        b: ca.b * inv + cb.b * t,
        a: ca.a * inv + cb.a * t,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_with_cover_keeps_light_readability() {
        let seed = Hsla { h: 0.60, s: 0.80, l: 0.45, a: 1.0 };
        let theme = Theme::light_with_cover(seed);
        assert_eq!(theme.mode, ThemeMode::Light);
        assert!(theme.cover_tint.is_some());
        assert!(theme.app_bg.l > 0.82 && theme.app_bg.l < 0.93);
        assert!(theme.sidebar_bg.l > 0.78 && theme.sidebar_bg.l < theme.app_bg.l);
        assert!(theme.card_bg.l > theme.app_bg.l);
        assert!(theme.text_primary.l < 0.15);
        // Ensure tint is genuinely visible in RGB (not washed out to neutral gray)
        let rgb = Rgba::from(theme.app_bg);
        let spread = rgb.r.max(rgb.g).max(rgb.b) - rgb.r.min(rgb.g).min(rgb.b);
        assert!(spread > 0.12, "expected visible color tint, got spread={spread}");
    }

    #[test]
    fn dark_mode_ignores_cover_tint() {
        let seed = Hsla { h: 0.12, s: 0.90, l: 0.50, a: 1.0 };
        let theme = Theme::for_mode(ThemeMode::Dark, Some(seed), true);
        assert_eq!(theme.mode, ThemeMode::Dark);
        assert!(theme.cover_tint.is_none());
    }
}
