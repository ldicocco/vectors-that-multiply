//! Text such as `3 e1 - 2 e12`, shared by every type of the library.

use std::fmt;

// ANCHOR: write_terms
/// Writes a sum of terms such as `3 e1 - 2 e12`.
///
/// Terms whose coefficient prints as zero are left out, so `{:.3}` also hides rounding
/// noise; if nothing is left, the sum is `0`. A coefficient that is a sum itself gets
/// parentheses.
pub(crate) fn write_terms<T: fmt::Display, N: fmt::Display>(
    f: &mut fmt::Formatter<'_>,
    terms: impl IntoIterator<Item = (T, N)>,
) -> fmt::Result {
    let mut is_first = true;
    for (coefficient, name) in terms {
        let number = match f.precision() {
            Some(digits) => format!("{coefficient:.digits$}"),
            None => coefficient.to_string(),
        };
        let number = if number.contains(' ') && !number.starts_with('(') {
            format!("({number})")
        } else {
            number
        };
        let (is_negative, size) = match number.strip_prefix('-') {
            Some(size) => (true, size),
            None => (false, number.as_str()),
        };
        if size.chars().all(|c| matches!(c, '0' | '.')) {
            continue;
        }
        f.write_str(match (is_first, is_negative) {
            (true, false) => "",
            (true, true) => "-",
            (false, false) => " + ",
            (false, true) => " - ",
        })?;
        match (name.to_string().as_str(), size) {
            ("", _) => f.write_str(size)?,
            (name, "1") => f.write_str(name)?,
            (name, _) => write!(f, "{size} {name}")?,
        }
        is_first = false;
    }
    if is_first { f.write_str("0") } else { Ok(()) }
}
// ANCHOR_END: write_terms

#[cfg(test)]
mod tests {
    use crate::algebra::G2;
    use crate::blade::Blade;
    use crate::sparse::Sparse;
    use crate::symbolic::Polynomial;

    #[test]
    fn sums_as_coefficients_have_parentheses() {
        let x = |i| Polynomial::from(('x', i));
        let terms = [(1, -x(0) + x(1)), (2, -x(2))];
        let element: Sparse<G2, _> = terms
            .into_iter()
            .map(|(bits, x)| (Blade::from_bits(bits), x))
            .collect();
        assert_eq!(element.to_string(), "(-x0 + x1) e1 - x2 e2");
    }
}
