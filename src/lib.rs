//! `Taccus` library support for the application crate.

/// Returns the generated application greeting.
///
/// # Examples
///
/// ```
/// use taccus::greet;
///
/// assert_eq!(greet(), "Hello from Taccus!");
/// ```
#[must_use]
pub const fn greet() -> &'static str { "Hello from Taccus!" }
