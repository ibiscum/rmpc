use std::time::{Duration, Instant};

use anyhow::Result;

use crate::shared::{id::Id, macros::try_skip};

type JobCallback<T> = Box<dyn FnOnce(&T) -> Result<()> + Send + 'static>;

#[derive(derive_more::Debug)]
pub(super) struct Job<T> {
    pub(super) id: Id,
    #[debug(skip)]
    pub(super) callback: JobCallback<T>,
    pub(super) run_at: Instant,
}

impl<T> Job<T> {
    pub(super) fn new(
        id: Id,
        timeout: Duration,
        now: Instant,
        callback: impl FnOnce(&T) -> Result<()> + Send + 'static,
    ) -> Self {
        Self { id, run_at: now + timeout, callback: Box::new(callback) }
    }

    /// Runs the job callback and logs any callback failure without propagating
    /// it, so the scheduler loop can continue processing other jobs.
    pub(super) fn run(self, args: &T) {
        try_skip!((self.callback)(args), "Scheduled job failed");
    }
}

impl<T> PartialEq for Job<T> {
    fn eq(&self, other: &Self) -> bool {
        self.run_at == other.run_at && self.id == other.id
    }
}
impl<T> Eq for Job<T> {}

impl<T> PartialOrd for Job<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl<T> Ord for Job<T> {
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

    use super::Job;
    use crate::shared::id;

    #[test]
    fn new_sets_run_at_to_now_plus_timeout() {
        let now = Instant::now();
        let timeout = Duration::from_millis(25);
        let job = Job::<()>::new(id::new(), timeout, now, |()| Ok(()));

        assert_eq!(job.run_at, now + timeout);
    }

    #[test]
    fn ordering_uses_id_when_run_at_matches() {
        let now = Instant::now();
        let id1 = id::new();
        let id2 = id::new();
        let first = Job::<()>::new(id1, Duration::ZERO, now, |()| Ok(()));
        let second = Job::<()>::new(id2, Duration::ZERO, now, |()| Ok(()));

        assert_ne!(first, second);
        assert!(first.cmp(&second).is_lt());
        assert!(second.cmp(&first).is_gt());
    }

    #[test]
    fn run_executes_callback_arguments() {
        let observed = Arc::new(AtomicUsize::new(0));
        let observed_in_callback = Arc::clone(&observed);
        let job = Job::new(id::new(), Duration::ZERO, Instant::now(), move |value: &usize| {
            observed_in_callback.store(*value, Ordering::SeqCst);
            Ok(())
        });

        job.run(&42);

        assert_eq!(observed.load(Ordering::SeqCst), 42);
    }

    #[test]
    fn run_does_not_panic_when_callback_returns_error() {
        let job = Job::new(id::new(), Duration::ZERO, Instant::now(), |()| {
            bail!("expected failure");
        });

        job.run(&());
    }
}
