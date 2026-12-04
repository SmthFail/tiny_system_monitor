//! Macros for widget composition.

/// Builds a `Vec<WidgetBox>` from a comma-separated list of widgets.
///
/// The `$crate` paths are deliberate: in an exported macro `crate` would resolve
/// to the *calling* crate, which does not know about `WidgetBox`.
#[macro_export]
macro_rules! children {
    () => {
        ::std::vec::Vec::<$crate::widget::WidgetBox>::new()
    };
    ($($widget:expr),+ $(,)?) => {
        ::std::vec::Vec::from([
            $($crate::widget::WidgetBox::from($widget)),+
        ])
    };
}
