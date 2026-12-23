// Writer's copy, verbatim.
import { shared } from "./shared";

export const copy = {
  ...shared,
  linechart: {
    line: "Line",
    area: "Area",
    live: "Live",
    requests: "Edge requests",
    bandwidth: "Daily bandwidth",
    latency: "P95 response time",
    environments: "Production | Preview",
    sources: "Edge cache | Origin",
  },
  barchart: {
    grouped: "Grouped",
    stacked: "Stacked",
    histogram: "Histogram",
    minutes: "Build minutes by project",
    bandwidth: "Bandwidth by project",
    kinds: "Static | Functions | Images",
    durations: "Build durations",
    builds: "builds",
  },
  piechart: {
    donut: "Donut",
    pie: "Pie",
    regions: "Requests by region",
    total: "Requests",
    devices: "Visits by device",
    kinds: "Desktop | Mobile | Tablet",
  },
  scatterchart: {
    scatter: "Scatter",
    bubble: "Bubble",
    builds: "Build time vs. bundle size",
    frameworks: "Static | Server",
    functions: "Duration vs. memory",
    calls: "calls",
  },
  heatmap: {
    cells: "Cells",
    dots: "Dots",
    requests: "Requests by day and hour",
    days: "Mon | Tue | Wed | Thu | Fri | Sat | Sun",
    low: "Low",
    high: "High",
  },
  radarchart: {
    filled: "Filled",
    outline: "Outline",
    scores: "Page quality scores",
    axes: "Performance | Accessibility | SEO | Caching | Security | Reliability",
    pages: "Storefront | Checkout",
  },
  sparkline: {
    metrics: "Requests | Response time | Error rate",
  },
  boxplot: {
    box: "Box",
    points: "Points",
    latency: "Response time by region",
    stats: "Low whisker | Lower quartile | Median | Upper quartile | High whisker",
  },
  candlestick: {
    candles: "Candles",
    ohlc: "OHLC bars",
    latency: "Hourly P95 response time",
    legend: "Up | Down | Open | High | Low | Close",
  },
  treemap: {
    tiles: "Tiles",
    outline: "Outlined",
    packages: "Bundle size by package",
  },
  sankey: {
    flow: "Filled",
    outline: "Outlined",
    traffic: "Edge traffic routing",
    nodes: "Browsers | API clients | Bots | Firewall | Cache | Functions | Blocked",
  },
  funnel: {
    centered: "Centered",
    steps: "Steps",
    deployments: "Weekly deployment funnel",
    stages: "Pushed | Built | Checked | Previewed | Promoted",
    unit: "deployments",
  },
  gauge: {
    bandwidth: "Plan bandwidth",
    cpu: "CPU load",
  },
  legend: {
    row: "Row",
    column: "Column",
    label: "Chart series",
    hidden_a11y: "hidden",
  },
  charttooltip: {
    time: "Thu, 14:00",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
};
