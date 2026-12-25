use dioxus::prelude::*;
use dioxus_components::chart::{
    candle_bollinger_bands, candle_ema, candle_sma, heikin_ashi, Candle, CandleStyle, ChartKind,
    ChartSeries, ValueFormatter,
};
use dioxus_components::Chart;

fn pill_cls(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground"
    }
}

#[component]
pub fn Demo() -> Element {
    let mut candle_style = use_signal(|| CandleStyle::Candlestick);
    let mut use_ha = use_signal(|| false);
    let mut show_sma = use_signal(|| true);
    let mut show_ema = use_signal(|| false);
    let mut show_bb = use_signal(|| true);

    let raw_candles = vec![
        Candle::new("D1", 142.0, 146.8, 139.5, 145.4),
        Candle::new("D2", 145.4, 150.2, 143.8, 149.1),
        Candle::new("D3", 149.1, 151.8, 144.0, 145.2),
        Candle::new("D4", 145.2, 148.9, 142.1, 147.8),
        Candle::new("D5", 147.8, 154.5, 146.9, 153.6),
        Candle::new("D6", 153.6, 157.8, 151.0, 152.4),
        Candle::new("D7", 152.4, 160.2, 151.6, 159.0),
        Candle::new("D8", 159.0, 163.4, 156.2, 161.8),
        Candle::new("D9", 161.8, 164.0, 155.8, 157.1),
        Candle::new("D10", 157.1, 161.2, 154.4, 160.5),
        Candle::new("D11", 160.5, 166.4, 159.1, 165.2),
        Candle::new("D12", 165.2, 169.8, 163.0, 168.4),
        Candle::new("D13", 168.4, 171.2, 162.5, 164.0),
        Candle::new("D14", 164.0, 168.5, 161.2, 167.3),
        Candle::new("D15", 167.3, 174.0, 166.1, 172.8),
        Candle::new("D16", 172.8, 176.5, 169.4, 171.0),
        Candle::new("D17", 171.0, 178.2, 170.2, 177.4),
        Candle::new("D18", 177.4, 181.6, 174.8, 180.1),
    ];

    let volumes = vec![
        18.4, 24.1, 21.0, 16.5, 29.8, 22.3, 31.5, 27.6, 25.2, 19.8, 33.4, 36.1, 28.9, 21.4, 38.2,
        26.7, 41.0, 35.8,
    ];

    let active_candles = if use_ha() {
        heikin_ashi(&raw_candles)
    } else {
        raw_candles.clone()
    };

    let mut overlays: Vec<ChartSeries> = Vec::new();
    if show_sma() {
        overlays.push(candle_sma(&active_candles, 5));
    }
    if show_ema() {
        overlays.push(candle_ema(&active_candles, 8));
    }
    if show_bb() {
        overlays.extend(candle_bollinger_bands(&active_candles, 8, 2.0));
    }

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 54rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-1",
                    style: "display: flex; flex-wrap: wrap; gap: 0.25rem;",
                    for (label , next_style) in [
                        ("Candlestick", CandleStyle::Candlestick),
                        ("OHLC Bar", CandleStyle::OhlcBar),
                    ] {
                        button {
                            r#type: "button",
                            class: pill_cls(candle_style() == next_style),
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| candle_style.set(next_style),
                            "{label}"
                        }
                    }
                    button {
                        r#type: "button",
                        class: pill_cls(use_ha()),
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| use_ha.set(!use_ha()),
                        "Heikin-Ashi"
                    }
                }
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-1",
                    style: "display: flex; flex-wrap: wrap; gap: 0.25rem;",
                    button {
                        r#type: "button",
                        class: pill_cls(show_sma()),
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| show_sma.set(!show_sma()),
                        "SMA(5)"
                    }
                    button {
                        r#type: "button",
                        class: pill_cls(show_ema()),
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| show_ema.set(!show_ema()),
                        "EMA(8)"
                    }
                    button {
                        r#type: "button",
                        class: pill_cls(show_bb()),
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| show_bb.set(!show_bb()),
                        "Bollinger Bands"
                    }
                }
            }

            Chart::Root {
                class: "dx-chart",
                kind: ChartKind::Candlestick,
                candle_style: candle_style(),
                candles: active_candles,
                candle_volumes: volumes,
                series: overlays,
                width: 720.0,
                height: 310.0,
                brush_enabled: true,
                y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}"))),
                Chart::Header {
                    Chart::Title {
                        description: "Pure-Rust technical indicators (SMA, EMA, Bollinger Bands, Heikin-Ashi) + lower volume pane".to_string(),
                        "ADRK / USD — Daily OHLC & Volume"
                    }
                    Chart::Legend {}
                }
                Chart::Canvas {}
                Chart::Tooltip {}
            }
        }
    }
}
