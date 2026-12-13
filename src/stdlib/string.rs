//! Unicode-aware string utilities.
pub fn length(value: &str) -> usize { value.chars().count() }
pub fn reverse(value: &str) -> String { value.chars().rev().collect() }
pub fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() { None => String::new(), Some(first) => first.to_uppercase().collect::<String>() + chars.as_str() }
}
pub fn words(value: &str) -> Vec<String> { value.split_whitespace().map(str::to_owned).collect() }
pub fn repeat(value: &str, count: usize) -> Result<String, String> {
    if count > 1_000_000 { return Err("repeat count exceeds 1,000,000".into()); }
    Ok(value.repeat(count))
}
pub fn pad_left(value: &str, width: usize, fill: char) -> String {
    let missing = width.saturating_sub(length(value));
    std::iter::repeat(fill).take(missing).collect::<String>() + value
}
pub fn pad_right(value: &str, width: usize, fill: char) -> String {
    let missing = width.saturating_sub(length(value));
    value.to_owned() + &std::iter::repeat(fill).take(missing).collect::<String>()
}
pub fn is_blank(value: &str) -> bool { value.trim().is_empty() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn handles_unicode_by_characters() {
        assert_eq!(length("salom 🌍"), 7);
        assert_eq!(reverse("olma"), "amlo");
        assert_eq!(capitalize("javser"), "Javser");
    }
    #[test] fn pads_and_splits() {
        assert_eq!(pad_left("42", 4, '0'), "0042");
        assert_eq!(pad_right("x", 3, '.'), "x..");
        assert_eq!(words("a  b\nc"), vec!["a", "b", "c"]);
    }
}
