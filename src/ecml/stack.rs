//! Room on the stack for templates that nest deeply. Compiling and drawing recurse once
//! per element, and running out of stack ends the process, so both go through [`grow`].

/// Runs `f`, on a new piece of stack when little is left of the current one.
///
/// The Web cannot do this. [`MAX_NESTING`](super::template::MAX_NESTING) keeps templates
/// within the stack a page has.
pub(super) fn grow<R>(f: impl FnOnce() -> R) -> R {
    #[cfg(not(target_arch = "wasm32"))]
    {
        /// More than an element uses before the next one inside it, with the widget it
        /// may be, in a debug build.
        const LEFT: usize = 256 * 1024;
        const PIECE: usize = 2 * 1024 * 1024;
        stacker::maybe_grow(LEFT, PIECE, f)
    }
    #[cfg(target_arch = "wasm32")]
    f()
}
