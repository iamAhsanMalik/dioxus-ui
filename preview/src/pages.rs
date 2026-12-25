use crate::components::{
    self,
    badge::{Badge, BadgeStyle, BadgeVariant},
    button::{Button, ButtonVariant},
    progress::Progress,
    switch::Switch,
    tabs::{TabContent, TabList, TabTrigger, Tabs, TabsVariant},
};
use crate::dashboard;
use crate::layout::{CopyButton, CopyCommandButton, Navbar};
use crate::shell;
use crate::showcase::{MasonryCard, BLOCKS};
use crate::{ComponentDemoData, ComponentType, ComponentVariantDemoData, HighlightedCode, Route};
use dioxus::prelude::*;
use dioxus_code::{advanced::HighlightedSource, Code, CodeTheme, Theme};
use dioxus_icons::lucide::{
    ArrowRight, ChartColumn, Check, Copy, ExternalLink, LayoutPanelLeft, Mail, Maximize2,
    MessageSquare, Minimize2, RotateCcw, Table,
};
use dx_docs_kit::browser;
use dx_docs_kit::prelude::{
    CodeTab, CodeTabs, CopyCommand, DocHeader, FeatureCard, LandingHero, MetricItem, MetricStrip,
    PreviewWindow, Step, Steps,
};

const CARGO_PRIMITIVES_SNIPPET: &str = r#"[dependencies]
dioxus = "0.8.0-alpha.4"
dioxus-primitives = { git = "https://github.com/iamAhsanMalik/dioxus-ui" }
dioxus-components = { git = "https://github.com/iamAhsanMalik/dioxus-ui" }"#;

const HERO_PREVIEW_CODE: &str = r#"use dioxus::prelude::*;
use dioxus_components::{
    badge::{Badge, BadgeStyle, BadgeVariant},
    button::Button,
    progress::Progress,
    switch::Switch,
};

#[component]
pub fn ReleaseReadinessCard() -> Element {
    let mut strict_a11y = use_signal(|| true);
    let mut blitz_safe = use_signal(|| true);
    let mut deployed = use_signal(|| 3u32);

    let score = match (strict_a11y(), blitz_safe()) {
        (true, true) => 100.0,
        (true, false) | (false, true) => 65.0,
        (false, false) => 30.0,
    };

    rsx! {
        div { class: "dx-hero-preview-card",
            div { class: "dx-hero-preview-header",
                strong { "Release Pipeline" }
                Badge { variant: BadgeVariant::Success, surface: BadgeStyle::Soft, "WCAG 2.2 AA" }
            }
            Progress { value: score, aria_label: "Readiness score" }
            div { class: "dx-hero-preview-row",
                span { "WAI-ARIA Focus Trap" }
                Switch {
                    checked: strict_a11y(),
                    aria_label: "Toggle WAI-ARIA focus trap",
                    on_checked_change: move |v| strict_a11y.set(v),
                }
            }
            div { class: "dx-hero-preview-row",
                span { "Zero document::eval (Blitz)" }
                Switch {
                    checked: blitz_safe(),
                    aria_label: "Toggle Blitz safety mode",
                    on_checked_change: move |v| blitz_safe.set(v),
                }
            }
            Button {
                onclick: move |_| deployed += 1,
                "Ship Build #{deployed}"
            }
        }
    }
}"#;

const QUICKSTART_TABS: &[CodeTab] = &[
    CodeTab {
        label: "CLI",
        code: r#"# List all 89 styled components in the registry
dx components list

# Copy compound components + CSS directly into your crate
dx components add button dialog data_grid tabs command"#,
    },
    CodeTab {
        label: "Cargo.toml",
        code: r#"[dependencies]
dioxus = "0.8.0-alpha.4"
dioxus-primitives = { git = "https://github.com/iamAhsanMalik/dioxus-ui" }
dioxus-components = { git = "https://github.com/iamAhsanMalik/dioxus-ui" }"#,
    },
    CodeTab {
        label: "dialog.rs",
        code: r#"use dioxus::prelude::*;
use dioxus_components::{
    button::Button,
    compound::Dialog,
};

#[component]
fn App() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        document::Link { rel: "stylesheet", href: dioxus_components::THEME }
        Button { onclick: move |_| open.set(true), "Open Dialog" }
        Dialog::Root {
            open: open(),
            on_open_change: move |v| open.set(v),
            Dialog::Content {
                Dialog::Title { "Welcome to Dioxus Ui" }
                Dialog::Description {
                    "Accessible, theme-aware components for Web, Desktop, and Blitz."
                }
            }
        }
    }
}"#,
    },
    CodeTab {
        label: "theming.css",
        code: r#"/* Toggle light/dark & accent presets on <html> */
html[data-theme="dark"][data-accent="ocean"] {
  --dx-accent: #5e6ad2;
  --dx-accent-fg: #ffffff;
  --dx-focus-ring: rgb(94 106 210 / 50%);
}"#,
    },
];

