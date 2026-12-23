import unittest

import ci
import manifest
import source

CATALOG = [
    {"number": "0001", "name": "Button", "zh": "按钮", "group": "buttons"},
    {"number": "0002", "name": "IconButton", "zh": "图标按钮", "group": "buttons"},
    {"number": "0003", "name": "Unbuilt", "zh": "未实现", "group": "inputs"},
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


class Checks(unittest.TestCase):
    def test_literals_are_reported_and_comments_are_not(self):
        self.assertEqual(ci.check_hardcoded([parsed()]), [])
        found = ci.check_hardcoded([parsed(BUTTON + "fn a() { view().p(px(4.0)).bg(rgb(0xffffff)) } // px(3.0)\n")])
        self.assertEqual(len(found), 3)

    def test_an_interactive_component_without_a_touch_target_is_reported(self):
        lacking = parsed(BUTTON.replace(".hit_slop(touch_slop(size))", ""))
        self.assertEqual(ci.check_access([lacking]), ["button.rs: 0001 Button 缺 44pt 触控目标"])

    def test_a_boolean_look_and_a_non_default_zero_value_are_reported(self):
        found = ci.check_props([parsed(BUTTON.replace("    #[default]\n", "").replace("pub label: Prop<SharedString>", "pub rounded: Prop<bool>"))])
        self.assertEqual(found, ["button.rs: Button.rounded 是布尔外观参数", "button.rs: ButtonVariant 的零值不是默认值"])


if __name__ == "__main__":
    unittest.main()
