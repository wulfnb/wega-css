//! `:placeholder-shown` asks the document for the value, which typing changes without a trace
//! in the markup.
use std::{cell::RefCell, rc::Rc};
use wega_css_selectors::parse_selector_list;
use wega_dom::{Document, DocumentView, NodeKey};
use wega_html::{HtmlDiagnostic, ParseReport, Parser, Step};

struct Quiet;
impl ParseReport for Quiet {
    fn warning(&self, _: HtmlDiagnostic<'_>) {}
}

/// A document where the user typed into some controls and emptied the others.
struct Typed(Document, Vec<NodeKey>);
impl DocumentView for Typed {
    type Node<'a> = <Document as DocumentView>::Node<'a>;
    fn node(&self, key: NodeKey) -> Option<Self::Node<'_>> {
        self.0.node(key)
    }
    fn element_by_id(&self, id: &str) -> Option<NodeKey> {
        self.0.element_by_id(id)
    }
    fn root(&self) -> NodeKey {
        self.0.root()
    }
    fn base_url(&self) -> &url::Url {
        self.0.base_url()
    }
    fn is_filled(&self, key: NodeKey) -> bool {
        self.1.contains(&key)
    }
}

#[test]
fn a_placeholder_shows_until_something_is_typed() {
    let url = url::Url::parse("https://wega.test/").unwrap();
    let document = Rc::new(RefCell::new(Document::new(url)));
    let html = "<input id=a placeholder=Name><input id=b placeholder=Name value=Ann>";
    let mut parser = Parser::new(document.clone(), html, 100, Quiet);
    assert!(matches!(parser.step(), Step::Finished));
    drop(parser);
    let document = Rc::into_inner(document).unwrap().into_inner();
    let (typed, emptied) = (
        document.element_by_id("a").unwrap(),
        document.element_by_id("b").unwrap(),
    );
    let shown = &parse_selector_list(":placeholder-shown")[0];
    assert!(shown.matches(&document, typed) && !shown.matches(&document, emptied));
    let document = Typed(document, vec![typed]);
    assert!(!shown.matches(&document, typed) && shown.matches(&document, emptied));
}
