//! Headless alert banner primitive (`Alert::Root`, `Alert::Title`, `Alert::Description`).

use crate::{data_flag, use_unique_id};
use dioxus_core::prelude::*;

/// Semantic severity variant for [`Root`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertVariant {
    /// Neutral informational banner (`role="status"`).
    #[default]
    Default,
    /// Informational highlight (`role="status"`).
    Info,
    /// Positive confirmation (`role="status"`).
    Success,
    /// Cautionary warning (`role="alert"`).
    Warning,
    /// Error or destructive notice (`role="alert"`).
    Destructive,
}

impl AlertVariant {
    /// Returns the `data-variant` attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Destructive => "destructive",
        }
    }

    /// Returns the appropriate WAI-ARIA live-region role for this variant.
    pub fn aria_role(&self) -> &'static str {
        match self {
            Self::Warning | Self::Destructive => "alert",
            Self::Default | Self::Info | Self::Success => "status",
        }
    }
}

#[derive(Clone, Copy)]
struct AlertContext {
    title_id: Signal<String>,
    description_id: Signal<String>,
    has_title: Signal<bool>,
    has_description: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Semantic severity variant.
    #[props(default)]
    pub variant: ReadSignal<AlertVariant>,

    /// Explicit ARIA role override (`"alert"` or `"status"`). Defaults based on `variant`.
    #[props(default)]
    pub role: Option<&'static str>,

    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child elements such as [`Title`] and [`Description`].
    pub children: Element,
}

/// Accessible alert banner container.
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Alert;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Alert::Root {
///             variant: Alert::AlertVariant::Info,
///             Alert::Title { "Heads up" }
///             Alert::Description { "Your workspace is up to date." }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let title_id = use_unique_id();
    let description_id = use_unique_id();
    let has_title = use_signal(|| false);
    let has_description = use_signal(|| false);

    use_context_provider(|| AlertContext {
        title_id,
        description_id,
        has_title,
        has_description,
    });

    let variant = (props.variant)();
    let role = props.role.unwrap_or_else(|| variant.aria_role());
    let labelledby = if has_title() { Some(title_id()) } else { None };
    let describedby = if has_description() {
        Some(description_id())
    } else {
        None
    };

    rsx! {
        div {
            role: "{role}",
            aria_labelledby: labelledby,
            aria_describedby: describedby,
            "data-variant": variant.as_str(),
            "data-alert": data_flag(role == "alert"),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes applied to the title element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Title text or markup.
    pub children: Element,
}

/// Heading element associated with the parent [`Root`] via `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let mut ctx: AlertContext = use_context();
    use_effect(move || {
        ctx.has_title.set(true);
    });
    use_drop(move || {
        ctx.has_title.set(false);
    });

    rsx! {
        div {
            id: "{ctx.title_id}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes applied to the description element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Description text or markup.
    pub children: Element,
}

/// Body description associated with the parent [`Root`] via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx: AlertContext = use_context();
    use_effect(move || {
        ctx.has_description.set(true);
    });
    use_drop(move || {
        ctx.has_description.set(false);
    });

    rsx! {
        div {
            id: "{ctx.description_id}",
            ..props.attributes,
            {props.children}
        }
    }
}
