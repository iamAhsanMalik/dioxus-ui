use dioxus_components::Select;
use dioxus::prelude::*;
use strum::IntoEnumIterator;

#[derive(Debug, Clone, Copy, PartialEq, strum::EnumIter, strum::Display)]
enum Topping {
    Pepperoni,
    Mushroom,
    Onion,
    Olive,
    Pineapple,
}

impl Topping {
    const fn emoji(&self) -> &'static str {
        match self {
            Topping::Pepperoni => "🍕",
            Topping::Mushroom => "🍄",
            Topping::Onion => "🧅",
            Topping::Olive => "🫒",
            Topping::Pineapple => "🍍",
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let toppings = Topping::iter().enumerate().map(|(i, t)| {
        rsx! {
            Select::Option::<Topping> { index: i, value: t, text_value: "{t}",
                "{t.emoji()} {t}"
            }
        }
    });

    rsx! {
        Select::Multi::<Topping> {
            default_values: vec![Topping::Pepperoni, Topping::Mushroom],
            width: "16rem",
            Select::Group {
                Select::GroupLabel { "Toppings" }
                {toppings}
            }
        }
    }
}
