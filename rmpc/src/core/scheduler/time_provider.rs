pub(crate) trait TimeProvider {
    fn now(&self) -> std::time::Instant;
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DefaultTimeProvider;
impl TimeProvider for DefaultTimeProvider {
    fn now(&self) -> std::time::Instant {
        std::time::Instant::now()
    }
}

#[cfg(test)]
mod tests {
    use super::{DefaultTimeProvider, TimeProvider};

    fn read_now(provider: &dyn TimeProvider) -> std::time::Instant {
        provider.now()
    }

    #[test]
    fn now_is_non_decreasing() {
        let provider = DefaultTimeProvider;
        let first = provider.now();
        let second = provider.now();

        assert!(second >= first);
    }

    #[test]
    fn trait_object_usage_returns_instant() {
        let provider = DefaultTimeProvider;
        let from_trait = read_now(&provider);
        let direct = provider.now();

        assert!(direct >= from_trait);
    }
}
