//! Headless carousel / slide deck primitive (`Carousel::Root`, `Viewport`, `Track`, `Slide`,
//! `Previous`, `Next`, `Indicators`, `Indicator`) with WAI-ARIA roledescription and zero
//! `document::eval`.

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Slide movement axis for [`Root`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CarouselOrientation {
    /// Horizontal slide track.
    #[default]
    Horizontal,
    /// Vertical slide track.
    Vertical,
}

impl CarouselOrientation {
    /// Returns the `data-orientation` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

#[derive(Clone, Copy)]
struct CarouselContext {
    index: Memo<usize>,
    set_index: Callback<usize>,
    count: ReadSignal<usize>,
    loop_slides: ReadSignal<bool>,
    orientation: ReadSignal<CarouselOrientation>,
}

impl CarouselContext {
    fn clamped_index(&self) -> usize {
        let n = (self.count)();
        if n == 0 {
            0
        } else {
            (self.index)().min(n - 1)
        }
    }

    fn can_prev(&self) -> bool {
        let n = (self.count)();
        if n <= 1 {
            return false;
        }
        (self.loop_slides)() || self.clamped_index() > 0
    }

    fn can_next(&self) -> bool {
        let n = (self.count)();
        if n <= 1 {
            return false;
        }
        (self.loop_slides)() || self.clamped_index() + 1 < n
    }

    fn prev(&self) {
        let n = (self.count)();
        if n == 0 {
            return;
        }
        let cur = self.clamped_index();
        if cur > 0 {
            self.set_index.call(cur - 1);
        } else if (self.loop_slides)() {
            self.set_index.call(n - 1);
        }
    }

    fn next(&self) {
        let n = (self.count)();
        if n == 0 {
            return;
        }
        let cur = self.clamped_index();
        if cur + 1 < n {
            self.set_index.call(cur + 1);
        } else if (self.loop_slides)() {
            self.set_index.call(0);
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Total number of slides in the carousel.
    pub count: ReadSignal<usize>,

    /// Controlled active slide index.
    #[props(default)]
    pub index: ReadSignal<Option<usize>>,

    /// Initial active slide index when uncontrolled.
    #[props(default = 0)]
    pub default_index: usize,

    /// Callback fired when the active slide index changes.
    #[props(default)]
    pub on_index_change: Callback<usize>,

    /// Wrap around from the last slide to the first and vice versa.
    #[props(default)]
    pub loop_slides: ReadSignal<bool>,

    /// Axis of slide transitions.
    #[props(default)]
    pub orientation: ReadSignal<CarouselOrientation>,

    /// Accessible label for the carousel region.
    #[props(default = "Carousel".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Carousel children (`Viewport`, `Track`, `Slide`, `Previous`, `Next`, `Indicators`).
    pub children: Element,
}

/// Accessible carousel region (`role="region"`, `aria-roledescription="carousel"`).
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Carousel;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Carousel::Root {
///             count: 2usize,
///             Carousel::Viewport {
///                 Carousel::Track {
///                     Carousel::Slide { index: 0, "Slide 1" }
///                     Carousel::Slide { index: 1, "Slide 2" }
///                 }
///             }
///             Carousel::Previous { "Prev" }
///             Carousel::Next { "Next" }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let initial_count = (props.count)();
    let clamped_default = if initial_count == 0 {
        0
    } else {
        props.default_index.min(initial_count - 1)
    };
    let (index, set_index) =
        use_controlled(props.index, clamped_default, props.on_index_change);
    let ctx = use_context_provider(|| CarouselContext {
        index,
        set_index,
        count: props.count,
        loop_slides: props.loop_slides,
        orientation: props.orientation,
    });

    rsx! {
        div {
            role: "region",
            aria_roledescription: "carousel",
            aria_label: "{props.aria_label}",
            tabindex: "0",
            "data-carousel-root": "",
            "data-orientation": (props.orientation)().as_str(),
            onkeydown: move |evt| {
                let horiz = (ctx.orientation)() == CarouselOrientation::Horizontal;
                match (horiz, evt.key()) {
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => {
                        evt.prevent_default();
                        ctx.prev();
                    }
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => {
                        evt.prevent_default();
                        ctx.next();
                    }
                    (_, Key::Named(NamedKey::Home)) => {
                        if (ctx.count)() > 0 {
                            evt.prevent_default();
                            ctx.set_index.call(0);
                        }
                    }
                    (_, Key::Named(NamedKey::End)) => {
                        let n = (ctx.count)();
                        if n > 0 {
                            evt.prevent_default();
                            ctx.set_index.call(n - 1);
                        }
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Additional HTML attributes applied to the clipping viewport.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Typically a [`Track`] containing [`Slide`] elements.
    pub children: Element,
}

/// Overflow-clipping viewport framing the active slide.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    rsx! {
        div {
            style: "overflow:hidden;",
            "data-carousel-viewport": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Track`].
#[derive(Props, Clone, PartialEq)]
pub struct TrackProps {
    /// Additional HTML attributes applied to the sliding track.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Slide`] elements.
    pub children: Element,
}

/// Sliding flex track positioned at `-index * 100%`.
#[component]
pub fn Track(props: TrackProps) -> Element {
    let ctx: CarouselContext = use_context();
    let idx = ctx.clamped_index();
    let transform = match (ctx.orientation)() {
        CarouselOrientation::Horizontal => format!("transform:translateX(-{}%);", idx * 100),
        CarouselOrientation::Vertical => format!("transform:translateY(-{}%);", idx * 100),
    };

    rsx! {
        div {
            style: "{transform}",
            "data-carousel-track": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Slide`].
#[derive(Props, Clone, PartialEq)]
pub struct SlideProps {
    /// Zero-based slide index.
    pub index: usize,

    /// Additional HTML attributes applied to the slide container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Slide contents.
    pub children: Element,
}

/// Single carousel slide (`role="group"`, `aria-roledescription="slide"`).
#[component]
pub fn Slide(props: SlideProps) -> Element {
    let ctx: CarouselContext = use_context();
    let is_active = (ctx.count)() > 0 && ctx.clamped_index() == props.index;
    let total = (ctx.count)();
    let slide_label = format!("{} of {total}", props.index + 1);

    rsx! {
        div {
            role: "group",
            aria_roledescription: "slide",
            aria_label: "{slide_label}",
            aria_hidden: if is_active { "false" } else { "true" },
            "data-carousel-slide": "",
            "data-active": data_flag(is_active),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Previous`].
#[derive(Props, Clone, PartialEq)]
pub struct PreviousProps {
    /// Additional HTML attributes applied to the previous button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom button content (defaults to `"‹"`).
    #[props(default)]
    pub children: Element,
}

/// Button navigating to the previous slide.
#[component]
pub fn Previous(props: PreviousProps) -> Element {
    let ctx: CarouselContext = use_context();
    let has_children = props.children != VNode::empty();

    rsx! {
        button {
            r#type: "button",
            aria_label: "Previous slide",
            disabled: !ctx.can_prev(),
            "data-carousel-prev": "",
            onclick: move |_| ctx.prev(),
            ..props.attributes,
            if has_children {
                {props.children}
            } else {
                "‹"
            }
        }
    }
}

/// Props for [`Next`].
#[derive(Props, Clone, PartialEq)]
pub struct NextProps {
    /// Additional HTML attributes applied to the next button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom button content (defaults to `"›"`).
    #[props(default)]
    pub children: Element,
}

/// Button navigating to the next slide.
#[component]
pub fn Next(props: NextProps) -> Element {
    let ctx: CarouselContext = use_context();
    let has_children = props.children != VNode::empty();

    rsx! {
        button {
            r#type: "button",
            aria_label: "Next slide",
            disabled: !ctx.can_next(),
            "data-carousel-next": "",
            onclick: move |_| ctx.next(),
            ..props.attributes,
            if has_children {
                {props.children}
            } else {
                "›"
            }
        }
    }
}

/// Props for [`Indicators`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorsProps {
    /// Additional HTML attributes applied to the indicators container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Indicator`] buttons.
    pub children: Element,
}

/// Container for slide pagination indicator dots.
#[component]
pub fn Indicators(props: IndicatorsProps) -> Element {
    rsx! {
        div {
            role: "tablist",
            aria_label: "Choose a slide to display",
            "data-carousel-indicators": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Zero-based slide index targeted by this indicator.
    pub index: usize,

    /// Additional HTML attributes applied to the indicator button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Individual pagination dot jumping directly to `index`.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx: CarouselContext = use_context();
    let is_active = (ctx.count)() > 0 && ctx.clamped_index() == props.index;
    let dot_label = format!("Go to slide {}", props.index + 1);

    rsx! {
        button {
            r#type: "button",
            role: "tab",
            aria_selected: if is_active { "true" } else { "false" },
            aria_label: "{dot_label}",
            "data-carousel-indicator": "",
            "data-active": data_flag(is_active),
            onclick: move |_| {
                let count = (ctx.count)();
                if count > 0 {
                    ctx.set_index.call(props.index.min(count - 1));
                }
            },
            ..props.attributes,
        }
    }
}
