use dioxus::prelude::*;
use dioxus_components::Chart;
use dioxus_components::chart::{CandlePoint, ChartKind, ChartRenderer};

fn generate_candles(days: usize) -> Vec<CandlePoint> {
    let mut out = Vec::with_capacity(days);
    let mut price = 148.0f64;
    for i in 0..days {
        let wave = ((i as f64 * 0.65).sin() * 4.2) + ((i as f64 * 1.3).cos() * 2.1);
        let open = price;
        let close = (open + wave + 0.65).max(110.0);
        let high = open.max(close) + 2.4 + ((i % 4) as f64 * 0.9);
        let low = (open.min(close) - 2.1 - ((i % 3) as f64 * 0.8)).max(100.0);
        out.push(CandlePoint::new(format!("D{}", i + 1), open, high, low, close));
        price = close;
    }
    out
}

fn btn_cls(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 font-mono text-xs font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent px-2.5 py-1 font-mono text-xs text-foreground-muted hover:text-foreground"
    }
}

#[component]
pub fn Demo() -> Element {
    let mut days = use_signal(|| 20usize);
    let mut renderer = use_signal(|| ChartRenderer::Svg);

    let candles = generate_candles(days());
    let first_open = candles.first().map(|c| c.open).unwrap_or(0.0);
    let last_close = candles.last().map(|c| c.close).unwrap_or(0.0);
    let period_high = candles.iter().map(|c| c.high).fold(f64::MIN, f64::max);
    let period_low = candles.iter().map(|c| c.low).fold(f64::MAX, f64::min);
    let pct_change = if first_open > 0.0 {
        ((last_close - first_open) / first_open) * 100.0
    } else {
        0.0
    };

    rsx! {
        div { class: "flex w-full max-w-4xl flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex flex-wrap items-center justify-between gap-2.5",
                div { class: "flex flex-wrap items-center gap-4 font-mono text-xs tabular-nums",
                    span { class: "font-semibold text-foreground", "DXUI / USD" }
                    span { class: "text-foreground-muted", "O: {first_open:.2}" }
                    span { class: "text-foreground-muted", "H: {period_high:.2}" }
                    span { class: "text-foreground-muted", "L: {period_low:.2}" }
                    span { class: "font-semibold text-foreground", "C: {last_close:.2}" }
                    span {
                        class: if pct_change >= 0.0 { "font-semibold text-[var(--secondary-success-color)]" } else { "font-semibold text-rose-500" },
                        if pct_change >= 0.0 { "+{pct_change:.1}%" } else { "{pct_change:.1}%" }
                    }
                }
                div { class: "flex items-center gap-2",
                    div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        for window in [10usize, 20usize, 30usize] {
                            button {
                                r#type: "button",
                                class: btn_cls(days() == window),
                                onclick: move |_| days.set(window),
                                "{window}D"
                            }
                        }
                    }
                    div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        button {
                            r#type: "button",
                            class: btn_cls(renderer() == ChartRenderer::Svg),
                            onclick: move |_| renderer.set(ChartRenderer::Svg),
                            "SVG"
                        }
                        button {
                            r#type: "button",
                            class: btn_cls(renderer() == ChartRenderer::Canvas),
                            onclick: move |_| renderer.set(ChartRenderer::Canvas),
                            "Canvas"
                        }
                    }
                }
            }

            Chart::Root {
                kind: ChartKind::Candlestick,
                renderer,
                width: 680.0,
                height: 300.0,
                candles,
                Chart::Header {
                    Chart::Title { "OHLC Price Action ({days()} Sessions)" }
                }
                Chart::Canvas {}
                Chart::Tooltip {}
            }
        }
    }
}
