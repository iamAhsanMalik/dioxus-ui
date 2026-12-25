use dioxus::prelude::*;
use dioxus_components::theme::ThemeMode;
use dioxus_components::Theme;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Theme::Provider {
            default_mode: ThemeMode::Light,
            sync_document: false,
            div { style: "width: 100%; max-width: 34rem; padding: 1.125rem; border-radius: 0.75rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4); display: flex; flex-direction: column; gap: 0.875rem;",
                div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                    div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                        span { style: "font-size: 0.875rem; font-weight: 600;",
                            "Scoped Theme Surface"
                        }
                        span { style: "font-size: 0.75rem; opacity: 0.78;",
                            "Toggles local CSS variables without mutating the document root"
                        }
                    }
                    Theme::Toggle { "Switch Theme" }
                }
                div { style: "display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 0.5rem;",
                    div { style: "padding: 0.625rem; border-radius: 0.5rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-2); display: flex; flex-direction: column; gap: 0.25rem;",
                        span { style: "font-size: 0.6875rem; opacity: 0.72;", "Surface" }
                        span { style: "font-family: monospace; font-size: 0.75rem; font-weight: 600;",
                            "primary-2"
                        }
                    }
                    div { style: "padding: 0.625rem; border-radius: 0.5rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-3); display: flex; flex-direction: column; gap: 0.25rem;",
                        span { style: "font-size: 0.6875rem; opacity: 0.72;", "Elevated" }
                        span { style: "font-family: monospace; font-size: 0.75rem; font-weight: 600;",
                            "primary-3"
                        }
                    }
                    div { style: "padding: 0.625rem; border-radius: 0.5rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-4); display: flex; flex-direction: column; gap: 0.25rem;",
                        span { style: "font-size: 0.6875rem; opacity: 0.72;", "Accent" }
                        span { style: "font-family: monospace; font-size: 0.75rem; font-weight: 600;",
                            "primary-4"
                        }
                    }
                }
            }
        }
    }
}
