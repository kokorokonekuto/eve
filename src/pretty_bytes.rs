use std::borrow::Cow;

// Stole this from here: https://github.com/banyan/rust-pretty-bytes/blob/master/src/converter.rs
// Author: https://github.com/banyan
const UNITS: [&str; 9] = ["B", "K", "M", "G", "T", "P", "E", "Z", "Y"];

pub fn pretty(bytes: f32) -> Cow<'static, str> {
    let negative = if bytes.is_sign_positive() { "" } else { "-" };
    let bytes = bytes.abs();
    if bytes < 1.0 {
        if bytes == 0.0 {
            "0B".into()
        } else {
            format!("{}{}{}", negative, bytes, "B").into()
        }
    } else {
        let delimiter: f32 = 1024.0;
        let exponent = ((bytes.ln() / delimiter.ln()).floor() as i32)
            .min(UNITS.len() as i32 - 1);

        let pretty_bytes = format!("{:.1}", bytes / delimiter.powi(exponent))
            .parse::<f32>()
            // This should never happen.
            .expect("format cannot parse the values");
        let unit = UNITS[exponent as usize];
        format!("{}{}{}", negative, pretty_bytes, unit).into()
    }
}
