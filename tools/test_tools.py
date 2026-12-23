import unittest

import ci
import color
import manifest
import source
import tokens

CATALOG = [
    {"number": "0001", "name": "Button", "zh": "按钮", "group": "buttons", "description": 'Runs a "primary" action.'},
    {"number": "0002", "name": "IconButton", "zh": "图标按钮", "group": "buttons", "description": "A glyph only."},
    {"number": "0003", "name": "Unbuilt", "zh": "未实现", "group": "inputs", "description": "Not built yet."},
]
BUTTON = '''//! 0001 Button: a press target.
pub enum ButtonVariant {
    /// Filled.
    #[default]
    Default,
    /// Alias 0002 IconButton: a glyph only.
    IconOnly,
}
pub struct ButtonProps {
    /// The label.
    pub label: Prop<SharedString>,
    /// The look.
    pub variant: Prop<ButtonVariant>,
}
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    nsh_base::button().hit_slop(touch_slop(size))
}
'''


def parsed(text=BUTTON):
    return source.parse(source.SRC / "styled" / "button.rs", text)


class Parse(unittest.TestCase):
    def test_reads_number_name_props_and_interaction(self):
        button = parsed()
        self.assertEqual((button.number, button.name, button.interactive), (1, "Button", True))
        self.assertEqual(button.props, [("label", "Prop<SharedString>"), ("variant", "Prop<ButtonVariant>")])

    def test_rejects_a_header_that_names_another_component(self):
        with self.assertRaisesRegex(ValueError, "header names Knob"):
            parsed(BUTTON.replace("0001 Button", "0001 Knob"))

    def test_snake_case_splits_acronyms(self):
        self.assertEqual([source.snake(n) for n in ("XYPad", "QrCode", "Button")], ["xy_pad", "qr_code", "button"])


class Manifest(unittest.TestCase):
    def test_an_alias_points_at_its_main_component(self):
        records = manifest.manifest(CATALOG, [parsed()])
        self.assertEqual(records[1]["aliasOf"], {"number": "0001", "name": "Button", "variant": "iconOnly"})
        self.assertIsNone(records[2]["source"])

    def test_an_alias_outside_the_catalog_fails(self):
        with self.assertRaisesRegex(ValueError, "not in the catalog"):
            manifest.aliases([parsed(BUTTON.replace("IconButton", "Nope"))], CATALOG)

    def test_a_catalog_entry_without_a_description_is_reported(self):
        absent = {key: value for key, value in CATALOG[0].items() if key != "description"}
        for entry in (absent, *(absent | {"description": empty} for empty in ("", "  ", None, 7))):
            self.assertEqual(manifest.check_catalog([], [entry]), ["0001 Button 没有说明"])

    def test_a_component_and_its_alias_each_carry_their_own_description(self):
        records = [r | {"demo": "gallery/demos/Button.tsx"} for r in manifest.manifest(CATALOG, [parsed()])]
        self.assertEqual([r["description"] for r in records], [e["description"] for e in CATALOG])
        pages = manifest.pages(records)
        self.assertIn(r'name: "Button", zh: "按钮", group: "buttons", description: "Runs a \"primary\" action.", source: "crates/ely-shadcn/src/styled/button.rs", aliasOf: null, load:', pages)
        self.assertIn('description: "A glyph only.", source: "crates/ely-shadcn/src/styled/button.rs", aliasOf: {"number": "0001", "name": "Button", "variant": "iconOnly"}, load:', pages)


class Color(unittest.TestCase):
    def test_oklch_and_hex_agree(self):
        self.assertEqual(color.to_hex(*color.parse("oklch(0.577 0.245 27.325)")), "#e7000b")
        self.assertEqual(color.to_hex(*color.parse("oklch(1 0 0 / 10%)")), "#ffffff1a")

    def test_contrast_is_wcags(self):
        self.assertAlmostEqual(color.contrast("#ffffff", "#000000"), 21)
        self.assertAlmostEqual(color.contrast("#737373", "#ffffff"), 4.74, places=2)

    def test_a_ring_drawn_at_half_strength_is_fitted_as_drawn(self):
        fitted = color.fit("#a1a1a1", ["#ffffff"], 3, 0.5)
        self.assertGreaterEqual(color.contrast(color.over(fitted, "#ffffff", 0.5), "#ffffff"), 3)

    def test_fit_keeps_a_passing_color_and_darkens_a_failing_one(self):
        self.assertEqual(color.fit("#111111", ["#ffffff"], 4.5), "#111111")
        fitted = color.fit("#a1a1a1", ["#ffffff", "#f5f5f5"], 4.5)
        self.assertGreaterEqual(color.contrast(fitted, "#f5f5f5"), 4.5)


