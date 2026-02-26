use std::sync::{Arc, Mutex};

/// Thread-local active run context for auto-instrumentation.
thread_local! {
    static ACTIVE_CONTEXT: std::cell::RefCell<Option<Arc<Mutex<crate::context::SdkRunContext>>>>
        = std::cell::RefCell::new(None);
}

pub fn set_active_context(ctx: Arc<Mutex<crate::context::SdkRunContext>>) {
    ACTIVE_CONTEXT.with(|c| {
        *c.borrow_mut() = Some(ctx);
    });
}

pub fn clear_active_context() {
    ACTIVE_CONTEXT.with(|c| {
        *c.borrow_mut() = None;
    });
}

pub fn with_active_context<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&mut crate::context::SdkRunContext) -> R,
{
    ACTIVE_CONTEXT.with(|c| {
        if let Some(ctx) = c.borrow().as_ref() {
            let mut guard = ctx.lock().ok()?;
            Some(f(&mut guard))
        } else {
            None
        }
    })
}
