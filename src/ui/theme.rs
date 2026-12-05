use bevy::prelude::*;

use crate::ui::mock::Tier;

/// Theme tokens: every colour, spacing, radius and font size the UI uses. The default is the Android
/// palette (navy surfaces, lighter blue cards, gold primary); a theme editor will later edit the same
/// resource.
#[derive(Resource, Clone, Debug)]
pub struct Theme {
    pub background: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub card: Color,
    pub card_hover: Color,
    pub card_selected: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub text_dim: Color,
    pub primary: Color,
    pub on_primary: Color,
    pub active: Color,
    pub active_surface: Color,
    pub done: Color,
    pub danger: Color,
    pub track: Color,
    pub backdrop: Color,

    pub space_xs: f32,
    pub space_sm: f32,
    pub space_md: f32,
    pub space_lg: f32,
    pub space_xl: f32,
    pub radius: f32,
    pub radius_sm: f32,

    pub font_xs: f32,
    pub font_sm: f32,
    pub font_md: f32,
    pub font_lg: f32,
    pub font_xl: f32,

    pub row_height: f32,
    pub top_bar_height: f32,
    pub status_bar_height: f32,
    pub rail_width: f32,
    pub rail_collapsed_width: f32,
    pub dock_width: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: Color::srgb_u8(0x0e, 0x14, 0x24),
            surface: Color::srgb_u8(0x14, 0x1c, 0x30),
            surface_alt: Color::srgb_u8(0x10, 0x17, 0x29),
            card: Color::srgb_u8(0x1f, 0x2a, 0x45),
            card_hover: Color::srgb_u8(0x2a, 0x37, 0x58),
            card_selected: Color::srgb_u8(0x33, 0x42, 0x6a),
            border: Color::srgb_u8(0x2c, 0x38, 0x56),
            text: Color::srgb_u8(0xe8, 0xec, 0xf4),
            text_muted: Color::srgb_u8(0xa3, 0xad, 0xc4),
            text_dim: Color::srgb_u8(0x6b, 0x76, 0x90),
            primary: Color::srgb_u8(0xe6, 0xb8, 0x4c),
            on_primary: Color::srgb_u8(0x1a, 0x14, 0x05),
            active: Color::srgb_u8(0xd9, 0x8c, 0x2b),
            active_surface: Color::srgb_u8(0x3a, 0x2a, 0x17),
            done: Color::srgb_u8(0x4c, 0xb8, 0x6a),
            danger: Color::srgb_u8(0xd6, 0x45, 0x45),
            track: Color::srgb_u8(0x0b, 0x10, 0x1c),
            backdrop: Color::srgba(0.0, 0.0, 0.0, 0.6),

            space_xs: 4.0,
            space_sm: 8.0,
            space_md: 12.0,
            space_lg: 16.0,
            space_xl: 24.0,
            radius: 6.0,
            radius_sm: 4.0,

            font_xs: 11.0,
            font_sm: 13.0,
            font_md: 15.0,
            font_lg: 18.0,
            font_xl: 24.0,

            row_height: 36.0,
            top_bar_height: 44.0,
            status_bar_height: 26.0,
            rail_width: 200.0,
            rail_collapsed_width: 56.0,
            dock_width: 260.0,
        }
    }
}

impl Theme {
    pub fn tier(&self, tier: Tier) -> Color {
        match tier {
            Tier::Bronze => Color::srgb_u8(0xcd, 0x7f, 0x32),
            Tier::Iron => Color::srgb_u8(0xa1, 0xa1, 0xa1),
            Tier::Steel => Color::srgb_u8(0x7f, 0x9c, 0xb5),
            Tier::Mithril => Color::srgb_u8(0x5b, 0x6e, 0xe1),
            Tier::Adamant => Color::srgb_u8(0x3e, 0x9e, 0x5a),
            Tier::Rune => Color::srgb_u8(0x3f, 0xc1, 0xc9),
            Tier::Dragon => Color::srgb_u8(0xd6, 0x28, 0x28),
        }
    }
}
