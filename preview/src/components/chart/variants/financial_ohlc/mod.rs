use dioxus::prelude::*;
use dioxus_components::chart::{Candle, ChartKind};
use dioxus_components::Chart;

#[component]
pub fn Demo() -> Element {
    let candles = vec![
        Candle::new("D1", 140.0, 146.5, 138.0, 145.2),
        Candle::new("D2", 145.2, 151.0, 143.5, 149.8),
        Candle::new("D3", 149.8, 152.0, 142.0, 144.1),
        Candle::new("D4", 144.1, 148.5, 141.0, 147.6),
        Candle::new("D5", 147.6, 156.0, 146.8, 154.9),
        Candle::new("D6", 154.9, 159.5, 151.2, 153.4),
        Candle::new("D7", 153.4, 163.0, 152.5, 161.8),
        Candle::new("D8", 161.8, 166.0, 158.0, 164.2),
    ];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 52rem;",
            Chart::Root {
                kind: ChartKind::Candlestick,
                candles,
                Chart::Header {
                    Chart::Title { "ADRK / USD — Daily OHLC" }
                }
                Chart::Canvas {}
                Chart::Tooltip {}
            }
        }
    }
}
