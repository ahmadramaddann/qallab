//! What has the keyboard, and whether our hooks still hear it.

/// Whether Windows has had input much newer than anything our hooks saw, which
/// means Windows has removed them. Times are Windows tick counts, which wrap.
pub fn hook_is_dead(last_input_ms: u32, last_seen_ms: u32) -> bool {
    last_input_ms.wrapping_sub(last_seen_ms).cast_signed() > 2_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hook_is_dead_when_input_is_much_newer_than_anything_seen() {
        assert!(!hook_is_dead(10_000, 10_000));
        assert!(!hook_is_dead(12_000, 10_000));
        assert!(hook_is_dead(12_001, 10_000));
        assert!(!hook_is_dead(10_000, 10_500), "seen after the last input");
    }

    #[test]
    fn tick_counts_wrap_around() {
        assert!(!hook_is_dead(500, u32::MAX - 500));
        assert!(hook_is_dead(3_000, u32::MAX - 500));
        assert!(!hook_is_dead(u32::MAX - 500, 500));
    }
}