const THEMING_SNIPPET: &str = r#"// Import the shared theme stylesheet once near your App root:
document::Link { rel: "stylesheet", href: dioxus_components::THEME }

// Switch themes or accent palettes at runtime via HTML attributes:
// <html data-theme="dark" data-accent="ocean">
// Supported accents: "neutral" | "ocean" | "emerald" | "rose""#;

const LANDING_METRICS: &[MetricItem] = &[
    MetricItem {
        value: "89",
        label: "Styled Components",
        detail: Some("Compound API + CSS tokens"),
    },
    MetricItem {
        value: "78",
        label: "Headless Primitives",
        detail: Some("Unstyled WAI-ARIA behavior"),
    },
    MetricItem {
        value: "0",
        label: "document::eval",
        detail: Some("Pure Rust + Blitz compatible"),
    },
    MetricItem {
        value: "WCAG 2.2",
        label: "AA Accessible",
        detail: Some("Axe-core & keyboard tested"),
    },
];

#[component]
fn HeroInteractiveCard() -> Element {
    let mut strict_a11y = use_signal(|| true);
    let mut blitz_safe = use_signal(|| true);
    let mut deployed = use_signal(|| 3u32);

    let score = match (strict_a11y(), blitz_safe()) {
        (true, true) => 100.0,
        (true, false) | (false, true) => 65.0,
        (false, false) => 30.0,
    };

    rsx! {
        div { class: "dx-hero-preview-card", "data-dx-demo-boundary": "",
            div { class: "dx-hero-preview-header",
                div { class: "dx-hero-preview-title-group",
                    strong { class: "dx-hero-preview-title", "Release Pipeline" }
                    span { class: "dx-hero-preview-subtitle", "dioxus-ui · Dioxus 0.8" }
                }
                Badge {
                    variant: if score >= 99.0 { BadgeVariant::Success } else { BadgeVariant::Outline },
                    surface: BadgeStyle::Soft,
                    if score >= 99.0 { "WCAG 2.2 AA" } else { "Draft" }
                }
            }
            div { class: "dx-hero-preview-progress",
                div { class: "dx-hero-preview-progress-meta",
                    span { "Readiness score" }
                    strong { "{score:.0}%" }
                }
                Progress {
                    value: score,
                    aria_label: "Release readiness score",
                    style: "width: 100%;",
                }
            }
            div { class: "dx-hero-preview-row",
                label { r#for: "hero-switch-a11y", class: "dx-hero-preview-label",
                    "WAI-ARIA Focus Trap"
                }
                Switch {
                    id: "hero-switch-a11y",
                    checked: strict_a11y(),
                    aria_label: "Toggle WAI-ARIA focus trap",
                    on_checked_change: move |v| strict_a11y.set(v),
                }
            }
            div { class: "dx-hero-preview-row",
                label { r#for: "hero-switch-blitz", class: "dx-hero-preview-label",
                    "Zero document::eval (Blitz)"
                }
                Switch {
                    id: "hero-switch-blitz",
                    checked: blitz_safe(),
                    aria_label: "Toggle Blitz safety mode",
                    on_checked_change: move |v| blitz_safe.set(v),
                }
            }
            div { class: "dx-hero-preview-actions",
                Button {
                    variant: ButtonVariant::Primary,
                    onclick: move |_| deployed += 1,
                    "Ship Build #{deployed}"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        strict_a11y.set(true);
                        blitz_safe.set(true);
                        deployed.set(3);
                    },
                    "Reset"
                }
            }
        }
    }
}

