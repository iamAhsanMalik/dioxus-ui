use dioxus::prelude::*;
use dioxus_components::switch::Switch;

#[component]
pub fn Demo() -> Element {
    let mut auto_deploy = use_signal(|| false);
    let mut preview_prs = use_signal(|| true);
    let mut edge_shield = use_signal(|| true);

    let active_count = [auto_deploy(), preview_prs(), edge_shield()]
        .iter()
        .filter(|&&v| v)
        .count();

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Deployment Controls" }
                    span { class: "text-xs text-foreground-subtle",
                        "Real-time workspace toggles with keyboard Spacebar support."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-muted",
                    style: "padding: 0.15rem 0.55rem; border-radius: 9999px; border: 1px solid var(--border, #334155); white-space: nowrap;",
                    "{active_count}/3 enabled"
                }
            }

            div { style: "display: flex; flex-direction: column; gap: 0.65rem;",
                // Primary row (preserves exact Playwright anchor: aria_label = "Switch Demo", initially unchecked)
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-3",
                    style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem;",
                    div { style: "display: flex; flex-direction: column; gap: 0.15rem; min-width: 0;",
                        span { class: "text-sm font-medium text-foreground", "Automatic deployments" }
                        span { class: "text-xs text-foreground-muted",
                            if auto_deploy() {
                                "Enabled on push to main"
                            } else {
                                "Manual deploys only"
                            }
                        }
                    }
                    Switch {
                        checked: auto_deploy(),
                        aria_label: "Switch Demo",
                        on_checked_change: move |next| auto_deploy.set(next),
                    }
                }

                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-3",
                    style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem;",
                    div { style: "display: flex; flex-direction: column; gap: 0.15rem; min-width: 0;",
                        span { class: "text-sm font-medium text-foreground", "Preview PR environments" }
                        span { class: "text-xs text-foreground-muted",
                            if preview_prs() {
                                "Spin up ephemeral URLs per PR"
                            } else {
                                "PR previews paused"
                            }
                        }
                    }
                    Switch {
                        checked: preview_prs(),
                        aria_label: "Preview PR environments",
                        on_checked_change: move |next| preview_prs.set(next),
                    }
                }

                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-3",
                    style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem;",
                    div { style: "display: flex; flex-direction: column; gap: 0.15rem; min-width: 0;",
                        span { class: "text-sm font-medium text-foreground", "Edge DDoS protection" }
                        span { class: "text-xs text-foreground-muted",
                            if edge_shield() {
                                "Automatic rate limiting active"
                            } else {
                                "Protection disabled"
                            }
                        }
                    }
                    Switch {
                        checked: edge_shield(),
                        aria_label: "Edge DDoS protection",
                        on_checked_change: move |next| edge_shield.set(next),
                    }
                }
            }
        }
    }
}
