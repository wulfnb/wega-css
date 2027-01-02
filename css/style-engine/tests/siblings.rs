//! Selectors about siblings, in short and in long lists: a long one takes another path.
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};
use wega_css_selectors::{ComplexSelector, parse_selector_list};
use wega_dom::{
    Document, DocumentMutation, DocumentView, Mutator, NodeKey, NodeKind, NodeView, preorder,
};
use wega_html::{HtmlDiagnostic, ParseReport, Parser, Step};

struct Quiet;
impl ParseReport for Quiet {
    fn warning(&self, _: HtmlDiagnostic<'_>) {}
}

fn selector(css: &str) -> ComplexSelector {
    parse_selector_list(css).remove(0)
}
/// `count` children of one element: every third is a `b`, the others are `i`, with a text
/// before each.
fn list(count: usize) -> (Document, NodeKey, Vec<NodeKey>) {
    let mut body = String::new();
    for at in 0..count {
        body += if at % 3 == 0 { " <b></b>" } else { " <i></i>" };
    }
    let url = url::Url::parse("https://wega.test/").unwrap();
    let document = Rc::new(RefCell::new(Document::new(url)));
    let html = format!("<!doctype html><div id=list>{body}</div>");
    let mut parser = Parser::new(document.clone(), &html, 100_000, Quiet);
    assert!(matches!(parser.step(), Step::Finished));
    drop(parser);
    let document = Rc::into_inner(document).unwrap().into_inner();
    let parent = document.element_by_id("list").unwrap();
    let is_element = |k: &NodeKey| document.node(*k).unwrap().kind() == NodeKind::Element;
    let elements = preorder(&document, parent).skip(1).filter(is_element);
    let elements = elements.collect();
    (document, parent, elements)
}

/// Checks each selector against what it means for the position (from one) of an element.
fn check(document: &Document, elements: &[NodeKey]) {
    let last = elements.len();
    let is_b = |at: usize| {
        let name = document.node(elements[at - 1]).unwrap().element_name();
        name.unwrap().local == "b"
    };
    // Position from either end among the elements with the same name.
    let same = |at: usize, range: std::ops::RangeInclusive<usize>| {
        range.filter(|other| is_b(*other) == is_b(at)).count()
    };
    type Expected<'a> = Box<dyn Fn(usize) -> bool + 'a>;
    let cases: Vec<(&str, Expected)> = vec![
        (":first-child", Box::new(|at| at == 1)),
        (":last-child", Box::new(move |at| at == last)),
        (":only-child", Box::new(move |_| last == 1)),
        (":nth-child(3n+2)", Box::new(|at| at % 3 == 2)),
        (":nth-last-child(4)", Box::new(move |at| last - at == 3)),
        (":nth-last-child(-n+2)", Box::new(move |at| last - at < 2)),
        (":nth-of-type(2n)", Box::new(|at| same(at, 1..=at) % 2 == 0)),
        (":last-of-type", Box::new(|at| same(at, at..=last) == 1)),
        (
            ":nth-child(2 of b)",
            Box::new(|at| is_b(at) && same(at, 1..=at) == 2),
        ),
        ("b + i", Box::new(|at| at > 1 && !is_b(at) && is_b(at - 1))),
        (
            "i ~ b",
            Box::new(|at| is_b(at) && (1..at).any(|o| !is_b(o))),
        ),
        (
            "i + i + b",
            Box::new(|at| at > 2 && is_b(at) && !is_b(at - 1) && !is_b(at - 2)),
        ),
    ];
    for (css, expected) in cases {
        let selector = selector(css);
        for at in 1..=last {
            let matches = selector.matches(document, elements[at - 1]);
            assert_eq!(matches, expected(at), "{css} at {at} of {last}");
        }
    }
}

#[test]
fn positions_count_in_short_and_long_lists() {
    for count in [1, 2, 15, 16, 17, 40] {
        let (document, _, elements) = list(count);
        check(&document, &elements);
    }
}

#[test]
fn positions_follow_every_change_of_the_list() {
    let (mut document, parent, mut elements) = list(40);
    check(&document, &elements);
    let first = elements.remove(0);
    document.mutate().remove(first).unwrap();
    check(&document, &elements);
    document.mutate().append_children(parent, &[first]).unwrap();
    elements.push(first);
    check(&document, &elements);
    let moved = elements.remove(20);
    document
        .mutate()
        .insert_before(elements[3], &[moved])
        .unwrap();
    elements.insert(3, moved);
    check(&document, &elements);
}

#[test]
fn long_lists_are_matched_quickly() {
    // Looking at all siblings of every element, this takes minutes.
    let start = Instant::now();
    let (document, _, elements) = list(20_000);
    for css in [
        ":first-child",
        ":nth-last-child(3n)",
        ":last-of-type",
        "b + b",
    ] {
        let selector = selector(css);
        for key in &elements {
            selector.matches(&document, *key);
        }
    }
    let taken = start.elapsed();
    assert!(taken < Duration::from_secs(20), "{taken:?}");
}
