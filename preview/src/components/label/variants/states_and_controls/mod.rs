use dioxus::prelude::*;
use dioxus_components::checkbox::Checkbox;
use dioxus_components::input::Input;
use dioxus_components::label::Label;

#[component]
pub fn Demo() -> Element {
    let mut full_name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut company = use_signal(String::new);
    let mut is_required = use_signal(|| true);
    let mut agreed = use_signal(|| false);

    let name_len = full_name.read().len();
    let email_ok = email.read().contains('@');

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Label States & Controls" }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface px-2 py-1 text-xs font-medium text-foreground",
                    style: "cursor: pointer;",
                    onclick: move |_| is_required.toggle(),
                    if is_required() { "Mode: Required" } else { "Mode: Optional" }
                }
            }

            div { class: "flex flex-col gap-1",
                Label {
                    html_for: "lbl-demo-name",
                    required: is_required(),
                    optional_hint: (!is_required()).then(|| "(optional)".to_string()),
                    "Full name"
                }
                Input {
                    id: "lbl-demo-name",
                    placeholder: "Ada Lovelace",
                    value: full_name(),
                    oninput: move |e: FormEvent| full_name.set(e.value()),
                }
                span { class: "text-xs text-foreground-subtle",
                    "Dynamic label mode · {name_len} characters entered"
                }
            }

            div { class: "flex flex-col gap-1",
                Label {
                    html_for: "lbl-demo-email",
                    required: true,
                    "Work email"
                }
                Input {
                    id: "lbl-demo-email",
                    r#type: "email",
                    placeholder: "ada@acme.dev",
                    value: email(),
                    oninput: move |e: FormEvent| email.set(e.value()),
                }
            }

            div { class: "flex flex-col gap-1",
                Label {
                    html_for: "lbl-demo-company",
                    optional_hint: "(optional)".to_string(),
                    "Company"
                }
                Input {
                    id: "lbl-demo-company",
                    placeholder: "Analytical Engines Ltd.",
                    value: company(),
                    oninput: move |e: FormEvent| company.set(e.value()),
                }
            }

            div { class: "flex items-center gap-2 border-t border-border pt-3",
                Checkbox {
                    id: "lbl-demo-terms",
                    on_checked_change: move |state| {
                        agreed.set(matches!(
                            state,
                            dioxus_components::checkbox::CheckboxState::Checked
                        ));
                    },
                }
                Label {
                    html_for: "lbl-demo-terms",
                    required: true,
                    "Accept workspace policy"
                }
            }

            div {
                class: "flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-surface px-3 py-2 text-xs text-foreground-muted",
                span {
                    if email_ok { "Email: valid" } else { "Email: awaiting @" }
                }
                span {
                    if agreed() { "Policy: accepted" } else { "Policy: pending" }
                }
            }
        }
    }
}
