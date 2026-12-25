use dioxus::prelude::*;
use dioxus_components::Breadcrumb;

#[component]
pub fn Demo() -> Element {
    let mut active_route = use_signal(|| "Breadcrumb".to_string());
    let mut sep = use_signal(|| "/".to_string());

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 9999px; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 34rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-sm font-semibold text-foreground", "Route Hierarchy" }
                div { style: "display: flex; align-items: center; gap: 0.3rem;",
                    span { class: "text-xs text-foreground-muted", "Separator:" }
                    for symbol in ["/", "›", "→"] {
                        button {
                            r#type: "button",
                            style: pill_style(sep() == symbol),
                            onclick: move |_| sep.set(symbol.to_string()),
                            "{symbol}"
                        }
                    }
                }
            }

            // Semantic Breadcrumb landmark (preserves [aria-current="page"] == "Breadcrumb" initially)
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-4 py-3",
                Breadcrumb::Root {
                    Breadcrumb::List {
                        Breadcrumb::Item {
                            Breadcrumb::Link {
                                href: "#home",
                                onclick: move |_| active_route.set("Home".to_string()),
                                "Home"
                            }
                        }
                        Breadcrumb::Separator { "{sep}" }
                        Breadcrumb::Item { Breadcrumb::Ellipsis {} }
                        Breadcrumb::Separator { "{sep}" }
                        Breadcrumb::Item {
                            Breadcrumb::Link {
                                href: "#components",
                                onclick: move |_| active_route.set("Components".to_string()),
                                "Components"
                            }
                        }
                        Breadcrumb::Separator { "{sep}" }
                        Breadcrumb::Item { Breadcrumb::Page { "{active_route}" } }
                    }
                }
            }

            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "font-mono text-xs text-foreground-muted",
                    "Path: /docs/.../components/{active_route().to_lowercase()}"
                }
                if active_route() != "Breadcrumb" {
                    button {
                        r#type: "button",
                        style: pill_style(false),
                        onclick: move |_| active_route.set("Breadcrumb".to_string()),
                        "Reset"
                    }
                }
            }
        }
    }
}
