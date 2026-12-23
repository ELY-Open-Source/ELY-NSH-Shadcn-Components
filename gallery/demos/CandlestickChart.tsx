import { View } from "nsh";
import { CandlestickChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const PERIODS = Array.from({ length: 16 }, (_, i) => {
  const open = 12 + Math.sin(i / 2.2) * 0.6;
  const close = open + Math.sin(i * 1.9) * 0.4;
  return [open, Math.max(open, close) + 0.15 + (i % 3) * 0.05, Math.min(open, close) - 0.12 - (i % 4) * 0.04, close].map((v) => Math.round(v * 100) / 100);
});
const TICKS = PERIODS.map((_, i) => `${String(i).padStart(2, "0")}`);
const LEGEND = [copy.candlestick.rise, copy.candlestick.fall];

/** 0224 CandlestickChart: candles grow in one period after another; rises stay hollow, falls fill vermilion. Ohlc ticks the open and close on a wick. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <CandlestickChart label={copy.candlestick.label} values={PERIODS} ticks={TICKS} unit={copy.candlestick.unit} legend={LEGEND} />
          <CandlestickChart label={copy.candlestick.label} values={PERIODS} ticks={TICKS} unit={copy.candlestick.unit} legend={LEGEND} variant="ohlc" />
        </View>
      </Section>
    </View>
  );
}
