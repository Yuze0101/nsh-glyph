import type { JSX } from "nsh";
import { signal, Text, View } from "nsh";
import { Badge, Button } from "nsh-glyph";
import {
  AnalysisCorrelationMatrix,
  AnalysisFactorRadar,
  AnalysisMonthlyReturns,
  AnalysisPriceTargets,
  AnalysisRiskReturn,
  AnalysisTradingActivity,
  AnalysisWatchlist,
} from "./chart-demos/analysis";
import {
  MarketCandles,
  MarketDrawdown,
  MarketLivePrice,
  MarketOrderBookDepth,
  MarketRevenueMargin,
  MarketVolumePrice,
} from "./chart-demos/market";
import {
  StructureAllocationMap,
  StructureCapacityRings,
  StructureConversionFunnel,
  StructureIncomeFlows,
  StructureMarketMap,
  StructureProfitBridge,
  StructureRevenueShare,
  StructureSalesBars,
} from "./chart-demos/structure";
import { Eyebrow, Muted } from "./ui";

type PlotScenario = {
  id: string;
  code: string;
  title: string;
  group: string;
  note: string;
  render: () => JSX.Element;
};

const SCENARIOS: PlotScenario[] = [
  { id: "live-price", code: "01", title: "Live price", group: "Market and time series", note: "Streaming line with a rolling high-low channel and a pauseable tick.", render: () => <MarketLivePrice /> },
  { id: "order-book-depth", code: "02", title: "Order book depth", group: "Market and time series", note: "Step areas on both sides of the spread, with range and side readouts.", render: () => <MarketOrderBookDepth /> },
  { id: "drawdown", code: "03", title: "Drawdown", group: "Market and time series", note: "Portfolio value over its underwater plot, with the worst run marked.", render: () => <MarketDrawdown /> },
  { id: "daily-candles", code: "04", title: "Daily candles", group: "Market and time series", note: "Open-close bodies, high-low wicks and matching volume bands.", render: () => <MarketCandles /> },
  { id: "volume-and-price", code: "05", title: "Volume and price", group: "Market and time series", note: "Shares and close price on aligned dual scales.", render: () => <MarketVolumePrice /> },
  { id: "revenue-and-margin", code: "06", title: "Revenue and margin", group: "Market and time series", note: "Revenue bars and net margin share one zero line across five quarters.", render: () => <MarketRevenueMargin /> },
  { id: "capacity", code: "07", title: "Capacity", group: "Part-to-whole and structure", note: "Rings of live load against each resource limit.", render: () => <StructureCapacityRings /> },
  { id: "revenue-by-region", code: "08", title: "Revenue by region", group: "Part-to-whole and structure", note: "Donut and pie views with labeled, keyboard-readable slices.", render: () => <StructureRevenueShare /> },
  { id: "sales", code: "09", title: "Sales", group: "Part-to-whole and structure", note: "Grouped and stacked monthly sales with channel mix.", render: () => <StructureSalesBars /> },
  { id: "profit-bridge", code: "10", title: "Profit bridge", group: "Part-to-whole and structure", note: "Revenue walks through signed changes to net profit.", render: () => <StructureProfitBridge /> },
  { id: "conversion-funnel", code: "11", title: "Conversion funnel", group: "Part-to-whole and structure", note: "Stage widths, drop-offs and channel switching on one scale.", render: () => <StructureConversionFunnel /> },
  { id: "income-flows", code: "12", title: "Income flows", group: "Part-to-whole and structure", note: "Segments feed revenue, profit and net income in one Sankey.", render: () => <StructureIncomeFlows /> },
  { id: "market-map", code: "13", title: "Market map", group: "Part-to-whole and structure", note: "Sector treemap sized by cap and colored by period return.", render: () => <StructureMarketMap /> },
  { id: "allocation", code: "14", title: "Allocation", group: "Part-to-whole and structure", note: "A live asset hierarchy, from today to a year ago.", render: () => <StructureAllocationMap /> },
  { id: "risk-vs-return", code: "15", title: "Risk vs return", group: "Comparison and analysis", note: "Holdings as market-cap bubbles across volatility and return.", render: () => <AnalysisRiskReturn /> },
  { id: "price-targets", code: "16", title: "Price targets", group: "Comparison and analysis", note: "Analyst targets, street range and prior mean in one readout.", render: () => <AnalysisPriceTargets /> },
  { id: "holdings-correlation", code: "17", title: "Holdings correlation", group: "Comparison and analysis", note: "Pairwise daily-return correlation across the holdings.", render: () => <AnalysisCorrelationMatrix /> },
  { id: "monthly-returns", code: "18", title: "Monthly returns", group: "Comparison and analysis", note: "A year-by-month heatmap with compounded annual totals.", render: () => <AnalysisMonthlyReturns /> },
  { id: "trading-activity", code: "19", title: "Trading activity", group: "Comparison and analysis", note: "Half-hour trade counts across the trading week.", render: () => <AnalysisTradingActivity /> },
  { id: "factor-exposure", code: "20", title: "Factor exposure", group: "Comparison and analysis", note: "Portfolio and index factors on a shared radar.", render: () => <AnalysisFactorRadar /> },
  { id: "watchlist", code: "21", title: "Watchlist", group: "Comparison and analysis", note: "Compact sparklines for every followed symbol.", render: () => <AnalysisWatchlist /> },
];

