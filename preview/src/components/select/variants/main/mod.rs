use dioxus::prelude::*;
use dioxus_components::Select;
use dioxus_components::select::{Select, SelectOption};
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
}

#[component]
pub fn Demo() -> Element {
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
        div { class: "flex w-full max-w-xs flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Favorite fruit" }
                span { class: "text-xs text-foreground-subtle",
                    "Supports typeahead search and skips disabled items."
                }
            }
            Select::<Option<Fruit>> { width: "100%",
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
        }
    }
}
