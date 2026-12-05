//! Display-only grouping; wire/database amounts remain numeric.
pub fn text(value: impl ToString) -> String {
    let value = value.to_string();
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return value;
    }
    let mut out = String::with_capacity(value.len() + value.len() / 3);
    for (i, c) in value.chars().enumerate() {
        if i > 0 && (value.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
#[cfg(test)]
mod tests {
    #[test]
    fn balances_prices_and_unknown_values_keep_their_value() {
        for (value, want) in [
            ("0", "0"),
            ("999", "999"),
            ("1000", "1,000"),
            ("4994918", "4,994,918"),
            ("18446744073709551615", "18,446,744,073,709,551,615"),
            ("--", "--"),
            ("", ""),
        ] {
            assert_eq!(super::text(value), want);
        }
    }
}