#[component]
pub(crate) fn Home(iframe: Option<bool>, dark_mode: Option<bool>) -> Element {
    let _ = (iframe, dark_mode);
    let nav = navigator();
    let mut hero_reset_key = use_signal(|| 0_u32);

    rsx! {
        div { id: "hero",
            LandingHero {
                eyebrow: Some("Dioxus 0.8 · Zero document::eval · Compound API"),
                title: "Build modern interfaces with Dioxus Ui.",
                description: "89 styled compound components and 78 headless WAI-ARIA primitives for Dioxus 0.8. Browse visually, switch Light/Dark & accent themes live, and ship to Web, Desktop, Mobile, and Blitz.",
                command: Some("dx components list"),
                primary_label: "Explore 89 Components →",
                on_primary: move |_| {
                    let _ = nav.push(Route::catalog());
                },
                secondary_label: Some("Read the Docs"),
                on_secondary: move |_| {
                    let _ = nav.push(Route::docs());
                },
                preview: Some(rsx! {
                    PreviewWindow {
                        title: "release-card.rs",
                        code: HERO_PREVIEW_CODE,
                        viewport_controls: false,
                        on_reset: move |_| hero_reset_key += 1,
                        div { key: "hero-preview-{hero_reset_key}", class: "dx-hero-preview-stage",
                            HeroInteractiveCard {}
                        }
                    }
                }),
            }
        }

        MetricStrip { items: LANDING_METRICS }

        section { id: "how-it-works", class: "dx-doc-section",
            h2 { "Built for Production Dioxus 0.8 Apps" }
            p {
                "Use the unstyled WAI-ARIA primitives directly or copy styled, theme-ready compound components into your repository with one CLI command."
            }
            div { class: "kit-bento-grid",
                FeatureCard {
                    eyebrow: "Layer 1",
                    title: "78 Headless Primitives",
                    description: "dioxus-primitives provides unstyled WAI-ARIA behavior, roving tabindex, focus traps, and reactive signals with zero document::eval.",
                    on_click: move |_| {
                        let _ = nav.push(Route::docs());
                    },
                }
                FeatureCard {
                    eyebrow: "Layer 2",
                    title: "89 Styled Compound Components",
                    description: "Clean namespaced APIs (Dialog::Root, DataGrid::Root, Form::Root, Tabs::Root) copied into your tree via dx components add.",
                    on_click: move |_| {
                        let _ = nav.push(Route::catalog());
                    },
                }
                FeatureCard {
                    eyebrow: "Cross-Target",
                    title: "100% Blitz & SSR Safe",
                    description: "Zero document::eval, Stylelint-verified Blitz-safe CSS (no backdrop-filter or color-mix), and automatic SVG fallbacks.",
                    on_click: move |_| {
                        let _ = nav.push(Route::docs());
                    },
                }
                FeatureCard {
                    eyebrow: "Design Tokens",
                    title: "Live Light/Dark & Accent Presets",
                    description: "Switch Neutral, Ocean, Emerald, and Rose palettes instantly via data-theme and data-accent attributes with --dx-* CSS variables.",
                    on_click: move |_| {
                        let _ = nav.push(Route::catalog());
                    },
                }
                FeatureCard {
                    eyebrow: "Enterprise Ready",
                    title: "DataGrid, Charts, Dock & WorldMap",
                    description: "High-density data grids with CSV export, interactive charts, IDE dock workspaces, AI chat streams, and 177-country WorldMap.",
                    on_click: move |_| {
                        let _ = nav.push(Route::demos());
                    },
                }
                FeatureCard {
                    eyebrow: "AI Native",
                    title: "llms.txt, SKILL.md & Copy MD",
                    description: "Machine-readable llms.txt, llms-full.txt, and coding-agent SKILL.md plus one-click Markdown copy on every component page.",
                    on_click: move |_| {
                        let _ = nav.push(Route::Skill {
                            dark_mode: Route::in_dark_mode(),
                        });
                    },
                }
            }
        }

        section { id: "showcase", class: "dx-doc-section",
            h2 { "Interactive showcase" }
            p {
                "Live UI blocks composed directly from Dioxus Ui primitives. Test keyboard navigation, sliders, and theme presets right here."
            }
            div { class: "dx-widget-masonry", "data-dx-demo-boundary": "",
                for entry in BLOCKS {
                    MasonryCard { component: entry.component, popout: entry.popout }
                }
            }
        }

        section { id: "quickstart", class: "dx-doc-section",
            h2 { "Ship Accessible UI in 3 Steps" }
            p {
                "Start with the Dioxus CLI to copy styled components into your workspace, or depend on dioxus-primitives and dioxus-components directly."
            }
            div { class: "kit-quickstart-split",
                Steps {
                    Step { number: "1", title: "Add primitives or run the CLI",
                        p { "Point Cargo.toml at dioxus-primitives, or run dx components add <name> to scaffold styled source files." }
                    }
                    Step { number: "2", title: "Import the theme stylesheet once",
                        p { "Mount dioxus_components::THEME at your App root for instant Light/Dark and accent token support." }
                    }
                    Step { number: "3", title: "Compose compound primitives in RSX",
                        p { "Use Dialog::Root, DataGrid::Root, Tabs::Root, and 86 more accessible components with full ownership of every CSS rule." }
                    }
                }
                CodeTabs { tabs: QUICKSTART_TABS }
            }
        }
    }
}

