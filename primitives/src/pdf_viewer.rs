//! Headless PDF viewer primitive (`PdfViewer::Root`, `PrevPageTrigger`, `NextPageTrigger`,
//! `ZoomInTrigger`, `ZoomOutTrigger`, `RotateTrigger`, `SidebarToggle`, `Viewport`,
//! `use_pdf_viewer`).

use dioxus_core::prelude::*;

/// Zoom fit strategy for [`PdfViewerContext`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfFitMode {
    /// Fit document width to viewport (default).
    #[default]
    FitWidth,
    /// Fit entire page inside viewport.
    FitPage,
    /// Render at 100% actual size.
    ActualSize,
}

impl PdfFitMode {
    /// Stable string identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FitWidth => "fit-width",
            Self::FitPage => "fit-page",
            Self::ActualSize => "actual-size",
        }
    }
}

/// Page layout mode for [`PdfViewerContext`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfViewMode {
    /// Single page at a time.
    SinglePage,
    /// Continuous vertical scrolling (default).
    #[default]
    Continuous,
    /// Two-page side-by-side book spread.
    TwoPageSpread,
}

impl PdfViewMode {
    /// Stable string identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SinglePage => "single",
            Self::Continuous => "continuous",
            Self::TwoPageSpread => "two-page",
        }
    }
}

/// Reactive PDF viewer state returned by [`use_pdf_viewer`].
#[derive(Clone, Copy)]
pub struct PdfViewerContext {
    /// Source PDF URL.
    pub src: Signal<String>,
    /// Active 1-indexed page number.
    pub page: Signal<usize>,
    /// Total number of pages.
    pub total_pages: Signal<usize>,
    /// Zoom factor (`0.5..=3.0`).
    pub zoom: Signal<f32>,
    /// Current fit mode.
    pub fit_mode: Signal<PdfFitMode>,
    /// Page rotation in degrees (`0`, `90`, `180`, `270`).
    pub rotation: Signal<u16>,
    /// Layout view mode.
    pub view_mode: Signal<PdfViewMode>,
    /// Whether the thumbnail/outline sidebar is open.
    pub sidebar_open: Signal<bool>,
    /// Active in-document search query.
    pub search_query: Signal<String>,
}

impl PdfViewerContext {
    /// Navigate to a 1-indexed page clamped to `1..=total_pages`.
    pub fn go_to_page(&mut self, target: usize) {
        let max_p = (self.total_pages)().max(1);
        self.page.set(target.clamp(1, max_p));
    }

    /// Advance to the next page.
    pub fn next_page(&mut self) {
        let cur = (self.page)();
        self.go_to_page(cur.saturating_add(1));
    }

    /// Go to the previous page.
    pub fn prev_page(&mut self) {
        let cur = (self.page)();
        self.go_to_page(cur.saturating_sub(1).max(1));
    }

    /// Increase zoom by 25% up to 300%.
    pub fn zoom_in(&mut self) {
        let next = ((self.zoom)() + 0.25).min(3.0);
        self.zoom.set(next);
    }

    /// Decrease zoom by 25% down to 50%.
    pub fn zoom_out(&mut self) {
        let next = ((self.zoom)() - 0.25).max(0.5);
        self.zoom.set(next);
    }

    /// Reset zoom to 100%.
    pub fn reset_zoom(&mut self) {
        self.zoom.set(1.0);
    }

    /// Rotate clockwise by 90 degrees.
    pub fn rotate_cw(&mut self) {
        let next = ((self.rotation)() + 90) % 360;
        self.rotation.set(next);
    }

    /// Toggle the thumbnail sidebar.
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_open.toggle();
    }

    /// Zoom percentage as an integer (e.g. `125`).
    pub fn zoom_percent(&self) -> u16 {
        ((self.zoom)() * 100.0).round() as u16
    }
}

/// Access the nearest [`Root`]'s reactive [`PdfViewerContext`].
pub fn use_pdf_viewer() -> PdfViewerContext {
    use_context::<PdfViewerContext>()
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// PDF document URL.
    pub src: String,
    /// Initial 1-indexed page (default `1`).
    #[props(default = 1)]
    pub default_page: usize,
    /// Total page count hint (default `1`).
    #[props(default = 1)]
    pub total_pages: usize,
    /// Initial zoom factor (default `1.0`).
    #[props(default = 1.0)]
    pub default_zoom: f32,
    /// Initial sidebar state (default `false`).
    #[props(default = false)]
    pub default_sidebar_open: bool,
    /// Accessible label for the viewer region.
    #[props(default = "PDF document viewer".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Viewer children.
    pub children: Element,
}

