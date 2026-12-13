//! Checked numeric helpers.
pub fn clamp(value: f64, min: f64, max: f64) -> Result<f64, String> {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || min > max {
        return Err("clamp expects finite numbers and min <= max".into());
    }
    Ok(value.clamp(min, max))
}
pub fn lerp(start: f64, end: f64, amount: f64) -> Result<f64, String> {
    if !start.is_finite() || !end.is_finite() || !amount.is_finite() {
        return Err("lerp expects finite numbers".into());
    }
    Ok(start + (end - start) * amount)
}
pub fn factorial(value: u64) -> Result<u128, String> {
    (2..=value).try_fold(1u128, |acc, n| acc.checked_mul(n as u128).ok_or_else(|| "factorial overflow".to_string()))
}
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 { let r = a % b; a = b; b = r; }
    a
}
pub fn lcm(a: u64, b: u64) -> Result<u64, String> {
    if a == 0 || b == 0 { return Ok(0); }
    (a / gcd(a, b)).checked_mul(b).ok_or_else(|| "lcm overflow".into())
}
pub fn is_prime(value: u64) -> bool {
    if value < 2 { return false; }
    if value % 2 == 0 { return value == 2; }
    let mut divisor = 3u64;
    while divisor <= value / divisor {
        if value % divisor == 0 { return false; }
        divisor += 2;
    }
    true
}
pub fn mean(values: &[f64]) -> Result<f64, String> {
    if values.is_empty() || values.iter().any(|v| !v.is_finite()) { return Err("mean expects a non-empty list of finite numbers".into()); }
    Ok(values.iter().sum::<f64>() / values.len() as f64)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn numeric_helpers_work() {
        assert_eq!(clamp(12.0, 0.0, 10.0).unwrap(), 10.0);
        assert_eq!(factorial(5).unwrap(), 120);
        assert_eq!(gcd(24, 18), 6);
        assert_eq!(lcm(4, 6).unwrap(), 12);
        assert!(is_prime(97)); assert!(!is_prime(1));
        assert_eq!(mean(&[2.0, 4.0]).unwrap(), 3.0);
    }
}
