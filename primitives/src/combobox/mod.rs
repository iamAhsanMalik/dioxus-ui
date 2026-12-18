//! Autocomplete input with a filterable popup list.
//!
//! `Input` is the text input and trigger. `Popup` contains
//! `Item` children.

mod components;
mod context;

pub use components::{
    Empty, EmptyProps, Input, InputProps, Item, ItemIndicator, ItemIndicatorProps, ItemProps,
    Popup, PopupProps, Root, RootProps,
};

pub use context::default_combobox_filter;
