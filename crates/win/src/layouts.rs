//! The keyboard layouts Windows has, what their keys type, and switching.

use qallab_core::engine::LayoutId;

/// The two layouts to convert between: the preferred two if both are
/// installed, else the first two. A single layout is paired with itself.
pub fn choose_pair(
    installed: &[LayoutId],
    preferred: Option<(LayoutId, LayoutId)>,
) -> Option<(LayoutId, LayoutId)> {
    if let Some((a, b)) = preferred
        && a != b
        && installed.contains(&a)
        && installed.contains(&b)
    {
        return Some((a, b));
    }
    let first = *installed.first()?;
    Some((first, installed.get(1).copied().unwrap_or(first)))
}

#[cfg(test)]
mod tests {
    use qallab_core::engine::LayoutId;

    use super::*;

    const A: LayoutId = LayoutId(1);
    const B: LayoutId = LayoutId(2);
    const C: LayoutId = LayoutId(3);

    #[test]
    fn the_first_two_are_the_pair() {
        assert_eq!(choose_pair(&[A, B, C], None), Some((A, B)));
    }

    #[test]
    fn named_layouts_win_when_both_are_installed() {
        assert_eq!(choose_pair(&[A, B, C], Some((C, A))), Some((C, A)));
        assert_eq!(choose_pair(&[A, B], Some((C, A))), Some((A, B)));
        assert_eq!(choose_pair(&[A, B], Some((B, B))), Some((A, B)));
    }

    /// Conversion then changes nothing, while shortcuts still work.
    #[test]
    fn one_layout_is_paired_with_itself() {
        assert_eq!(choose_pair(&[A], None), Some((A, A)));
        assert_eq!(choose_pair(&[], None), None);
    }
}
