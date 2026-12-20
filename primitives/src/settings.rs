//! Headless structured settings panel primitive (`Settings::Root`, `Search`, `Sidebar`,
//! `NavItem`, `Content`, `Section`, `Group`, `Item`, `ItemTitle`, `ItemDescription`,
//! `ItemControl`) with live search filtering and category navigation.

use std::collections::BTreeSet;

use crate::{data_flag, use_controlled, use_unique_id};
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct SettingsContext {
    active_section: Memo<String>,
    set_active_section: Callback<String>,
    query: Signal<String>,
}

#[derive(Clone, Copy)]
struct SectionContext {
    matched_items: Signal<BTreeSet<String>>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled active section identifier.
    #[props(default)]
    pub active_section: ReadSignal<Option<String>>,

    /// Initial active section when uncontrolled.
    #[props(default)]
    pub default_section: String,

    /// Callback invoked when the active section changes.
    #[props(default)]
    pub on_section_change: Callback<String>,

    /// Accessible label for the settings workspace.
    #[props(default = "Application settings".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Settings layout subcomponents.
    pub children: Element,
}

/// Root settings workspace container sharing active section and live search query.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Settings;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Settings::Root {
///             default_section: "general".to_string(),
///             Settings::Search { placeholder: "Search settings..." }
///             Settings::Sidebar {
///                 Settings::NavItem { id: "general".to_string(), "General" }
///             }
///             Settings::Content {
///                 Settings::Section {
///                     id: "general".to_string(),
///                     Settings::Group {
///                         Settings::Item {
///                             keywords: "theme dark light".to_string(),
///                             Settings::ItemTitle { "Appearance" }
///                             Settings::ItemDescription { "Choose light or dark mode." }
///                             Settings::ItemControl { "Light" }
///                         }
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let (active_section, set_active_section) = use_controlled(
        props.active_section,
        props.default_section.clone(),
        props.on_section_change,
    );
    let query = use_signal(String::new);

    use_context_provider(|| SettingsContext {
        active_section,
        set_active_section,
        query,
    });

    rsx! {
        div {
            role: "region",
            aria_label: "{props.aria_label}",
            "data-settings-root": "",
            "data-active-section": "{active_section()}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Search`].
#[derive(Props, Clone, PartialEq)]
pub struct SearchProps {
    /// Input placeholder text.
    #[props(default = "Filter settings...".to_string())]
    pub placeholder: String,

    /// Accessible label for the search box.
    #[props(default = "Search settings".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the `<input>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Live search input filtering [`Item`] rows by their `keywords`.
#[component]
pub fn Search(props: SearchProps) -> Element {
    let mut ctx: SettingsContext = use_context();
    rsx! {
        input {
            r#type: "search",
            value: "{(ctx.query)()}",
            placeholder: "{props.placeholder}",
            aria_label: "{props.aria_label}",
            "data-settings-search": "",
            oninput: move |evt| ctx.query.set(evt.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`Sidebar`].
#[derive(Props, Clone, PartialEq)]
pub struct SidebarProps {
    /// Accessible label for the category navigation landmark.
    #[props(default = "Settings categories".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to `<nav>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`NavItem`] buttons.
    pub children: Element,
}

/// Category navigation sidebar (`<nav>`).
#[component]
pub fn Sidebar(props: SidebarProps) -> Element {
    rsx! {
        nav {
            aria_label: "{props.aria_label}",
            "data-settings-sidebar": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`NavItem`].
#[derive(Props, Clone, PartialEq)]
pub struct NavItemProps {
    /// Section identifier activated when clicked.
    pub id: String,

    /// Additional HTML attributes applied to the navigation button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Category label.
    pub children: Element,
}

/// Category navigation button setting the active [`Section`].
#[component]
pub fn NavItem(props: NavItemProps) -> Element {
    let ctx: SettingsContext = use_context();
    let is_active = (ctx.active_section)() == props.id;
    let target_id = props.id.clone();

    rsx! {
        button {
            r#type: "button",
            aria_current: is_active.then_some("page"),
            "data-settings-nav-item": "",
            "data-section-id": "{props.id}",
            "data-active": data_flag(is_active),
            onclick: move |_| ctx.set_active_section.call(target_id.clone()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes applied to the content pane.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`Section`] panels.
    pub children: Element,
}

/// Main content container holding [`Section`] panels.
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! {
        div {
            "data-settings-content": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Section`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionProps {
    /// Unique identifier matching a [`NavItem`]'s `id`.
    pub id: String,

    /// Additional HTML attributes applied to `<section>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`Group`] and [`Item`] children.
    pub children: Element,
}

/// Settings category panel shown when active or when a search query is active.
#[component]
pub fn Section(props: SectionProps) -> Element {
    let ctx: SettingsContext = use_context();
    let matched_items = use_signal(BTreeSet::<String>::new);
    use_context_provider(|| SectionContext { matched_items });

    let searching = !(ctx.query)().trim().is_empty();
    let active = (ctx.active_section)() == props.id;
    let is_empty_search = searching && matched_items.read().is_empty();
    if !searching && !active {
        return rsx! {};
    }

    rsx! {
        section {
            hidden: is_empty_search,
            "data-settings-section": "",
            "data-section-id": "{props.id}",
            "data-empty": data_flag(is_empty_search),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes applied to the group card.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`Item`] rows.
    pub children: Element,
}

/// Visual grouping of related setting rows.
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! {
        div {
            role: "group",
            "data-settings-group": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Searchable text/keywords matched case-insensitively against [`Search`].
    #[props(default)]
    pub keywords: String,

    /// Optional searchable title text matched case-insensitively against [`Search`].
    #[props(default)]
    pub title: String,

    /// Optional searchable description text matched case-insensitively against [`Search`].
    #[props(default)]
    pub description: String,

    /// Additional HTML attributes applied to the setting row.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`ItemTitle`], [`ItemDescription`], and [`ItemControl`].
    pub children: Element,
}

/// Individual setting row automatically hidden when it does not match [`Search`].
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx: SettingsContext = use_context();
    let section_ctx = try_use_context::<SectionContext>();
    let item_id = use_unique_id();

    let keywords = props.keywords.to_lowercase();
    let title = props.title.to_lowercase();
    let description = props.description.to_lowercase();
    let q = (ctx.query)().trim().to_lowercase();
    let matches = q.is_empty()
        || keywords.contains(&q)
        || title.contains(&q)
        || description.contains(&q);

    use_effect(move || {
        let q_now = (ctx.query)().trim().to_lowercase();
        let is_match = q_now.is_empty()
            || keywords.contains(&q_now)
            || title.contains(&q_now)
            || description.contains(&q_now);
        if let Some(mut sctx) = section_ctx {
            let id = item_id();
            let already = sctx.matched_items.read().contains(&id);
            if is_match && !already {
                sctx.matched_items.write().insert(id);
            } else if !is_match && already {
                sctx.matched_items.write().remove(&id);
            }
        }
    });

    use_drop(move || {
        if let Some(mut sctx) = section_ctx {
            let id = item_id();
            if let Ok(mut set) = sctx.matched_items.try_write() {
                set.remove(&id);
            }
        }
    });

    if !matches {
        return rsx! {};
    }

    rsx! {
        div {
            "data-settings-item": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`ItemTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemTitleProps {
    /// Additional HTML attributes applied to the title.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Setting name.
    pub children: Element,
}

/// Setting row title.
#[component]
pub fn ItemTitle(props: ItemTitleProps) -> Element {
    rsx! {
        div {
            "data-settings-item-title": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`ItemDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemDescriptionProps {
    /// Additional HTML attributes applied to the description.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Setting helper description.
    pub children: Element,
}

/// Setting row helper description.
#[component]
pub fn ItemDescription(props: ItemDescriptionProps) -> Element {
    rsx! {
        p {
            "data-settings-item-description": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`ItemControl`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemControlProps {
    /// Additional HTML attributes applied to the control slot.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Interactive control (switch, select, input, button).
    pub children: Element,
}

/// Control slot aligned to the trailing edge of an [`Item`].
#[component]
pub fn ItemControl(props: ItemControlProps) -> Element {
    rsx! {
        div {
            "data-settings-item-control": "",
            ..props.attributes,
            {props.children}
        }
    }
}
