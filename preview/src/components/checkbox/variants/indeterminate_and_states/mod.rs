use dioxus::prelude::*;
use dioxus_components::checkbox::{Checkbox, CheckboxSize, CheckboxState, CheckboxVariant};

#[component]
pub fn Demo() -> Element {
    let mut email_alerts = use_signal(|| true);
    let mut sms_alerts = use_signal(|| false);
    let mut push_alerts = use_signal(|| true);

    let selected_count =
        usize::from(email_alerts()) + usize::from(sms_alerts()) + usize::from(push_alerts());
    let master_state = match selected_count {
        0 => CheckboxState::Unchecked,
        3 => CheckboxState::Checked,
        _ => CheckboxState::Indeterminate,
    };
    let master_label = match master_state {
        CheckboxState::Checked => "Checked (3/3)",
        CheckboxState::Unchecked => "Unchecked (0/3)",
        CheckboxState::Indeterminate => "Indeterminate",
    };

    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Indeterminate & Tri-State" }
                span { class: "rounded-md border border-border bg-surface px-2 py-1 font-mono text-xs text-foreground-muted",
                    "{master_label} · {selected_count}/3"
                }
            }

            div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface p-3",
                Checkbox {
                    checked: Some(master_state),
                    label: "Select all notification channels".to_string(),
                    description: "Toggles every channel below or reflects partial selection.".to_string(),
                    on_checked_change: move |next| {
                        let enable = next == CheckboxState::Checked;
                        email_alerts.set(enable);
                        sms_alerts.set(enable);
                        push_alerts.set(enable);
                    },
                }
                div {
                    class: "flex flex-col gap-2 border-t border-border pt-3",
                    style: "padding-left: 1.5rem;",
                    Checkbox {
                        size: CheckboxSize::Sm,
                        checked: Some(if email_alerts() { CheckboxState::Checked } else { CheckboxState::Unchecked }),
                        label: "Email alerts".to_string(),
                        on_checked_change: move |s| email_alerts.set(s == CheckboxState::Checked),
                    }
                    Checkbox {
                        size: CheckboxSize::Sm,
                        checked: Some(if sms_alerts() { CheckboxState::Checked } else { CheckboxState::Unchecked }),
                        label: "SMS alerts".to_string(),
                        on_checked_change: move |s| sms_alerts.set(s == CheckboxState::Checked),
                    }
                    Checkbox {
                        size: CheckboxSize::Sm,
                        checked: Some(if push_alerts() { CheckboxState::Checked } else { CheckboxState::Unchecked }),
                        label: "Push notifications".to_string(),
                        on_checked_change: move |s| push_alerts.set(s == CheckboxState::Checked),
                    }
                }
            }

            div { class: "flex flex-col gap-2 border-t border-border pt-3",
                span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                    "Sizes & Semantic Variants"
                }
                div { class: "flex flex-wrap items-center gap-4",
                    Checkbox {
                        size: CheckboxSize::Sm,
                        variant: CheckboxVariant::Default,
                        default_checked: CheckboxState::Checked,
                        label: "Default Sm".to_string(),
                    }
                    Checkbox {
                        size: CheckboxSize::Md,
                        variant: CheckboxVariant::Success,
                        default_checked: CheckboxState::Checked,
                        label: "Success Md".to_string(),
                    }
                    Checkbox {
                        size: CheckboxSize::Md,
                        variant: CheckboxVariant::Warning,
                        indeterminate: true,
                        label: "Warning".to_string(),
                    }
                    Checkbox {
                        size: CheckboxSize::Lg,
                        variant: CheckboxVariant::Danger,
                        default_checked: CheckboxState::Checked,
                        label: "Danger Lg".to_string(),
                    }
                    Checkbox {
                        size: CheckboxSize::Md,
                        variant: CheckboxVariant::Info,
                        default_checked: CheckboxState::Checked,
                        label: "Info".to_string(),
                    }
                }
            }

            div { class: "flex flex-wrap items-center gap-4 border-t border-border pt-3",
                Checkbox {
                    invalid: true,
                    required: true,
                    label: "Required & invalid".to_string(),
                }
                Checkbox {
                    disabled: true,
                    default_checked: CheckboxState::Checked,
                    label: "Disabled checked".to_string(),
                }
                Checkbox {
                    disabled: true,
                    label: "Disabled unchecked".to_string(),
                }
            }

            Checkbox {
                card: true,
                sound_disabled: true,
                default_checked: CheckboxState::Checked,
                label: "Selectable Card (Muted)".to_string(),
                description: "Expands the click target across the entire bordered row with sound_disabled: true.".to_string(),
            }
        }
    }
}
