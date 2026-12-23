import { View } from "nsh";
import { CandlestickChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const HOURS = Array.from({ length: 24 }, (_, hour) => `${String(hour).padStart(2, "0")}:00`);
const CLOSES = [148, 144, 141, 143, 139, 146, 158, 171, 182, 178, 186, 191, 184, 188, 179, 172, 176, 168, 161, 164, 157, 152, 155, 149];
const PERIODS = CLOSES.map((close, i) => {
  const open = CLOSES[i - 1] ?? 151;
  return [open, Math.max(open, close) + 3 + ((i * 5) % 7), Math.min(open, close) - 2 - ((i * 3) % 6), close];
});
const LEGEND = copy.candlestick.legend.split(" | ");

/** 0224 CandlestickChart: each hour as `[open, high, low, close]`. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.candlestick.candles}>
        <View class="w-full max-w-xl">
          <CandlestickChart label={copy.candlestick.latency} values={PERIODS} ticks={HOURS} unit="ms" legend={LEGEND} />
        </View>
      </Section>
      <Section title={copy.candlestick.ohlc}>
        <View class="w-full max-w-xl">
          <CandlestickChart label={copy.candlestick.latency} values={PERIODS} ticks={HOURS} unit="ms" legend={LEGEND} variant="ohlc" />
        </View>
      </Section>
    </View>
  );
}
