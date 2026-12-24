use std::collections::HashSet;

use dioxus::prelude::*;
use dioxus_components::ToggleGroup;

#[component]
pub fn Demo() -> Element {
    let mut alignment = use_signal(|| {
        let mut s = HashSet::new();
        s.insert(0usize);
        s
    });
    let mut formats = use_signal(|| {
        let mut s = HashSet::new();
        s.insert(0usize);
        s
    });
    let mut density = use_signal(|| {
        let mut s = HashSet::new();
        s.insert(1usize);
        s
    });

    let align_css = if alignment().contains(&1) {
        "center"
    } else if alignment().contains(&2) {
        "right"
    } else {
        "left"
    };
    let is_bold = formats().contains(&0);
    let is_italic = formats().contains(&1);
    let is_underline = formats().contains(&2);
    let density_label = if density().contains(&0) {
        "Compact"
    } else if density().contains(&2) {
        "Spacious"
    } else {
        "Comfortable"
    };

    let preview_style = format!(
        "text-align: {align_css}; font-weight: {}; font-style: {}; text-decoration: {};",
        if is_bold { "700" } else { "400" },
        if is_italic { "italic" } else { "normal" },
        if is_underline { "underline" } else { "none" },
    );

    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-2",
                div { class: "flex items-center justify-between gap-2",
                    span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                        "Single Select (Radio-style)"
                    }
                    span { class: "font-mono text-xs text-foreground-muted", "align: {align_css}" }
                }
                ToggleGroup::Root {
                    horizontal: true,
                    allow_multiple_pressed: false,
                    roving_loop: true,
                    aria_label: "Text alignment",
                    pressed: Some(alignment()),
                    on_pressed_change: move |next| alignment.set(next),
                    ToggleGroup::Item { index: 0usize, "Left" }
                    ToggleGroup::Item { index: 1usize, "Center" }
                    ToggleGroup::Item { index: 2usize, "Right" }
                }
            }

            div { class: "flex flex-col gap-2 border-t border-border pt-3",
                div { class: "flex items-center justify-between gap-2",
                    span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                        "Multiple Select"
                    }
                    span { class: "font-mono text-xs text-foreground-muted",
                        "{formats().len()} active"
                    }
                }
                ToggleGroup::Root {
                    horizontal: true,
                    allow_multiple_pressed: true,
                    aria_label: "Text formatting",
                    pressed: Some(formats()),
                    on_pressed_change: move |next| formats.set(next),
                    ToggleGroup::Item { index: 0usize,
                        b { "B" }
                    }
                    ToggleGroup::Item { index: 1usize,
                        i { "I" }
                    }
                    ToggleGroup::Item { index: 2usize,
                        u { "U" }
                    }
                    ToggleGroup::Item { index: 3usize, disabled: true,
                        span { "S" }
                    }
                }
                div {
                    class: "rounded-lg border border-border bg-surface px-3 py-2 text-sm text-foreground",
                    style: "{preview_style}",
                    "Preview text updates live with alignment and style toggles."
                }
            }

            div { class: "flex flex-wrap items-start gap-6 border-t border-border pt-3",
                div { class: "flex flex-col gap-2",
                    span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                        "Vertical ({density_label})"
                    }
                    ToggleGroup::Root {
                        horizontal: false,
                        allow_multiple_pressed: false,
                        roving_loop: true,
                        aria_label: "Density",
                        pressed: Some(density()),
                        on_pressed_change: move |next| density.set(next),
                        ToggleGroup::Item { index: 0usize, "Compact" }
                        ToggleGroup::Item { index: 1usize, "Comfortable" }
                        ToggleGroup::Item { index: 2usize, "Spacious" }
                    }
                }
                div { class: "flex flex-col gap-2",
                    span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                        "Disabled Group"
                    }
                    ToggleGroup::Root {
                        horizontal: true,
                        disabled: true,
                        aria_label: "Disabled options",
                        ToggleGroup::Item { index: 0usize, "Day" }
                        ToggleGroup::Item { index: 1usize, "Week" }
                        ToggleGroup::Item { index: 2usize, "Month" }
                    }
                }
            }
        }
    }
}
