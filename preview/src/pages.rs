use crate::components::{
    self,
    tabs::{TabContent, TabList, TabTrigger, Tabs, TabsVariant},
};
use crate::dashboard;
use crate::layout::{CopyButton, CopyCommandButton, DocsSidebar, Navbar};
use crate::shell;
use crate::showcase::{MasonryCard, BLOCKS};
use crate::{ComponentDemoData, ComponentType, ComponentVariantDemoData, HighlightedCode, Route};
use dioxus::prelude::*;
use dioxus_code::{advanced::HighlightedSource, Code, CodeTheme, Theme};
use dioxus_icons::lucide::{
    ArrowRight, ChartColumn, Check, Copy, ExternalLink, LayoutPanelLeft, Mail, Maximize2,
    MessageSquare, Minimize2, RotateCcw, Table,
};

#[component]
pub(crate) fn Home(iframe: Option<bool>, dark_mode: Option<bool>) -> Element {
    let _ = (iframe, dark_mode);
    let shell = shell::use_shell_state();
    let total_count = components::DEMOS.len();
    let layout_class = if (shell.compact_sidebar)() {
        "dx-docs-layout dx-docs-layout-compact"
    } else {
        "dx-docs-layout"
    };

    rsx! {
        div { class: "{layout_class}",
            DocsSidebar { active_component: None, catalog_active: false }
            main { class: "dx-docs-page",
                header { id: "hero", class: "dx-docs-page-header",
                    p { class: "dx-docs-eyebrow", "Docs / Introduction" }
                    h1 { "Build modern interfaces with Dioxus Ui" }
                    p {
                        "Accessible, zero-eval, compound UI components for Dioxus 0.8. Browse {total_count} production components visually, customize themes live, and copy only what your app needs."
                    }
                    div { class: "dx-intro-cta-row",
                        Link { to: Route::catalog(), class: "dx-intro-cta-primary",
                            "Explore {total_count} components"
                            ArrowRight { size: "15", stroke_width: "1.9" }
                        }
                        div { class: "dx-component-inline-command",
                            code { "dx components list" }
                            CopyCommandButton { command: "dx components list".to_string() }
                        }
                    }
                }
                section { id: "how-it-works", class: "dx-docs-section",
                    h2 { "Two clean layers" }
                    div { class: "dx-intro-grid",
                        div { class: "dx-intro-card",
                            h3 { "Headless Primitives" }
                            p {
                                "dioxus-primitives provides unstyled WAI-ARIA behavior, keyboard navigation, and reactive signals with zero document::eval calls."
                            }
                        }
                        div { class: "dx-intro-card",
                            h3 { "Styled Components" }
                            p {
                                "dioxus-components adds theme-ready CSS and copy-paste wrappers via dx components add so you own every line of styling."
                            }
                        }
                    }
                }
                section { id: "showcase", class: "dx-docs-section",
                    h2 { "Interactive showcase" }
                    p {
                        "Live UI blocks composed directly from Dioxus Ui primitives. Test keyboard navigation, sliders, and theme presets right here."
                    }
                    div { class: "dx-widget-masonry",
                        for entry in BLOCKS {
                            MasonryCard { component: entry.component, popout: entry.popout }
                        }
                    }
                }
            }
            shell::DocsRightPanel { mode: shell::RightPanelMode::Docs }
        }
    }
}

#[component]
pub(crate) fn Catalog(dark_mode: Option<bool>) -> Element {
    let _ = dark_mode;
    rsx! {
        shell::CatalogPage {}
    }
}

