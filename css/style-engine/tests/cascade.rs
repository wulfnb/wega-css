//! The cascade of parsed documents. Expected values come from css-cascade-5, css-variables-1
//! and the rendering section of HTML.
use std::{cell::RefCell, rc::Rc};
use wega_css_parser::StyleSheet;
use wega_css_values::*;
use wega_dom::{Document, DocumentView, NodeView};
use wega_html::{HtmlDiagnostic, ParseReport, Parser, Step};
use wega_style::{ComputedStyle, resolve_computed_style};

struct Quiet;
impl ParseReport for Quiet {
    fn warning(&self, _: HtmlDiagnostic<'_>) {}
}

/// The computed style of `#t` in `<body>`, resolved from the root down.
fn style_with(sheets: &[&str], body: &str) -> ComputedStyle {
    let document = Rc::new(RefCell::new(Document::new(
        url::Url::parse("https://wega.test/").unwrap(),
    )));
    let html = format!("<!doctype html><body>{body}");
    let mut parser = Parser::new(document.clone(), &html, 30_000, Quiet);
    assert!(matches!(parser.step(), Step::Finished));
    let document = document.borrow();
    let sheets: Vec<_> = sheets.iter().map(|css| StyleSheet::parse(css)).collect();
    let sheets: Vec<_> = sheets.iter().collect();
    let mut path = vec![document.element_by_id("t").unwrap()];
    while let Some(parent) = document.node(path[path.len() - 1]).unwrap().parent() {
        path.push(parent);
    }
    let mut style = None;
    for key in path.into_iter().rev().skip(1) {
        style = Some(resolve_computed_style(
            &*document,
            key,
            style.as_ref(),
            &sheets,
            None,
        ));
    }
    style.unwrap()
}
fn style(css: &str, body: &str) -> ComputedStyle {
    style_with(&[css], body)
}
/// `color` as `[r, g, b]`: each test colors `#t` and asks which rule won.
fn color(css: &str, body: &str) -> [u8; 3] {
    let color = style(css, body).color;
    [color.r, color.g, color.b]
}
/// A length of `style` in px; `em` lengths are kept until layout.
fn px(style: &ComputedStyle, length: Length) -> f64 {
    length.resolve(0.0, style.font_size, style.root_font_size)
}
const RED: [u8; 3] = [255, 0, 0];
const LIME: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const BLACK: [u8; 3] = [0, 0, 0];

#[test]
fn higher_specificity_wins_in_either_order() {
    let body = "<p id=t class='a b' title=x>";
    for (winner, loser) in [
        ("#t", "p.a.b[title]"),
        (".a", "html body p"),
        ("[title]", "p"),
        ("p.a", ".a"),
        (".a.b", "p.a"),
        (":is(#t, p)", ".a.b"),
        ("p:not(#x)", ".a.b"),
        (".a", "p:where(#t)"),
        ("p:first-child", "p"),
    ] {
        let winner = format!("{winner} {{ color: lime }}");
        let loser = format!("{loser} {{ color: red }}");
        assert_eq!(color(&format!("{winner}{loser}"), body), LIME, "{winner}");
        assert_eq!(color(&format!("{loser}{winner}"), body), LIME, "{winner}");
    }
}

#[test]
fn a_list_counts_only_the_selector_that_matches() {
    let css = ".a { color: lime } p, #other { color: red }";
    assert_eq!(color(css, "<p id=t class=a>"), LIME);
}

#[test]
fn later_rules_win_at_equal_specificity_within_and_across_sheets() {
    let body = "<p id=t class='a b'>";
    assert_eq!(color(".a { color: red } .b { color: lime }", body), LIME);
    assert_eq!(color(".b { color: red } .a { color: lime }", body), LIME);
    assert_eq!(color("p { color: red; color: lime }", body), LIME);
    let sheets = [".a { color: red }", ".b { color: lime }"];
    assert_eq!(style_with(&sheets, body).color.g, 255);
    // An invalid declaration is ignored, it does not replace the valid one.
    assert_eq!(color("p { color: lime; color: nonsense }", body), LIME);
    assert_eq!(color("p { color: lime; colour: red }", body), LIME);
}

#[test]
fn important_beats_specificity_order_and_the_style_attribute() {
    assert_eq!(
        color("p { color: lime !important } #t { color: red }", "<p id=t>"),
        LIME
    );
    assert_eq!(
        color(
            "p { color: lime !important }",
            "<p id=t style='color: red'>"
        ),
        LIME
    );
    assert_eq!(
        color(
            "#t { color: red !important }",
            "<p id=t style='color: lime !important'>"
        ),
        LIME
    );
    // Among important declarations specificity counts again.
    assert_eq!(
        color(
            "#t { color: lime !important } p { color: red !important }",
            "<p id=t>"
        ),
        LIME
    );
    // Every longhand of an important shorthand is important.
    let css = "p { margin: 1px !important } #t { margin-left: 9px }";
    assert_eq!(style(css, "<p id=t>").margin.left, Length::Px(1.0));
}

#[test]
fn the_style_attribute_beats_every_normal_rule() {
    let css = "#t#t#t { color: red }";
    assert_eq!(color(css, "<p id=t style='color: lime'>"), LIME);
}

#[test]
fn important_reverses_the_order_of_layers() {
    let body = "<p id=t>";
    let css = "@layer a, b; @layer b { p { color: lime } } @layer a { #t { color: red } }";
    assert_eq!(color(css, body), LIME, "the later layer wins");
    let css = "p { color: lime } @layer a { #t { color: red } }";
    assert_eq!(color(css, body), LIME, "unlayered rules win");
    let css = "@layer a { p { color: lime !important } } #t { color: red !important }";
    assert_eq!(color(css, body), LIME, "important layers win");
    let css = "@layer a { p { color: lime !important } } @layer b { #t { color: red !important } }";
    assert_eq!(color(css, body), LIME, "the earlier important layer wins");
    let css = "@layer a { #t { color: red !important } }";
    let inline = "<p id=t style='color: lime !important'>";
    assert_eq!(
        color(css, inline),
        LIME,
        "the attribute is not part of a layer"
    );
}

#[test]
fn only_inherited_properties_pass_to_children() {
    let css = "div { color: lime; font-size: 20px; text-align: right; width: 50px;
        margin-left: 7px; padding-left: 7px; background-color: red; opacity: 0.5 }";
    let child = style(css, "<div><span id=t>");
    assert_eq!([child.color.r, child.color.g, child.color.b], LIME);
    assert_eq!(child.font_size, 20.0);
    assert_eq!(child.text_align, TextAlign::Right);
    assert_eq!(child.width, Length::Auto);
    assert_eq!(child.margin.left, Length::Px(0.0));
    assert_eq!(child.padding.left, Length::Px(0.0));
    assert_eq!(child.background_color.a, 0);
    assert_eq!(child.opacity, 1.0);
}