class Tokens(unittest.TestCase):
    def test_every_theme_holds_every_contrast_pair(self):
        source_tokens, themes = tokens.load()
        self.assertEqual(len(themes), 24)
        for theme in themes:
            for mode in ("light", "dark"):
                self.assertEqual(tokens.failures(source_tokens, tokens.theme_roles(source_tokens, themes, theme, mode)), [], f"{theme} {mode}")

    def test_code_reads_on_every_surface_of_every_theme(self):
        source_tokens, themes = tokens.load()
        for theme in themes:
            css = tokens.css_vars(source_tokens, themes, theme)
            for mode in ("light", "dark"):
                faint = [(kind, on) for kind, look in css[mode]["syntax"].items() for on in source_tokens["syntax"]["on"] if color.contrast(look["color"], css[mode][on]) < 4.5]
                self.assertEqual(faint, [], f"{theme} {mode}")


class Checks(unittest.TestCase):
    def test_literals_are_reported_and_comments_are_not(self):
        self.assertEqual(ci.check_hardcoded([parsed()]), [])
        found = ci.check_hardcoded([parsed(BUTTON + "fn a() { view().p(px(4.0)).bg(rgb(0xffffff)) } // px(3.0)\n")])
        self.assertEqual(len(found), 3)

    def test_a_color_built_by_hand_is_reported_and_a_return_type_is_not(self):
        self.assertEqual(ci.check_hardcoded([parsed(BUTTON + "fn a(c: AdaptiveColor) -> Hsla {\n    color(c)\n}\n")]), [])
        self.assertEqual(len(ci.check_hardcoded([parsed(BUTTON + "fn a() -> Hsla {\n    Hsla { h: 0.0, s: 0.0, l: 0.0, a: 1.0 }\n}\n")])), 1)

    def test_the_industrial_look_is_reported_and_dropzones_keep_their_dashes(self):
        found = ci.check_leftovers([parsed(BUTTON.replace("a press target", "a vermilion press target") + "fn a() { view().border_dashed() }\n")], [])
        self.assertEqual([f.split(": ")[1] for f in found], ["工业风用语", "虚线"])
        dropzone = source.parse(source.SRC / "styled" / "dropzone.rs", BUTTON + "fn a() { view().border_dashed() }\n")
        self.assertEqual(ci.check_leftovers([dropzone], []), [])

    def test_an_interactive_component_without_a_touch_target_is_reported(self):
        lacking = parsed(BUTTON.replace(".hit_slop(touch_slop(size))", ""))
        self.assertEqual(ci.check_access([lacking]), ["button.rs: 0001 Button 缺 44pt 触控目标"])

    def test_only_an_imported_helper_that_brings_role_and_keys_counts(self):
        def using(helper):
            return parsed("use crate::{\n    styled::{\n        chart_legend::{%s},\n    },\n};\n" % helper + BUTTON.replace("nsh_base::button()", helper + "()"))
        self.assertEqual(ci.check_access([using("pick")]), [])
        self.assertEqual(ci.check_access([using("picked_name")]), ["button.rs: 0001 Button 缺 role", "button.rs: 0001 Button 缺 键盘"])

    def test_a_method_of_an_imported_type_counts_only_when_it_is_called(self):
        def using(call):
            return parsed("use crate::{\n    styled::{\n        mention_input::Suggesting,\n    },\n};\n" + BUTTON.replace("nsh_base::button()", call))
        self.assertEqual(ci.check_access([using("Suggesting::nothing()")]), ["button.rs: 0001 Button 缺 role", "button.rs: 0001 Button 缺 键盘"])
        self.assertEqual(ci.check_access([using("line.input().list()")]), [])

    def test_a_boolean_look_and_a_non_default_zero_value_are_reported(self):
        found = ci.check_props([parsed(BUTTON.replace("    #[default]\n", "").replace("pub label: Prop<SharedString>", "pub rounded: Prop<bool>"))])
        self.assertEqual(found, ["button.rs: Button.rounded 是布尔外观参数", "button.rs: ButtonVariant 的零值不是默认值"])

    def test_a_documented_zero_value_that_is_not_the_default_is_reported(self):
        documented = "/// The look of a [`Button`]; `{}` is the zero value.\npub enum ButtonVariant"
        self.assertEqual(ci.check_props([parsed(BUTTON.replace("pub enum ButtonVariant", documented.format("default")))]), [])
        self.assertEqual(ci.check_props([parsed(BUTTON.replace("pub enum ButtonVariant", documented.format("filled")))]), ["button.rs: ButtonVariant 的文档写零值是 filled，代码是 default"])


if __name__ == "__main__":
    unittest.main()
