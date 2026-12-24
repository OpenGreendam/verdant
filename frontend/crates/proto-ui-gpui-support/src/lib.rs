mod disabled;
pub mod context;
pub mod declared_task;
pub mod owned_tasks;
pub use disabled::button_availability;

use gpui::{App, Context, WeakEntity};
use std::collections::VecDeque;

/// A host closure can own native resources whose destructors read another entity
/// through AsyncApp. GPUI runs deferred effects with the App still borrowed.
/// Unlink the resource at the call site, then drop it on the foreground executor.
pub fn release_after_update<T: 'static>(cx: &mut App, value: T) {
    if std::mem::needs_drop::<T>() {
        cx.defer(move |app| {
            app.foreground_executor().spawn(async move { drop(value); }).detach();
        });
    }
}

/// One reached writable location. Reading an untouched String borrows its original storage.
pub struct PendingWrite<'a, T> {
    published: &'a T,
    pending: Option<T>,
}

impl<'a, T> PendingWrite<'a, T> {
    pub fn new(published: &'a T) -> Self {
        Self { published, pending: None }
    }

    pub fn read(&self) -> &T {
        self.pending.as_ref().unwrap_or(self.published)
    }

    pub fn write(&mut self, next: T) {
        self.pending = Some(next);
    }

    pub fn finish(self) -> Option<T> {
        self.pending
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentFailure {
    pub reason: &'static str,
    pub file: &'static str,
    pub start: u64,
    pub end: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionOutcome {
    Committed,
    Queued,
    Disposed,
    Failed(SegmentFailure),
}

/// Dispatch from an external native owner through a weak handle. A callback
/// already borrowing this entity dispatches through its `actions(cx)` directly.
pub fn with_owner<T: 'static>(
    owner: &WeakEntity<T>,
    cx: &mut App,
    action: impl FnOnce(&mut T, &mut Context<T>) -> ActionOutcome,
) -> ActionOutcome {
    match owner.upgrade() {
        Some(owner) => owner.update(cx, action),
        None => ActionOutcome::Disposed,
    }
}

#[derive(Default)]
struct ActionDelivery(usize);
impl gpui::Global for ActionDelivery {}

/// Bitwise float difference: two NaNs compare equal to themselves only when
/// both are NaN, mirroring the compiler's numeric data-change rule.
pub fn diff_f64(a: f64, b: f64) -> bool {
    a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan())
}

/// Open a delivery interval on the App. GPUI delivers the batch after the
/// entity update, so the marker is installed with the deferred effects that
/// carry the notification.
pub fn begin_delivery(cx: &mut App) {
    cx.defer(|app| app.default_global::<ActionDelivery>().0 += 1);
}

/// GPUI delivers a batch after the entity update. Mark that interval on the App so
/// a listener calling a separately compiled receiver observes the same boundary.
pub fn publish_action<'a, T: 'static, A: 'a>(
    cx: &mut Context<T>,
    effects: impl FnOnce(&mut Context<T>) -> &'a mut PublicationQueue<A>,
    resume: fn(&mut T, &mut Context<T>),
) {
    begin_delivery(cx);
    let queue = effects(cx);
    queue.mark(cx, true, resume);
}

/// A receiver with its own pending batch admits the call through its local queue.
/// Other receivers defer only during delivery, using GPUI's existing effect queue.
pub fn dispatch_action<T: 'static>(
    defer: bool,
    owner: &mut T,
    cx: &mut Context<T>,
    run: impl FnOnce(&mut T, &mut Context<T>) -> ActionOutcome + 'static,
    report: fn(SegmentFailure, &mut Context<T>),
) -> ActionOutcome {
    if !defer || !cx.try_global::<ActionDelivery>().is_some_and(|depth| depth.0 > 0) {
        return run(owner, cx);
    }
    let owner = cx.weak_entity();
    cx.defer(move |app| {
        if let Some(owner) = owner.upgrade() {
            owner.update(app, |owner, cx| {
                if let ActionOutcome::Failed(failure) = run(owner, cx) {
                    report(failure, cx);
                }
            });
        }
    });
    ActionOutcome::Queued
}

