//! The position of an element among its siblings, for `:nth-child()` and its relatives and for
//! the sibling combinators.
use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use wega_dom::{DocumentView, NodeKey, NodeKind, NodeView};

/// Up to this many, looking through the siblings is faster than remembering them.
const FEW: usize = 16;
/// How many parents are remembered.
const PARENTS: usize = 1024;

/// The element children of one parent.
pub(crate) struct Siblings {
    pub elements: Vec<NodeKey>,
    positions: HashMap<NodeKey, usize>,
    /// Position from zero among the siblings with the same name, and their number.
    of_type: OnceCell<HashMap<NodeKey, (usize, usize)>>,
}

thread_local! {
    /// By parent, with the version of the document that they belong to. Node keys are never
    /// used twice, not even in different documents.
    static CACHE: RefCell<HashMap<NodeKey, (u64, Rc<Siblings>)>> = RefCell::default();
}

impl Siblings {
    pub fn of<D: DocumentView>(doc: &D, parent: NodeKey) -> Option<Rc<Self>> {
        let children = doc.node(parent)?.children();
        let version = doc.version().filter(|_| children.len() > FEW);
        if let Some(version) = version {
            let known = CACHE.with_borrow(|cache| cache.get(&parent).cloned());
            if let Some((_, siblings)) = known.filter(|(of, _)| *of == version) {
                return Some(siblings);
            }
        }
        let is_element = |k: &NodeKey| doc.node(*k).is_some_and(|n| n.kind() == NodeKind::Element);
        let elements: Vec<_> = children.filter(is_element).collect();
        let many = elements.iter().enumerate().filter(|_| elements.len() > FEW);
        let siblings = Rc::new(Self {
            positions: many.map(|(at, key)| (*key, at)).collect(),
            elements,
            of_type: OnceCell::new(),
        });
        if let Some(version) = version {
            CACHE.with_borrow_mut(|cache| {
                if cache.len() >= PARENTS {
                    cache.clear();
                }
                cache.insert(parent, (version, siblings.clone()));
            });
        }
        Some(siblings)
    }

    pub fn position(&self, key: NodeKey) -> Option<usize> {
        if self.elements.len() > FEW {
            return self.positions.get(&key).copied();
        }
        self.elements.iter().position(|k| *k == key)
    }

    /// The position of `key` among the siblings with its name, and how many there are.
    pub fn of_type<D: DocumentView>(&self, doc: &D, key: NodeKey) -> Option<(usize, usize)> {
        let all = self.of_type.get_or_init(|| {
            let name = |k: NodeKey| {
                let name = doc.node(k).and_then(NodeView::element_name);
                name.map(|name| (name.local, name.namespace))
            };
            let mut counts = HashMap::new();
            let mut found = HashMap::new();
            for key in &self.elements {
                let count = counts.entry(name(*key)).or_insert(0);
                found.insert(*key, (*count, 0));
                *count += 1;
            }
            for (key, (_, count)) in &mut found {
                *count = counts[&name(*key)];
            }
            found
        });
        all.get(&key).copied()
    }
}