#[component]
pub(crate) fn Docs(dark_mode: Option<bool>) -> Element {
    let _ = dark_mode;
    let shell = shell::use_shell_state();
    let layout_class = if (shell.compact_sidebar)() {
        "dx-docs-layout dx-docs-layout-compact"
    } else {
        "dx-docs-layout"
    };

    rsx! {
        div { class: "{layout_class}",
            DocsSidebar { active_component: None, catalog_active: false }
            main { class: "dx-docs-page dx-docs-prose",
                header { class: "dx-docs-page-header",
                    p { class: "dx-docs-eyebrow", "Docs" }
                    h1 { "Build with Dioxus Ui" }
                    p {
                        "Dioxus Ui is a collection of styled, accessible, zero-eval Dioxus components designed to be copied into your app. Use the CLI when you want the fastest path, or copy the source when you want complete ownership."
                    }
                }
                section { id: "how-it-works", class: "dx-docs-section",
                    h2 { "How it works" }
                    p {
                        "dioxus-ui is not yet on crates.io. For now, components ship from this Git repository — you point your app at the primitives library here, then pull individual styled components into your source tree with the Dioxus CLI."
                    }
                    p {
                        "Start by adding the underlying primitives library to your app's "
                        code { "Cargo.toml" }
                        " from the Git path:"
                    }
                    pre {
                        code { r#"dioxus-primitives = {{ git = "https://github.com/iamAhsanMalik/dioxus-ui" }}"# }
                    }
                    p {
                        "The styled components live in this same repository as a registry. The "
                        code { "dx components" }
                        " subcommand of the Dioxus CLI is what reads from it. To see everything that's available:"
                    }
                    div { class: "dx-docs-command",
                        code { "dx components list" }
                        CopyCommandButton { command: "dx components list".to_string() }
                    }
                    p {
                        "Then add a specific component to your app — swap "
                        code { "button" }
                        " for any name from the list:"
                    }
                    div { class: "dx-docs-command",
                        code { "dx components add button" }
                        CopyCommandButton { command: "dx components add button".to_string() }
                    }
                    p {
                        "Each "
                        code { "dx components add" }
                        " copies the component's Rust source and its stylesheet directly into your project. Once it's in your tree, the code is yours: keep the included CSS as-is, replace the class names with Tailwind utilities, or rewrite the styles from scratch. There is no runtime dependency on this registry after the copy."
                    }
                }
                section { id: "add-a-component", class: "dx-docs-section",
                    h2 { "Add a component" }
                    p { "Run the add command from your Dioxus app. Swap the final name for any component in the sidebar." }
                    div { class: "dx-docs-command",
                        code { "dx components add button" }
                        CopyCommandButton { command: "dx components add button".to_string() }
                    }
                    p { class: "dx-docs-muted",
                        "If you do not have the Dioxus CLI yet, install it once with cargo install dioxus-cli."
                    }
                }
                section { id: "recommended-workflow", class: "dx-docs-section",
                    h2 { "Recommended workflow" }
                    ol {
                        li { "Pick a component from the sidebar or catalog." }
                        li { "Preview the default example and variants." }
                        li { "Run the CLI command shown on the component page." }
                        li { "Customize the generated Rust and CSS to fit your app." }
                    }
                }
            }
            shell::DocsRightPanel { mode: shell::RightPanelMode::Docs }
        }
    }
}

struct DemoEntry {
    tag: &'static str,
    title: &'static str,
    description: &'static str,
    route: fn() -> Route,
    thumb: fn() -> Element,
}

fn email_client_thumb() -> Element {
    rsx! {
        Mail { size: "56", stroke_width: "1.4" }
    }
}

fn analytics_charts_thumb() -> Element {
    rsx! {
        ChartColumn { size: "56", stroke_width: "1.4" }
    }
}

fn data_grid_thumb() -> Element {
    rsx! {
        Table { size: "56", stroke_width: "1.4" }
    }
}

fn ai_chat_thumb() -> Element {
    rsx! {
        MessageSquare { size: "56", stroke_width: "1.4" }
    }
}

fn dock_workspace_thumb() -> Element {
    rsx! {
        LayoutPanelLeft { size: "56", stroke_width: "1.4" }
    }
}

fn world_map_thumb() -> Element {
    rsx! {
        div { class: "flex h-full w-full items-center justify-center rounded-lg border border-border bg-surface-subtle p-3",
            svg {
                view_box: "0 0 180 96",
                class: "h-full w-full",
                circle {
                    cx: "90",
                    cy: "48",
                    r: "36",
                    fill: "var(--dx-accent-soft)",
                    stroke: "var(--dx-accent)",
                    stroke_width: "1.4",
                }
                ellipse {
                    cx: "90",
                    cy: "48",
                    rx: "18",
                    ry: "36",
                    fill: "none",
                    stroke: "var(--dx-accent)",
                    stroke_width: "0.9",
                    stroke_opacity: "0.45",
                }
                line {
                    x1: "54",
                    y1: "48",
                    x2: "126",
                    y2: "48",
                    stroke: "var(--dx-accent)",
                    stroke_width: "0.9",
                    stroke_opacity: "0.45",
                }
                path {
                    d: "M 64 56 Q 90 22 118 40",
                    fill: "none",
                    stroke: "var(--dx-accent)",
                    stroke_width: "2.2",
                    stroke_dasharray: "4 3",
                    stroke_linecap: "round",
                }
                circle { cx: "64", cy: "56", r: "3.5", fill: "var(--dx-accent)" }
                circle { cx: "118", cy: "40", r: "3.5", fill: "var(--dx-accent)" }
            }
        }
    }
}

const DEMO_ENTRIES: &[DemoEntry] = &[
    DemoEntry {
        tag: "Dashboard",
        title: "Email client",
        description:
            "Multi-pane mail app composed from the sidebar, item list, reading pane, and compose modal.",
        route: || Route::EmailClientDashboard {
            dark_mode: Route::in_dark_mode(),
        },
        thumb: email_client_thumb,
    },
    DemoEntry {
        tag: "Data Visualization",
        title: "Analytics & Charts",
        description:
            "Interactive SVG/Canvas line, area, bar, and donut charts with tooltips, legends, and theme presets.",
        route: || Route::component("chart"),
        thumb: analytics_charts_thumb,
    },
    DemoEntry {
        tag: "Enterprise Data",
        title: "Data Grid & Filtering",
        description:
            "High-density data grid with sorting, live search, row selection, aggregations, and CSV export.",
        route: || Route::component("data_grid"),
        thumb: data_grid_thumb,
    },
    DemoEntry {
        tag: "AI & Messaging",
        title: "AI Chat Stream",
        description:
            "Accessible log viewport with auto-scroll, unread indicators, message bubbles, and action toolbars.",
        route: || Route::component("message_scroller"),
        thumb: ai_chat_thumb,
    },
    DemoEntry {
        tag: "Workspace",
        title: "Pro IDE Dock Layout",
        description:
            "Multi-pane tabbed workspace with resizable panels, pane switching, and layout serialization.",
        route: || Route::component("dock"),
        thumb: dock_workspace_thumb,
    },
    DemoEntry {
        tag: "Logistics & Geo",
        title: "Global Freight & World Map",
        description:
            "Flat & 3D Globe shipment distance calculator with SVG/Canvas renderers, zoom country labels, and choropleth analytics.",
        route: || Route::component("world_map"),
        thumb: world_map_thumb,
    },
];

#[component]
pub(crate) fn Demos(dark_mode: Option<bool>) -> Element {
    let _ = dark_mode;
    let shell = shell::use_shell_state();
    let layout_class = if (shell.compact_sidebar)() {
        "dx-docs-layout dx-docs-layout-compact"
    } else {
        "dx-docs-layout"
    };

    rsx! {
        div { class: "{layout_class}",
            DocsSidebar { active_component: None, catalog_active: false }
            main { class: "dx-docs-page",
                header { class: "dx-docs-page-header",
                    p { class: "dx-docs-eyebrow", "Demos" }
                    h1 { "Demo apps" }
                    p {
                        "End-to-end app demos assembled from Dioxus Ui primitives. Open one to explore the layout and try it live."
                    }
                }
                section { class: "dx-docs-section",
                    ul { class: "dx-demos-grid",
                        for entry in DEMO_ENTRIES {
                            li { class: "dx-demos-item",
                                Link {
                                    to: (entry.route)(),
                                    class: "dx-demos-card",
                                    div { class: "dx-demos-card-thumb", {(entry.thumb)()} }
                                    div { class: "dx-demos-card-meta",
                                        span { class: "dx-demos-card-tag", "{entry.tag}" }
                                        h2 { class: "dx-demos-card-title", "{entry.title}" }
                                        p { class: "dx-demos-card-description", "{entry.description}" }
                                        span { class: "dx-demos-card-cta",
                                            "Open demo"
                                            ArrowRight { size: "16", stroke_width: "1.6" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            shell::DocsRightPanel { mode: shell::RightPanelMode::Catalog }
        }
    }
}

#[component]
pub(crate) fn ComponentDemo(
    iframe: Option<bool>,
    dark_mode: Option<bool>,
    name: String,
) -> Element {
    let _ = (iframe, dark_mode);
    let route = router().current::<Route>();
    tracing::info!("route: {route}");
    if name.trim().is_empty() {
        return rsx! {
            main { class: "dx-component-demo-not-found", aria_busy: "true",
                p { "Loading component..." }
            }
        };
    }
    let Some(demo) = components::DEMOS
        .iter()
        .find(|demo| demo.name == name)
        .cloned()
    else {
        return rsx! {
            main { class: "dx-component-demo-not-found",
                h1 { "Component not found" }
                p { "The requested component does not exist." }
            }
        };
    };
    rsx! {
        ComponentHighlight { key: "{demo.name}", demo }
    }
}

#[component]
fn ComponentHighlight(demo: ComponentDemoData) -> Element {
    let ComponentDemoData {
        name: raw_name,
        r#type,
        docs,
        docs_md,
        description,
        variants,
        component,
        style,
    } = demo;
    let name = raw_name.replace('_', " ");
    let [main, variants @ ..] = variants else {
        unreachable!("Expected at least one variant for component: {}", name);
    };

    let shell = shell::use_shell_state();
    let layout_class = if (shell.compact_sidebar)() {
        "dx-docs-layout dx-docs-layout-compact"
    } else {
        "dx-docs-layout"
    };

    rsx! {
        div { class: "{layout_class}",
            DocsSidebar { active_component: Some(raw_name), catalog_active: false }
            main { class: "dx-component-page",
                header { class: "dx-component-page-header",
                    p { class: "dx-docs-eyebrow", "Component" }
                    div { class: "dx-component-page-title-row",
                        h1 { "{name}" }
                        div { class: "dx-component-header-actions",
                            ComponentInstallCommand { name: raw_name }
                            CopyMarkdownButton { markdown: docs_md }
                        }
                    }
                    p { "{description}" }
                }
                section { id: "component-preview", class: "dx-component-section",
                    match r#type {
                        ComponentType::Normal => rsx! {
                            ComponentVariantHighlight {
                                variant: main.clone(),
                                main_variant: true,
                                component_name: None,
                                window_title: Some(name.clone()),
                            }
                        },
                        ComponentType::Block => rsx! {
                            BlockComponentVariantHighlight { variant: main.clone(), main_variant: true, component_name: raw_name, show_install: false }
                        },
                    }
                }
                section { id: "installation", class: "dx-component-section",
                    div { class: "dx-component-section-heading",
                        h2 { "Installation" }
                        p { "Use the CLI command for the common path, or copy the component files manually." }
                    }
                    details { class: "dx-component-manual-install dx-component-manual-install-code",
                        summary { "Manual installation files" }
                        ManualComponentInstallation { component, style }
                    }
                }
                section { id: "usage-notes", class: "dx-component-section dx-docs-prose",
                    div { class: "dx-component-section-heading",
                        h2 { "Usage notes" }
                    }
                    div { class: "dx-component-description",
                        div { dangerous_inner_html: docs }
                    }
                }
                if !variants.is_empty() {
                    section { id: "variants", class: "dx-component-section",
                        div { class: "dx-component-section-heading",
                            h2 { "Variants" }
                            p { "Alternative examples for common configurations." }
                        }
                        for variant in variants {
                            div { class: "dx-component-variant",
                                match r#type {
                                    ComponentType::Normal => rsx! {
                                        ComponentVariantHighlight {
                                            variant: variant.clone(),
                                            main_variant: false,
                                            component_name: None,
                                            window_title: None,
                                        }
                                    },
                                    ComponentType::Block => rsx! {
                                        BlockComponentVariantHighlight { variant: variant.clone(), main_variant: false, component_name: raw_name, show_install: false }
                                    },
                                }
                            }
                        }
                    }
                }
                shell::ComponentPager { current_name: raw_name }
            }
            shell::DocsRightPanel {
                mode: shell::RightPanelMode::Component {
                    name: raw_name,
                    has_variants: !variants.is_empty(),
                    docs_html: docs,
                },
            }
        }
    }
}

#[component]
pub(crate) fn ComponentInstallCommand(name: &'static str) -> Element {
    let command = format!("dx components add {name}");

    rsx! {
        div { class: "dx-component-inline-command",
            code { "{command}" }
            CopyCommandButton { command: command.clone() }
        }
    }
}

#[component]
fn CopyMarkdownButton(markdown: &'static str) -> Element {
    let mut copied = use_signal(|| false);

    rsx! {
        button {
            class: "dx-copy-md-btn",
            r#type: "button",
            title: "Copy component Markdown docs for LLMs",
            "data-copied": copied,
            "data-copy-text": "{markdown}",
            "onclick": "navigator.clipboard.writeText(this.dataset.copyText);",
            onclick: move |_| copied.set(true),
            if copied() {
                Check { size: "14px" }
                span { "Copied MD" }
            } else {
                Copy { size: "14px" }
                span { "Copy MD" }
            }
        }
    }
}

#[component]
fn ManualComponentInstallation(component: HighlightedCode, style: HighlightedCode) -> Element {
    rsx! {
        div { class: "dx-component-manual-copy",
            p { class: "dx-docs-muted",
                "Copy the component source and CSS into your app. Import the shared theme CSS once near your app root."
            }
        }
        div { class: "dx-component-manual-code",
            ComponentCode {
                rs_highlighted: component,
                css_highlighted: style,
                component_type: ComponentType::Normal,
            }
        }
    }
}

fn title_case_slug(raw: &str) -> String {
    raw.split(['_', ' ', '-'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
fn ComponentVariantHighlight(
    variant: ComponentVariantDemoData,
    main_variant: bool,
    component_name: Option<&'static str>,
    window_title: Option<String>,
) -> Element {
    let ComponentVariantDemoData {
        name,
        rs_highlighted: highlighted,
        css_highlighted: _,
        component: Comp,
    } = variant;
    let mut active_tab = use_signal(|| "Demo".to_string());
    let mut fullscreen = use_signal(|| false);
    let mut reset_key = use_signal(|| 0u32);
    let chrome_label = match window_title {
        Some(title) => format!("{} — Dioxus Ui", title_case_slug(&title)),
        None => format!("{} — Dioxus Ui", title_case_slug(name)),
    };
    let wrapper_class = if fullscreen() {
        "dx-preview-shell dx-preview-fullscreen"
    } else {
        "dx-preview-shell"
    };

    rsx! {
        if !main_variant {
            h3 { class: "dx-component-variant-title", "{name}" }
        }
        div {
            class: "{wrapper_class}",
            onkeydown: move |evt: KeyboardEvent| {
                if fullscreen() && evt.key() == Key::Named(NamedKey::Escape) {
                    fullscreen.set(false);
                }
            },
            Tabs {
                value: active_tab(),
                on_value_change: move |v: String| active_tab.set(v),
                default_value: "Demo",
                border_bottom_left_radius: "0.5rem",
                border_bottom_right_radius: "0.5rem",
                horizontal: true,
                width: "100%",
                variant: TabsVariant::Ghost,
                div { class: "dx-window-frame",
                    div { class: "dx-window-chrome",
                        div { class: "dx-window-chrome-left",
                            div { class: "dx-window-dots", aria_hidden: "true",
                                span { class: "dx-window-dot dx-window-dot-red" }
                                span { class: "dx-window-dot dx-window-dot-amber" }
                                span { class: "dx-window-dot dx-window-dot-green" }
                            }
                            TabList {
                                TabTrigger { value: "Demo", index: 0usize, "DEMO" }
                                TabTrigger { value: "Code", index: 1usize, "CODE" }
                            }
                        }
                        span { class: "dx-window-title", "{chrome_label}" }
                        div { class: "dx-window-chrome-actions",
                            if active_tab() == "Demo" {
                                button {
                                    class: "dx-window-action-btn",
                                    r#type: "button",
                                    title: "Reset demo state",
                                    aria_label: "Reset demo",
                                    onclick: move |_| reset_key += 1,
                                    RotateCcw { size: "13" }
                                }
                            }
                            button {
                                class: "dx-window-zoom-btn",
                                r#type: "button",
                                title: if fullscreen() { "Exit fullscreen (Esc)" } else { "Expand preview fullscreen" },
                                aria_label: if fullscreen() { "Exit fullscreen" } else { "Fullscreen preview" },
                                onclick: move |_| fullscreen.toggle(),
                                if fullscreen() {
                                    Minimize2 { size: "13" }
                                } else {
                                    Maximize2 { size: "13" }
                                }
                            }
                        }
                    }
                    div {
                        class: "dx-preview-body",
                        width: "100%",
                        height: "100%",
                        display: "flex",
                        flex_direction: "column",
                        justify_content: "center",
                        align_items: "center",
                        TabContent {
                            index: 0usize,
                            class: "dx-component-preview-frame dx-window-tab-panel",
                            id: if main_variant { Some("component-preview-frame".to_string()) } else { None },
                            value: "Demo",
                            width: "100%",
                            position: "relative",
                            div { class: "dx-window-canvas",
                                div { key: "{reset_key()}", class: "dx-stage-inner",
                                    Comp {}
                                }
                            }
                        }
                        TabContent {
                            index: 1usize,
                            class: "dx-component-preview-frame dx-window-tab-panel",
                            value: "Code",
                            width: "100%",
                            position: "relative",
                            CodeBlock { source: highlighted }
                        }
                    }
                }
                if let Some(component_name) = component_name {
                    div { class: "dx-preview-install-footer",
                        ComponentInstallCommand { name: component_name }
                    }
                }
            }
        }
    }
}

#[component]
fn BlockComponentVariantHighlight(
    component_name: &'static str,
    variant: ComponentVariantDemoData,
    main_variant: bool,
    show_install: bool,
) -> Element {
    let ComponentVariantDemoData {
        name,
        rs_highlighted: highlighted,
        css_highlighted,
        component: _,
    } = variant;
    let mut viewport = use_signal(|| "desktop");
    let mut active_tab = use_signal(|| "Demo".to_string());
    let mut fullscreen = use_signal(|| false);
    let mut reset_key = use_signal(|| 0u32);

    let route = Route::ComponentBlockDemo {
        name: component_name.to_string(),
        variant: Some(name.to_string()),
        dark_mode: Route::in_dark_mode(),
    };
    let route_path = route.to_string();
    let iframe_src = match router().prefix() {
        Some(prefix) => format!("{prefix}{route_path}"),
        None => route_path,
    };

    let stage_class = match viewport() {
        "tablet" => "dx-block-stage dx-stage-tablet",
        "mobile" => "dx-block-stage dx-stage-mobile",
        _ => "dx-block-stage",
    };
    let chrome_label = if main_variant {
        format!("{} — Dioxus Ui", title_case_slug(component_name))
    } else {
        format!(
            "{} ({}) — Dioxus Ui",
            title_case_slug(component_name),
            title_case_slug(name)
        )
    };
    let wrapper_class = if fullscreen() {
        "dx-preview-shell dx-preview-fullscreen"
    } else {
        "dx-preview-shell"
    };

    rsx! {
        if !main_variant {
            h3 { class: "dx-component-variant-title", "{name}" }
        }
        div {
            class: "{wrapper_class}",
            onkeydown: move |evt: KeyboardEvent| {
                if fullscreen() && evt.key() == Key::Named(NamedKey::Escape) {
                    fullscreen.set(false);
                }
            },
            Tabs {
                value: active_tab(),
                on_value_change: move |v: String| active_tab.set(v),
                default_value: "Demo",
                border_bottom_left_radius: "0.5rem",
                border_bottom_right_radius: "0.5rem",
                horizontal: true,
                width: "100%",
                variant: TabsVariant::Ghost,
                div { class: "dx-window-frame",
                    div { class: "dx-window-chrome",
                        div { class: "dx-window-chrome-left",
                            div { class: "dx-window-dots", aria_hidden: "true",
                                span { class: "dx-window-dot dx-window-dot-red" }
                                span { class: "dx-window-dot dx-window-dot-amber" }
                                span { class: "dx-window-dot dx-window-dot-green" }
                            }
                            TabList {
                                TabTrigger { value: "Demo", index: 0usize, "DEMO" }
                                TabTrigger { value: "Code", index: 1usize, "CODE" }
                            }
                        }
                        span { class: "dx-window-title", "{chrome_label}" }
                        div { class: "dx-window-chrome-actions",
                            if active_tab() == "Demo" {
                                div {
                                    class: "dx-viewport-switcher",
                                    role: "group",
                                    aria_label: "Preview viewport width",
                                    button {
                                        class: if viewport() == "desktop" { "dx-viewport-btn dx-viewport-btn-active" } else { "dx-viewport-btn" },
                                        r#type: "button",
                                        onclick: move |_| viewport.set("desktop"),
                                        "Desktop"
                                    }
                                    button {
                                        class: if viewport() == "tablet" { "dx-viewport-btn dx-viewport-btn-active" } else { "dx-viewport-btn" },
                                        r#type: "button",
                                        onclick: move |_| viewport.set("tablet"),
                                        "Tablet"
                                    }
                                    button {
                                        class: if viewport() == "mobile" { "dx-viewport-btn dx-viewport-btn-active" } else { "dx-viewport-btn" },
                                        r#type: "button",
                                        onclick: move |_| viewport.set("mobile"),
                                        "Mobile"
                                    }
                                }
                                button {
                                    class: "dx-window-action-btn",
                                    r#type: "button",
                                    title: "Reset demo state",
                                    aria_label: "Reset demo",
                                    onclick: move |_| reset_key += 1,
                                    RotateCcw { size: "13" }
                                }
                                Link {
                                    class: "dx-window-action-btn",
                                    to: route.clone(),
                                    new_tab: true,
                                    title: "Open preview in new tab",
                                    aria_label: "Open preview in new tab",
                                    ExternalLink { size: "13" }
                                }
                            }
                            button {
                                class: "dx-window-zoom-btn",
                                r#type: "button",
                                title: if fullscreen() { "Exit fullscreen (Esc)" } else { "Expand preview fullscreen" },
                                aria_label: if fullscreen() { "Exit fullscreen" } else { "Fullscreen preview" },
                                onclick: move |_| fullscreen.toggle(),
                                if fullscreen() {
                                    Minimize2 { size: "13" }
                                } else {
                                    Maximize2 { size: "13" }
                                }
                            }
                        }
                    }
                    div {
                        class: "dx-preview-body",
                        width: "100%",
                        height: "100%",
                        display: "flex",
                        flex_direction: "column",
                        justify_content: "center",
                        align_items: "center",
                        TabContent {
                            index: 0usize,
                            class: "dx-component-preview-frame dx-window-tab-panel dx-component-preview-frame-block",
                            id: if main_variant { Some("component-preview-frame".to_string()) } else { None },
                            value: "Demo",
                            width: "100%",
                            position: "relative",
                            div { class: "dx-block-canvas",
                                div { key: "{reset_key()}", class: "{stage_class}",
                                    iframe {
                                        class: "dx-component-block-iframe",
                                        src: "{iframe_src}",
                                        title: "{component_name} - {name} preview",
                                    }
                                }
                            }
                        }
                        TabContent {
                            index: 1usize,
                            class: "dx-component-preview-frame dx-window-tab-panel",
                            value: "Code",
                            width: "100%",
                            position: "relative",
                            if let Some(css_highlighted) = css_highlighted {
                                ComponentCode {
                                    rs_highlighted: highlighted,
                                    css_highlighted,
                                    component_type: ComponentType::Block,
                                }
                            } else {
                                CodeBlock { source: highlighted }
                            }
                        }
                    }
                }
                if show_install {
                    div { class: "dx-preview-install-footer",
                        ComponentInstallCommand { name: component_name }
                    }
                }
            }
        }
    }
}

#[component]
fn ComponentCode(
    rs_highlighted: HighlightedCode,
    css_highlighted: HighlightedCode,
    #[props(default = ComponentType::Normal)] component_type: ComponentType,
) -> Element {
    rsx! {
        Tabs {
            default_value: "main.rs",
            border_bottom_left_radius: "0.5rem",
            border_bottom_right_radius: "0.5rem",
            horizontal: true,
            width: "100%",
            TabList {
                TabTrigger { value: "main.rs", index: 0usize, "main.rs" }
                TabTrigger { value: "style.css", index: 1usize, "style.css" }
                if component_type != ComponentType::Block {
                    TabTrigger { value: "dx-components-theme.css", index: 2usize, "dx-components-theme.css" }
                }
            }
            div {
                width: "100%",
                height: "100%",
                display: "flex",
                flex_direction: "column",
                justify_content: "center",
                align_items: "center",
                TabContent {
                    index: 0usize,
                    padding: 0,
                    value: "main.rs",
                    width: "100%",
                    position: "relative",
                    CodeBlock { source: rs_highlighted }
                }
                TabContent {
                    index: 1usize,
                    padding: 0,
                    value: "style.css",
                    width: "100%",
                    position: "relative",
                    CodeBlock { source: css_highlighted }
                }
                if component_type != ComponentType::Block {
                    TabContent {
                        index: 2usize,
                        padding: 0,
                        value: "dx-components-theme.css",
                        width: "100%",
                        position: "relative",
                        CodeBlock { source: THEME_CSS }
                    }
                }
            }
        }
    }
}

#[component]
fn CodeBlock(source: HighlightedCode) -> Element {
    rsx! {
        div {
            class: "dx-code-block",
            tabindex: "0",
            PreviewCode { source: source.source }
        }
        CopyButton { position: "absolute", top: "0.5em", right: "0.5em" }
    }
}

#[component]
fn PreviewCode(source: HighlightedSource) -> Element {
    rsx! {
        div {
            class: "dx-preview-code-theme",
            tabindex: "0",
            Code {
                src: source,
                theme: CodeTheme::system(Theme::GITHUB_LIGHT, Theme::GITHUB_DARK),
            }
        }
    }
}

#[component]
pub(crate) fn EmailClientDashboard(dark_mode: Option<bool>) -> Element {
    let _ = dark_mode;
    use_context_provider(shell::ShellState::new);
    rsx! {
        div { class: "dx-demo-shell",
            Navbar {}
            div { class: "dx-demo-viewport",
                dashboard::views::email_client::EmailClient {}
            }
        }
    }
}

#[component]
pub(crate) fn ComponentBlockDemo(
    name: String,
    variant: Option<String>,
    dark_mode: Option<bool>,
) -> Element {
    let _ = dark_mode;
    let Some(demo) = components::DEMOS
        .iter()
        .find(|demo| demo.name == name)
        .cloned()
    else {
        return rsx! {
            div { class: "dx-component-demo-not-found",
                h1 { "Component not found" }
                p { "The requested component does not exist." }
            }
        };
    };

    let selected = variant
        .as_deref()
        .and_then(|v| demo.variants.iter().find(|var| var.name == v))
        .unwrap_or(&demo.variants[0]);
    let Comp = selected.component;

    rsx! {
        div { style: "min-height: 100vh;", Comp {} }
    }
}

const THEME_CSS: HighlightedCode = HighlightedCode {
    source: dioxus_code::code!("/../components/assets/dx-components-theme.css"),
};

const SKILL_MD_SOURCE: &str = include_str!("../../SKILL.md");

#[component]
pub fn Skill(dark_mode: Option<bool>) -> Element {
    let _ = dark_mode;
    let prefix = router().prefix().unwrap_or_default();
    let raw_skill_url = format!("{prefix}/SKILL.md");

    rsx! {
        div { class: "dx-docs-article",
            div { class: "dx-component-header",
                div { class: "dx-component-header-main",
                    h1 { class: "dx-component-title", "SKILL.md" }
                    p { class: "dx-component-lead",
                        "Coding-agent skill instructions for building with Dioxus Ui (compound API, theming, Blitz-safe CSS, and Playwright conventions)."
                    }
                }
                div { class: "dx-component-header-actions",
                    CopyMarkdownButton { markdown: SKILL_MD_SOURCE }
                    a {
                        href: "{raw_skill_url}",
                        download: "SKILL.md",
                        class: "dx-copy-md-btn",
                        "Download raw"
                    }
                }
            }
            pre {
                class: "overflow-x-auto rounded-xl border border-border bg-surface-subtle p-4 font-mono text-xs leading-relaxed text-foreground whitespace-pre-wrap",
                "{SKILL_MD_SOURCE}"
            }
        }
    }
}
