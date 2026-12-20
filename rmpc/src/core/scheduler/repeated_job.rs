use std::time::{Duration, Instant};

use anyhow::Result;

use crate::shared::{id::Id, macros::try_skip};

type JobCallback<T> = Box<dyn FnMut(&T) -> Result<()> + Send + 'static>;
#[derive(derive_more::Debug)]
pub(super) struct RepeatedJob<T> {
    pub(super) id: Id,
    #[debug(skip)]
    pub(super) callback: JobCallback<T>,
    pub(super) interval: Duration,
    pub(super) run_at: Instant,
}

impl<T> RepeatedJob<T> {
    pub(super) fn new(
        id: Id,
        interval: Duration,
        now: Instant,
        callback: impl FnMut(&T) -> Result<()> + Send + 'static,
    ) -> Self {
        assert!(interval > Duration::ZERO, "Repeated job interval must be greater than zero");
        Self { id, interval, callback: Box::new(callback), run_at: now + interval }
    }

    /// Runs the repeated job callback and logs any callback failure without
    /// propagating it, then schedules the next run relative to `now`.
    pub(super) fn run(&mut self, args: &T, now: Instant) {
        try_skip!((self.callback)(args), "Repeated job failed");
        self.run_at = now + self.interval;
    }
}

impl<T> PartialEq for RepeatedJob<T> {
    fn eq(&self, other: &Self) -> bool {
        self.run_at == other.run_at && self.id == other.id
    }
}
impl<T> Eq for RepeatedJob<T> {}

impl<T> PartialOrd for RepeatedJob<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl<T> Ord for RepeatedJob<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.run_at.cmp(&other.run_at).then_with(|| self.id.cmp(&other.id))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        time::{Duration, Instant},
    };

    use anyhow::bail;

    use super::RepeatedJob;
    use crate::shared::id;

    #[test]
    fn new_sets_run_at_to_now_plus_interval() {
        let now = Instant::now();
        let interval = Duration::from_millis(25);
        let job = RepeatedJob::<()>::new(id::new(), interval, now, |()| Ok(()));

        assert_eq!(job.run_at, now + interval);
    }

    #[test]
    fn run_updates_next_run_at_relative_to_now() {
        let now = Instant::now();
        let interval = Duration::from_millis(10);
        let mut job = RepeatedJob::new(id::new(), interval, now, |value: &usize| {
            let _ = value;
            Ok(())
        });

        let after = now + Duration::from_millis(123);
        job.run(&42, after);

        assert_eq!(job.run_at, after + interval);
    }

    #[test]
    fn run_does_not_panic_when_callback_returns_error_and_still_reschedules() {
        let now = Instant::now();
        let interval = Duration::from_millis(10);
        let mut job = RepeatedJob::new(id::new(), interval, now, |()| {
            bail!("expected failure");
        });

        let after = now + Duration::from_millis(50);
        job.run(&(), after);

        assert_eq!(job.run_at, after + interval);
    }

    #[test]
    fn ordering_uses_id_when_run_at_matches() {
        let now = Instant::now();
        let id1 = id::new();
        let id2 = id::new();
        let first = RepeatedJob::<()>::new(id1, Duration::from_millis(1), now, |()| Ok(()));
        let second = RepeatedJob::<()>::new(id2, Duration::from_millis(1), now, |()| Ok(()));

        assert_ne!(first, second);
        assert!(first.cmp(&second).is_lt());
        assert!(second.cmp(&first).is_gt());
    }

    #[test]
    #[should_panic(expected = "Repeated job interval must be greater than zero")]
    fn new_rejects_zero_interval() {
        let _ = RepeatedJob::<()>::new(id::new(), Duration::ZERO, Instant::now(), |()| Ok(()));
    }

    #[test]
    fn run_executes_callback() {
        let now = Instant::now();
        let observed = Arc::new(AtomicUsize::new(0));
        let observed_in_callback = Arc::clone(&observed);
        let mut job = RepeatedJob::new(
            id::new(),
            Duration::from_millis(1),
            now,
            move |value: &usize| {
                observed_in_callback.store(*value, Ordering::SeqCst);
                Ok(())
            },
        );

        job.run(&77, now + Duration::from_millis(3));

        assert_eq!(observed.load(Ordering::SeqCst), 77);
    }
}
