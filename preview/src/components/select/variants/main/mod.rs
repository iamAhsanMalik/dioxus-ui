use dioxus::prelude::*;
use dioxus_components::select::{Select, SelectOption};
use dioxus_components::Select;
use strum::{EnumCount, IntoEnumIterator};

#[derive(Debug, Clone, Copy, PartialEq, strum::EnumCount, strum::EnumIter, strum::Display)]
enum Fruit {
    Apple,
    Banana,
    Orange,
    Orangeade,
    Strawberry,
    Watermelon,
}

impl Fruit {
    const fn emoji(&self) -> &'static str {
        match self {
            Fruit::Apple => "🍎",
            Fruit::Banana => "🍌",
            Fruit::Orange => "🍊",
            Fruit::Orangeade => "🧃",
            Fruit::Strawberry => "🍓",
            Fruit::Watermelon => "🍉",
        }
    }

    const fn note(&self) -> &'static str {
        match self {
            Fruit::Apple => "Crisp orchard classic · 95 kcal",
            Fruit::Banana => "Potassium-rich energy · 105 kcal",
            Fruit::Orange => "Out of stock (disabled)",
            Fruit::Orangeade => "Chilled citrus blend · 110 kcal",
            Fruit::Strawberry => "Antioxidant berry · 50 kcal",
            Fruit::Watermelon => "Summer hydration · 85 kcal",
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| None::<Option<Fruit>>);

    let fruits = Fruit::iter().enumerate().map(|(i, f)| {
        rsx! {
            SelectOption::<Option<Fruit>> {
                index: i,
                value: f,
                text_value: "{f}",
                disabled: matches!(f, Fruit::Orange),
                "{f.emoji()} {f}"
            }
        }
    });

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 24rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                span { class: "text-sm font-semibold text-foreground", "Favorite fruit" }
                span { class: "text-xs text-foreground-subtle",
                    "Supports typeahead search (e.g. \"Ban\", \"Ora\") and skips disabled items."
                }
            }

            // Preserves all Playwright select.spec.ts contracts verbatim
            Select::<Option<Fruit>> {
                width: "100%",
                on_value_change: move |val| selected.set(val),
                Select::Group {
                    Select::GroupLabel { "Fruits" }
                    {fruits}
                }
                Select::Group {
                    Select::GroupLabel { "Other" }
                    SelectOption::<Option<Fruit>> {
                        index: Fruit::COUNT,
                        value: None,
                        text_value: "Other",
                        "Other"
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "min-height: 2.3rem; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                match selected() {
                    Some(Some(fruit)) => rsx! {
                        span { class: "text-xs font-semibold text-foreground", "{fruit.emoji()} {fruit}" }
                        span { class: "font-mono text-xs text-foreground-muted", "{fruit.note()}" }
                    },
                    Some(None) => rsx! {
                        span { class: "text-xs font-semibold text-foreground", "Other" }
                        span { class: "font-mono text-xs text-foreground-muted", "Custom entry" }
                    },
                    None => rsx! {
                        span { class: "text-xs text-foreground-subtle", "No selection yet · Orange is disabled." }
                    },
                }
            }
        }
    }
}