const GROUPS = [
  { index: "01", title: "Market and time series", note: "Streaming and historical market charts: line, depth, drawdown, candles, dual-axis volume and segment margins." },
  { index: "02", title: "Part-to-whole and structure", note: "Rings, pies, grouped and stacked bars, waterfalls, funnels, flows, treemaps and allocation maps." },
  { index: "03", title: "Comparison and analysis", note: "Risk and return, analyst targets, correlation, seasonality, activity, factor exposure and sparkline watchlists." },
];

export function PlotDemo() {
  const filterGroup = signal<string>("All");
  const shownGroups = () =>
    filterGroup() === "All" ? GROUPS : GROUPS.filter((g) => g.title === filterGroup());

  return (
    <View class="gap-8">
      <View class="flex-row flex-wrap items-center justify-between gap-3 border border-border bg-card p-3">
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label={`All (${SCENARIOS.length})`}
            size="sm"
            variant={filterGroup() === "All" ? "default" : "outline"}
            onPress={() => filterGroup.set("All")}
          />
          {GROUPS.map((g) => {
            const count = SCENARIOS.filter((s) => s.group === g.title).length;
            return (
              <Button
                label={`${g.index} ${g.title} (${count})`}
                size="sm"
                variant={filterGroup() === g.title ? "default" : "outline"}
                onPress={() => filterGroup.set(g.title)}
              />
            );
          })}
        </View>
        <Badge label={`${SCENARIOS.length} live plots`} variant="accent" />
      </View>

      {shownGroups().map((group) => {
        const items = SCENARIOS.filter((s) => s.group === group.title);
        return (
          <View class="gap-4">
            <View class="gap-1 border-b border-border pb-3">
              <Eyebrow>{`${group.index} / ${group.title}`}</Eyebrow>
              <Text class="font-display text-2xl tracking-tight">{group.title}</Text>
              <Muted>{group.note}</Muted>
            </View>
            <View class="gap-6">
              {items.map((scenario) => (
                <View class="gap-2">
                  <View class="flex-row flex-wrap items-center justify-between gap-2">
                    <Text class="font-mono text-xs font-bold text-foreground">
                      {`${scenario.code} · ${scenario.title}`}
                    </Text>
                    <Text class="font-mono text-[11px] text-muted-foreground">{scenario.note}</Text>
                  </View>
                  {scenario.render()}
                </View>
              ))}
            </View>
          </View>
        );
      })}
    </View>
  );
}
