//! Defines the [`Root`] component and its sub-components, which provide a searchable select input with keyboard navigation.
//!
//! The Root component consists of several parts that work together:
//! - [`Root`] - The root container component
//! - [`Trigger`] - The button that opens/closes the dropdown
//! - [`Popup`] - The dropdown container for options
//! - [`Item`] - Individual selectable options
//! - [`ItemIndicator`] - Visual indicator for selected items
//! - [`Group`] - Groups related options together
//! - [`GroupLabel`] - Labels for option groups
//! - [`Value`] - Displays the currently selected value
//!
//! ## Features
//!
//! - **Keyboard Navigation**: Full keyboard support with arrow keys, home/end, enter, and escape
//! - **Typeahead Search**: Smart text search that adapts to different keyboard layouts
//! - **Accessibility**: ARIA compliant with proper roles and attributes
//! - **Customizable**: Flexible styling through data attributes and CSS
//! - **Focus Management**: Automatic focus handling and restoration
//!
//! ## Typeahead Buffer Behavior
//!
//! The Root component implements an typeahead search buffer that lets you type while the dropdown is open to focus a matching
//! option. The buffer will be cleared after some amount of time has passed with no new input. The timeout is 1 second by default,
//! but can be configured by setting the [`RootProps::typeahead_timeout`].
//!
//! ## Example
//!
//! ```rust
//! use dioxus::prelude::*;
//! use dioxus_primitives::Select;
//!
//! #[component]
//! fn Demo() -> Element {
//!     rsx! {
//!         Select::Root::<String> {
//!             Select::Trigger{
//!                 aria_label: "Root Trigger",
//!                 width: "12rem",
//!                 Select::Value { placeholder: "Root a fruit..." }
//!             }
//!             Select::Popup {
//!                 aria_label: "Root Demo",
//!                 Select::Group {
//!                     Select::GroupLabel { "Fruits" }
//!                     Select::Item::<String> {
//!                         index: 0usize,
//!                         value: "apple",
//!                         "Apple"
//!                         Select::ItemIndicator { "✔️" }
//!                     }
//!                     Select::Item::<String> {
//!                         index: 1usize,
//!                         value: "banana",
//!                         "Banana"
//!                         Select::ItemIndicator { "✔️" }
//!                     }
//!                 }
//!             }
//!         }
//!     }
//! }
//! ```

// Internal modules
mod components;
mod context;
pub(crate) mod text_search;

// Re-export all public components and types
pub use components::{
    Group, GroupLabel, GroupLabelProps, GroupProps, Icon, IconProps, Item, ItemIndicator,
    ItemIndicatorProps, ItemProps, Multi, MultiProps, Popup, PopupProps, Root, RootProps, Trigger,
    TriggerProps, Value, ValueProps,
};
