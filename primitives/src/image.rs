//! Headless stateful image primitive (`Image::Root`, `Img`, `Loading`, `Fallback`) with native
//! `onload` / `onerror` lifecycle tracking and zero `document::eval`.

use dioxus_core::prelude::*;

/// Current network/decode lifecycle status of an [`Image::Root`](Root).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageStatus {
    /// Image has not finished loading yet.
    #[default]
    Loading,
    /// Image loaded successfully.
    Loaded,
    /// Image failed to load.
    Error,
}

impl ImageStatus {
    /// Returns the `data-status` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Loading => "loading",
            Self::Loaded => "loaded",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, Copy)]
struct ImageContext {
    status: Signal<ImageStatus>,
    on_status_change: Callback<ImageStatus>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional callback fired when [`ImageStatus`] transitions.
    #[props(default)]
    pub on_status_change: Callback<ImageStatus>,

    /// Additional HTML attributes applied to the image container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Img`], [`Loading`], and [`Fallback`] elements.
    pub children: Element,
}

/// Stateful image container tracking loading, loaded, and error states.
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Image;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Image::Root {
///             Image::Img { src: "/logo.png", alt: "Logo" }
///             Image::Loading { "Loading..." }
///             Image::Fallback { "Image unavailable" }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let status = use_signal(|| ImageStatus::Loading);
    use_context_provider(|| ImageContext {
        status,
        on_status_change: props.on_status_change,
    });

    rsx! {
        span {
            "data-image-root": "",
            "data-status": status().as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Img`].
#[derive(Props, Clone, PartialEq)]
pub struct ImgProps {
    /// Image source URL or asset string.
    pub src: String,

    /// Accessible alternative text.
    #[props(default)]
    pub alt: String,

    /// Enable native browser lazy loading (`loading="lazy"`).
    #[props(default)]
    pub lazy: bool,

    /// Additional HTML attributes applied to the `<img>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Native `<img>` element wired to the parent [`Root`] status signal.
#[component]
pub fn Img(props: ImgProps) -> Element {
    let mut ctx: ImageContext = use_context();
    let mut last_src = use_signal(|| props.src.clone());
    if *last_src.peek() != props.src {
        last_src.set(props.src.clone());
        if *ctx.status.peek() != ImageStatus::Loading {
            ctx.status.set(ImageStatus::Loading);
            ctx.on_status_change.call(ImageStatus::Loading);
        }
    }
    let current = (ctx.status)();

    rsx! {
        img {
            src: "{props.src}",
            alt: "{props.alt}",
            loading: props.lazy.then_some("lazy"),
            hidden: current == ImageStatus::Error,
            "data-image-img": "",
            "data-status": current.as_str(),
            onload: move |_| {
                ctx.status.set(ImageStatus::Loaded);
                ctx.on_status_change.call(ImageStatus::Loaded);
            },
            onerror: move |_| {
                ctx.status.set(ImageStatus::Error);
                ctx.on_status_change.call(ImageStatus::Error);
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Loading`].
#[derive(Props, Clone, PartialEq)]
pub struct LoadingProps {
    /// Additional HTML attributes applied to the loading slot.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Placeholder content rendered while loading.
    pub children: Element,
}

/// Slot rendered only while the parent [`Root`] is in [`ImageStatus::Loading`].
#[component]
pub fn Loading(props: LoadingProps) -> Element {
    let ctx: ImageContext = use_context();
    if (ctx.status)() != ImageStatus::Loading {
        return rsx! {};
    }

    rsx! {
        span {
            "data-image-loading": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Fallback`].
#[derive(Props, Clone, PartialEq)]
pub struct FallbackProps {
    /// Additional HTML attributes applied to the fallback slot.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Fallback content rendered on image load error.
    pub children: Element,
}

/// Slot rendered only when the parent [`Root`] enters [`ImageStatus::Error`].
#[component]
pub fn Fallback(props: FallbackProps) -> Element {
    let ctx: ImageContext = use_context();
    if (ctx.status)() != ImageStatus::Error {
        return rsx! {};
    }

    rsx! {
        span {
            role: "img",
            "data-image-fallback": "",
            ..props.attributes,
            {props.children}
        }
    }
}
