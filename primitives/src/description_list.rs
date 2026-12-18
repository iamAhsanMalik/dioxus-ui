//! Headless key-value description list primitive (`DescriptionList::Root`, `Item`, `Term`, `Details`).

use crate::data_flag;
use dioxus_core::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional number of columns exposed via `data-columns` and `--dx-dl-columns`.
    #[props(default = 1)]
    pub columns: usize,

    /// Render visual borders between rows/items (`data-bordered`).
    #[props(default)]
    pub bordered: bool,

    /// Additional HTML attributes applied to the `<dl>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Item`] entries (or direct [`Term`]/[`Details`] pairs).
    pub children: Element,
}

/// Semantic `<dl>` key-value description list container.
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::DescriptionList;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         DescriptionList::Root {
///             columns: 2,
///             DescriptionList::Item {
///                 DescriptionList::Term { "Status" }
///                 DescriptionList::Details { "Active" }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let cols = props.columns.max(1);
    rsx! {
        dl {
            style: "--dx-dl-columns:{cols};",
            "data-dl-root": "",
            "data-columns": "{cols}",
            "data-bordered": data_flag(props.bordered),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Additional HTML attributes applied to the item wrapper `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Paired [`Term`] and [`Details`] elements.
    pub children: Element,
}

/// Wrapper grouping a [`Term`] and its [`Details`] inside `<dl>`.
#[component]
pub fn Item(props: ItemProps) -> Element {
    rsx! {
        div {
            "data-dl-item": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Term`].
#[derive(Props, Clone, PartialEq)]
pub struct TermProps {
    /// Additional HTML attributes applied to the `<dt>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Key / label content.
    pub children: Element,
}

/// Key label (`<dt>`) inside a description list.
#[component]
pub fn Term(props: TermProps) -> Element {
    rsx! {
        dt {
            "data-dl-term": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Details`].
#[derive(Props, Clone, PartialEq)]
pub struct DetailsProps {
    /// Additional HTML attributes applied to the `<dd>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Value / description content.
    pub children: Element,
}

/// Value description (`<dd>`) paired with a [`Term`].
#[component]
pub fn Details(props: DetailsProps) -> Element {
    rsx! {
        dd {
            "data-dl-details": "",
            ..props.attributes,
            {props.children}
        }
    }
}
