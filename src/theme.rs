/// Configurable color themes for the overlay UI.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba { pub r: f64, pub g: f64, pub b: f64, pub a: f64 }

impl Rgba {
    pub fn set_source(&self, cr: &cairo::Context) { cr.set_source_rgba(self.r, self.g, self.b, self.a); }
    pub fn as_f32_array(&self) -> [f32; 4] { [self.r as f32, self.g as f32, self.b as f32, self.a as f32] }
    pub fn to_hex_rgb(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", (self.r*255.0).round() as u8, (self.g*255.0).round() as u8, (self.b*255.0).round() as u8)
    }
    /// Parse #RRGGBB or #RRGGBBAA.
    pub fn parse_hex(raw: &str) -> anyhow::Result<Self> {
        let value = raw.strip_prefix('#').unwrap_or(raw);
        anyhow::ensure!(value.len() == 6 || value.len() == 8, "color must be #RRGGBB or #RRGGBBAA, got `{raw}`");
        let channel = |range: std::ops::Range<usize>| -> anyhow::Result<u8> {
            Ok(u8::from_str_radix(&value[range], 16)?)
        };
        let r=channel(0..2)?; let g=channel(2..4)?; let b=channel(4..6)?;
        let a=if value.len()==8 { channel(6..8)? as f64 / 255.0 } else { 1.0 };
        Ok(Self { r:r as f64/255.0, g:g as f64/255.0, b:b as f64/255.0, a })
    }
}

const fn rgb(r:u8,g:u8,b:u8)->Rgba { Rgba { r:r as f64/255.0,g:g as f64/255.0,b:b as f64/255.0,a:1.0 } }
const fn rgba(r:u8,g:u8,b:u8,a:f64)->Rgba { Rgba { r:r as f64/255.0,g:g as f64/255.0,b:b as f64/255.0,a } }

#[derive(Debug, Clone)]
pub struct Theme {
    pub panel_bg:Rgba, pub panel_border:Rgba, pub text:Rgba, pub text_dim:Rgba,
    pub badge_bg:Rgba, pub badge_text:Rgba, pub accent:Rgba, pub dim_mask:Rgba,
}
impl Default for Theme {
    fn default()->Self { Self {
        panel_bg:rgb(0x22,0x22,0x33), panel_border:rgb(0x44,0x44,0x55),
        text:rgb(0xE0,0xE4,0xF0), text_dim:rgb(0x99,0x9D,0xAA),
        badge_bg:rgb(0x33,0x33,0x44), badge_text:rgb(0x7A,0xA2,0xF7),
        accent:rgb(0x7A,0xA2,0xF7), dim_mask:rgba(0,0,0,0.5),
    }}
}
impl Theme {
    pub fn catppuccin_mocha()->Self { Self { panel_bg:rgb(0x18,0x18,0x25),panel_border:rgb(0x45,0x47,0x5A),text:rgb(0xBA,0xC2,0xDE),text_dim:rgb(0xA6,0xAD,0xC8),badge_bg:rgb(0x31,0x32,0x44),badge_text:rgb(0xB4,0xBE,0xFE),accent:rgb(0xB4,0xBE,0xFE),dim_mask:rgba(0x11,0x11,0x1B,0.5) } }
    pub fn catppuccin_macchiato()->Self { Self { panel_bg:rgb(0x1E,0x20,0x30),panel_border:rgb(0x49,0x4D,0x64),text:rgb(0xB8,0xC0,0xE0),text_dim:rgb(0xA5,0xAD,0xCB),badge_bg:rgb(0x36,0x3A,0x4F),badge_text:rgb(0xB7,0xBD,0xF8),accent:rgb(0xB7,0xBD,0xF8),dim_mask:rgba(0x18,0x19,0x26,0.5) } }
    pub fn catppuccin_frappe()->Self { Self { panel_bg:rgb(0x29,0x2C,0x3C),panel_border:rgb(0x51,0x57,0x6D),text:rgb(0xB5,0xBF,0xE2),text_dim:rgb(0xA5,0xAD,0xCE),badge_bg:rgb(0x41,0x45,0x59),badge_text:rgb(0xBA,0xBB,0xF1),accent:rgb(0xBA,0xBB,0xF1),dim_mask:rgba(0x23,0x26,0x34,0.5) } }
    pub fn catppuccin_latte()->Self { Self { panel_bg:rgb(0xE6,0xE9,0xEF),panel_border:rgb(0xBC,0xC0,0xCC),text:rgb(0x5C,0x5F,0x77),text_dim:rgb(0x6C,0x6F,0x85),badge_bg:rgb(0xCC,0xD0,0xDA),badge_text:rgb(0x72,0x87,0xFD),accent:rgb(0x72,0x87,0xFD),dim_mask:rgba(0xFF,0xFF,0xFF,0.4) } }
}
pub fn resolve_theme(name:Option<&str>,flavor:Option<&str>)->anyhow::Result<Theme> {
    match name.unwrap_or("default") {
        "default"=>Ok(Theme::default()),
        "catppuccin"=>match flavor.unwrap_or("mocha") {
            "mocha"=>Ok(Theme::catppuccin_mocha()),"macchiato"=>Ok(Theme::catppuccin_macchiato()),
            "frappe"=>Ok(Theme::catppuccin_frappe()),"latte"=>Ok(Theme::catppuccin_latte()),
            other=>anyhow::bail!("unknown catppuccin flavor `{other}`"),
        },
        other=>anyhow::bail!("unknown theme `{other}`"),
    }
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn parses_rgb_and_rgba_hex() {
   assert_eq!(Rgba::parse_hex("#B4BEFE").unwrap().to_hex_rgb(),"#B4BEFE");
   assert!((Rgba::parse_hex("#11223380").unwrap().a-128.0/255.0).abs()<0.001);
 }
}
