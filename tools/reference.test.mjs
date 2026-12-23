import assert from "node:assert/strict";
import { test } from "node:test";
import { defaults, props, standalone } from "./reference.mjs";

const copy = { sections: { variants: "Variants" }, button: { names: "Save | Cancel", pressed: "Pressed {n} times", save: "Save" } };

const demo = `import { signal, View } from "nsh";
import { Button } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import take from "../assets/take.png?url";
import { copy, fill } from "../copy/buttons";
import { Section } from "../section";

const NAMES = copy.button.names.split(" | ");

/** 0001 Button: presses. */
export function Demo() {
  const b = copy.button;
  const n = signal(0);
  return (
    <Section title={copy.sections.variants}>
      <Button label={b.save} tooltip={fill(b.pressed, { n: n() })} />
      {NAMES.map((copy) => <Button label={copy} />)}
    </Section>
  );
}
`;

test("a demo stands alone: its copy in place, its sections as comments, no import from the gallery", () => {
  const code = standalone(demo, { copy });
  for (const part of ['const NAMES = ["Save","Cancel"];', 'label="Save"', "tooltip={`Pressed ${n()} times`}", "{/* Variants */}", 'from "./ely/aliases"', 'from "./gallery/assets/take.png?url"']) assert.ok(code.includes(part), `${part}\n${code}`);
  for (const part of ["../copy", "Section", "fill(", "const b =", "0001"]) assert.ok(!code.includes(part), `${part}\n${code}`);
});

test("a name that hides the copy is left alone", () => {
  assert.ok(standalone(demo, { copy }).includes("NAMES.map((copy) => <Button label={copy} />)"));
});

test("a second copy is in place too, whole or taken apart", () => {
  const source = 'import { copy } from "../copy/buttons";\nimport { copy as other } from "../copy/other";\nconst { looks } = other;\nexport const all = [copy.button.save, other.busy, looks.round];\n';
  const code = standalone(source, { copy, other: { busy: "Saving", looks: { round: "Round" } } });
  assert.ok(code.includes('["Save", "Saving", "Round"]'), code);
  assert.ok(!/looks|other/.test(code), code);
});

test("copy read by a key that is not fixed is an error", () => {
  assert.throws(() => standalone('import { copy } from "../copy/buttons";\nexport const text = (key: string) => copy[key];\n', { copy }), /not fixed/);
});

const types = `/** The look of a \`Knob\`; \`dial\` is the zero value. */
export type KnobVariant = "dial" | "bar";

export interface Bounds {
  /** The least. */
  min: number;
  /** The most. */
  max: number;
}

export interface Words {
  /** Turned up. */
  up: string;
  /** The marks. */
  marks: (string)[];
}

/** A knob. */
export declare const Knob: ((props: KnobProps) => JSX.Element);
export interface KnobProps extends ComponentHostProps {
  /** Its name. */
  label: string;
  /** Its values. */
  value?: (number)[];
  /** Its turns a minute. */
  rate?: number;
  /** Its bounds. */
  range?: Bounds;
  /** Its words. */
  words?: Words;
  /** The look. */
  variant?: KnobVariant;
  /** It turned. */
  onChange?: (event: { value: number }) => void;
}
`;

const rust = `pub enum KnobVariant {
    /// A dial.
    Dial,
    /// A bar.
    #[default]
    Bar,
}

impl Default for Bounds {
    /// 0 to 1.
    fn default() -> Self {
        Self { min: 0.0, max: 1.0 }
    }
}

pub struct KnobProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub value: Prop<Vec<f64>>,
    #[prop(default = 1_200.0)]
    pub rate: Prop<f32>,
    #[prop(default)]
    pub range: Prop<Bounds>,
    #[prop(default)]
    pub words: Prop<Words>,
    #[prop(default)]
    pub variant: Prop<KnobVariant>,
}
`;

test("props carry their type, their default as the code has it, and their meaning", () => {
  assert.deepEqual(props("Knob", types, rust, defaults([rust], types)), [
    ["label", "string", null, "Its name."],
    ["value", "number[]", "[]", "Its values."],
    ["rate", "number", "1200", "Its turns a minute."],
    ["range", "Bounds", "{ min: 0, max: 1 }", "Its bounds."],
    ["words", "Words", '{ up: "", marks: [] }', "Its words."],
    ["variant", '"dial" | "bar"', '"bar"', "The look."],
    ["onChange", "(event: { value: number }) => void", "", "It turned."],
  ]);
});
