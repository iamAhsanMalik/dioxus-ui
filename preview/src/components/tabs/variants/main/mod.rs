use dioxus::prelude::*;
use dioxus_components::tabs::TabsVariant;
use dioxus_components::Tabs;

#[component]
pub fn Demo() -> Element {
    let mut ghost_style = use_signal(|| false);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Workspace Sections" }
                    span { class: "text-xs text-foreground-subtle",
                        "Use ArrowLeft / ArrowRight and Enter to switch panels."
                    }
                }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    button {
                        r#type: "button",
                        style: pill_style(!ghost_style()),
                        onclick: move |_| ghost_style.set(false),
                        "Default"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(ghost_style()),
                        onclick: move |_| ghost_style.set(true),
                        "Ghost"
                    }
                }
            }

            // Preserves exact Playwright tab names ("Tab 1".."Tab 3") and panel regex /^Tab \d Content$/
            Tabs::Root {
                default_value: "tab1".to_string(),
                horizontal: true,
                variant: if ghost_style() { TabsVariant::Ghost } else { TabsVariant::Default },
                width: "100%",
                Tabs::List {
                    Tabs::Trigger { value: "tab1".to_string(), index: 0usize, "Tab 1" }
                    Tabs::Trigger { value: "tab2".to_string(), index: 1usize, "Tab 2" }
                    Tabs::Trigger { value: "tab3".to_string(), index: 2usize, "Tab 3" }
                }
                Tabs::Content { index: 0usize, value: "tab1".to_string(),
                    div { class: "mt-3 flex min-h-24 items-center justify-center rounded-lg border border-border bg-surface-subtle p-4 text-sm font-medium text-foreground",
                        "Tab 1 Content"
                    }
                }
                Tabs::Content { index: 1usize, value: "tab2".to_string(),
                    div { class: "mt-3 flex min-h-24 items-center justify-center rounded-lg border border-border bg-surface-subtle p-4 text-sm font-medium text-foreground",
                        "Tab 2 Content"
                    }
                }
                Tabs::Content { index: 2usize, value: "tab3".to_string(),
                    div { class: "mt-3 flex min-h-24 items-center justify-center rounded-lg border border-border bg-surface-subtle p-4 text-sm font-medium text-foreground",
                        "Tab 3 Content"
                    }
                }
            }
        }
    }
}
