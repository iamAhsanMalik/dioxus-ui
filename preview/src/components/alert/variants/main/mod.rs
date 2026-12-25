use dioxus::prelude::*;
use dioxus_components::alert::AlertVariant;
use dioxus_components::Alert;

#[derive(Copy, Clone, PartialEq, Eq)]
enum AlertFilter {
    All,
    Info,
    Success,
    Warning,
    Destructive,
}

#[component]
pub fn Demo() -> Element {
    let mut filter = use_signal(|| AlertFilter::All);
    let mut dismissed_warning = use_signal(|| false);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.25rem 0.6rem; border-radius: 9999px; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer; white-space: nowrap;"
        } else {
            "padding: 0.25rem 0.6rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer; white-space: nowrap;"
        }
    };

    let show = |target: AlertFilter| filter() == AlertFilter::All || filter() == target;

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 36rem; display: flex; flex-direction: column; gap: 1rem;",

            // Filter Header
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                    for (label_text, target) in [
                        ("All", AlertFilter::All),
                        ("Info", AlertFilter::Info),
                        ("Success", AlertFilter::Success),
                        ("Warning", AlertFilter::Warning),
                        ("Destructive", AlertFilter::Destructive),
                    ] {
                        button {
                            r#type: "button",
                            style: pill_style(filter() == target),
                            onclick: move |_| filter.set(target),
                            "{label_text}"
                        }
                    }
                }
                if dismissed_warning() {
                    button {
                        r#type: "button",
                        style: pill_style(false),
                        onclick: move |_| dismissed_warning.set(false),
                        "Restore Warning"
                    }
                }
            }

            // Semantic Alerts (preserves role="status" System update + role="alert" Action required)
            div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
                if show(AlertFilter::Info) {
                    Alert::Root { variant: AlertVariant::Info,
                        Alert::Title { "System update" }
                        Alert::Description { "Dioxus 0.8 runtime optimizations are active across all preview routes." }
                    }
                }
                if show(AlertFilter::Success) {
                    Alert::Root { variant: AlertVariant::Success,
                        Alert::Title { "Deployment verified" }
                        Alert::Description { "All 14 edge regions passed post-release health checks in 1.4s." }
                    }
                }
                if show(AlertFilter::Warning) && !dismissed_warning() {
                    Alert::Root { variant: AlertVariant::Warning,
                        div { style: "display: flex; align-items: flex-start; justify-content: space-between; gap: 0.75rem; width: 100%;",
                            div {
                                Alert::Title { "Approaching quota" }
                                Alert::Description { "Preview builds have used 82% of monthly compute minutes." }
                            }
                            button {
                                r#type: "button",
                                style: "padding: 0.2rem 0.5rem; border-radius: 0.35rem; border: 1px solid currentColor; background: transparent; color: inherit; font-size: 0.7rem; cursor: pointer; white-space: nowrap;",
                                onclick: move |_| dismissed_warning.set(true),
                                "Dismiss"
                            }
                        }
                    }
                }
                if show(AlertFilter::Destructive) {
                    Alert::Root { variant: AlertVariant::Destructive,
                        Alert::Title { "Action required" }
                        Alert::Description { "Your API token expires in 24 hours. Rotate credentials to avoid downtime." }
                    }
                }
            }
        }
    }
}