/// A native notification and all signals from one commit finish before the next queued action.
#[derive(Debug)]
pub struct PublicationQueue<A> {
    pub publishing: bool,
    pub q: VecDeque<A>,
}

impl<A> Default for PublicationQueue<A> {
    fn default() -> Self {
        Self { publishing: false, q: VecDeque::new() }
    }
}

impl<A> PublicationQueue<A> {
    /// An empty queue with no delivery interval open.
    pub const fn new() -> Self {
        Self { publishing: false, q: VecDeque::new() }
    }

    pub fn is_publishing(&self) -> bool { self.publishing }

    pub fn retire(&mut self) { self.q.clear(); }

    /// A queued scope can be the final owner of a native host callback.
    pub fn retire_after_update(&mut self, cx: &mut App) where A: 'static {
        if !self.q.is_empty() {
            release_after_update(cx, std::mem::take(&mut self.q));
        }
    }

    pub fn admit(&mut self, action: A) -> Option<A> {
        if self.publishing {
            self.q.push_back(action);
            None
        } else {
            Some(action)
        }
    }

    /// Enqueue the end marker after the actual GPUI notify/emit effects. A weak
    /// entity ties both the marker and queued work to the original lifetime.
    pub fn after_effects<T: 'static>(
        &mut self,
        cx: &mut Context<T>,
        resume: fn(&mut T, &mut Context<T>),
    ) {
        self.mark(cx, false, resume);
    }

    /// Close the delivery interval and resume queued actions after the deferred
    /// notify/emit effects. `closes_delivery` decrements the interval opened by
    /// `begin_delivery` for this batch.
    pub fn mark<T: 'static>(
        &mut self,
        cx: &mut Context<T>,
        closes_delivery: bool,
        resume: fn(&mut T, &mut Context<T>),
    ) {
        self.publishing = true;
        let owner = cx.weak_entity();
        cx.defer(move |app| {
            if closes_delivery {
                app.global_mut::<ActionDelivery>().0 -= 1;
            }
            if let Some(owner) = owner.upgrade() {
                owner.update(app, resume);
            }
        });
    }

    pub fn resume(&mut self) {
        self.publishing = false;
    }

    /// A queued action that publishes a new batch installs its own end marker.
    pub fn next_ready(&mut self) -> Option<A> {
        if self.publishing { None } else { self.q.pop_front() }
    }
}

#[cfg(test)]
mod tests {
    use super::{PendingWrite, PublicationQueue};

    #[test]
    fn pending_write_stages_without_mutating_published() {
        let published = String::from("ready");
        let mut staged = PendingWrite::new(&published);
        assert_eq!(staged.read(), "ready");
        staged.write(String::from("rendering"));
        assert_eq!(staged.read(), "rendering");
        assert_eq!(published, "ready");
        assert_eq!(staged.finish(), Some(String::from("rendering")));
    }

    #[test]
    fn publication_queue_orders_reentrant_actions() {
        let mut queue = PublicationQueue::default();
        assert!(!queue.is_publishing());
        assert_eq!(queue.admit(1), Some(1));
        queue.publishing = true;
        assert!(queue.is_publishing());
        assert_eq!(queue.admit(2), None);
        assert_eq!(queue.admit(3), None);
        assert_eq!(queue.next_ready(), None);
        queue.resume();
        assert_eq!(queue.next_ready(), Some(2));
        assert_eq!(queue.next_ready(), Some(3));
        assert_eq!(queue.next_ready(), None);
        queue.publishing = true;
        assert_eq!(queue.admit(4), None);
        queue.retire();
        queue.resume();
        assert_eq!(queue.next_ready(), None);
    }
}