#[component]
pub(crate) fn Catalog(dark_mode: Option<bool>) -> Element {
    let _ = dark_mode;
    let mut selected_category = use_signal(|| Option::<components::ComponentCategory>::None);
    let mut search_query = use_signal(String::new);

    let total_count = components::DEMOS.len();
    let query_lower = search_query().trim().to_lowercase();
    let has_query = !query_lower.is_empty();

    let filtered: Vec<&crate::ComponentDemoData> = components::DEMOS
        .iter()
        .filter(|demo| {
            let cat_ok = match selected_category() {
                Some(cat) => components::category_of(demo.name) == cat,
                None => true,
            };
            if !cat_ok {
                return false;
            }
            if query_lower.is_empty() {
                return true;
            }
            let display = demo.name.replace('_', " ");
            display.to_lowercase().contains(&query_lower)
                || demo.description.to_lowercase().contains(&query_lower)
        })
        .collect();

    rsx! {
        section { class: "dx-doc-section",
            DocHeader {
                eyebrow: "Docs / Catalog",
                badge: Some("Dioxus 0.8"),
                title: "Component Catalog",
                description: "Browse every Dioxus Ui component visually with preview thumbnails, category filters, and instant CLI install.",
            }
            div { class: "kit-showcase-wrap",
                div { class: "kit-showcase-controls",
                    div { class: "kit-showcase-search-wrap",
                        svg {
                            class: "kit-showcase-search-icon",
                            width: "14",
                            height: "14",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            "aria-hidden": "true",
                            circle { cx: "11", cy: "11", r: "8" }
                            line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                        }
                        input {
                            class: "kit-showcase-search dx-catalog-search",
                            r#type: "search",
                            placeholder: "Search catalog...",
                            aria_label: "Search component catalog",
                            value: "{search_query}",
                            oninput: move |e| search_query.set(e.value()),
                        }
                        if has_query {
                            button {
                                r#type: "button",
                                class: "kit-showcase-search-clear",
                                title: "Clear search",
                                aria_label: "Clear catalog search",
                                onclick: move |_| search_query.set(String::new()),
                                svg {
                                    width: "12",
                                    height: "12",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2.2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    line { x1: "18", y1: "6", x2: "6", y2: "18" }
                                    line { x1: "6", y1: "6", x2: "18", y2: "18" }
                                }
                            }
                        }
                    }
                    div { class: "kit-showcase-tabs", role: "tablist", aria_label: "Filter by category",
                        button {
                            class: if selected_category().is_none() {
                                "kit-showcase-tab kit-showcase-tab--active"
                            } else {
                                "kit-showcase-tab"
                            },
                            r#type: "button",
                            role: "tab",
                            aria_selected: selected_category().is_none(),
                            onclick: move |_| selected_category.set(None),
                            "All ({total_count})"
                        }
                        for cat in components::ComponentCategory::ALL.iter().copied() {
                            button {
                                key: "{cat.label()}",
                                class: if selected_category() == Some(cat) {
                                    "kit-showcase-tab kit-showcase-tab--active"
                                } else {
                                    "kit-showcase-tab"
                                },
                                r#type: "button",
                                role: "tab",
                                aria_selected: selected_category() == Some(cat),
                                onclick: move |_| selected_category.set(Some(cat)),
                                "{cat.label()}"
                            }
                        }
                    }
                }
                if filtered.is_empty() {
                    div { class: "kit-showcase-empty",
                        "No components match your current filter."
                    }
                } else {
                    div { class: "dx-catalog-grid",
                        for demo in filtered {
                            Link {
                                key: "{demo.name}",
                                to: Route::component(demo.name),
                                class: "dx-catalog-card",
                                shell::CatalogCardThumb { name: demo.name }
                                div { class: "dx-catalog-card-body",
                                    div { class: "dx-catalog-card-top",
                                        h2 { class: "dx-catalog-card-name",
                                            {demo.name.replace('_', " ")}
                                        }
                                        span { class: "dx-catalog-card-cat",
                                            {components::category_of(demo.name).label()}
                                        }
                                    }
                                    p { class: "dx-catalog-card-desc", "{demo.description}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(crate) fn Docs(dark_mode: Option<bool>) -> Element {
    let _ = dark_mode;

    rsx! {
        article { class: "dx-docs-prose",
            DocHeader {
                eyebrow: "Docs / Introduction",
                badge: Some("Dioxus 0.8"),
                title: "Build with Dioxus Ui",
                description: "Dioxus Ui ships 78 headless WAI-ARIA primitives and 89 styled compound components with zero document::eval calls. Use the CLI for full source ownership or depend on the crates directly.",
            }
            section { id: "how-it-works", class: "dx-doc-section",
                h2 { "How it works" }
                p {
                    "Components ship from this Git repository — add "
                    code { class: "kit-inline-code", "dioxus-primitives" }
                    " (and optionally "
                    code { class: "kit-inline-code", "dioxus-components" }
                    ") in your "
                    code { class: "kit-inline-code", "Cargo.toml" }
                    ", or copy individual styled components into your crate with the Dioxus CLI."
                }
                dx_docs_kit::tables::CodeBlock {
                    title: "Cargo.toml",
                    code: CARGO_PRIMITIVES_SNIPPET,
                }
                p {
                    "To inspect every available component in the registry:"
                }
                CopyCommand { command: "dx components list" }
            }
            section { id: "add-a-component", class: "dx-doc-section",
                h2 { "Add a component" }
                p {
                    "Run the add command from your Dioxus app root. Swap "
                    code { class: "kit-inline-code", "button" }
                    " for any component slug in the sidebar — both the Rust source and stylesheet are copied into your tree."
                }
                CopyCommand { command: "dx components add button" }
                p { class: "dx-docs-muted",
                    "Need the CLI? Install it once with cargo install dioxus-cli."
                }
            }
            section { id: "theming", class: "dx-doc-section",
                h2 { "Theming & Accents" }
                p {
                    "Import "
                    code { class: "kit-inline-code", "dioxus_components::THEME" }
                    " once near your app root. Toggle Light/Dark mode via "
                    code { class: "kit-inline-code", "data-theme" }
                    " and switch accent presets ("
                    code { class: "kit-inline-code", "neutral" }
                    ", "
                    code { class: "kit-inline-code", "ocean" }
                    ", "
                    code { class: "kit-inline-code", "emerald" }
                    ", "
                    code { class: "kit-inline-code", "rose" }
                    ") via "
                    code { class: "kit-inline-code", "data-accent" }
                    "."
                }
                dx_docs_kit::tables::CodeBlock {
                    title: "Theme Setup",
                    code: THEMING_SNIPPET,
                }
            }
            section { id: "architecture", class: "dx-doc-section",
                h2 { "Architecture & Blitz Safety" }
                p {
                    "Every interactive widget splits cleanly into an unstyled behavior crate ("
                    code { class: "kit-inline-code", "dioxus-primitives" }
                    ") and a styled compound wrapper crate ("
                    code { class: "kit-inline-code", "dioxus-components" }
                    "). All focus management and outside-dismiss logic uses typed "
                    code { class: "kit-inline-code", "web-sys" }
                    " with zero "
                    code { class: "kit-inline-code", "document::eval" }
                    " calls."
                }
                p {
                    "Component stylesheets are enforced in CI with Stylelint to disallow Blitz-incompatible CSS ("
                    code { class: "kit-inline-code", "backdrop-filter" }
                    ", "
                    code { class: "kit-inline-code", "color-mix()" }
                    ", "
                    code { class: "kit-inline-code", "light-dark()" }
                    ", and "
                    code { class: "kit-inline-code", "position: sticky" }
                    ") so your UI renders identically across Web, Desktop, Mobile, SSR, and Blitz."
                }
            }
            section { id: "accessibility", class: "dx-doc-section",
                h2 { "Accessibility & ARIA" }
                p {
                    "Primitives implement WAI-ARIA Authoring Practices (APG) patterns out of the box — roving tabindex, Escape dismissal, focus traps, and explicit ARIA state attributes — continuously verified across Chromium, Firefox, and WebKit with "
                    code { class: "kit-inline-code", "@axe-core/playwright" }
                    " to WCAG 2.2 AA standards."
                }
            }
            section { id: "recommended-workflow", class: "dx-doc-section",
                h2 { "Recommended workflow" }
                Steps {
                    Step { number: "1", title: "Pick a component",
                        p { "Browse the left sidebar or Component Catalog (or press ⌘K) to find the primitive you need." }
                    }
                    Step { number: "2", title: "Preview variants & slots",
                        p { "Test keyboard navigation, states, and responsive behavior directly in the live preview." }
                    }
                    Step { number: "3", title: "Install with the CLI",
                        p { "Run the dx components add command shown on the component page." }
                    }
                    Step { number: "4", title: "Own and customize",
                        p { "Tailor the generated Rust and CSS directly in your repository with zero runtime lock-in." }
                    }
                }
            }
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

    rsx! {
        section { class: "dx-doc-section",
            DocHeader {
                eyebrow: "Demos",
                badge: Some("6 Apps"),
                title: "Demo apps",
                description: "End-to-end app demos assembled from Dioxus Ui primitives. Open one to explore the layout and try it live.",
            }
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
            div { class: "dx-component-demo-not-found", aria_busy: "true",
                div { class: "dx-demo-loading", role: "status", aria_label: "Loading component",
                    span { class: "dx-demo-spinner", aria_hidden: "true" }
                    span { class: "dx-demo-loading-label", "Loading component..." }
                }
            }
        };
    }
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

    rsx! {
        article { class: "dx-component-page",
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
                            key: "{raw_name}-{main.name}",
                            variant: main.clone(),
                            main_variant: true,
                            component_name: None,
                            window_title: Some(title_case_slug(raw_name)),
                        }
                    },
                    ComponentType::Block => rsx! {
                        BlockComponentVariantHighlight {
                            key: "{raw_name}-{main.name}",
                            variant: main.clone(),
                            main_variant: true,
                            component_name: raw_name,
                            show_install: false,
                        }
                    },
                }
            }
            if !variants.is_empty() {
                section { id: "variants", class: "dx-component-section",
                    div { class: "dx-component-section-heading",
                        h2 { "Examples & Slots" }
                        p { "Interactive configurations showcasing variants, sizes, states, and compound slots." }
                    }
                    for variant in variants {
                        div {
                            id: "variant-{variant.name}",
                            class: "dx-component-variant",
                            match r#type {
                                ComponentType::Normal => rsx! {
                                    ComponentVariantHighlight {
                                        key: "{raw_name}-{variant.name}",
                                        variant: variant.clone(),
                                        main_variant: false,
                                        component_name: None,
                                        window_title: None,
                                    }
                                },
                                ComponentType::Block => rsx! {
                                    BlockComponentVariantHighlight {
                                        key: "{raw_name}-{variant.name}",
                                        variant: variant.clone(),
                                        main_variant: false,
                                        component_name: raw_name,
                                        show_install: false,
                                    }
                                },
                            }
                        }
                    }
                }
            }
            section { id: "installation", class: "dx-component-section",
                div { class: "dx-component-section-heading",
                    h2 { "Installation" }
                    p { "Use the CLI command above, or expand below to copy the component source manually." }
                }
                details { class: "dx-component-manual-install dx-component-manual-install-code",
                    summary { "Manual installation files" }
                    ManualComponentInstallation { component, style }
                }
            }
            section { id: "usage-notes", class: "dx-component-section dx-docs-prose kit-prose",
                div { class: "dx-component-section-heading",
                    h2 { "API & Usage notes" }
                }
                div { class: "dx-component-description kit-prose-html",
                    div { dangerous_inner_html: docs }
                }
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
            onclick: move |_| {
                browser::copy_text(markdown);
                copied.set(true);
            },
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
        .map(|w| match w.to_ascii_lowercase().as_str() {
            "qr" => "QR".to_string(),
            "otp" => "OTP".to_string(),
            "pdf" => "PDF".to_string(),
            "totp" => "TOTP".to_string(),
            "ohlc" => "OHLC".to_string(),
            "kpi" => "KPI".to_string(),
            "gfm" => "GFM".to_string(),
            "ai" => "AI".to_string(),
            "ui" => "UI".to_string(),
            "css" => "CSS".to_string(),
            "svg" => "SVG".to_string(),
            _ => {
                let mut chars = w.chars();
                match chars.next() {
                    Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                    None => String::new(),
                }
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
    #[cfg(target_arch = "wasm32")]
    let mut stage_ready = use_signal(|| false);
    #[cfg(not(target_arch = "wasm32"))]
    let stage_ready = use_signal(|| true);
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let _ = reset_key();
        stage_ready.set(false);
        spawn(async move {
            let _ = document::eval(
                r#"
                await new Promise((resolve) => {
                    requestAnimationFrame(() => {
                        const pending = Array.from(document.querySelectorAll('link[rel="stylesheet"]'))
                            .filter((link) => !link.sheet);
                        if (pending.length === 0) {
                            requestAnimationFrame(() => resolve());
                            return;
                        }
                        let done = false;
                        const finish = () => {
                            if (!done) {
                                done = true;
                                requestAnimationFrame(() => resolve());
                            }
                        };
                        let remaining = pending.length;
                        const onLoad = () => {
                            remaining -= 1;
                            if (remaining <= 0) finish();
                        };
                        for (const link of pending) {
                            link.addEventListener('load', onLoad, { once: true });
                            link.addEventListener('error', onLoad, { once: true });
                        }
                        setTimeout(finish, 600);
                    });
                });
                "#,
            )
            .await;
            stage_ready.set(true);
        });
    });
    let _ = window_title;
    let display_name = title_case_slug(name);
    let wrapper_class = if fullscreen() {
        "dx-preview-shell dx-preview-fullscreen"
    } else {
        "dx-preview-shell"
    };
    let canvas_class = if main_variant {
        "dx-window-canvas"
    } else {
        "dx-window-canvas dx-window-canvas-compact"
    };

    rsx! {
        if !main_variant {
            h3 { class: "dx-component-variant-title", "{display_name}" }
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
                horizontal: true,
                variant: TabsVariant::Ghost,
                div { class: "dx-window-frame",
                    div { class: "dx-window-chrome",
                        div { class: "dx-window-chrome-left",
                            TabList {
                                TabTrigger { value: "Demo", index: 0usize, "Preview" }
                                TabTrigger { value: "Code", index: 1usize, "Code" }
                            }
                        }
                        div { class: "dx-window-chrome-actions",
                            button {
                                class: if active_tab() == "Demo" {
                                    "dx-window-action-btn"
                                } else {
                                    "dx-window-action-btn dx-window-action-hidden"
                                },
                                r#type: "button",
                                disabled: active_tab() != "Demo",
                                tabindex: if active_tab() == "Demo" { "0" } else { "-1" },
                                aria_hidden: if active_tab() == "Demo" { "false" } else { "true" },
                                title: "Reset demo state",
                                aria_label: "Reset demo",
                                onclick: move |_| reset_key += 1,
                                RotateCcw { size: "13" }
                            }
                            button {
                                class: "dx-window-zoom-btn",
                                r#type: "button",
                                title: if fullscreen() {
                                    "Exit fullscreen (Esc)"
                                } else {
                                    "Expand preview fullscreen"
                                },
                                aria_label: if fullscreen() {
                                    "Exit fullscreen"
                                } else {
                                    "Fullscreen preview"
                                },
                                onclick: move |_| fullscreen.toggle(),
                                if fullscreen() {
                                    Minimize2 { size: "13" }
                                } else {
                                    Maximize2 { size: "13" }
                                }
                            }
                        }
                    }
                    div { class: "dx-preview-body",
                        TabContent {
                            index: 0usize,
                            class: "dx-component-preview-frame dx-window-tab-panel",
                            id: if main_variant {
                                Some("component-preview-frame".to_string())
                            } else {
                                None
                            },
                            value: "Demo",
                            div { class: "{canvas_class}",
                                if !stage_ready() {
                                    div {
                                        class: "dx-demo-loading-overlay",
                                        role: "status",
                                        aria_label: "Loading preview",
                                        span { class: "dx-demo-spinner", aria_hidden: "true" }
                                    }
                                }
                                div {
                                    key: "{reset_key()}",
                                    class: "dx-stage-inner",
                                    "data-dx-demo-boundary": "",
                                    "data-ready": if stage_ready() { "true" } else { "false" },
                                    Comp {}
                                }
                            }
                        }
                        TabContent {
                            index: 1usize,
                            class: "dx-component-preview-frame dx-window-tab-panel dx-window-code-panel",
                            value: "Code",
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
    let mut iframe_loaded = use_signal(|| false);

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
    let wrapper_class = if fullscreen() {
        "dx-preview-shell dx-preview-fullscreen"
    } else {
        "dx-preview-shell"
    };

    let display_name = title_case_slug(name);
    rsx! {
        if !main_variant {
            h3 { class: "dx-component-variant-title", "{display_name}" }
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
                horizontal: true,
                variant: TabsVariant::Ghost,
                div { class: "dx-window-frame",
                    div { class: "dx-window-chrome",
                        div { class: "dx-window-chrome-left",
                            TabList {
                                TabTrigger { value: "Demo", index: 0usize, "Preview" }
                                TabTrigger { value: "Code", index: 1usize, "Code" }
                            }
                        }
                        div { class: "dx-window-chrome-actions",
                            if active_tab() == "Demo" {
                                div {
                                    class: "dx-viewport-switcher",
                                    role: "group",
                                    aria_label: "Preview viewport width",
                                    button {
                                        class: if viewport() == "desktop" {
                                            "dx-viewport-btn dx-viewport-btn-active"
                                        } else {
                                            "dx-viewport-btn"
                                        },
                                        r#type: "button",
                                        onclick: move |_| viewport.set("desktop"),
                                        "Desktop"
                                    }
                                    button {
                                        class: if viewport() == "tablet" {
                                            "dx-viewport-btn dx-viewport-btn-active"
                                        } else {
                                            "dx-viewport-btn"
                                        },
                                        r#type: "button",
                                        onclick: move |_| viewport.set("tablet"),
                                        "Tablet"
                                    }
                                    button {
                                        class: if viewport() == "mobile" {
                                            "dx-viewport-btn dx-viewport-btn-active"
                                        } else {
                                            "dx-viewport-btn"
                                        },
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
                                    onclick: move |_| {
                                        iframe_loaded.set(false);
                                        reset_key += 1;
                                    },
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
                                title: if fullscreen() {
                                    "Exit fullscreen (Esc)"
                                } else {
                                    "Expand preview fullscreen"
                                },
                                aria_label: if fullscreen() {
                                    "Exit fullscreen"
                                } else {
                                    "Fullscreen preview"
                                },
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
                            id: if main_variant {
                                Some("component-preview-frame".to_string())
                            } else {
                                None
                            },
                            value: "Demo",
                            width: "100%",
                            position: "relative",
                            div { class: "dx-block-canvas",
                                div {
                                    key: "{reset_key()}",
                                    class: "{stage_class}",
                                    "data-dx-demo-boundary": "",
                                    if !iframe_loaded() {
                                        div {
                                            class: "dx-demo-loading-overlay",
                                            role: "status",
                                            aria_label: "Loading block preview",
                                            span { class: "dx-demo-spinner", aria_hidden: "true" }
                                        }
                                    }
                                    iframe {
                                        class: "dx-component-block-iframe",
                                        src: "{iframe_src}",
                                        title: "{component_name} - {name} preview",
                                        "data-loaded": if iframe_loaded() { "true" } else { "false" },
                                        onload: move |_| iframe_loaded.set(true),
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
        section { class: "dx-doc-section",
            header { class: "dx-component-page-header",
                p { class: "dx-docs-eyebrow", "Agent Reference" }
                div { class: "dx-component-page-title-row",
                    h1 { "SKILL.md" }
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
                p {
                    "Coding-agent skill instructions for building with Dioxus Ui (compound API, theming, Blitz-safe CSS, and Playwright conventions)."
                }
            }
            h2 { class: "dx-component-variant-title", "Skill source" }
            pre { class: "dx-skill-source", "{SKILL_MD_SOURCE}" }
        }
    }
}