#[test]
fn a_rule_for_the_element_beats_an_important_inherited_value() {
    let css = "div { color: red !important } * { color: lime }";
    assert_eq!(color(css, "<div><span id=t>"), LIME);
}

#[test]
fn css_wide_keywords() {
    let body = "<div style='color: lime; margin-left: 5px'><p id=t style='color: red'>";
    let with = |declaration: &str| style(&format!("#t {{ {declaration} !important }}"), body);
    let rgb = |s: &ComputedStyle| [s.color.r, s.color.g, s.color.b];
    assert_eq!(rgb(&with("color: inherit")), LIME);
    assert_eq!(rgb(&with("color: unset")), LIME, "color is inherited");
    assert_eq!(rgb(&with("color: initial")), BLACK);
    assert_eq!(with("margin-left: inherit").margin.left, Length::Px(5.0));
    assert_eq!(with("margin-left: unset").margin.left, Length::Px(0.0));
    assert_eq!(with("display: initial").display, Display::Inline);
    assert_eq!(with("display: revert").display, Display::Block);
}

#[test]
fn wide_keywords_apply_to_sides_shorthands_and_logical_names() {
    let parent = "font-size: 20px; margin: 1em 2px 3px 4px; padding: 5px; border: 6px solid red;
        float: left; column-gap: 7px; background: url(a.png) lime";
    let child = |declarations: &str| {
        style(
            "p { font-size: 10px }",
            &format!("<div style='{parent}'><p id=t style='{declarations}'>"),
        )
    };
    let s = child(
        "margin: inherit; padding-inline-start: INHERIT; border: inherit; float: inherit;
        gap: inherit; background: inherit",
    );
    assert_eq!(px(&s, s.margin.top), 20.0, "1em of the parent's font");
    assert_eq!(s.margin.left, Length::Px(4.0));
    assert_eq!(
        (s.padding.left, s.padding.right),
        (Length::Px(5.0), Length::Px(0.0))
    );
    assert_eq!((s.borders.top.width, s.borders.top.color.r), (6.0, 255));
    assert_eq!(s.float, Float::Left);
    assert_eq!(s.column_gap, 7.0);
    assert!(s.background_image.is_some());
    assert_eq!(s.background_color.g, 255);

    let s = child(
        "margin: 9px; margin-left: initial; border: 9px solid red; border-top: unset;
        border-left-width: initial; float: right; float: unset; gap: 9px; row-gap: initial;
        background: url(a.png) red; background: initial",
    );
    assert_eq!(
        (s.margin.left, s.margin.right),
        (Length::Px(0.0), Length::Px(9.0))
    );
    assert_eq!(s.borders.top.width, 0.0, "no style, no width");
    assert_eq!(s.borders.left.width, 3.0, "medium");
    assert_eq!(s.borders.right.width, 9.0);
    assert_eq!(s.float, Float::None);
    assert_eq!((s.row_gap, s.column_gap), (0.0, 9.0));
    assert!(s.background_image.is_none());
    assert_eq!(s.background_color.a, 0);
}