/// Root headless PDF viewer container providing [`PdfViewerContext`].
#[component]
pub fn Root(props: RootProps) -> Element {
    let total = props.total_pages.max(1);
    let src = use_signal(|| props.src.clone());
    let page = use_signal(|| props.default_page.clamp(1, total));
    let total_pages = use_signal(|| total);
    let zoom = use_signal(|| props.default_zoom.clamp(0.5, 3.0));
    let fit_mode = use_signal(|| PdfFitMode::FitWidth);
    let rotation = use_signal(|| 0u16);
    let view_mode = use_signal(|| PdfViewMode::Continuous);
    let sidebar_open = use_signal(|| props.default_sidebar_open);
    let search_query = use_signal(String::new);

    let ctx = use_context_provider(|| PdfViewerContext {
        src,
        page,
        total_pages,
        zoom,
        fit_mode,
        rotation,
        view_mode,
        sidebar_open,
        search_query,
    });

    rsx! {
        div {
            role: "region",
            aria_label: props.aria_label,
            "data-slot": "pdf-viewer",
            "data-view-mode": (ctx.view_mode)().as_str(),
            "data-fit-mode": (ctx.fit_mode)().as_str(),
            "data-sidebar-open": if (ctx.sidebar_open)() { "true" } else { "false" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for headless PDF toolbar triggers.
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button children.
    pub children: Element,
}

/// Headless previous-page button.
#[component]
pub fn PrevPageTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    let disabled = (ctx.page)() <= 1;
    rsx! {
        button {
            r#type: "button",
            disabled,
            aria_label: "Previous page",
            "data-slot": "pdf-prev-page",
            onclick: move |_| ctx.prev_page(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless next-page button.
#[component]
pub fn NextPageTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    let disabled = (ctx.page)() >= (ctx.total_pages)();
    rsx! {
        button {
            r#type: "button",
            disabled,
            aria_label: "Next page",
            "data-slot": "pdf-next-page",
            onclick: move |_| ctx.next_page(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless zoom-in button.
#[component]
pub fn ZoomInTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Zoom in",
            "data-slot": "pdf-zoom-in",
            onclick: move |_| ctx.zoom_in(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless zoom-out button.
#[component]
pub fn ZoomOutTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Zoom out",
            "data-slot": "pdf-zoom-out",
            onclick: move |_| ctx.zoom_out(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless rotate-clockwise button.
#[component]
pub fn RotateTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Rotate clockwise",
            "data-slot": "pdf-rotate",
            onclick: move |_| ctx.rotate_cw(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless sidebar toggle button.
#[component]
pub fn SidebarToggle(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    let open = (ctx.sidebar_open)();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Toggle page thumbnails",
            aria_pressed: if open { "true" } else { "false" },
            "data-slot": "pdf-sidebar-toggle",
            onclick: move |_| ctx.toggle_sidebar(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Accessible title for the embedded PDF frame.
    #[props(default = "PDF Document".to_string())]
    pub title: String,
    /// Additional HTML attributes applied to the iframe.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Headless PDF iframe viewport synced to `page`, `zoom`, and `rotation`.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let ctx = use_pdf_viewer();
    let url = format!(
        "{}#page={}&zoom={}",
        (ctx.src)(),
        (ctx.page)(),
        ctx.zoom_percent()
    );
    let rot = (ctx.rotation)();

    rsx! {
        iframe {
            src: url,
            title: props.title,
            "data-slot": "pdf-viewport",
            "data-rotation": "{rot}",
            ..props.attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_viewer_primitives_render_via_ssr() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Root {
                    src: "https://example.com/spec.pdf".to_string(),
                    total_pages: 12,
                    default_page: 2,
                    PrevPageTrigger { "Prev" }
                    NextPageTrigger { "Next" }
                    ZoomInTrigger { "+" }
                    ZoomOutTrigger { "-" }
                    RotateTrigger { "Rot" }
                    SidebarToggle { "Pages" }
                    Viewport {}
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-slot="pdf-viewer""#));
        assert!(html.contains("https://example.com/spec.pdf#page=2"));
    }
}
