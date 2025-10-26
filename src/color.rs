use std::borrow::Cow;

#[allow(unused)]
pub enum Color {
    DarkRed,
    DarkGreen,
    DarkOrange,
    DarkWhite,
    SetColor(u32, u32),
    End,
}

impl Color {
    pub fn as_str(&self) -> Cow<'static, str> {
        match self {
            Color::DarkRed => "\x1b[1;91m".into(),
            Color::DarkGreen => "\x1b[1;92m".into(),
            Color::DarkOrange => "\x1b[1;38;5;208m".into(),
            Color::DarkWhite => "\x1b[1;97m".into(),
            Color::SetColor(prefix, index) => format!("\x1b[{};{}m", prefix, index).into(),
            Color::End => "\x1b[0m".into(),
        }
    }
}