#[test]
fn relative_sizes_use_the_font_of_the_right_element() {
    let css = "div { font-size: 20px } #t { font-size: 2em; margin-left: 1em; padding-left: 1rem }";
    let style = style(css, "<div><p id=t>");
    assert_eq!(style.font_size, 40.0, "em in font-size is the parent's");
    assert_eq!(px(&style, style.margin.left), 40.0, "elsewhere its own");
    assert_eq!(px(&style, style.padding.left), 16.0, "rem is the root's");
}

#[test]
fn variables_inherit_and_follow_the_cascade() {
    let body = "<div><p id=t class=a>";
    let css = "div { --c: lime } p { color: var(--c) }";
    assert_eq!(color(css, body), LIME);
    let css = "p { color: var(--c); --c: red } .a { --c: lime }";
    assert_eq!(color(css, body), LIME, "the winning --c is used");
    let css = "div { --c: red; --d: var(--c) } p { --c: blue; color: var(--d) }";
    assert_eq!(color(css, body), RED, "substituted where it is declared");
    let css = "div { --C: red; --c: lime } p { color: var(--c) }";
    assert_eq!(color(css, body), LIME, "names are case-sensitive");
}

#[test]
fn variable_fallbacks() {
    let body = "<div style='color: blue'><p id=t>";
    let p = |value: &str| {
        color(
            &format!("#t {{ color: red }} #t {{ color: {value} }}"),
            body,
        )
    };
    assert_eq!(p("var(--none, lime)"), LIME);
    assert_eq!(p("var(--none, var(--neither, lime))"), LIME);
    assert_eq!(
        p("rgb(var(--none, 0, 255, 0))"),
        LIME,
        "commas belong to it"
    );
    // Invalid at computed-value time: as `unset`, and not as the earlier declaration.
    assert_eq!(p("var(--none)"), BLUE);
    assert_eq!(p("var(--none,)"), BLUE);
    let css = "#t { --c: 20px; color: red; color: var(--c, lime) }";
    assert_eq!(color(css, body), BLUE, "no fallback for a set variable");
    let css = "#t { --c: initial; color: var(--c, lime) }";
    assert_eq!(color(css, body), LIME, "initial leaves it unset");
}

#[test]
fn variable_cycles_are_invalid_and_do_not_affect_others() {
    let css = "#t { --a: var(--b); --b: var(--a); --c: lime;
        color: var(--a, var(--c)); margin-left: var(--a); padding-left: 3px }";
    let style = style(css, "<p id=t>");
    assert_eq!([style.color.r, style.color.g, style.color.b], LIME);
    assert_eq!(style.margin.left, Length::Px(0.0));
    assert_eq!(style.padding.left, Length::Px(3.0));
    assert_eq!(
        color("#t { --a: var(--a); color: var(--a, lime) }", "<p id=t>"),
        LIME
    );
}

#[test]
fn a_shorthand_with_a_variable_keeps_its_place_in_the_cascade() {
    let css = ":root { --m: 1px 2px } #t { margin: var(--m); margin-left: 9px }";
    let margin = style(css, "<p id=t>").margin;
    assert_eq!(
        (margin.top, margin.right, margin.left),
        (Length::Px(1.0), Length::Px(2.0), Length::Px(9.0))
    );
    let css = ":root { --m: 1px 2px } #t { margin-left: 9px; margin: var(--m) }";
    assert_eq!(style(css, "<p id=t>").margin.left, Length::Px(2.0));
}

#[test]
fn the_default_stylesheet_gives_way_to_any_author_rule() {
    let heading = style("", "<h1 id=t>");
    assert_eq!(heading.display, Display::Block);
    assert_eq!(heading.font_size, 32.0);
    assert_eq!(heading.font_weight, 700.0);
    assert_eq!(px(&heading, heading.margin.top), 0.67 * 32.0);
    assert_eq!(style("", "<b id=t>").font_weight, 700.0);
    assert_eq!(style("", "<ul><li id=t>").display, Display::ListItem);
    assert_eq!(style("", "<p id=t hidden>").display, Display::None);
    let css = "* { font-size: 10px; font-weight: 400; display: inline }";
    let heading = style(css, "<h1 id=t hidden>");
    assert_eq!(heading.font_size, 10.0);
    assert_eq!(heading.font_weight, 400.0);
    assert_eq!(heading.display, Display::Inline);
}

#[test]
fn important_default_rules_cannot_be_overridden() {
    let css = "input { display: block !important }";
    let body = "<input id=t type=hidden style='display: block !important'>";
    assert_eq!(style(css, body).display, Display::None);
}

#[test]
fn body_inherits_text_properties_from_the_root() {
    let css = "html { color: lime; font-size: 20px; line-height: 2 }";
    let text = style(css, "<div id=t>");
    assert_eq!([text.color.r, text.color.g, text.color.b], LIME);
    assert_eq!(text.font_size, 20.0);
    assert_eq!(text.line_height, 40.0);
}

#[test]
fn presentational_attributes_lose_to_any_author_rule() {
    let font = "<font id=t color=red>";
    assert_eq!(color("", font), RED);
    assert_eq!(color(":where(font) { color: lime }", font), LIME);
}
