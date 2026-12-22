# Plot and chart scenario contract

The Plot catalog page mounts the 21 scenarios below in the TSX gallery, each
with its own axes, grid, labels, interaction and accessible description. The
list mirrors the official NSH gallery's Charts page and is the scenario set in
`examples/gallery/src/plot-demos.tsx`. The gallery groups them into three
filter groups: Market and time series (6), Part-to-whole and structure (8) and
Comparison and analysis (7).

## Market and time series

| Scenario | Behavior |
|---|---|
| Live price | Simulated tick each second on a streaming line with a rolling high-low channel, Pause/Resume, newest point, high/low/range readout and pointer/keyboard readout. |
| Order book depth | Cumulative step areas on both sides of the spread, hover side readout, depth range toggle (10, 20 or 40 ticks). |
| Drawdown | Portfolio value line over an underwater drawdown plot sharing one hover row, worst underwater run shaded, day readout. |
| Daily candles | Open-close bodies over high-low wicks with a matching volume plot, candle period toggle (1M, 2M, 3M) and day readout. |
| Volume and price | Volume bars and a close line on aligned dual y scales, period toggle (1M, 6M, 2Y). |
| Revenue and margin | Revenue bars on the left scale and net margin line on the right with zero aligned, business segment toggle (Cloud, Devices). |

## Part-to-whole and structure

| Scenario | Behavior |
|---|---|
| Capacity | Three arc ring gauges (Compute, Memory, Network) with period toggle (Now, 24h peak, 7d peak) and numeric readout. |
| Revenue by region | Donut and pie views with labeled slices, keyboard-readable slices, hover readout and shape toggle (Donut, Pie). |
| Sales | Grouped and stacked monthly online/in-store bars, per-bar and per-stack values and bar layout toggle (Side by side, Stacked). |
| Profit bridge | Waterfall bars for revenue, signed costs/gains, totals and net profit, with quarter toggle (1Q26–4Q26). |
| Conversion funnel | Centered stage bars on one shared scale, conversion/drop labels and channel toggle (All, App, Web). |
| Income flows | Sankey from product and service segments through revenue and profit accounts to net income, with quarter toggle (Q3, Q4). |
| Market map | Sector treemap of stocks sized by market cap and colored by period return, with period toggle (Day, Week, Month) and diverging legend. |
| Allocation | Nested treemap of asset classes and positions in a live hierarchy, with snapshot toggle (Today, A year ago) and hover tooltip. |

## Comparison and analysis

| Scenario | Behavior |
|---|---|
| Risk vs return | Bubbles sized by market cap across volatility and annualized return, S&P 500 benchmark quadrants, hover/keyboard readout and period toggle (1Y, 3Y, 5Y). |
| Price targets | Dot plot of analyst mean targets, three-month-ago range and low-to-high street range as a list toggle (Semis, Software, Banks) with hover/keyboard stock readout. |
| Holdings correlation | Heatmap matrix of pairwise daily-return correlation with hover/keyboard pair readout and lookback toggle (1 year, 3 years). |
| Monthly returns | Calendar heatmap by year and month with compounded year totals at the right and symbol toggle (S&P 500, NVDA). |
| Trading activity | Weekday by half-hour trade-count heatmap with market toggle (US, HK); the HK view shows the lunch closure gaps. |
| Factor exposure | Multi-series radar of six portfolio factors against a benchmark, with benchmark toggle (vs Index, vs Peers) and nearest-factor readout. |
| Watchlist | Sparkline rows for the followed symbols with period toggle (1D, 1W, 1M) and accessible value summaries. |

## Shared quality bar

- No ASCII mirror overlay stands in for native Plot paint.
- Every chart uses printable-ASCII labels and theme tokens.
- Every chart has one accessible label and readable values; interactive plots
  expose the hovered row as an accessibility value.
- Pointer hover and keyboard focus report the same underlying row.
- Toggles preserve the chart's scale semantics and update labels.
- Charts fill their card width and reflow at compact widths; the Plot page's
  group filters and controls stay touch-sized.

## Reusable recipes

The Rust crate also exports and registers `WaterfallChart`, `FunnelChart`,
`CandlestickChart`, `HeatmapChart` and `RadarChart`. They use the same native
Plot engine, events, motion and accessibility behavior as the raw plot marks.
The showcase composes the scenarios directly so each keeps its own data model,
while the recipes provide compact APIs for application code. The Plot page's
usage snippet shows the recipes; they are not separate catalog pages.
