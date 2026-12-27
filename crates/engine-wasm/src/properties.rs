//! The property test of the bridge's validation (Q-7, ARCH-one-workspace-per-example): graph data
//! of any shape, well formed or not, ends in a typed error or a graph, never in a panic, and in a
//! graph exactly when an oracle written apart from the bridge finds nothing to refuse. Every field
//! crosses, those the engine does not keep among them: node content, label texts and backgrounds,
//! the patch of `updateNode`, the node of `addNode` and the edge of `addEdge`, each refused exactly
//! as a load of it alone is, and the patch of `updateEdge`, refused exactly as a load of the edge
//! it makes.
//!
//! The data starts as a value of any shape, as the host application hands it over. A load's nodes
//! and edges cross as the columns the snapshot of `api` builds of it
//! (API-bridge-counts-index-builds), its strings in pieces of a bound generated with it, each
//! node read as the node of `addNode` is and each edge as the edge of `addEdge` is, but for an
//! arrowhead and the sides, any string of which crosses as its code, so that a value of the wrong
//! type or a missing field at any position among them, a string that names no arrowhead or side,
//! and an item that is no object, reach the bridge as the shell hands them over. A
//! second oracle, written on that value alone, says which field of which node or edge is missing
//! or of another type, and whether the value has the shape of graph data at all: the bridge names
//! such a field (`invalidField`), and refuses as malformed only what has no such shape, and no
//! message names a Rust type or crate. A property holds the engine's count of the code units of
//! content to what the graph holds through loads, additions, updates, and removals.
//!
//! One generator builds nested graph data: containers at any depth, regions, border nodes, node
//! shapes, and ends on edges. Beside it, a node of every field of a node is loaded, added by
//! `addNode` with its container or the node it rides, and given its patchable fields by
//! `updateNode`, and the three accept or refuse it alike; and a patch of any field of `NodePatch`
//! given to a node of such data is accepted and refused alike with a load of the node it makes,
//! and lays it out as that load does. Placed now and then near the world's limit, its divided
//! nodes and their regions among it, such data is loaded, patched, and added to, and every call
//! accepted leaves every node within the limit, every call refused the graph as it was.
// Verifies: Q-7, ARCH-one-workspace-per-example, API-bridge-counts-index-builds
// Verifies: API-edges-dock-nodes-or-edges

use std::cell::Cell;

use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use serde::Deserialize;
use serde::de::value::{MapDeserializer, SeqDeserializer};
use serde::de::{self, IntoDeserializer, Visitor};

use comb_engine::content::{Font, Fonts, MAX_METRIC, Role};
use comb_engine::graph::Level;

use super::{
    ContentInput, DirectionCode, EdgeCells, EdgeInput, EdgePatch, EdgeRefusal, GraphBatch,
    GraphDataProblem, GraphList, KindCode, NodeInput, OwnedColumns, OwnedEdgeColumns, Unflat,
};
use super::{MAX_CONTENT_UNITS, RoleCode, content::TEST_BUDGET, tests::load_into};
use super::{
    NodePatch, add_edge_to, add_node_to, graph_of, load_of, numbered, patch_of, unshaped,
    update_edge_in,
};
use crate::{CallRefusal, Engine, NumberError};

/// How many random batches one run feeds the bridge: the ticket's floor, which runs in seconds.
const CASES: u32 = 10_000;

/// A value as JavaScript hands it over: of any shape, whatever the field expects.
#[derive(Clone, Debug)]
pub(super) enum Value {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Value>),
    Object(Vec<(String, Value)>),
}

type Error = de::value::Error;

impl IntoDeserializer<'_, Error> for Value {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

/// Above this magnitude a JavaScript number is no longer a safe integer.
const SAFE_INTEGER: f64 = 9_007_199_254_740_992.0;

impl<'de> de::Deserializer<'de> for Value {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self {
            Self::Null => visitor.visit_unit(),
            Self::Bool(b) => visitor.visit_bool(b),
            // An integral number reaches an integer field, as serde-wasm-bindgen lets it.
            Self::Number(n) if n.fract() == 0.0 && n.abs() < SAFE_INTEGER => {
                visitor.visit_i64(n as i64)
            }
            Self::Number(n) => visitor.visit_f64(n),
            Self::Text(s) => visitor.visit_string(s),
            Self::List(items) => visitor.visit_seq(SeqDeserializer::new(items.into_iter())),
            Self::Object(entries) => visitor.visit_map(MapDeserializer::new(entries.into_iter())),
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self {
            Self::Null => visitor.visit_none(),
            other => visitor.visit_some(other),
        }
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self {
            Self::Text(s) => visitor.visit_enum(s.into_deserializer()),
            other => other.deserialize_any(visitor),
        }
    }

    /// A struct is read by its fields' names, as serde-wasm-bindgen reads a JavaScript object: a
    /// list is an object too, one without the fields.
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self {
            Self::List(_) => visitor.visit_map(MapDeserializer::new(
                Vec::<(String, Self)>::new().into_iter(),
            )),
            other => other.deserialize_any(visitor),
        }
    }

    /// A newtype is read as the value it wraps, as serde-wasm-bindgen reads one.
    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit
        unit_struct seq tuple tuple_struct map identifier ignored_any
    }
}

/// Mostly ordinary coordinates, now and then a non-finite or negative one, or any `f64` at all.
fn number() -> impl Strategy<Value = f64> {
    prop_oneof![
        200 => -1e4..1e4f64,
        1 => Just(f64::NAN),
        1 => Just(f64::INFINITY),
        1 => Just(f64::NEG_INFINITY),
        1 => Just(-1.0),
        1 => Just(0.0),
        1 => any::<f64>(),
        1 => prop::sample::select(vec![1e39, -1e300, 3.5e38, 1e-300]),
    ]
}

/// Mostly a size, now and then any number.
fn size() -> impl Strategy<Value = Value> {
    prop_oneof![20 => 0.0..500.0f64, 1 => number()].prop_map(Value::Number)
}

/// Mostly a colour, now and then one around the largest; loose, also any number.
fn color(loose: bool) -> impl Strategy<Value = Value> {
    let colour = (0_u32..=0xff_ffff).prop_map(f64::from);
    let beyond = (0xff_fff0_u32..=0x100_0010).prop_map(f64::from);
    let any = if loose {
        number().boxed()
    } else {
        colour.clone().boxed()
    };
    prop_oneof![20 => colour, 1 => beyond, 1 => any].prop_map(Value::Number)
}

/// A text, now and then of a JavaScript value of another type; loose, of any value at all.
fn text(loose: bool) -> BoxedStrategy<Value> {
    let other = prop_oneof![
        Just(Value::Null),
        num(),
        any::<bool>().prop_map(Value::Bool)
    ];
    let wrong = if loose {
        anything().boxed()
    } else {
        other.boxed()
    };
    // Around the limit of 1,000 UTF-16 code units, with characters that count once and twice.
    let long = prop::sample::select(vec![
        "x".repeat(1_000),
        "x".repeat(1_001),
        "\u{1F600}".repeat(500),
        "\u{1F600}".repeat(500) + "x",
        "é".repeat(1_001),
    ]);
    prop_oneof![
        20 => id().prop_map(Value::Text),
        1 => long.prop_map(Value::Text),
        1 => wrong
    ]
    .boxed()
}

/// Mostly no label background or one that is a colour, now and then one around the largest or
/// below the smallest, or a fraction; loose, also any number or a value of any shape.
fn background(loose: bool) -> BoxedStrategy<Value> {
    let edges = prop::sample::select(vec![-5.0, -1.0, 0.5, 1e20, f64::NAN, f64::INFINITY]);
    let any = if loose {
        prop_oneof![num(), anything()].boxed()
    } else {
        Just(Value::Null).boxed()
    };
    prop_oneof![
        10 => Just(Value::Null),
        10 => color(false),
        1 => edges.prop_map(Value::Number),
        1 => any,
    ]
    .boxed()
}

/// The identifier of the `i`th node or edge, now and then that of one of the first four, so
/// that duplicates occur.
fn nth(prefix: &'static str, i: usize) -> impl Strategy<Value = Value> {
    let id = prop_oneof![10 => Just(i), 1 => 0..4_usize]
        .prop_map(move |k| Value::Text(format!("{prefix}{k}")));
    // Now and then an identifier of 256 or 257 UTF-16 code units, characters of one and two.
    let long = prop::sample::select(vec![256_usize, 257])
        .prop_map(move |n| Value::Text(long_id(prefix, n)));
    prop_oneof![40 => id, 1 => long]
}

/// An identifier of `units` UTF-16 code units: `prefix`, then characters of two units and of one.
fn long_id(prefix: &str, units: usize) -> String {
    let pairs = 127;
    let ones = units - prefix.len() - 2 * pairs;
    format!("{prefix}{}{}", "\u{1F600}".repeat(pairs), "y".repeat(ones))
}

/// The end of an edge among `nodes` nodes: mostly one of them, now and then one beyond, or one
/// longer than an identifier may be.
fn end(nodes: usize) -> impl Strategy<Value = Value> {
    let named = prop_oneof![20 => 0..nodes.max(1), 1 => Just(nodes)]
        .prop_map(|k| Value::Text(format!("n{k}")));
    prop_oneof![40 => named, 1 => Just(Value::Text(long_id("n", 257)))]
}

/// Identifiers from a small pool.
fn id() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "",
    ])
    .prop_map(str::to_owned)
}

/// A value of any shape, nested a little.
fn anything() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        number().prop_map(Value::Number),
        id().prop_map(Value::Text),
    ];
    leaf.prop_recursive(2, 8, 3, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..3).prop_map(Value::List),
            prop::collection::vec((id(), inner), 0..3).prop_map(Value::Object),
        ]
    })
}

type Field = Option<(String, Value)>;

/// A field that holds what `good` makes; loose, now and then a value of any shape instead, or
/// none at all.
fn field(
    name: &'static str,
    good: impl Strategy<Value = Value> + 'static,
    loose: bool,
) -> BoxedStrategy<Field> {
    let named = move |value| Some((name.to_owned(), value));
    if !loose {
        return good.prop_map(named).boxed();
    }
    prop_oneof![
        40 => good.prop_map(named),
        1 => anything().prop_map(named),
        // What the snapshot of `api` hands over in place of a value of another type.
        1 => Just(named(Value::Bool(false))),
        1 => Just(None),
    ]
    .boxed()
}

fn object(fields: Vec<BoxedStrategy<Field>>) -> impl Strategy<Value = Value> {
    fields.prop_map(|fields| Value::Object(fields.into_iter().flatten().collect()))
}

fn num() -> impl Strategy<Value = Value> {
    number().prop_map(Value::Number)
}

fn node(loose: bool, i: usize) -> impl Strategy<Value = Value> {
    object(vec![
        field("id", nth("n", i), loose),
        field("x", num(), loose),
        field("y", num(), loose),
        field("width", size(), loose),
        sometimes("height", given_height(loose)),
        field("shape", node_shape(loose), loose),
        sometimes("outline", outline(loose)),
        sometimes("resizable", flag(loose)),
        field("content", content(loose), loose),
    ])
}

/// A field now and then left out, else holding what `good` makes.
fn sometimes(
    name: &'static str,
    good: impl Strategy<Value = Value> + 'static,
) -> BoxedStrategy<Field> {
    prop_oneof![
        3 => Just(None),
        1 => good.prop_map(move |value| Some((name.to_owned(), value))),
    ]
    .boxed()
}

/// Mostly a height above 0, now and then null, which is none, or one the bridge refuses; loose,
/// also a value of another type (API-bridge-counts-index-builds).
fn given_height(loose: bool) -> BoxedStrategy<Value> {
    let good = prop_oneof![10 => (1.0..500.0f64).prop_map(Value::Number), 1 => Just(Value::Null), 1 => num()];
    if !loose {
        return good.boxed();
    }
    prop_oneof![20 => good, 1 => Just(Value::Bool(false)), 1 => anything()].boxed()
}

/// Whether the node is resizable, or null; loose, now and then a value of another type.
fn flag(loose: bool) -> BoxedStrategy<Value> {
    let good = prop_oneof![any::<bool>().prop_map(Value::Bool), Just(Value::Null)];
    if !loose {
        return good.boxed();
    }
    prop_oneof![20 => good, 1 => Just(Value::Number(1.0))].boxed()
}

/// An outline: `"solid"`, `"none"`, null, which is none, or a dash pattern, now and then one an
/// edge's rule refuses; loose, also a name of none, a list of three numbers, or a value of another
/// type (REN-node-shapes-cover-uml, *Outline*).
fn outline(loose: bool) -> BoxedStrategy<Value> {
    let text = |name: &str| Value::Text(name.to_owned());
    let pattern =
        |[dash, gap]: [f64; 2]| Value::List(vec![Value::Number(dash), Value::Number(gap)]);
    let good = prop_oneof![
        4 => prop::sample::select(vec![text("solid"), text("none"), Value::Null]),
        4 => (0.5..20.0f64, 0.0..20.0f64).prop_map(move |(dash, gap)| pattern([dash, gap])),
        1 => prop::sample::select(vec![pattern([0.0, 4.0]), pattern([6.0, -1.0]), pattern([1e300, 4.0])]),
    ];
    if !loose {
        return good.boxed();
    }
    let three = Value::List(vec![Value::Number(1.0); 3]);
    prop_oneof![
        20 => good,
        1 => prop::sample::select(vec![text("dotted"), three, Value::Number(1.0)]),
    ]
    .boxed()
}

/// Mostly a rectangle, now and then another node shape, a filled one among them, which refuses
/// content; loose, now and then a name of none or a value of another type
/// (REN-node-shapes-cover-uml).
fn node_shape(loose: bool) -> BoxedStrategy<Value> {
    let text = |name: &str| Value::Text(name.to_owned());
    let mut good = vec![text("rectangle"); 6];
    good.extend(
        [
            "rounded-rectangle",
            "ellipse",
            "circle",
            "ringed-circle",
            "diamond",
            "bar",
            "pentagon",
            "notched-rectangle",
            "note",
            "frame",
            "crossed-circle",
            "cross",
            "actor",
            "hourglass",
        ]
        .map(text),
    );
    one_of(good, vec![text("hexagon"), Value::Number(1.0)], loose)
}

/// Mostly a weight, now and then null, which is 1, or one the bridge refuses or of another type.
fn weight() -> BoxedStrategy<Value> {
    let bad = prop::sample::select(vec![
        Value::Number(0.0),
        Value::Number(-1.0),
        Value::Number(f64::NAN),
        Value::Number(f64::INFINITY),
        Value::Bool(false),
    ]);
    let good = prop_oneof![
        10 => Just(1.0),
        10 => 0.01..100.0f64,
        1 => Just(f64::MAX),
        1 => Just(f64::MIN_POSITIVE),
    ];
    prop_oneof![20 => good.prop_map(Value::Number), 1 => Just(Value::Null), 1 => bad].boxed()
}

/// An element of content: mostly a text in a role, an action with an identifier, a badge on a
/// colour, a progress bar of segments, a metric with its trend, or an icon by its name, now and
/// then of a kind or a role the bridge refuses, without a field, or no object.
fn element(loose: bool) -> BoxedStrategy<Value> {
    let named = |name: &str| Value::Text(name.to_owned());
    let kind = one_of(
        vec![named("text")],
        vec![named("chart"), named(""), Value::Number(1.0)],
        true,
    );
    let roles = ["title", "body", "caption"].map(named).to_vec();
    let role = one_of(roles, vec![named("headline"), Value::Bool(true)], true);
    let text_element = object(vec![
        field("kind", kind, false),
        field("role", role, false),
        // Loose, so that a weight is now and then left out, which is 1.
        field("weight", weight(), true),
        field("text", text(loose), false),
    ]);
    let action = object(vec![
        field("kind", Just(named("action")).boxed(), false),
        field("weight", weight(), true),
        field("text", text(loose), loose),
        field("id", text(loose), loose),
    ]);
    // A colour of an edge's: mostly one, now and then past it; loose, any number or none.
    let shade = prop_oneof![
        20 => color(loose).boxed(),
        1 => prop::sample::select(vec![
            Value::Number(-1.0),
            Value::Number(0.5),
            Value::Number(f64::NAN),
            Value::Text("red".to_owned()),
        ]),
    ];
    let badge = object(vec![
        field("kind", Just(named("badge")).boxed(), false),
        field("weight", weight(), true),
        field("text", text(loose), loose),
        field("color", shade.clone(), loose),
    ]);
    let directions = ["up", "down", "flat"].map(named).to_vec();
    let direction = one_of(directions, vec![named("sideways"), Value::Bool(true)], true);
    let trend = object(vec![
        field("text", text(loose), loose),
        field("direction", direction, loose),
        field("color", shade.clone().boxed(), loose),
    ]);
    let odd_trend =
        prop::sample::select(vec![Value::Null, Value::Number(1.0), Value::List(vec![])]);
    let metric = object(vec![
        field("kind", Just(named("metric")).boxed(), false),
        field("weight", weight(), true),
        field("caption", text(loose), loose),
        field("value", text(loose), loose),
        field(
            "trend",
            prop_oneof![20 => trend.boxed(), 1 => odd_trend.boxed()].boxed(),
            loose,
        ),
    ]);
    let progress = object(vec![
        field("kind", Just(named("progress")).boxed(), false),
        field("weight", weight(), true),
        field("segments", segments(shade.boxed(), loose), loose),
    ]);
    let odd = prop::sample::select(vec![
        Value::Bool(false),
        Value::Number(3.0),
        Value::List(Vec::new()),
        Value::Text("text".to_owned()),
        Value::Object(Vec::new()),
    ]);
    prop_oneof![
        30 => text_element,
        5 => action,
        5 => badge,
        5 => progress,
        5 => metric,
        5 => icon(loose),
        1 => odd
    ]
    .boxed()
}

/// An icon by its name, now and then without it or with a name the bridge refuses.
fn icon(loose: bool) -> BoxedStrategy<Value> {
    object(vec![
        field("kind", Just(Value::Text("icon".to_owned())).boxed(), false),
        field("weight", weight(), true),
        field("name", text(loose), loose),
    ])
    .boxed()
}

/// A progress bar's segments: mostly a few of a fraction and a colour, now and then as many as the
/// limit of 8 allows and one more, fractions that sum to 1 and a little past it, one the bridge
/// refuses, a segment that is no object, or segments that are no list.
fn segments(shade: BoxedStrategy<Value>, loose: bool) -> BoxedStrategy<Value> {
    let fraction = prop_oneof![
        20 => prop::sample::select(vec![0.0, 0.1, 0.25, 0.5]).prop_map(Value::Number),
        1 => prop::sample::select(vec![
            Value::Number(-0.1),
            Value::Number(f64::NAN),
            Value::Number(f64::INFINITY),
            Value::Text("half".to_owned()),
        ]),
    ];
    let segment = object(vec![
        field("fraction", fraction, loose),
        field("color", shade, loose),
    ]);
    let odd_segment = prop::sample::select(vec![Value::Null, Value::Number(0.5)]);
    let one = prop_oneof![30 => segment.boxed(), 1 => odd_segment.boxed()];
    let some = prop_oneof![20 => 0..=3_usize, 1 => 8..=9_usize]
        .prop_flat_map(move |n| prop::collection::vec(one.clone(), n))
        .prop_map(Value::List);
    // Halves summing to 1, and a little past it within and beyond what the bridge admits.
    let at_one = prop::sample::select(vec![0.0, 5e-10, 2e-9]).prop_map(|past| {
        let half = |fraction| {
            Value::Object(vec![
                ("fraction".to_owned(), Value::Number(fraction)),
                ("color".to_owned(), Value::Number(0.0)),
            ])
        };
        Value::List(vec![half(0.5), half(0.5 + past)])
    });
    let odd = prop::sample::select(vec![Value::Null, Value::Object(Vec::new())]);
    prop_oneof![20 => some, 2 => at_one, 1 => odd].boxed()
}

/// The content of a node: mostly a row or two of a text or two, now and then rows and columns at
/// and past the bridge's limits of 8 and 6, a row that is no list, or none.
fn content(loose: bool) -> BoxedStrategy<Value> {
    let row = move || {
        let columns = prop_oneof![20 => 1..=2_usize, 1 => 0..=7_usize];
        let elements = columns
            .prop_flat_map(move |n| prop::collection::vec(element(loose), n))
            .prop_map(Value::List);
        let odd = prop::sample::select(vec![
            Value::Bool(false),
            Value::Null,
            Value::Object(Vec::new()),
            Value::Text("line".to_owned()),
        ]);
        // A separator, a row of its own (REN-node-content-and-outline-hits, *Separator*).
        let separator = Just(Value::Text("separator".to_owned()));
        prop_oneof![30 => elements, 3 => separator, 1 => odd]
    };
    let rows = prop_oneof![20 => 1..=2_usize, 1 => 0..=9_usize];
    let any = rows
        .prop_flat_map(move |n| prop::collection::vec(row(), n))
        .prop_map(Value::List);
    // Well-formed titles, as many rows or columns as the limits allow and one more.
    let title = || match titled("t") {
        Value::List(rows) => rows[0].clone(),
        _ => unreachable!(),
    };
    let tall = (8..=9_usize).prop_map(move |n| Value::List(vec![title(); n]));
    let wide = (6..=7_usize).prop_map(move |n| {
        let Value::List(elements) = title() else {
            unreachable!()
        };
        Value::List(vec![Value::List(vec![elements[0].clone(); n])])
    });
    prop_oneof![20 => any, 1 => tall, 1 => wide].boxed()
}

/// One of `good` and, loose, now and then one of `bad`.
fn one_of(good: Vec<Value>, bad: Vec<Value>, loose: bool) -> BoxedStrategy<Value> {
    let good = prop::sample::select(good);
    if loose {
        prop_oneof![10 => good, 1 => prop::sample::select(bad)].boxed()
    } else {
        good.boxed()
    }
}

/// The identifier of a label: one of forty, so that a list now and then holds one twice, now and
/// then one of 256 or 257 UTF-16 code units.
fn label_id() -> BoxedStrategy<Value> {
    let id = (0..40_usize).prop_map(|k| Value::Text(format!("l{k}")));
    let long =
        prop::sample::select(vec![256_usize, 257]).prop_map(|n| Value::Text(long_id("l", n)));
    prop_oneof![40 => id, 1 => long].boxed()
}

/// A list of edge labels (API-edges-dock-nodes-or-edges): mostly none to three, now and then up
/// to ten, past the limit of eight; identifiers now and then shared within the list, and the
/// place left out; loose, a label that is no object, or labels that are no list.
fn labels(loose: bool) -> BoxedStrategy<Value> {
    let optional = |name: &'static str| {
        let given = field(name, num(), loose);
        prop_oneof![4 => given, 1 => Just(None).boxed()].boxed()
    };
    let label = object(vec![
        field("id", label_id(), loose),
        field("text", text(loose), loose),
        optional("t"),
        optional("offset"),
        field("background", background(loose), loose),
    ]);
    let item = if loose {
        prop_oneof![20 => label, 1 => num()].boxed()
    } else {
        label.boxed()
    };
    let list = prop_oneof![
        10 => prop::collection::vec(item.clone(), 0..4),
        1 => prop::collection::vec(item, 0..11),
    ]
    .prop_map(Value::List);
    one_of(vec![Value::Null], vec![Value::Number(1.0)], loose)
        .prop_union(list.boxed())
        .boxed()
}

/// One end of an edge among `nodes` nodes and `edges` edges, its fields named by `names`, the node,
/// the edge, the path parameter, and the side (API-edges-dock-nodes-or-edges, *Ends*): mostly a
/// node and the side it docks on; where there are edges, now and then an edge, mostly one of the
/// batch, chains and cycles among them, at a path parameter mostly from 0 to 1, and no side;
/// loose, now and then a node and an edge both, a path parameter outside 0 to 1 or left out, and a
/// side beside an end on an edge.
fn end_fields(
    names: [&'static str; 4],
    nodes: usize,
    edges: usize,
    (loose, focus): (bool, Focus),
) -> BoxedStrategy<Vec<Field>> {
    let shapes = loose || focus == Focus::Shapes;
    let text = |name: &str| Value::Text(name.to_owned());
    let sides = ["top", "right", "bottom", "left", "outline"]
        .map(text)
        .to_vec();
    let side = one_of(sides, vec![text("middle"), Value::Number(1.0)], loose);
    // Focused, an end names a node of the batch, so that no other refusal settles the case.
    let node_named = if focus == Focus::None {
        end(nodes).boxed()
    } else {
        (0..nodes.max(1))
            .prop_map(|k| Value::Text(format!("n{k}")))
            .boxed()
    };
    let node = (
        field(names[0], node_named.clone(), loose),
        field(names[3], side.clone(), loose),
    )
        .prop_map(|(node, side)| vec![node, side]);
    if edges == 0 && !loose {
        return node.boxed();
    }
    let beyond = if focus == Focus::Rules { 4 } else { 1 };
    let named = prop_oneof![20 => 0..edges.max(1), beyond => Just(edges)]
        .prop_map(|k| Value::Text(format!("e{k}")));
    let t = if shapes {
        prop_oneof![
            10 => (0.0..=1.0f64).prop_map(Value::Number),
            1 => prop::sample::select(vec![-0.5, 1.5, f64::NAN]).prop_map(Value::Number),
            1 => Just(Value::Null),
        ]
        .boxed()
    } else {
        (0.0..=1.0f64).prop_map(Value::Number).boxed()
    };
    let beside = if focus == Focus::Shapes { 4 } else { 1 };
    let lone_side = if shapes {
        prop_oneof![
            10 => Just(None),
            beside => side.prop_map(move |s| Some((names[3].to_owned(), s))),
        ]
        .boxed()
    } else {
        Just(None).boxed()
    };
    let on_edge = (
        field(names[1], named.clone(), loose),
        field(names[2], t, loose),
        lone_side,
    )
        .prop_map(|(edge, t, side)| vec![edge, t, side]);
    let both = (node_named, named).prop_map(move |(node, edge)| {
        vec![
            Some((names[0].to_owned(), node)),
            Some((names[1].to_owned(), edge)),
        ]
    });
    if edges == 0 {
        return prop_oneof![20 => node, 1 => both].boxed();
    }
    if focus == Focus::Shapes {
        prop_oneof![3 => node, 8 => on_edge, 1 => both].boxed()
    } else if focus == Focus::Rules {
        prop_oneof![5 => node, 3 => on_edge].boxed()
    } else if loose {
        prop_oneof![12 => node, 8 => on_edge, 1 => both].boxed()
    } else {
        prop_oneof![12 => node, 8 => on_edge].boxed()
    }
}

/// The fields that name the source of an edge, and its target.
const SOURCE: [&str; 4] = ["source", "sourceEdge", "sourceT", "sourceSide"];
const TARGET: [&str; 4] = ["target", "targetEdge", "targetT", "targetSide"];

/// What a batch's ends on edges are made to settle (`EndClauses`): nothing in particular; the rules
/// of where an end may lie, its fields all of their type and shape; or the shapes an end is
/// refused for, a node and an edge both, a parameter off the path, and a side beside, its fields of
/// no other type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
    None,
    Rules,
    Shapes,
}

/// The edge at `j` of a batch of `nodes` nodes and `edges` edges; `focus` as `end_fields` takes it.
fn edge(
    (loose, focus): (bool, Focus),
    j: usize,
    nodes: usize,
    edges: usize,
) -> impl Strategy<Value = Value> {
    let length = || prop_oneof![10 => 0.5..20.0f64, 1 => number()];
    let pair = (length(), length())
        .prop_map(|(d, g)| Value::List(vec![d, g].into_iter().map(Value::Number).collect()));
    let other = prop::collection::vec(num(), 0..4).prop_map(Value::List);
    let dash = prop_oneof![
        8 => Just(Value::Null),
        8 => pair,
        1 => if loose { other.boxed() } else { Just(Value::Null).boxed() },
    ];
    let text = |arrow: &str| Value::Text(arrow.to_owned());
    let arrows = ["end", "none", "open", "hollow"].map(text).to_vec();
    let arrow = one_of(arrows, vec![text("start")], loose);
    let lightning = one_of(
        vec![Value::Null, Value::Bool(false), Value::Bool(true)],
        vec![Value::Number(1.0)],
        loose,
    );
    // `label`, which `labels` replaced, now and then still carried (API-edges-dock-nodes-or-edges).
    let stale = if loose {
        prop_oneof![20 => Just(None), 1 => Just(Some(("label".to_owned(), Value::Number(0.0))))]
            .boxed()
    } else {
        Just(None).boxed()
    };
    // Focused, an edge holds nothing but its identifier, its colour, its arrowhead, and its ends,
    // so that no other refusal settles the case.
    let fields = if focus == Focus::None {
        object(vec![
            field("id", nth("e", j), loose),
            stale,
            field("labels", labels(loose), loose),
            field("color", color(loose), loose),
            field("dash", dash, loose),
            field("arrow", arrow, loose),
            field("lightning", lightning, loose),
        ])
        .boxed()
    } else {
        Just(Value::Object(vec![
            ("id".to_owned(), Value::Text(format!("e{j}"))),
            ("color".to_owned(), Value::Number(0.0)),
            ("arrow".to_owned(), text("end")),
        ]))
        .boxed()
    };
    let ends = (
        end_fields(SOURCE, nodes, edges, (loose, focus)),
        end_fields(TARGET, nodes, edges, (loose, focus)),
    );
    (fields, ends).prop_map(|(fields, (source, target))| {
        let Value::Object(mut fields) = fields else {
            unreachable!("an object")
        };
        fields.extend(source.into_iter().chain(target).flatten());
        Value::Object(fields)
    })
}

/// A node or an edge that `good` makes; loose, now and then the snapshot's `false` in its place,
/// which is no object, or a list, which is an object without the fields.
fn item(good: impl Strategy<Value = Value> + 'static, loose: bool) -> BoxedStrategy<Value> {
    if !loose {
        return good.boxed();
    }
    let odd = prop::sample::select(vec![Value::Bool(false), Value::List(Vec::new())]);
    prop_oneof![40 => good, 1 => odd].boxed()
}

/// Graph data as the host application might hand it over: mostly of the right shape with values
/// to refuse here and there; loose, with a value of the wrong type or a missing field now and
/// then; and now and then a value of any shape at all.
fn graph_data() -> impl Strategy<Value = Value> {
    let batch = |loose| {
        (0..8_usize, 0..8_usize).prop_flat_map(move |(nodes, edges)| {
            let nodes_of = (0..nodes)
                .map(|i| item(node(loose, i), loose))
                .collect::<Vec<_>>();
            let edges_of = (0..edges)
                .map(|j| item(edge((loose, Focus::None), j, nodes, edges), loose))
                .collect::<Vec<_>>();
            object(vec![
                field("nodes", nodes_of.prop_map(Value::List), loose),
                field("edges", edges_of.prop_map(Value::List), loose),
            ])
        })
    };
    // Ends on edges, among a few nodes and edges of no other value refused, so that each clause
    // of an end of an edge settles hundreds of cases a run (`EndClauses`).
    let ends = |focus| {
        (1..4_usize, 2..6_usize).prop_flat_map(move |(nodes, edges)| {
            // Rectangles side by side, each of one title, which no rule refuses.
            let nodes_of: Vec<Value> = (0..nodes)
                .map(|i| {
                    let id = format!("n{i}");
                    Value::Object(vec![
                        ("id".to_owned(), Value::Text(id.clone())),
                        ("x".to_owned(), Value::Number(300.0 * i as f64)),
                        ("y".to_owned(), Value::Number(0.0)),
                        ("width".to_owned(), Value::Number(100.0)),
                        ("shape".to_owned(), Value::Text("rectangle".to_owned())),
                        ("content".to_owned(), titled(&id)),
                    ])
                })
                .collect();
            let edges_of = (0..edges)
                .map(|j| edge((false, focus), j, nodes, edges))
                .collect::<Vec<_>>();
            edges_of.prop_map(move |edges_of| {
                Value::Object(vec![
                    ("nodes".to_owned(), Value::List(nodes_of.clone())),
                    ("edges".to_owned(), Value::List(edges_of)),
                ])
            })
        })
    };
    prop_oneof![
        6 => batch(false),
        3 => batch(true),
        1 => anything(),
        3 => ends(Focus::Rules),
        1 => ends(Focus::Shapes),
    ]
}

/// Whether `v` stays finite as the `f32` the engine keeps.
fn finite32(v: f64) -> bool {
    v.is_finite() && (v as f32).is_finite()
}

/// Whether a load of the two nodes and `edge` alone is to be refused by nothing, by the oracle
/// above: what an added edge and a patched one are held to on their own, not only to a load.
fn accepted_alone(edge: Value) -> bool {
    let data = two_nodes(vec![edge]);
    named_fields(&data).is_empty()
        && GraphBatch::deserialize(data.clone()).is_ok_and(|batch| acceptable(&batch, &data))
}

/// Whether nothing in `batch`, read of `data`, is to be refused, by brute force over the batch
/// and, for the content of its nodes, over `data` itself, in the fonts of no font handed over.
fn acceptable(batch: &GraphBatch, data: &Value) -> bool {
    acceptable_in(batch, data, LINES)
}

/// The line heights of the title, the body, and the caption before a font is handed over.
const LINES: [f64; 3] = [18.0, 16.0, 14.0];

/// Whether nothing in `batch`, read of `data`, is to be refused where the roles' lines are
/// `lines` high: `acceptable`, and each node's far side, at the height its rows and padding make,
/// at least 64, within the world's limit.
fn acceptable_in(batch: &GraphBatch, data: &Value, lines: [f64; 3]) -> bool {
    accepts(batch).unwrap_or(false)
        && nodes_of_data(data)
            .iter()
            .all(|node| shape_ok(node) && content_ok(node) && far_side_ok(node, lines))
}

/// The node shape `node` names, a rectangle where it names none.
fn shape_name(node: &Value) -> &str {
    match fields_of(node).and_then(|fields| get(fields, "shape")) {
        Some(Value::Text(shape)) => shape,
        _ => "rectangle",
    }
}

/// Whether `node` is of a filled node shape, which holds no content (REN-node-shapes-cover-uml).
fn filled(node: &Value) -> bool {
    ["circle", "ringed-circle", "bar", "crossed-circle", "cross"].contains(&shape_name(node))
}

/// Whether `node` holds no content in a filled node shape, which holds none
/// (REN-node-shapes-cover-uml).
fn shape_ok(node: &Value) -> bool {
    let rows = fields_of(node).and_then(|fields| get(fields, "content"));
    !(filled(node) && matches!(rows, Some(Value::List(rows)) if !rows.is_empty()))
}

/// Whether the far side of `node`, its content well formed, lies within the world's limit: its
/// `y`, as `f32` holds it, and its height by its node shape: of a content node shape, the height
/// of its rows, each as high as its tallest text, and its padding of 10 above and below, at least
/// 64, grown to its inner rectangle, or the height its data gives where that is more, and without
/// rows the height given or as wide; of a circle, a ringed circle, a crossed circle, and a cross
/// its width; of a bar 8 or the height given; and of an actor and an hourglass their drawing, 2 and
/// 1.5 times their width and at most 48, above their rows and padding, at least 64 together, or the
/// height given where that is more.
fn far_side_ok(node: &Value, lines: [f64; 3]) -> bool {
    let Some(fields) = fields_of(node) else {
        return true;
    };
    let (Some(Value::Number(y)), Some(Value::List(rows))) =
        (get(fields, "y"), get(fields, "content"))
    else {
        return true;
    };
    // An action is drawn in the body's font, and a badge too, on a pill 3 higher above and below.
    let line = |element: &Value| {
        let field = |name| fields_of(element).and_then(|fields| get(fields, name));
        match (field("kind"), field("role")) {
            (Some(Value::Text(kind)), _) if kind == "action" => lines[1],
            (Some(Value::Text(kind)), _) if kind == "badge" => lines[1] + 6.0,
            (Some(Value::Text(kind)), _) if kind == "progress" => lines[1],
            (Some(Value::Text(kind)), _) if kind == "icon" => lines[1],
            (Some(Value::Text(kind)), _) if kind == "metric" => lines[2] + lines[1],
            (_, Some(Value::Text(role))) if role == "title" => lines[0],
            (_, Some(Value::Text(role))) if role == "body" => lines[1],
            _ => lines[2],
        }
    };
    // In a row that holds a badge, every other element lies 3 lower.
    let badge = |element: &Value| matches!(fields_of(element).and_then(|fields| get(fields, "kind")), Some(Value::Text(kind)) if kind == "badge");
    let row = |row: &Value| match row {
        Value::List(elements) => {
            let shift = if elements.iter().any(badge) { 3.0 } else { 0.0 };
            let reach = |e: &Value| line(e) + if badge(e) { 0.0 } else { shift };
            elements.iter().map(reach).fold(0.0, f64::max)
        }
        // A separator's line of 1 and the padding of 10 above and below it.
        Value::Text(name) if name == "separator" => 21.0,
        _ => 0.0,
    };
    let padded = 20.0 + rows.iter().map(row).sum::<f64>();
    let height = padded.max(64.0);
    let width = match get(fields, "width") {
        Some(Value::Number(width)) => f64::from(*width as f32),
        _ => 0.0,
    };
    // The height its data gives, as f32 holds it, a value of another type named elsewhere.
    let given = match get(fields, "height") {
        Some(Value::Number(given)) => Some(f64::from(*given as f32)),
        _ => None,
    };
    let drawing = |proportion: f64| (width.max(0.0) * proportion).min(48.0);
    let height = match shape_name(node) {
        "circle" | "ringed-circle" | "crossed-circle" | "cross" => width,
        "bar" => given.unwrap_or(8.0),
        "actor" if rows.is_empty() => drawing(2.0),
        "hourglass" if rows.is_empty() => drawing(1.5),
        "actor" => (drawing(2.0) + padded).max(64.0),
        "hourglass" => (drawing(1.5) + padded).max(64.0),
        _ if rows.is_empty() => given.unwrap_or(width),
        "ellipse" => height / core::f64::consts::FRAC_1_SQRT_2,
        "diamond" => height / 0.5,
        _ => height,
    };
    let height = match shape_name(node) {
        "circle" | "ringed-circle" | "bar" | "crossed-circle" | "cross" => height,
        _ => given.map_or(height, |given| given.max(height)),
    };
    let height = f64::from(height as f32);
    // NaN beside a coordinate the oracle names elsewhere: within, as `<=` reads it here.
    (height <= 2f64.powi(120) - f64::from(*y as f32)) || y.is_nan()
}

/// The nodes of graph data `data`, none where it holds no list of them.
fn nodes_of_data(data: &Value) -> &[Value] {
    match fields_of(data).and_then(|fields| get(fields, "nodes")) {
        Some(Value::List(nodes)) => nodes,
        _ => &[],
    }
}

/// Whether the content of `node` is to be refused by nothing, by brute force over the value: a
/// list of at most 8 rows, each a list of at most 6 elements, each an object of the kind `text`,
/// a positive finite weight, a role of the three, and a text of at most 1,000 UTF-16 code units, of
/// the kind `action`, a positive finite weight, and a text and an identifier of at most 1,000
/// code units each, of the kind `badge`, a positive finite weight, a text of at most 1,000 code
/// units, and a colour that is an integer from 0 to 0xFFFFFF, or of the kind `progress`, a
/// positive finite weight and a list of at most 8 segments, each an object of a finite fraction of
/// 0 or more and a colour as a badge's, their fractions summing to at most 1 and 1e-9, or of the
/// kind `metric`, a positive finite weight, a caption and a value as texts are, and a trend, an
/// object of a text as theirs, a direction of the three, and a colour as a badge's, or of the kind
/// `icon`, a positive finite weight and a name as a text is; or a row that is the string
/// `"separator"`.
fn content_ok(node: &Value) -> bool {
    let Some(Value::List(rows)) = fields_of(node).and_then(|fields| get(fields, "content")) else {
        return false;
    };
    let units = |text: &str| text.chars().map(char::len_utf16).sum::<usize>();
    let element_ok = |element: &Value| {
        let Value::Object(fields) = element else {
            return false;
        };
        let named = |name, values: &[&str]| matches!(get(fields, name), Some(Value::Text(v)) if values.contains(&v.as_str()));
        // A weight left out, or null, is 1.
        let weight = match get(fields, "weight") {
            None | Some(Value::Null) => true,
            Some(Value::Number(w)) => w.is_finite() && *w > 0.0,
            Some(_) => false,
        };
        let string = |name| matches!(get(fields, name), Some(Value::Text(t)) if units(t) <= 1_000);
        let text = named("kind", &["text"]) && named("role", &["title", "body", "caption"]);
        let action = named("kind", &["action"]) && string("id");
        let rgb = |c: &f64| c.fract() == 0.0 && (0.0..=16_777_215.0).contains(c);
        let color = matches!(get(fields, "color"), Some(Value::Number(c)) if rgb(c));
        let badge = named("kind", &["badge"]) && color;
        let segment_ok = |segment: &Value| match segment {
            Value::Object(fields) => {
                let fraction = matches!(get(fields, "fraction"), Some(Value::Number(f)) if f.is_finite() && *f >= 0.0);
                let color = matches!(get(fields, "color"), Some(Value::Number(c)) if rgb(c));
                fraction && color
            }
            _ => false,
        };
        let fraction = |segment: &Value| match fields_of(segment).and_then(|f| get(f, "fraction")) {
            Some(Value::Number(f)) => *f,
            _ => 0.0,
        };
        let progress = named("kind", &["progress"])
            && matches!(get(fields, "segments"), Some(Value::List(segments))
                if segments.len() <= 8
                    && segments.iter().all(segment_ok)
                    && segments.iter().map(fraction).sum::<f64>() <= 1.0 + 1e-9);
        let trend_ok = |trend: &Value| {
            let Value::Object(trend) = trend else {
                return false;
            };
            let directions = ["up", "down", "flat"];
            let direction = matches!(get(trend, "direction"),
                Some(Value::Text(d)) if directions.contains(&d.as_str()));
            let text = matches!(get(trend, "text"), Some(Value::Text(t)) if units(t) <= 1_000);
            let color = matches!(get(trend, "color"), Some(Value::Number(c)) if rgb(c));
            direction && text && color
        };
        let metric = named("kind", &["metric"])
            && string("caption")
            && string("value")
            && get(fields, "trend").is_some_and(trend_ok);
        let icon = named("kind", &["icon"]) && string("name");
        (progress || metric || icon) && weight
            || (text || action || badge) && weight && string("text")
    };
    rows.len() <= 8
        && rows.iter().all(|row| match row {
            Value::List(elements) => elements.len() <= 6 && elements.iter().all(element_ok),
            Value::Text(name) => name == "separator",
            _ => false,
        })
}

/// The position of the first shape of the content of a node, `fields`, that the snapshot cannot
/// flatten: a row that is no list, an element that is no object, or a progress bar's segments that
/// are no list or hold a segment that is no object; or none.
fn first_shape(fields: &Fields) -> Option<(u32, Option<u32>)> {
    let Some(Value::List(rows)) = get(fields, "content") else {
        return None;
    };
    for (r, row) in rows.iter().enumerate() {
        if matches!(row, Value::Text(name) if name == "separator") {
            continue;
        }
        let Value::List(elements) = row else {
            return Some((r as u32, None));
        };
        let unflat = |element: &Value| match element {
            Value::Object(fields) => {
                let progress =
                    matches!(get(fields, "kind"), Some(Value::Text(kind)) if kind == "progress");
                progress
                    && !matches!(get(fields, "segments"), Some(Value::List(segments))
                        if segments.iter().all(|segment| matches!(segment, Value::Object(_))))
            }
            _ => true,
        };
        if let Some(c) = elements.iter().position(unflat) {
            return Some((r as u32, Some(c as u32)));
        }
    }
    None
}

/// Where an end of an edge lies by the oracle (API-edges-dock-nodes-or-edges, *Ends*): on the node
/// or the edge it names, at the path parameter it gives.
enum End {
    Node(String),
    Edge(String, f64),
}

impl End {
    /// The identifier it names, of a node or of an edge.
    fn id(&self) -> &str {
        match self {
            Self::Node(id) | Self::Edge(id, _) => id,
        }
    }
}

/// The source of `e`, or its target, or none where a field of it is missing or of another type:
/// a node by a string beside no edge with a side, or an edge by a string beside no node, with a
/// path parameter that is a number, and no side.
fn end_of(e: &EdgeInput, source: bool) -> Option<End> {
    let (node, edge, t, side) = if source {
        (&e.source, &e.source_edge, e.source_t, e.source_side)
    } else {
        (&e.target, &e.target_edge, e.target_t, e.target_side)
    };
    let given = |field: &super::Field<Option<String>>| !matches!(field.0, Some(None));
    if !given(edge) {
        side.0.flatten()?;
        return node.0.clone().flatten().map(End::Node);
    }
    if given(node) || side.0?.is_some() {
        return None;
    }
    Some(End::Edge(edge.0.clone().flatten()?, t.0.flatten()?))
}

/// Whether the ends of `e` lie where they may, or none where a field of one is missing or of
/// another type: on a node of `nodes`, or on an edge of `edges`, not `e`, whose own ends lie on
/// nodes, at a path parameter from 0 to 1 (API-edges-dock-nodes-or-edges, *Ends*).
fn ends_ok(e: &EdgeInput, batch: &GraphBatch, nodes: &[String], edges: &[String]) -> Option<bool> {
    let mut ok = true;
    for end in [end_of(e, true)?, end_of(e, false)?] {
        ok &= match end {
            End::Node(node) => nodes.contains(&node),
            End::Edge(on, t) => {
                let at = edges.iter().position(|id| *id == on);
                let on_nodes = at.is_some_and(|at| {
                    let other = &batch.edges[at];
                    [true, false]
                        .into_iter()
                        .all(|source| matches!(end_of(other, source), Some(End::Node(_))))
                });
                on_nodes && e.id.0.as_deref() != Some(on.as_str()) && (0.0..=1.0).contains(&t)
            }
        };
    }
    Some(ok)
}

/// Whether nothing in `batch` is to be refused, or none where a field is missing or of another
/// type.
fn accepts(batch: &GraphBatch) -> Option<bool> {
    let unique = |ids: &[String]| (0..ids.len()).all(|i| !ids[..i].contains(&ids[i]));
    let units = |id: &str| id.chars().map(char::len_utf16).sum::<usize>();
    let short = |id: &String| units(id) <= 256;
    let rgb = |n: f64| n.floor() == n && (0.0..16_777_216.0).contains(&n);
    let id = |field: &'_ super::Field<String>| field.0.clone();
    let nodes: Vec<String> = batch
        .nodes
        .iter()
        .map(|n| id(&n.id))
        .collect::<Option<_>>()?;
    let edges: Vec<String> = batch
        .edges
        .iter()
        .map(|e| id(&e.id))
        .collect::<Option<_>>()?;
    let mut ends = Vec::new();
    for e in &batch.edges {
        for end in [end_of(e, true)?, end_of(e, false)?] {
            ends.push(end.id().to_owned());
        }
    }
    // The world's limit, 2^120: a node within it, its far side included, as f32 holds them, and
    // a label offset within it.
    let world = 2f64.powi(120);
    let as_f32 = |v: f64| f64::from(v as f32);
    let node_ok = |n: &NodeInput| {
        let [x, y, width] = [n.x.0.flatten()?, n.y.0.flatten()?, n.width.0?];
        n.content.0.as_ref()?;
        n.resizable.0?;
        n.outline.0?;
        // A height its data gives is a finite number above 0 as f32 holds it.
        let height_ok = n.height.0?.is_none_or(|h| finite32(h) && h as f32 > 0.0);
        let within = [x, y, x]
            .into_iter()
            .zip([0.0, 0.0, width])
            .all(|(at, size)| (as_f32(at) + as_f32(size)).abs() <= world);
        Some([x, y, width].into_iter().all(finite32) && width as f32 >= 0.0 && within && height_ok)
    };
    let edge_ok = |e: &EdgeInput| {
        if e.label {
            return None;
        }
        let labels = e.labels.0.as_ref()?.as_deref().unwrap_or(&[]);
        let mut label_ids = Vec::new();
        let mut label_ok = labels.len() <= 8;
        for label in labels {
            let l = label.0.as_ref()?;
            let id = l.id.0.clone()?;
            let (t, offset) = (l.t.0?.unwrap_or(0.5), l.offset.0?.unwrap_or(0.0));
            label_ok &= short(&id)
                && t.is_finite()
                && offset.is_finite()
                && offset.abs() <= world
                && l.text_length.is_some_and(|l| l <= 1_000)
                && l.background.is_none_or(rgb);
            label_ids.push(id);
        }
        label_ok &= unique(&label_ids);
        e.lightning.0?;
        let dash_ok = e.dash.0?.is_none_or(|super::Pair([d, g])| {
            finite32(d) && finite32(g) && d as f32 > 0.0 && g as f32 >= 0.0
        });
        e.arrow.0?;
        let ends_ok = ends_ok(e, batch, &nodes, &edges)?;
        Some(ends_ok && label_ok && rgb(e.color.0?) && dash_ok)
    };
    let mut all_nodes = true;
    for n in &batch.nodes {
        all_nodes &= node_ok(n)?;
    }
    let mut all_edges = true;
    for e in &batch.edges {
        all_edges &= edge_ok(e)?;
    }
    Some(
        nodes.iter().chain(&edges).chain(&ends).all(short)
            && unique(&nodes)
            && unique(&edges)
            && all_nodes
            && all_edges,
    )
}

type Fields = [(String, Value)];

/// The fields of `value` as JavaScript reads them by name, or none where it is no object: an
/// object's own, and none of a list's.
fn fields_of(value: &Value) -> Option<&Fields> {
    match value {
        Value::Object(entries) => Some(entries),
        Value::List(_) => Some(&[]),
        _ => None,
    }
}

fn get<'v>(fields: &'v Fields, name: &str) -> Option<&'v Value> {
    fields
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

/// Whether `value` has the shape of graph data: an object whose nodes and edges are lists, of
/// objects up to the first that holds a field the bridge names, after which the bridge reads none.
fn shaped(value: &Value) -> bool {
    let list = |name| match fields_of(value).and_then(|fields| get(fields, name)) {
        Some(Value::List(items)) => Some(items.as_slice()),
        _ => None,
    };
    let (Some(nodes), Some(edges)) = (list("nodes"), list("edges")) else {
        return false;
    };
    let nodes = nodes.iter().map(|item| (GraphList::Nodes, item));
    let edges = edges.iter().map(|item| (GraphList::Edges, item));
    for (list, item) in nodes.chain(edges) {
        let Some(fields) = fields_of(item) else {
            return false;
        };
        if !mistyped(list, fields).is_empty() {
            return true;
        }
    }
    true
}

/// Whether the outline of the node `item` is none, `"solid"`, `"none"`, or a dash pattern of a
/// dash above 0 and a gap not below 0 as `f32` holds them, which the bridge reads with the field.
fn outline_typed(item: &Fields) -> bool {
    let finite = |n: f64| (n as f32).is_finite();
    match get(item, "outline") {
        None | Some(Value::Null) => true,
        Some(Value::Text(name)) => name == "solid" || name == "none",
        Some(Value::List(pair)) => match pair.as_slice() {
            [Value::Number(dash), Value::Number(gap)] => {
                finite(*dash) && finite(*gap) && *dash as f32 > 0.0 && *gap as f32 >= 0.0
            }
            _ => false,
        },
        Some(_) => false,
    }
}

/// Whether the node shape of the node `item` names one, and whether its height and whether it is
/// resizable are of their types, or none.
fn shape_and_sizing_typed(item: &Fields) -> [(&'static str, bool); 3] {
    let shapes = [
        "rectangle",
        "rounded-rectangle",
        "ellipse",
        "circle",
        "ringed-circle",
        "diamond",
        "bar",
        "pentagon",
        "notched-rectangle",
        "note",
        "frame",
        "crossed-circle",
        "cross",
        "actor",
        "hourglass",
    ];
    let shape = matches!(get(item, "shape"), Some(Value::Text(s)) if shapes.contains(&s.as_str()));
    let absent = |value: Option<&Value>| matches!(value, None | Some(Value::Null));
    let height = get(item, "height");
    let resizable = get(item, "resizable");
    [
        ("shape", shape),
        (
            "height",
            absent(height) || matches!(height, Some(Value::Number(_))),
        ),
        (
            "resizable",
            absent(resizable) || matches!(resizable, Some(Value::Bool(_))),
        ),
    ]
}

/// A field the bridge names: the list, the index, the identifier where the item has a string
/// one, and the field.
type Named = (GraphList, u32, Option<String>, String);

/// The fields of `item` that are missing or hold a value of another type, by name: of a node,
/// its identifier and its numbers; of an edge, its identifiers, colour, and arrow, and its label
/// and dash where they are given, and a given label's placement. A title, a label text, and a
/// background are refused by kinds of their own.
fn mistyped(list: GraphList, item: &Fields) -> Vec<String> {
    let text = |name| matches!(get(item, name), Some(Value::Text(_)));
    let number = |fields, name| matches!(get(fields, name), Some(Value::Number(_)));
    let absent = |value: Option<&Value>| matches!(value, None | Some(Value::Null));
    let mut wrong = Vec::new();
    let mut check = |name: &str, ok: bool| {
        if !ok {
            wrong.push(name.to_owned());
        }
    };
    match list {
        GraphList::Nodes => {
            check("id", text("id"));
            for name in ["x", "y", "width"] {
                check(name, number(item, name));
            }
            for (name, typed) in shape_and_sizing_typed(item) {
                check(name, typed);
            }
            check("outline", outline_typed(item));
            check(
                "content",
                matches!(get(item, "content"), Some(Value::List(_))),
            );
            check("content.shape", first_shape(item).is_none());
        }
        GraphList::Edges => {
            check("id", text("id"));
            for name in mistyped_ends(item) {
                check(name, false);
            }
            check("label", absent(get(item, "label")));
            for name in mistyped_labels(item) {
                check(&name, false);
            }
            check("color", number(item, "color"));
            let dash = get(item, "dash");
            let number = |n: &Value| matches!(n, Value::Number(_));
            let pair = matches!(dash, Some(Value::List(v)) if v.len() == 2 && v.iter().all(number));
            check("dash", absent(dash) || pair);
            let arrows = ["end", "none", "open", "hollow"];
            let arrow =
                matches!(get(item, "arrow"), Some(Value::Text(a)) if arrows.contains(&a.as_str()));
            check("arrow", arrow);
            let lightning = get(item, "lightning");
            check(
                "lightning",
                absent(lightning) || matches!(lightning, Some(Value::Bool(_))),
            );
        }
    }
    wrong
}

/// The fields of the ends of the edge `item` that are missing or hold a value of another type, by
/// name (API-edges-dock-nodes-or-edges, *Ends*): of an end that names an edge, the edge given
/// beside a node or no string, a path parameter that is no number from 0 to 1, and a side given;
/// of any other end, a node that is no string and a side that names none of the five.
fn mistyped_ends(item: &Fields) -> Vec<&'static str> {
    let absent = |value: Option<&Value>| matches!(value, None | Some(Value::Null));
    let text = |name| matches!(get(item, name), Some(Value::Text(_)));
    let sides = ["top", "right", "bottom", "left", "outline"];
    let mut wrong = Vec::new();
    for names in [SOURCE, TARGET] {
        let side = get(item, names[3]);
        if absent(get(item, names[1])) {
            let named = matches!(side, Some(Value::Text(s)) if sides.contains(&s.as_str()));
            wrong.extend([(names[0], text(names[0])), (names[3], named)]);
        } else {
            let t = get(item, names[2]);
            let on_path = matches!(t, Some(Value::Number(t)) if (0.0..=1.0).contains(t));
            let alone = absent(get(item, names[0])) && text(names[1]);
            wrong.extend([
                (names[1], alone),
                (names[2], on_path),
                (names[3], absent(side)),
            ]);
        }
    }
    wrong.retain(|&(_, ok)| !ok);
    wrong.into_iter().map(|(name, _)| name).collect()
}

/// The fields of the labels of the edge `item` that are missing or hold a value of another type,
/// by name: the list, then of each of the first nine labels, which the bridge reads, the label as
/// an object, its identifier, and its place where it gives one (API-edges-dock-nodes-or-edges).
fn mistyped_labels(item: &Fields) -> Vec<String> {
    let absent = |value: Option<&Value>| matches!(value, None | Some(Value::Null));
    let labels = match get(item, "labels") {
        Some(Value::List(labels)) => labels,
        labels if absent(labels) => return Vec::new(),
        _ => return vec!["labels".to_owned()],
    };
    let mut wrong = Vec::new();
    for (i, label) in labels.iter().take(9).enumerate() {
        let Some(placed) = fields_of(label) else {
            wrong.push(format!("labels[{i}]"));
            continue;
        };
        if !matches!(get(placed, "id"), Some(Value::Text(_))) {
            wrong.push(format!("labels[{i}].id"));
        }
        for name in ["t", "offset"] {
            let value = get(placed, name);
            if !(absent(value) || matches!(value, Some(Value::Number(_)))) {
                wrong.push(format!("labels[{i}].{name}"));
            }
        }
    }
    wrong
}

/// Every field of graph data `value` that the bridge may name, by brute force over the value.
fn named_fields(value: &Value) -> Vec<Named> {
    let mut named = Vec::new();
    for (list, name) in [(GraphList::Nodes, "nodes"), (GraphList::Edges, "edges")] {
        let items = match fields_of(value).and_then(|fields| get(fields, name)) {
            Some(Value::List(items)) => items.as_slice(),
            _ => &[],
        };
        for (index, item) in items.iter().enumerate() {
            let Some(fields) = fields_of(item) else {
                continue;
            };
            let id = match get(fields, "id") {
                Some(Value::Text(id)) => Some(id.clone()),
                _ => None,
            };
            for field in mistyped(list, fields) {
                let id = if field == "id" { None } else { id.clone() };
                named.push((list, index as u32, id, field));
            }
        }
    }
    named
}

/// Whether `text` names a Rust type or crate: a path, a backtick, a primitive, a type of the
/// bridge crate, or a word in camel case.
fn names_rust(text: &str) -> bool {
    const RUST: [&str; 18] = [
        "f32",
        "f64",
        "u8",
        "u32",
        "u64",
        "i64",
        "usize",
        "str",
        "String",
        "Vec",
        "Option",
        "JsValue",
        "GraphBatch",
        "NodeInput",
        "EdgeInput",
        "LabelInput",
        "Arrow",
        "Field",
    ];
    let camel = |word: &str| {
        let mut chars = word.chars();
        chars.next().is_some_and(char::is_uppercase) && chars.any(char::is_uppercase)
    };
    text.contains("::")
        || text.contains('`')
        || text
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|w| RUST.contains(&w) || w.contains('_') || w.starts_with("serde") || camel(w))
}

/// The texts of `error` the bridge writes itself: a malformed value's message, and what a field
/// expects.
fn messages(error: &GraphDataProblem) -> Vec<&str> {
    match error {
        GraphDataProblem::Malformed { message } => vec![message],
        GraphDataProblem::InvalidField { expected, .. } => vec![expected],
        _ => Vec::new(),
    }
}

#[test]
fn the_items_after_one_with_a_refused_field_are_left_unread() {
    let node = |x: Value| {
        let entries = [("id", Value::Text("a".into()))];
        let mut node: Vec<_> = entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect();
        let size = [("y", 0.0), ("width", 1.0)].map(|(k, v)| (k.to_owned(), Value::Number(v)));
        node.push(("x".to_owned(), x));
        node.extend(size);
        node.push(("shape".to_owned(), Value::Text("rectangle".into())));
        node.push(("content".to_owned(), titled("A")));
        Value::Object(node)
    };
    // The second node is no object, which the bridge leaves unread after the first is refused.
    let nodes = Value::List(vec![node(Value::Bool(false)), Value::Bool(false)]);
    let value = Value::Object(vec![
        ("nodes".to_owned(), nodes),
        ("edges".to_owned(), Value::List(Vec::new())),
    ]);
    let batch = GraphBatch::deserialize(value).map_err(unshaped);
    let batch = batch.unwrap_or_else(|error| panic!("refused as {error:?}"));
    assert_eq!(batch.nodes.len(), 2);
    assert!(matches!(
        graph_of(&batch),
        Err(GraphDataProblem::InvalidField { index: 0, field, .. }) if field == "x"
    ));
    // A reading after it reads every item again.
    let well = Value::Object(vec![
        (
            "nodes".to_owned(),
            Value::List(vec![node(Value::Number(0.0))]),
        ),
        ("edges".to_owned(), Value::List(Vec::new())),
    ]);
    let batch = GraphBatch::deserialize(well).map_err(unshaped);
    assert!(graph_of(&batch.unwrap_or_else(|error| panic!("refused as {error:?}"))).is_ok());
}

#[test]
fn content_read_through_serde_names_its_first_shape_and_reads_the_rest() {
    // Verifies: API-bridge-counts-index-builds
    // A row that is no list and an element that is no object, as `addNode` and `updateNode`
    // read content: the first named, each read as empty in its place.
    let read = |rows: Vec<Value>| ContentInput::deserialize(Value::List(rows)).unwrap();
    let Value::List(rows) = titled("t") else {
        unreachable!()
    };
    let Value::List(elements) = rows[0].clone() else {
        unreachable!()
    };
    let title = || elements[0].clone();
    let shaped = read(vec![
        Value::List(vec![title(), Value::Bool(false)]),
        Value::Number(3.0),
    ]);
    assert_eq!(shaped.shape, Some((0, Some(1))));
    assert_eq!(shaped.data.element_bounds, [0, 2, 2]);
    assert_eq!(
        shaped.data.kinds,
        [KindCode::Text as u8, KindCode::Unnamed as u8]
    );
    let list = Value::List(vec![title()]);
    assert_eq!(read(vec![Value::Null, list.clone()]).shape, Some((0, None)));
    assert_eq!(read(vec![list.clone(), list]).shape, None);
}

#[test]
fn a_progress_bar_read_through_serde_names_its_segments_shape_and_reads_the_rest() {
    // Verifies: API-bridge-counts-index-builds
    // Segments that are no list, and a segment that is no object, as `addNode` and `updateNode`
    // read content: the first named, the segments read as none and the segment as NaN.
    let read = |segments: Value| {
        let bar = Value::Object(vec![
            ("kind".to_owned(), Value::Text("progress".to_owned())),
            ("segments".to_owned(), segments),
        ]);
        ContentInput::deserialize(Value::List(vec![Value::List(vec![bar])])).unwrap()
    };
    let segment = |fraction: f64, color: f64| {
        Value::Object(vec![
            ("fraction".to_owned(), Value::Number(fraction)),
            ("color".to_owned(), Value::Number(color)),
        ])
    };
    let whole = read(Value::List(vec![segment(0.3, 1.0), segment(0.2, 2.0)]));
    assert_eq!(whole.shape, None);
    assert_eq!(whole.data.segment_bounds, [0, 2]);
    assert_eq!(whole.data.fractions, [0.3, 0.2]);
    assert_eq!(whole.data.segment_colors, [1.0, 2.0]);
    assert!(whole.data.text_valid.is_empty());
    let odd = read(Value::List(vec![segment(0.3, 1.0), Value::Null]));
    assert_eq!(
        (odd.shape, odd.unread),
        (Some((0, Some(0))), Unflat::Segment)
    );
    assert_eq!(odd.data.segment_bounds, [0, 2]);
    assert!(odd.data.fractions[1].is_nan() && odd.data.segment_colors[1].is_nan());
    let none = read(Value::Number(5.0));
    assert_eq!(
        (none.shape, none.unread),
        (Some((0, Some(0))), Unflat::Segments)
    );
    assert_eq!(none.data.segment_bounds, [0, 0]);
}

#[test]
fn a_metric_read_through_serde_fills_its_trend_and_a_trend_that_is_no_object_holds_none() {
    // Verifies: API-bridge-counts-index-builds
    // As `addNode` and `updateNode` read content: a metric's caption, value, and trend's text
    // among the texts, its direction by its code and its colour; a trend that is no object, and
    // a direction or a colour of another type, read as none, which their rules refuse, and no
    // shape named.
    let text = |value: &str| Value::Text(value.to_owned());
    let read = |trend: Value| {
        let metric = Value::Object(vec![
            ("kind".to_owned(), text("metric")),
            ("caption".to_owned(), text("Revenue")),
            ("value".to_owned(), Value::Number(42.0)),
            ("trend".to_owned(), trend),
        ]);
        ContentInput::deserialize(Value::List(vec![Value::List(vec![metric])])).unwrap()
    };
    let trend = Value::Object(vec![
        ("text".to_owned(), text("+3%")),
        ("direction".to_owned(), text("flat")),
        ("color".to_owned(), Value::Number(255.0)),
    ]);
    let whole = read(trend);
    assert_eq!(whole.shape, None);
    assert_eq!(whole.data.kinds, [KindCode::Metric as u8]);
    assert_eq!(whole.data.directions, [DirectionCode::Flat as u8]);
    assert_eq!(whole.data.colors, [255.0]);
    // The value, a number, is no text: it crosses empty and marked as none.
    assert_eq!(whole.data.text_valid, [1, 0, 1]);
    assert_eq!(whole.data.text_bounds, [0, 7, 7, 10]);
    for odd in [Value::Null, Value::Number(1.0), Value::List(Vec::new())] {
        let none = read(odd);
        assert_eq!(none.shape, None);
        assert_eq!(none.data.directions, [DirectionCode::Unnamed as u8]);
        assert!(none.data.colors[0].is_nan());
        assert_eq!(none.data.text_valid, [1, 0, 0]);
    }
    let sideways = read(Value::Object(vec![
        ("direction".to_owned(), text("sideways")),
        ("color".to_owned(), text("red")),
    ]));
    assert_eq!(sideways.data.directions, [DirectionCode::Unnamed as u8]);
    assert!(sideways.data.colors[0].is_nan());
}

#[test]
fn an_icon_read_through_serde_fills_its_name_among_the_names_and_no_text() {
    // Verifies: API-bridge-counts-index-builds
    // As `addNode` and `updateNode` read content: an icon's name among the names, read as a text
    // is, an `id` or a `text` beside it read as none of its fields; a name of another type crosses
    // empty and marked as none, which its rule refuses.
    let text = |value: &str| Value::Text(value.to_owned());
    let read = |name: Value| {
        let icon = Value::Object(vec![
            ("kind".to_owned(), text("icon")),
            ("id".to_owned(), text("details")),
            ("text".to_owned(), text("Bet")),
            ("name".to_owned(), name),
        ]);
        ContentInput::deserialize(Value::List(vec![Value::List(vec![icon])])).unwrap()
    };
    let named = read(text("bet"));
    assert_eq!(named.shape, None);
    assert_eq!(named.data.kinds, [KindCode::Icon as u8]);
    assert_eq!(named.data.roles, [0]);
    assert!(named.data.text_valid.is_empty());
    assert_eq!(named.data.text_bounds, [0]);
    assert_eq!(named.data.names, ["bet"]);
    assert_eq!(
        (&named.data.name_bounds[..], &named.data.name_valid[..]),
        (&[0, 3][..], &[1][..])
    );
    let numbered = read(Value::Number(3.0));
    assert_eq!(
        (
            &numbered.data.name_bounds[..],
            &numbered.data.name_valid[..]
        ),
        (&[0, 0][..], &[0][..])
    );
}

#[test]
fn a_trend_read_through_serde_reads_its_text_direction_and_colour_alone() {
    // Verifies: API-bridge-counts-index-builds
    // A trend that holds a trend of its own and segments, as a host application may hand one:
    // read for its text, its direction, and its colour, the rest ignored and not read as content.
    let text = |value: &str| Value::Text(value.to_owned());
    let inner = Value::Object(vec![
        ("text".to_owned(), text("inner")),
        ("direction".to_owned(), text("down")),
        ("color".to_owned(), Value::Number(1.0)),
    ]);
    let segment = Value::Object(vec![("fraction".to_owned(), Value::Number(0.5))]);
    let trend = Value::Object(vec![
        ("trend".to_owned(), inner),
        ("segments".to_owned(), Value::List(vec![segment])),
        ("kind".to_owned(), text("progress")),
        ("text".to_owned(), text("+3%")),
        ("direction".to_owned(), text("up")),
        ("color".to_owned(), Value::Number(255.0)),
    ]);
    let metric = Value::Object(vec![
        ("kind".to_owned(), text("metric")),
        ("caption".to_owned(), text("Revenue")),
        ("value".to_owned(), text("42")),
        ("trend".to_owned(), trend),
    ]);
    let read = ContentInput::deserialize(Value::List(vec![Value::List(vec![metric])])).unwrap();
    assert_eq!(read.shape, None);
    assert_eq!(read.data.kinds, [KindCode::Metric as u8]);
    assert_eq!(read.data.directions, [DirectionCode::Up as u8]);
    assert_eq!(read.data.colors, [255.0]);
    assert_eq!(read.data.text_bounds, [0, 7, 9, 12]);
    assert_eq!(read.data.segment_bounds, [0, 0]);
    assert!(read.data.fractions.is_empty());
}

#[test]
fn the_check_for_rust_names_finds_them() {
    let message = "Failed to deserialize JsValue into type `comb_engine_wasm::GraphBatch`: \
                   Error: invalid type: string \"1\", expected f64";
    assert!(names_rust(message));
    for named in [
        "TooManySlots",
        "expected f64",
        "a usize",
        "serde_wasm_bindgen",
    ] {
        assert!(names_rust(named), "{named}");
    }
    assert!(!names_rust("an integer from 0 to 0xFFFFFF"));
    assert!(!names_rust(
        "the value does not have the shape the bridge expects"
    ));
}

/// The content of a node of the time before content: one row of one title, `title`.
pub(super) fn titled(title: &str) -> Value {
    let text = |value: &str| Value::Text(value.to_owned());
    let element = Value::Object(vec![
        ("kind".to_owned(), text("text")),
        ("role".to_owned(), text("title")),
        ("weight".to_owned(), Value::Number(1.0)),
        ("text".to_owned(), text(title)),
    ]);
    Value::List(vec![Value::List(vec![element])])
}

/// A patch of `updateNode` of content: mostly content of any value, now and then another field of
/// a node or none, and now and then a value of any shape at all; the oracle of content judges it.
fn content_patch() -> impl Strategy<Value = Value> {
    let key = prop::sample::select(vec![
        "content", "content", "content", "id", "width", "x", "",
    ]);
    let value = prop_oneof![8 => content(true), 1 => anything()];
    let entries = prop::collection::vec((key.prop_map(str::to_owned), value), 0..3);
    prop_oneof![
        8 => entries.prop_map(Value::Object),
        1 => anything(),
    ]
}

/// A node `addNode` might be handed: mostly of the right shape with values to refuse here and
/// there, loose now and then, and now and then a value of any shape at all.
fn added_node() -> impl Strategy<Value = Value> {
    prop_oneof![
        6 => node(false, 0),
        3 => item(node(true, 0), true),
        1 => anything(),
    ]
}

/// Graph data of nodes `n0` and `n1` and the edges `edges`.
fn two_nodes(edges: Vec<Value>) -> Value {
    let node = |id: &str| {
        Value::Object(vec![
            ("id".to_owned(), Value::Text(id.to_owned())),
            ("x".to_owned(), Value::Number(0.0)),
            ("y".to_owned(), Value::Number(0.0)),
            ("width".to_owned(), Value::Number(1.0)),
            ("shape".to_owned(), Value::Text("rectangle".to_owned())),
            ("content".to_owned(), titled(id)),
        ])
    };
    Value::Object(vec![
        (
            "nodes".to_owned(),
            Value::List(vec![node("n0"), node("n1")]),
        ),
        ("edges".to_owned(), Value::List(edges)),
    ])
}

/// The bound on a piece of a string column (API-bridge-counts-index-builds): mostly a few code
/// units, so that a column crosses in many pieces, now and then around the longest values, and now
/// and then the snapshot's.
fn piece_bound() -> impl Strategy<Value = usize> {
    prop_oneof![
        6 => 1..=8_usize,
        3 => 1..=1_100_usize,
        1 => Just(1_usize << 28),
    ]
}

/// The graph a load of `data` builds, or why the load was refused, as the shell hands it to the
/// bridge, each string column in pieces of at most `bound` code units, or of its longest value:
/// graph data that is no object, or whose nodes or edges are no list, the snapshot of `api` cannot
/// read and refuses as malformed itself; the nodes cross as the columns it builds, each node read
/// as the node of `addNode` is, and one that is no object, nor a list, which is an object without
/// the fields, named as such; the edges as columns too, each read as the edge of `addEdge` is but
/// for its arrowhead and sides, which cross as their codes.
fn loaded(bound: usize, data: Value) -> Result<comb_engine::graph::Graph, GraphDataProblem> {
    loaded_in(bound, data, &Fonts::default())
}

/// The graph a load of `data` builds, as `loaded` builds it, laid out in `fonts`; every node of a
/// load the bridge accepts is laid out and drawn as a query at the near level does, and held to
/// its node: every placed rectangle finite and inside the node's width and height, and each
/// drawn text a prefix of its text, followed by an ellipsis where it was cut.
fn loaded_in(
    bound: usize,
    data: Value,
    fonts: &Fonts,
) -> Result<comb_engine::graph::Graph, GraphDataProblem> {
    let (nodes, edges) = match &data {
        Value::Object(fields) => (get(fields, "nodes"), get(fields, "edges")),
        _ => (None, None),
    };
    let (Some(Value::List(nodes)), Some(Value::List(edges))) = (nodes, edges) else {
        return Err(unshaped("the snapshot cannot read it"));
    };
    /// Each item of `items` read as an object, none where it is no object.
    fn read<T: for<'de> Deserialize<'de>>(items: &[Value]) -> Vec<Option<T>> {
        let item = |item: &Value| {
            fields_of(item).map(|_| {
                T::deserialize(item.clone())
                    .unwrap_or_else(|error| panic!("an object read as an item: {error}"))
            })
        };
        items.iter().map(item).collect()
    }
    let nodes: Vec<Option<NodeInput>> = read(nodes);
    let edges: Vec<Option<EdgeCells>> = read(edges);
    let nodes = OwnedColumns::in_pieces(bound, nodes.iter().map(Option::as_ref));
    let edges = OwnedEdgeColumns::in_pieces(bound, edges.iter().map(Option::as_ref));
    let loaded = load_of(&nodes.view(), &edges.view(), fonts)?;
    let mut content = nodes.content.clone();
    content.spans = loaded.spans;
    content.name_spans = loaded.name_spans;
    content.index_strings();
    let (mut cells, mut rows, mut placed) = (Vec::new(), Vec::new(), Vec::new());
    let mut drawn = crate::kept::Drawn::default();
    drawn.clear();
    // The texts each placed element shows, none of a progress bar and three of a metric, and the
    // name of an icon, which the shell draws as the image registered under it.
    let mut texts = Vec::new();
    for node in 0..loaded.graph.nodes_in_use() as usize {
        let [width, height] = [0, 1].map(|axis| f64::from(loaded.graph.sizes()[node * 2 + axis]));
        let start = placed.len();
        let frame = (
            loaded.graph.shape(node as u32),
            [width, height].map(|v| v as f32),
        );
        content.lay_out(node, frame, fonts, &mut cells, &mut rows, &mut placed);
        let laid = &placed[start..];
        drawn.draw(&content, node, &cells, laid, Level::Near, fonts);
        push_shown(&content, node, &cells, &mut texts);
        for at in &placed[start..] {
            let [x, y, w, h] = [at.x, at.y, at.width, at.height].map(f64::from);
            assert!(
                [x, y, w, h].iter().all(|v| v.is_finite() && *v >= 0.0),
                "{at:?}"
            );
            assert!(
                x + w <= width && y + h <= height,
                "{at:?} in {width} x {height}"
            );
        }
        content.content_of(node);
    }
    assert_eq!(drawn.bounds.len(), placed.len() + 1);
    assert_eq!(drawn.colors.len(), placed.len());
    assert_bars_within(&drawn, &placed);
    assert_parts_within(&drawn, &placed);
    assert_texts_drawn(&drawn, &placed, &texts);
    assert_names_whole(&drawn, &texts);
    // Each text is read back as the column holds it, mapped or not.
    let texts = super::values(&content.texts, &content.text_bounds).expect("mapped texts");
    for (index, text) in texts.into_iter().enumerate() {
        assert_eq!(content.text(index), text);
    }
    Ok(loaded.graph)
}

/// Pushes onto `texts` what each of `cells`, the content of the node at `node` of `content` as the
/// layout read it, shows: none of a progress bar and of a separator, which holds no element of the
/// columns, three of a metric, and the name of an icon, which the shell draws as its image.
fn push_shown<'c>(
    content: &'c super::ContentData,
    node: usize,
    cells: &[comb_engine::content::Cell],
    texts: &mut Vec<Vec<&'c str>>,
) {
    let mut elements = content.elements_of(node);
    for cell in cells {
        if matches!(cell.element, comb_engine::content::Element::Separator) {
            texts.push(vec![""]);
            continue;
        }
        let Some((_, _, element, at)) = elements.next() else {
            break;
        };
        let kind = content.kinds[element];
        texts.push(if kind == KindCode::Progress as u8 {
            vec![""]
        } else if kind == KindCode::Icon as u8 {
            vec![content.name(at.name)]
        } else if kind == KindCode::Metric as u8 {
            (0..3).map(|i| content.text(at.text + i)).collect()
        } else {
            vec![content.text(at.text)]
        });
    }
}

/// Asserts that the pieces of each bar `drawn` holds lie within the element `placed` holds of it,
/// from its left in order.
fn assert_bars_within(drawn: &crate::kept::Drawn, placed: &[comb_engine::content::Placed]) {
    assert_eq!(drawn.bar_bounds.len(), placed.len() + 1);
    assert_eq!(drawn.bars.len(), 4 * drawn.bar_colors.len());
    for (index, at) in placed.iter().enumerate() {
        let pieces = drawn.bar_bounds[index] as usize..drawn.bar_bounds[index + 1] as usize;
        let mut from = f64::from(at.x);
        for piece in pieces {
            let [x, y, w, h] = [0, 1, 2, 3].map(|i| f64::from(drawn.bars[piece * 4 + i]));
            assert!((x - from).abs() <= from.abs() * 1e-6, "{at:?}");
            assert!(
                w >= 0.0 && x + w <= f64::from(at.x) + f64::from(at.width),
                "{at:?}"
            );
            assert!(y >= f64::from(at.y) && y + h <= f64::from(at.y) + f64::from(at.height));
            from = x + w;
        }
    }
}

/// Asserts that each icon's text `drawn` holds is its name, `texts`, whole, never cut.
fn assert_names_whole(drawn: &crate::kept::Drawn, texts: &[Vec<&str>]) {
    let shown = split_utf16(&drawn.texts, &drawn.bounds);
    for ((shown, &kind), text) in shown.iter().zip(&drawn.kinds).zip(texts) {
        if kind == KindCode::Icon as u8 {
            assert_eq!(*shown, text[0]);
        }
    }
}

/// Asserts that each text `drawn` holds is a prefix of the text of its element, `texts`, an
/// ellipsis after it where it was cut; a metric's three, each cut on its own.
fn assert_texts_drawn(
    drawn: &crate::kept::Drawn,
    placed: &[comb_engine::content::Placed],
    texts: &[Vec<&str>],
) {
    let shown = split_utf16(&drawn.texts, &drawn.bounds);
    for (index, ((shown, at), text)) in shown.iter().zip(placed).zip(texts).enumerate() {
        let parts = drawn.part_bounds[index] as usize..drawn.part_bounds[index + 1] as usize;
        if parts.is_empty() {
            let prefix = if at.ellipsis {
                shown
                    .strip_suffix('\u{2026}')
                    .expect("an ellipsis after a cut text")
            } else {
                shown
            };
            assert!(text[0].starts_with(prefix), "{shown:?} of {text:?}");
            continue;
        }
        let start = drawn.bounds[index];
        let ends: Vec<u32> = std::iter::once(start)
            .chain(parts.map(|part| drawn.part_ends[part]))
            .collect();
        assert_eq!(ends.last(), Some(&drawn.bounds[index + 1]));
        let relative: Vec<u32> = ends.iter().map(|end| end - start).collect();
        for (part, text) in split_utf16(shown, &relative).into_iter().zip(text) {
            let prefix = part
                .strip_suffix('\u{2026}')
                .filter(|_| !text.starts_with(part))
                .unwrap_or(part);
            assert!(text.starts_with(prefix), "{part:?} of {text:?}");
        }
    }
}

/// Asserts that the parts and the arrow of each metric `drawn` holds lie within the cell `placed`
/// holds of it, and that no other element holds either.
fn assert_parts_within(drawn: &crate::kept::Drawn, placed: &[comb_engine::content::Placed]) {
    assert_eq!(drawn.part_bounds.len(), placed.len() + 1);
    assert_eq!(drawn.arrow_bounds.len(), placed.len() + 1);
    assert_eq!(drawn.parts.len(), 4 * drawn.part_ends.len());
    for (index, at) in placed.iter().enumerate() {
        let [left, top, width, height] = [at.x, at.y, at.width, at.height].map(f64::from);
        let parts = drawn.part_bounds[index] as usize..drawn.part_bounds[index + 1] as usize;
        let metric = drawn.kinds[index] == KindCode::Metric as u8;
        assert_eq!(parts.len(), if metric { 3 } else { 0 });
        for part in parts {
            let [x, y, w, h] = [0, 1, 2, 3].map(|i| f64::from(drawn.parts[part * 4 + i]));
            assert!(w >= 0.0 && x >= left && x + w <= left + width, "{at:?}");
            assert!(y >= top && y + h <= top + height, "{at:?}");
        }
        let arrows = drawn.arrow_bounds[index] as usize..drawn.arrow_bounds[index + 1] as usize;
        assert!(arrows.len() <= usize::from(metric));
        for arrow in arrows {
            for i in [0, 2, 4] {
                let x = f64::from(drawn.arrows[arrow * 6 + i]);
                assert!(x >= left && x <= left + width, "{at:?}");
            }
        }
    }
}

/// `text` cut at `bounds`, in UTF-16 code units.
fn split_utf16<'t>(text: &'t str, bounds: &[u32]) -> Vec<&'t str> {
    let mut offsets = Vec::with_capacity(bounds.len());
    let mut units = 0;
    let mut next = bounds.iter().peekable();
    for (byte, character) in text.char_indices() {
        while next.next_if(|&&bound| bound as usize == units).is_some() {
            offsets.push(byte);
        }
        units += character.len_utf16();
    }
    offsets.extend(next.map(|_| text.len()));
    offsets.windows(2).map(|at| &text[at[0]..at[1]]).collect()
}

/// Fonts of any metrics: per role a glyph advance, an ellipsis's, and a line height, mostly of an
/// ordinary font, now and then of none or of the largest, so that texts are cut and rows tall.
fn fonts() -> impl Strategy<Value = (Fonts, [f64; 3])> {
    let metric = || prop::sample::select(vec![0.0, 1.0, 6.5, 9.0, 30.0, MAX_METRIC]);
    let role = (metric(), metric(), metric());
    (role.clone(), role.clone(), role).prop_map(|roles| {
        let mut fonts = Fonts::default();
        let mut lines = [0.0; 3];
        let ellipsis = [u32::from(comb_engine::content::ELLIPSIS)];
        for (i, (role, (advance, dots, line))) in [Role::Title, Role::Body, Role::Caption]
            .into_iter()
            .zip([roles.0, roles.1, roles.2])
            .enumerate()
        {
            fonts.set(role, Font::new(&ellipsis, &[dots], advance, line).unwrap());
            lines[i] = line;
        }
        (fonts, lines)
    })
}

/// The edge `e0` from `n0` to `n1`, styled, dashed, and labelled, which a patch of `updateEdge`
/// changes.
fn base_edge() -> Vec<(String, Value)> {
    vec![
        ("id".to_owned(), Value::Text("e0".to_owned())),
        ("source".to_owned(), Value::Text("n0".to_owned())),
        ("target".to_owned(), Value::Text("n1".to_owned())),
        ("color".to_owned(), Value::Number(f64::from(0x12_3456))),
        ("arrow".to_owned(), Value::Text("end".to_owned())),
        ("sourceSide".to_owned(), Value::Text("bottom".to_owned())),
        ("targetSide".to_owned(), Value::Text("top".to_owned())),
        // A dash, labels, and a lightning bolt too, so that a patch that names none of them is
        // seen to keep them.
        (
            "dash".to_owned(),
            Value::List(vec![Value::Number(8.0), Value::Number(4.0)]),
        ),
        (
            "labels".to_owned(),
            Value::List(vec![Value::Object(vec![
                ("id".to_owned(), Value::Text("m".to_owned())),
                ("text".to_owned(), Value::Text("x".to_owned())),
                ("t".to_owned(), Value::Number(0.3)),
                ("offset".to_owned(), Value::Number(5.0)),
            ])]),
        ),
        ("lightning".to_owned(), Value::Bool(true)),
    ]
}

/// The fields a patch of `updateEdge` may set.
const PATCHED: [&str; 7] = [
    "color",
    "dash",
    "arrow",
    "labels",
    "lightning",
    "sourceSide",
    "targetSide",
];

/// A patch of `updateEdge`: some of the fields of an edge, of any value, and now and then a field
/// of another name among them.
fn edge_patch() -> impl Strategy<Value = Vec<(String, Value)>> {
    // `label`, which `labels` replaced, among the other names (API-edges-dock-nodes-or-edges).
    let other = prop::sample::select(vec!["id", "source", "width", "", "colour", "label"]);
    (
        edge((true, Focus::None), 0, 2, 0),
        0..128_u32,
        prop::option::of((0..5_usize, other)),
    )
        .prop_map(|(edge, keep, other)| {
            let Value::Object(fields) = edge else {
                unreachable!()
            };
            let mut patch: Vec<(String, Value)> = fields
                .into_iter()
                .filter(|(name, _)| {
                    let bit = PATCHED.iter().position(|f| f == name);
                    bit.is_some_and(|bit| keep & (1 << bit) != 0)
                })
                .collect();
            if let Some((at, name)) = other {
                patch.insert(at.min(patch.len()), (name.to_owned(), Value::Bool(false)));
            }
            patch
        })
}

/// The clauses of an end of an edge a load of random graph data rests on
/// (API-edges-dock-nodes-or-edges, *Ends*), each counted where it settles the case: a graph with
/// an end on an edge; an end on itself, on an edge that ends on another, and in a cycle, refused as
/// `invalidEdgeEnd`; an end on an edge the batch does not hold, as `missingEdge`; and, as
/// `invalidField`, an end that names a node and an edge both, a path parameter off 0 to 1, and a
/// side beside an end on an edge.
#[derive(Default)]
struct EndClauses {
    on_edge: Cell<u32>,
    itself: Cell<u32>,
    chain: Cell<u32>,
    cycle: Cell<u32>,
    missing: Cell<u32>,
    both: Cell<u32>,
    off_path: Cell<u32>,
    side_beside: Cell<u32>,
}

/// The edge of `value` whose identifier is `id`, and its fields.
fn edge_named<'v>(value: &'v Value, id: &str) -> Option<&'v Fields> {
    let edges = match fields_of(value).and_then(|fields| get(fields, "edges")) {
        Some(Value::List(edges)) => edges,
        _ => return None,
    };
    edges
        .iter()
        .filter_map(fields_of)
        .find(|fields| matches!(get(fields, "id"), Some(Value::Text(named)) if named == id))
}

/// The edge an end of `fields` names by `name`, `sourceEdge` or `targetEdge`, where it is a string.
fn named_edge<'v>(fields: &'v Fields, name: &str) -> Option<&'v str> {
    match get(fields, name) {
        Some(Value::Text(on)) => Some(on),
        _ => None,
    }
}

/// Counts in `clauses` the clause of an end of an edge that settled the load of `value`, by its
/// outcome `loaded`, where one did.
fn count_end_clause(
    value: &Value,
    loaded: &Result<comb_engine::graph::Graph, GraphDataProblem>,
    clauses: &EndClauses,
) {
    let bump = |count: &Cell<u32>| count.set(count.get() + 1);
    let absent = |value: Option<&Value>| matches!(value, None | Some(Value::Null));
    let index = |list: &GraphList, index: u32| match (list, value) {
        (GraphList::Edges, Value::Object(_)) => match get(fields_of(value).unwrap(), "edges") {
            Some(Value::List(edges)) => edges.get(index as usize).and_then(fields_of),
            _ => None,
        },
        _ => None,
    };
    match loaded {
        Ok(graph) => {
            let ends_on_edge = (0..graph.edges_in_use()).any(|e| {
                graph.edge(e).is_some_and(|spec| {
                    spec.source.edge().is_some() || spec.target.edge().is_some()
                })
            });
            if ends_on_edge {
                bump(&clauses.on_edge);
            }
        }
        Err(GraphDataProblem::InvalidEdgeEnd { edge, end }) => {
            let Some(fields) = edge_named(value, edge) else {
                return;
            };
            let Some(on) = named_edge(fields, end) else {
                return;
            };
            if on == edge {
                bump(&clauses.itself);
                return;
            }
            let back = edge_named(value, on).is_some_and(|other| {
                [SOURCE[1], TARGET[1]]
                    .into_iter()
                    .any(|name| named_edge(other, name) == Some(edge.as_str()))
            });
            bump(if back { &clauses.cycle } else { &clauses.chain });
        }
        Err(GraphDataProblem::MissingEdge { .. }) => bump(&clauses.missing),
        Err(GraphDataProblem::InvalidField {
            list,
            index: at,
            field,
            ..
        }) => {
            let Some(item) = index(list, *at) else { return };
            for names in [SOURCE, TARGET] {
                let on_edge = !absent(get(item, names[1]));
                if field == names[1] && on_edge && !absent(get(item, names[0])) {
                    bump(&clauses.both);
                } else if field == names[2] && on_edge {
                    bump(&clauses.off_path);
                } else if field == names[3] && on_edge {
                    bump(&clauses.side_beside);
                }
            }
        }
        Err(_) => {}
    }
}

/// One case of the test below: `value` loaded as columns, its strings in pieces of `bound`, in
/// `fonts` of the line heights `lines`, held to the oracles of the value it was built of, the
/// clause of an end of an edge that settled it counted in `clauses`.
fn graph_data_case(
    value: Value,
    bound: usize,
    (fonts, lines): (Fonts, [f64; 3]),
    clauses: &EndClauses,
) -> Result<(), TestCaseError> {
    let loaded = loaded_in(bound, value.clone(), &fonts);
    count_end_clause(&value, &loaded, clauses);
    let named = named_fields(&value);
    let batch = || GraphBatch::deserialize(value.clone()).ok();
    match loaded {
        // A value without the shape of graph data is refused before any check of the
        // bridge's own, as malformed.
        Err(error @ GraphDataProblem::Malformed { .. }) => {
            prop_assert!(!shaped(&value), "refused {:?}", error);
            prop_assert!(!messages(&error).into_iter().any(names_rust), "{:?}", error);
        }
        Ok(graph) => {
            prop_assert!(shaped(&value));
            let batch = batch().expect("graph data of its shape reads as a batch");
            prop_assert!(named.is_empty() && acceptable_in(&batch, &value, lines));
            prop_assert_eq!(graph.positions().len(), 2 * batch.nodes.len());
        }
        Err(error) => {
            prop_assert!(shaped(&value), "refused {:?}", error);
            prop_assert!(!messages(&error).into_iter().any(names_rust), "{:?}", error);
            match &error {
                // A field missing or of another type is named before any other check.
                GraphDataProblem::InvalidField {
                    list,
                    index,
                    id,
                    field,
                    ..
                } => {
                    let at = (*list, *index, id.clone(), field.clone());
                    prop_assert!(named.contains(&at), "refused {:?}", error);
                }
                // So is a shape of content the snapshot cannot flatten, at its position.
                GraphDataProblem::InvalidContentShape {
                    index,
                    id,
                    row,
                    column,
                    ..
                } => {
                    let at = (
                        GraphList::Nodes,
                        *index,
                        id.clone(),
                        "content.shape".to_owned(),
                    );
                    prop_assert!(named.contains(&at), "refused {:?}", error);
                    let node = &nodes_of_data(&value)[*index as usize];
                    let shape = fields_of(node).and_then(first_shape);
                    prop_assert_eq!(shape, Some((*row, *column)));
                }
                _ => {
                    let batch = batch().expect("graph data of its shape reads as a batch");
                    prop_assert!(named.is_empty(), "refused {:?}, not {:?}", error, named);
                    prop_assert!(!acceptable_in(&batch, &value, lines), "refused {:?}", error);
                }
            }
        }
    }
    Ok(())
}

/// Runs the cases of any graph data through a runner of its own, so that the floors of the clauses
/// of an end of an edge are asserted once, after its last case, from counts this test alone holds.
#[test]
fn any_graph_data_ends_in_a_typed_error_or_a_graph() {
    // Verifies: API-bridge-counts-index-builds, API-edges-dock-nodes-or-edges
    // A panic anywhere below fails the case; the runner catches it and shrinks the input. The load
    // crosses as columns, its strings in pieces of the bound generated with it, and is held to the
    // oracles of the value it was built of.
    let clauses = EndClauses::default();
    let mut config = ProptestConfig::with_cases(CASES);
    config.source_file = Some(file!());
    // As `proptest!` does: the environment's `PROPTEST_*` variables override the cases.
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let cases = (graph_data(), piece_bound(), fonts());
    let result = runner.run(&cases, |(value, bound, fonts)| {
        graph_data_case(value, bound, fonts, &clauses)
    });
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    let counts = [
        ("an end on an edge", clauses.on_edge.get()),
        ("on itself", clauses.itself.get()),
        ("on an edge on an edge", clauses.chain.get()),
        ("in a cycle", clauses.cycle.get()),
        ("on a missing edge", clauses.missing.get()),
        ("a node and an edge both", clauses.both.get()),
        ("a parameter off the path", clauses.off_path.get()),
        ("a side beside an end on an edge", clauses.side_beside.get()),
    ];
    for (clause, count) in counts {
        assert!(count >= END_FLOOR, "{clause}: {count} cases");
    }
}

/// The floor of cases each clause of an end of an edge rests on, in a run of `CASES`, well below
/// the fewest six runs met: from 179 to 199 cases in a cycle, the rarest clause, and 198 to 229 of
/// a node and an edge both, 273 to 337 of a parameter off the path, 250 to 289 of a side beside an
/// end on an edge, 282 to 330 loaded with an end on an edge, 375 to 444 on a missing edge, 488 to
/// 563 on an edge on an edge, and 669 to 723 on itself; so that a generator that stops making a
/// clause fails, and no run of the seeds proptest draws at random does.
const END_FLOOR: u32 = 100;

/// Runs the cases of an added edge through a runner of its own, so that the floor of loops is
/// asserted once, after its last case, from counts this test alone holds: a case proptest replays
/// before the new ones, from a persisted regression, cannot move when the floor is checked.
#[test]
fn an_added_edge_is_refused_exactly_as_a_load_of_it_alone_and_a_loop_besides_unless_allowed() {
    // Verifies: ARCH-one-workspace-per-example, API-edges-dock-nodes-or-edges, Q-7
    let (taken, refused) = (Cell::new(0_u32), Cell::new(0_u32));
    let mut config = ProptestConfig::with_cases(CASES);
    config.source_file = Some(file!());
    // As `proptest!` does: the environment's `PROPTEST_*` variables, `PROPTEST_CASES` among them,
    // override the cases, as they do for every other test of this file.
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let cases = (
        prop_oneof![9 => edge((true, Focus::None), 0, 2, 0), 1 => anything()],
        piece_bound(),
        any::<bool>(),
    );
    let result = runner.run(&cases, |(value, bound, loops)| {
        added_edge_case(value, bound, loops, &taken, &refused)
    });
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    // Every case has run: each clause rests on loops enough.
    let (taken, refused) = (taken.get(), refused.get());
    assert!(
        taken >= 200 && refused >= 200,
        "{taken} added, {refused} refused"
    );
}

/// One case of the test above: the edge `value` added to two nodes whose strings cross in pieces
/// of `bound`, loops allowed or not, the loops it adds counted in `taken` and those it refuses in
/// `refused`.
fn added_edge_case(
    value: Value,
    bound: usize,
    loops: bool,
    taken: &Cell<u32>,
    refused: &Cell<u32>,
) -> Result<(), TestCaseError> {
    // Where loops are allowed, a loop is added exactly as a load of it alone takes it.
    let as_load = loaded(bound, two_nodes(vec![value.clone()]));
    // An end the graph does not hold is `api`'s to refuse, against its map.
    prop_assume!(!matches!(
        as_load,
        Err(GraphDataProblem::MissingNode { .. })
    ));
    let end = |name: &str| match &value {
        Value::Object(fields) => {
            fields
                .iter()
                .find(|(k, _)| k == name)
                .and_then(|(_, v)| match v {
                    Value::Text(t) if t == "n0" || t == "n1" => Some(t.clone()),
                    _ => None,
                })
        }
        _ => None,
    };
    let (source, target) = (end("source"), end("target"));
    let slot_of = |end: &Option<String>| u32::from(end.as_deref() == Some("n1"));
    let mut graph = loaded(bound, two_nodes(Vec::new())).unwrap();
    let added = EdgeInput::deserialize(value.clone())
        .map_err(|error| EdgeRefusal::Data(unshaped(error)))
        .and_then(|edge| add_edge_to(&mut graph, &edge, slot_of(&source), slot_of(&target), loops));
    let typed = matches!(
        as_load,
        Err(GraphDataProblem::InvalidField { .. }
            | GraphDataProblem::IdTooLong { .. }
            | GraphDataProblem::Malformed { .. })
    );
    let looped = source.is_some() && source == target;
    if looped && loops && added.is_ok() {
        taken.set(taken.get() + 1);
    }
    if looped && !typed && !loops {
        refused.set(refused.get() + 1);
        prop_assert!(
            matches!(
                added,
                Err(EdgeRefusal::Data(GraphDataProblem::SelfEdge { .. }))
            ),
            "{:?}",
            added
        );
        prop_assert_eq!(graph.edges_in_use(), 0);
        return Ok(());
    }
    // Held to the oracle on its own too, so that a check a load shares with it, dropped,
    // is seen.
    prop_assert_eq!(added.is_ok(), accepted_alone(value.clone()), "{:?}", added);
    match (added, as_load) {
        (Ok(slot), Ok(expected)) => {
            prop_assert_eq!(slot, 0);
            prop_assert_eq!(graph.edge(0), expected.edge(0));
        }
        (Err(error), Err(expected)) => {
            prop_assert_eq!(error, EdgeRefusal::Data(expected));
            prop_assert_eq!(graph.edges_in_use(), 0);
        }
        (added, as_load) => {
            prop_assert!(false, "added {:?}, loaded {:?}", added, as_load.map(|_| ()))
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn an_edge_patch_is_refused_exactly_as_a_load_of_the_edge_it_makes_and_the_edge_kept(
        patch in edge_patch(),
        bound in piece_bound(),
    ) {
        // Verifies: ARCH-one-workspace-per-example, API-edits-report-companion-moves, Q-7
        let mut graph = loaded(bound, two_nodes(vec![Value::Object(base_edge())])).unwrap();
        let before = graph.edge(0).cloned();
        let other = patch
            .iter()
            .find(|(name, _)| !PATCHED.contains(&name.as_str()))
            .map(|(name, _)| name.clone());
        let mut merged = base_edge();
        for (name, value) in patch.iter().take_while(|(name, _)| Some(name) != other.as_ref()) {
            merged.retain(|(k, _)| k != name);
            merged.push((name.clone(), value.clone()));
        }
        let updated = EdgePatch::deserialize(Value::Object(patch))
            .map_err(|error| EdgeRefusal::Data(unshaped(error)))
            .and_then(|patch| update_edge_in(&mut graph, 0, "e0", patch));
        if let Some(field) = other {
            prop_assert_eq!(updated, Err(EdgeRefusal::Data(GraphDataProblem::UnknownEdgePatchField {
                edge: "e0".to_owned(),
                field,
            })));
            prop_assert_eq!(graph.edge(0).cloned(), before);
            return Ok(());
        }
        // Held to the oracle on its own too, as an added edge is.
        prop_assert_eq!(updated.is_ok(), accepted_alone(Value::Object(merged.clone())), "{:?}", updated);
        match (updated, loaded(bound, two_nodes(vec![Value::Object(merged)]))) {
            (Ok(()), Ok(expected)) => prop_assert_eq!(graph.edge(0), expected.edge(0)),
            (Err(error), Err(expected)) => {
                prop_assert_eq!(error, EdgeRefusal::Data(expected));
                prop_assert_eq!(graph.edge(0).cloned(), before);
            }
            (updated, as_load) => prop_assert!(false, "updated {:?}, loaded {:?}", updated, as_load.map(|_| ())),
        }
    }

    #[test]
    fn an_added_node_is_refused_exactly_as_a_load_of_it_alone_and_the_graph_kept(
        value in added_node(),
        bound in piece_bound(),
    ) {
        // Verifies: ARCH-one-workspace-per-example, ARCH-engine-edits-nested-graph, Q-7
        let with_a = || {
            let a = Value::Object(vec![
                ("id".to_owned(), Value::Text("a".to_owned())),
                ("x".to_owned(), Value::Number(0.0)),
                ("y".to_owned(), Value::Number(0.0)),
                ("width".to_owned(), Value::Number(1.0)),
                ("shape".to_owned(), Value::Text("rectangle".to_owned())),
                ("content".to_owned(), titled("A")),
            ]);
            let data = Value::Object(vec![
                ("nodes".to_owned(), Value::List(vec![a])),
                ("edges".to_owned(), Value::List(Vec::new())),
            ]);
            graph_of(&GraphBatch::deserialize(data).unwrap()).unwrap()
        };
        let alone = Value::Object(vec![
            ("nodes".to_owned(), Value::List(vec![value.clone()])),
            ("edges".to_owned(), Value::List(Vec::new())),
        ]);
        let as_load = loaded(bound, alone)
            .map(|graph| (graph.positions().to_vec(), graph.sizes().to_vec()));
        let mut graph = with_a();
        let added = NodeInput::deserialize(value)
            .map_err(unshaped)
            .and_then(|node| add_node_to(&mut graph, &node, (None, None, None), &Fonts::default(), 0));
        match (added, as_load) {
            (Ok(super::load::Added { slot, .. }), Ok((positions, sizes))) => {
                prop_assert_eq!(slot, 1);
                prop_assert_eq!(&graph.positions()[2..], &positions[..]);
                prop_assert_eq!(&graph.sizes()[2..], &sizes[..]);
            }
            (Err(error), Err(expected)) => {
                prop_assert_eq!(error, expected);
                prop_assert_eq!(graph.positions(), &[0.0, 0.0][..]);
                prop_assert_eq!(graph.nodes_in_use(), 1);
            }
            (added, as_load) => prop_assert!(false, "added {:?}, loaded {:?}", added, as_load),
        }
    }

    #[test]
    fn any_patch_ends_in_a_typed_error_or_is_accepted(value in content_patch()) {
        // Verifies: REN-node-content-and-outline-hits, Q-7
        // A patch is accepted exactly where each of its fields is content a load of the node
        // accepts, up to the first field of another name, after which nothing is read.
        let entries = match &value {
            Value::Object(entries) => Some(entries.clone()),
            _ => None,
        };
        match NodePatch::deserialize(value).map_err(unshaped) {
            Err(error) => prop_assert!(!messages(&error).into_iter().any(names_rust)),
            Ok(patch) => {
                let entries = entries.expect("a patch read of an object");
                let read: Vec<_> = entries.iter().scan(false, |done, (key, value)| {
                    (!*done).then(|| { *done = key != "content"; (key, value) })
                }).collect();
                let fine = read.iter().all(|(key, value)| {
                    let node = Value::Object(vec![("content".to_owned(), (*value).clone())]);
                    *key == "content" && content_ok(&node)
                });
                let sets = read.iter().any(|(key, _)| *key == "content");
                match patch_of("n", (crate::graph_data::RECTANGLE.0, false), None, &patch, &Fonts::default(), 0) {
                    Ok(checked) => prop_assert!(fine && checked.content.is_some() == sets),
                    Err(error) => {
                        prop_assert!(!fine);
                        prop_assert!(!messages(&error).into_iter().any(names_rust));
                    }
                }
            }
        }
    }
}

/// An element of well-formed content as the count of the budget reads it: its strings, the texts
/// and the names alike, a progress bar none.
#[derive(Clone, Debug)]
enum Counted {
    Text(String),
    Action(String, String),
    Badge(String),
    Progress,
    Metric([String; 3]),
    Icon(String),
}

/// A string of content of up to three characters of one, two, and one UTF-16 code units.
fn counted_string() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(vec!['a', '😀', 'é']), 0..4)
        .prop_map(|characters| characters.into_iter().collect())
}

/// Well-formed content of up to three rows of up to three elements of every kind.
fn counted_content() -> impl Strategy<Value = Vec<Vec<Counted>>> {
    let s = counted_string;
    let element = prop_oneof![
        s().prop_map(Counted::Text),
        (s(), s()).prop_map(|(text, id)| Counted::Action(text, id)),
        s().prop_map(Counted::Badge),
        Just(Counted::Progress),
        (s(), s(), s()).prop_map(|(c, v, t)| Counted::Metric([c, v, t])),
        s().prop_map(Counted::Icon),
    ];
    prop::collection::vec(prop::collection::vec(element, 1..4), 0..4)
}

/// The code units of the strings of `rows`, counted apart from the bridge.
fn units_in(rows: &[Vec<Counted>]) -> u64 {
    let units = |s: &String| s.encode_utf16().count() as u64;
    rows.iter()
        .flatten()
        .map(|element| match element {
            Counted::Text(text) | Counted::Badge(text) | Counted::Icon(text) => units(text),
            Counted::Action(text, id) => units(text) + units(id),
            Counted::Metric(texts) => texts.iter().map(units).sum(),
            Counted::Progress => 0,
        })
        .sum()
}

/// `rows` as the node of `addNode` crosses its content.
fn content_input(rows: &[Vec<Counted>]) -> ContentInput {
    let mut content = ContentInput::new();
    for row in rows {
        for element in row {
            match element {
                Counted::Text(s) => {
                    let body = RoleCode::Body as u8;
                    content.push(KindCode::Text, 1.0, body, f64::NAN, Some(s), None);
                }
                Counted::Action(s, id) => {
                    content.push(KindCode::Action, 1.0, 0, f64::NAN, Some(s), Some(id));
                }
                Counted::Badge(s) => content.push(KindCode::Badge, 1.0, 0, 0.0, Some(s), None),
                Counted::Progress => {
                    content.push(KindCode::Progress, 1.0, 0, f64::NAN, None, None);
                    content.push_segment(0.5, 0.0);
                }
                Counted::Metric([c, v, t]) => content.push_metric(
                    1.0,
                    DirectionCode::Up as u8,
                    0.0,
                    [Some(c), Some(v), Some(t)],
                ),
                Counted::Icon(name) => {
                    content.push(KindCode::Icon, 1.0, 0, f64::NAN, None, Some(name));
                }
            }
        }
        content.end_row(false);
    }
    content
}

/// The node `id` at (0, 0), 100 wide, of `rows`.
fn counted_node(id: String, rows: &[Vec<Counted>]) -> NodeInput {
    NodeInput {
        id: id.into(),
        x: 0.0.into(),
        y: 0.0.into(),
        width: 100.0.into(),
        shape: crate::NodeShape::Rectangle.into(),
        container: None.into(),
        is_container: None.into(),
        height: None.into(),
        resizable: None.into(),
        outline: None.into(),
        divide: None.into(),
        regions: None.into(),
        attached_to: None.into(),
        side: None.into(),
        offset: None.into(),
        rides: None.into(),
        content: content_input(rows).into(),
    }
}

/// An edit of the count's property test: a load of nodes of content, an addition, an update of
/// the node a pick chooses among those the graph holds, or a removal of those its picks choose,
/// one now and then named twice.
#[derive(Clone, Debug)]
enum Edit {
    Load(Vec<Vec<Vec<Counted>>>),
    Add(Vec<Vec<Counted>>),
    Update(usize, Vec<Vec<Counted>>),
    Remove(Vec<usize>),
}

fn edit() -> impl Strategy<Value = Edit> {
    prop_oneof![
        1 => prop::collection::vec(counted_content(), 0..4).prop_map(Edit::Load),
        3 => counted_content().prop_map(Edit::Add),
        3 => (any::<usize>(), counted_content()).prop_map(|(pick, c)| Edit::Update(pick, c)),
        2 => prop::collection::vec(any::<usize>(), 1..3).prop_map(Edit::Remove),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn the_count_of_content_equals_the_code_units_the_graph_holds_after_every_edit(
        budget in 0..48_u64,
        edits in prop::collection::vec(edit(), 1..12),
    ) {
        // Verifies: REN-node-content-and-outline-hits, API-bridge-counts-index-builds, Q-7
        // The budget lowered so that edits pass it; each edit is taken exactly where the code
        // units the graph holds besides the node, and the node's, stay within it, and the engine's
        // count is the sum of what the nodes it holds were given, counted apart from the bridge.
        let past = |node: &str| GraphDataProblem::ContentBudgetExceeded {
            node: node.to_owned(),
            limit: MAX_CONTENT_UNITS,
        };
        TEST_BUDGET.set(Some(budget));
        let mut engine = Engine::new();
        // Per node the graph holds, its slot and the code units of its content.
        let mut held: Vec<(u32, u64)> = Vec::new();
        for (step, edit) in edits.into_iter().enumerate() {
            let total: u64 = held.iter().map(|&(_, units)| units).sum();
            match edit {
                Edit::Load(nodes) => {
                    let units: Vec<u64> = nodes.iter().map(|rows| units_in(rows)).collect();
                    let inputs: Vec<NodeInput> = nodes
                        .iter()
                        .enumerate()
                        .map(|(i, rows)| counted_node(format!("n{i}"), rows))
                        .collect();
                    let columns = OwnedColumns::of(inputs.iter().map(Some));
                    let loaded = load_into(&mut engine, &columns, &OwnedEdgeColumns::of([]));
                    if units.iter().sum::<u64>() <= budget {
                        prop_assert_eq!(loaded, Ok(numbered(nodes.len())));
                        held = units
                            .into_iter()
                            .enumerate()
                            .map(|(i, u)| (numbered(i), u))
                            .collect();
                    } else {
                        let refused = matches!(
                            loaded,
                            Err(GraphDataProblem::ContentBudgetExceeded { .. })
                        );
                        prop_assert!(refused, "{:?}", loaded);
                    }
                }
                Edit::Add(rows) => {
                    let id = format!("a{step}");
                    let added = engine.add(&counted_node(id.clone(), &rows), (None, None, None));
                    let units = units_in(&rows);
                    if total + units <= budget {
                        let slot = added.expect("an addition within the budget is taken");
                        held.push((slot, units));
                    } else {
                        prop_assert_eq!(added, Err(past(&id)));
                    }
                }
                Edit::Update(pick, rows) => {
                    if held.is_empty() {
                        continue;
                    }
                    let at = pick % held.len();
                    let (slot, old) = held[at];
                    let content = content_input(&rows).into();
                    let patch = NodePatch(vec![("content".to_owned(), content)]);
                    let updated = engine.update(slot, "u", &patch);
                    let units = units_in(&rows);
                    if total - old + units <= budget {
                        prop_assert_eq!(updated, Ok(()));
                        held[at].1 = units;
                    } else {
                        prop_assert_eq!(updated, Err(CallRefusal::Data(past("u"))));
                    }
                }
                Edit::Remove(picks) => {
                    if held.is_empty() {
                        continue;
                    }
                    let slots: Vec<u32> =
                        picks.iter().map(|pick| held[pick % held.len()].0).collect();
                    prop_assert!(engine.nodes_removed(&slots).is_ok());
                    held.retain(|(slot, _)| !slots.contains(slot));
                }
            }
            let total: u64 = held.iter().map(|&(_, units)| units).sum();
            prop_assert_eq!(engine.content.units(), total);
            prop_assert_eq!(engine.graph.nodes_in_use() as usize, held.len());
        }
        TEST_BUDGET.set(None);
    }
}

/// The outcomes a load of a random nesting rests on, counted per clause: a field of another type
/// named in the first pass, a container that names no node, one that is no container, a node in
/// itself or a node it holds, and a nesting taken.
#[derive(Default)]
struct NestingCases {
    first_pass: Cell<u32>,
    no_node: Cell<u32>,
    not_a_container: Cell<u32>,
    in_itself: Cell<u32>,
    taken: Cell<u32>,
}

/// A nesting as the test below generates it: per node the slot its container names, or none;
/// whether it is a container; and the first field of another type, its node and whether it is the
/// mark, or none.
type NestingInput = (Vec<Option<u32>>, Vec<bool>, Option<(u32, bool)>);

/// A random nesting of up to eight nodes, a container naming one past the nodes where it names
/// none.
fn random_nesting() -> impl Strategy<Value = NestingInput> {
    (1_usize..=8).prop_flat_map(|count| {
        let slot = prop_oneof![1 => Just(None), 3 => (0..=count as u32).prop_map(Some)];
        (
            proptest::collection::vec(slot, count),
            proptest::collection::vec(prop_oneof![1 => Just(false), 2 => Just(true)], count),
            proptest::option::weighted(0.1, (0..count as u32, any::<bool>())),
        )
    })
}

#[test]
fn a_load_s_nesting_is_refused_exactly_where_an_oracle_finds_a_node_out_of_place() {
    // Verifies: API-bridge-counts-index-builds, ARCH-engine-edits-nested-graph, Q-7
    let cases = NestingCases::default();
    let mut config = ProptestConfig::with_cases(CASES);
    config.source_file = Some(file!());
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let result = runner.run(&random_nesting(), |(containers, marks, mistyped)| {
        nesting_case(&containers, &marks, mistyped, &cases)
    });
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    for (clause, count) in [
        ("first pass", &cases.first_pass),
        ("no node", &cases.no_node),
        ("not a container", &cases.not_a_container),
        ("in itself", &cases.in_itself),
        ("taken", &cases.taken),
    ] {
        assert!(count.get() >= 200, "{clause}: {}", count.get());
    }
}

/// The name of node `i` of the test above.
fn nested_name(i: usize) -> String {
    format!("n{i}")
}

/// One case of the test above: nodes `n0`, `n1`, … at (10 i, 5 i), each 100 wide, nested by
/// `containers` and `marks`, a field of another type at `mistyped`, loaded and judged by an oracle
/// that walks each chain of containers from the inputs alone.
fn nesting_case(
    containers: &[Option<u32>],
    marks: &[bool],
    mistyped: Option<(u32, bool)>,
    cases: &NestingCases,
) -> Result<(), TestCaseError> {
    use super::{NodeField, node_columns::Refused};
    let count = containers.len();
    let names: Vec<String> = (0..count).map(nested_name).collect();
    let nodes: Vec<(&str, f64, f64)> = (0..count)
        .map(|i| (names[i].as_str(), 10.0 * i as f64, 5.0 * i as f64))
        .collect();
    let data = super::tests::batch(&nodes, &[]);
    let mut columns = OwnedColumns::of(data.nodes.iter().map(Some)).nested(containers, marks);
    columns.refused = mistyped.map(|(index, mark)| Refused {
        index,
        field: if mark {
            NodeField::IsContainer
        } else {
            NodeField::Container
        },
        row: None,
        column: None,
    });
    let loaded = super::tests::load_columns(&columns);
    match (loaded, expected_nesting(containers, marks, mistyped, cases)) {
        (Err(problem), Some(expected)) => prop_assert_eq!(problem, expected),
        (Ok(graph), None) => {
            cases.taken.set(cases.taken.get() + 1);
            for (node, &mark) in marks.iter().enumerate() {
                let (mut x, mut y, mut at) = (0.0, 0.0, node);
                loop {
                    x += 10.0 * at as f64;
                    y += 5.0 * at as f64;
                    match containers[at] {
                        Some(up) => at = up as usize,
                        None => break,
                    }
                }
                let world = &graph.positions()[node * 2..node * 2 + 2];
                prop_assert_eq!(world, &[x as f32, y as f32][..], "node {}", node);
                prop_assert_eq!(graph.is_container(node as u32), mark);
            }
        }
        (outcome, expected) => {
            prop_assert!(false, "{outcome:?}, but expected {expected:?}");
        }
    }
    Ok(())
}

/// What the oracle of the test above expects a load of a nesting to refuse, counted in `cases`
/// by the clause that settles it: the field of another type, else the first node in slot order out
/// of place, by its rules in order; or none.
fn expected_nesting(
    containers: &[Option<u32>],
    marks: &[bool],
    mistyped: Option<(u32, bool)>,
    cases: &NestingCases,
) -> Option<GraphDataProblem> {
    use super::problem::{
        A_FLAG, A_MARKED_CONTAINER, A_NODE_OF_THE_GRAPH, AN_ID_OR_NONE, NOT_IN_ITSELF,
    };
    let count = containers.len();
    if let Some((index, mark)) = mistyped {
        cases.first_pass.set(cases.first_pass.get() + 1);
        let (field, expected) = if mark {
            ("isContainer", A_FLAG)
        } else {
            ("container", AN_ID_OR_NONE)
        };
        return Some(GraphDataProblem::InvalidField {
            list: GraphList::Nodes,
            index,
            id: Some(nested_name(index as usize)),
            field: field.to_owned(),
            expected: expected.to_owned(),
        });
    }
    let within = |slot: u32| (slot as usize) < count;
    // Whether the chain of containers up from `from` reaches `node` within as many steps as there
    // are nodes.
    let reaches = |from: u32, node: u32| {
        let mut at = from;
        for _ in 0..=count {
            if at == node {
                return true;
            }
            match containers[at as usize] {
                Some(up) if within(up) && marks[up as usize] => at = up,
                _ => return false,
            }
        }
        false
    };
    (0..count).find_map(|node| {
        let container = containers[node]?;
        let (clause, expected) = if !within(container) {
            (&cases.no_node, A_NODE_OF_THE_GRAPH)
        } else if !marks[container as usize] {
            (&cases.not_a_container, A_MARKED_CONTAINER)
        } else if reaches(container, node as u32) {
            (&cases.in_itself, NOT_IN_ITSELF)
        } else {
            return None;
        };
        clause.set(clause.get() + 1);
        Some(GraphDataProblem::InvalidContainer {
            node: nested_name(node),
            field: "container".to_owned(),
            expected: expected.to_owned(),
        })
    })
}

/// A region of the test below: the index of the region it lies in, picked among those before it,
/// or none; its size; whether it has a name and a dashed line; its division, which a region that
/// holds regions takes in any case.
type RegionCase = (Option<usize>, f64, bool, bool, bool);

/// Regions of the test below, one to twelve, and now and then a field of another type in one of
/// them, by the index of the region and of the field.
fn random_regions() -> impl Strategy<Value = (Vec<RegionCase>, Option<(usize, usize)>)> {
    (1_usize..=12).prop_flat_map(|count| {
        let region = (
            proptest::option::weighted(0.5, 0_usize..64),
            1.0..200.0f64,
            any::<bool>(),
            any::<bool>(),
            any::<bool>(),
        );
        (
            proptest::collection::vec(region, count),
            proptest::option::weighted(0.2, (0..count, 0_usize..6)),
        )
    })
}

/// The region `k` of `cases` as the host application's data, flat as `api` hands it over, its
/// `of` the region it lies in, of the division `axis` where it divides, and `mistyped` naming one
/// of its fields of another type.
fn region_value(k: usize, case: &RegionCase, holds: bool, mistyped: Option<usize>) -> Value {
    let (of, size, named, dashed, across) = *case;
    let text = |s: &str| Value::Text(s.to_owned());
    let mut fields = vec![
        ("id".to_owned(), text(&format!("r{k}"))),
        ("size".to_owned(), Value::Number(size)),
        (
            "line".to_owned(),
            if dashed {
                Value::List(vec![Value::Number(6.0), Value::Number(4.0)])
            } else {
                text("solid")
            },
        ),
    ];
    if named {
        fields.push(("name".to_owned(), text("name")));
    }
    if holds || across {
        fields.push((
            "divide".to_owned(),
            text(if across { "across" } else { "down" }),
        ));
    }
    if let Some(of) = of {
        fields.push(("of".to_owned(), Value::Number(of as f64)));
    }
    let Some(field) = mistyped else {
        return Value::Object(fields);
    };
    let wrong = match field {
        0 => ("id", Value::Number(1.0)),
        1 => ("size", text("1")),
        2 => ("line", Value::Number(1.0)),
        3 => ("name", Value::Number(1.0)),
        4 => ("divide", text("sideways")),
        _ => return Value::Bool(false),
    };
    fields.retain(|(name, _)| name != wrong.0);
    fields.push((wrong.0.to_owned(), wrong.1));
    Value::Object(fields)
}

#[test]
fn a_load_of_random_regions_crosses_them_unchanged_and_refuses_a_value_of_another_type_by_its_field()
 {
    // Verifies: API-bridge-counts-index-builds, ARCH-regions-are-container-slots
    let (crossed, refused) = (Cell::new(0), Cell::new(0));
    let mut config = ProptestConfig::with_cases(2_000);
    config.source_file = Some(file!());
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let result = runner.run(&random_regions(), |(mut cases, mistyped)| {
        // Each region lies in one before it, or in the node.
        for (k, case) in cases.iter_mut().enumerate() {
            case.0 = case.0.filter(|_| k > 0).map(|pick| pick % k);
        }
        let mut holds = vec![false; cases.len()];
        for parent in cases.iter().filter_map(|case| case.0) {
            holds[parent] = true;
        }
        let regions: Vec<Value> = cases
            .iter()
            .enumerate()
            .map(|(k, case)| {
                let wrong = mistyped.filter(|&(at, _)| at == k).map(|(_, field)| field);
                region_value(k, case, holds[k], wrong)
            })
            .collect();
        let mut node = match titled_node("act") {
            Value::Object(fields) => fields,
            _ => unreachable!("a node is an object"),
        };
        node.push(("divide".to_owned(), Value::Text("across".to_owned())));
        node.push(("regions".to_owned(), Value::List(regions)));
        let data = Value::Object(vec![
            ("nodes".to_owned(), Value::List(vec![Value::Object(node)])),
            ("edges".to_owned(), Value::List(Vec::new())),
        ]);
        let batch = GraphBatch::deserialize(data).expect("graph data of the right shape");
        let loaded = graph_of(&batch);
        if mistyped.is_some() {
            prop_assert!(
                matches!(&loaded, Err(GraphDataProblem::InvalidField { field, .. })
                    if field == "regions" || field == "divide"),
                "{loaded:?}"
            );
            refused.set(refused.get() + 1);
            return Ok(());
        }
        let graph = loaded.expect("a valid load");
        // Names, lines, sizes, and what each lies in cross the columns unchanged.
        let node = &batch.nodes[0];
        let (_, read) = super::regions_of("act", 0, &node.divide, &node.regions)
            .expect("regions of their types");
        for (region, case) in read.iter().zip(&cases) {
            prop_assert_eq!(region.parent, case.0);
            prop_assert_eq!(region.size, case.1);
            prop_assert_eq!(region.name.as_deref(), case.2.then_some("name"));
            prop_assert_eq!(region.dash, case.3.then_some([6.0, 4.0]));
        }
        let columns = OwnedColumns::of(batch.nodes.iter().map(Some));
        let view = columns.view();
        let trees = view.regions.trees(view.divide).expect("columns that fit");
        prop_assert_eq!(&trees[0].1, &read);
        // Each region in its slot after the node, in what it lies in, divided where it holds
        // regions, and at least its size along the division it lies in.
        let slot = |k: usize| k as u32 + 1;
        prop_assert_eq!(graph.regions_of(0).len(), cases.len());
        for (k, case) in cases.iter().enumerate() {
            let container = case.0.map_or(0, slot);
            prop_assert_eq!(graph.container(slot(k)), container);
            prop_assert!(graph.is_region(slot(k)));
            prop_assert_eq!(graph.holds_regions(slot(k)), holds[k]);
            let axis = graph
                .divided(container)
                .expect("what a region lies in is divided");
            let extent = graph.sizes()[slot(k) as usize * 2 + axis.index()];
            prop_assert!(f64::from(extent) >= case.1 as f32 as f64 - 1e-3);
        }
        crossed.set(crossed.get() + 1);
        Ok(())
    });
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    assert!(
        crossed.get() >= 500 && refused.get() >= 100,
        "{crossed:?} {refused:?}"
    );
}

/// A node of the example's shape: `id` at the origin, 100 wide, of one title.
fn titled_node(id: &str) -> Value {
    Value::Object(vec![
        ("id".to_owned(), Value::Text(id.to_owned())),
        ("x".to_owned(), Value::Number(0.0)),
        ("y".to_owned(), Value::Number(0.0)),
        ("width".to_owned(), Value::Number(100.0)),
        ("shape".to_owned(), Value::Text("rectangle".to_owned())),
        ("content".to_owned(), titled("t")),
    ])
}

/// The boxes and the marks of the node in slot 0 and of its regions, at every depth, in the order
/// `regions_of` gives them: each slot with its box, whether it is a region, a container, and
/// divided, and in which direction.
type Laid = Vec<(u32, [f32; 4], bool, bool, Option<comb_engine::graph::Axis>)>;

/// What `engine` holds of the node in slot 0 and its regions, as `Laid` says.
fn laid_out(engine: &Engine) -> Laid {
    let graph = &engine.graph;
    std::iter::once(0)
        .chain(graph.regions_of(0))
        .map(|slot| {
            let i = slot as usize * 2;
            let (at, size) = (graph.positions(), graph.sizes());
            let bounds = [at[i], at[i + 1], size[i], size[i + 1]];
            let marks = (graph.is_region(slot), graph.is_container(slot));
            (slot, bounds, marks.0, marks.1, graph.divided(slot))
        })
        .collect()
}

#[test]
fn a_random_division_by_a_load_by_add_node_and_by_update_node_gives_equal_boxes_and_marks() {
    // Verifies: ARCH-regions-are-container-slots, ARCH-engine-edits-nested-graph
    // The division of a node is one operation of the engine, whichever of the three paths
    // hands it over, so that all three lay the node and its regions out alike.
    let compared = Cell::new(0);
    let mut config = ProptestConfig::with_cases(1_000);
    config.source_file = Some(file!());
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let strategy = (
        random_regions(),
        any::<bool>(),
        any::<bool>(),
        20.0..400.0f64,
    );
    let result = runner.run(&strategy, |((mut cases, _), across, marked, width)| {
        for (k, case) in cases.iter_mut().enumerate() {
            case.0 = case.0.filter(|_| k > 0).map(|pick| pick % k);
        }
        let mut holds = vec![false; cases.len()];
        for parent in cases.iter().filter_map(|case| case.0) {
            holds[parent] = true;
        }
        let regions = Value::List(
            cases
                .iter()
                .enumerate()
                .map(|(k, case)| region_value(k, case, holds[k], None))
                .collect(),
        );
        let divide = Value::Text(if across { "across" } else { "down" }.to_owned());
        let mut plain = match titled_node("act") {
            Value::Object(fields) => fields,
            _ => unreachable!("a node is an object"),
        };
        plain.retain(|(key, _)| key != "width");
        plain.push(("width".to_owned(), Value::Number(width)));
        plain.push(("isContainer".to_owned(), Value::Bool(marked)));
        let mut divided = plain.clone();
        divided.push(("divide".to_owned(), divide.clone()));
        divided.push(("regions".to_owned(), regions.clone()));
        let node = |fields: Vec<(String, Value)>| {
            NodeInput::deserialize(Value::Object(fields)).expect("a node of the right shape")
        };
        let (plain, divided) = (node(plain), node(divided));
        // By a load.
        let mut loaded = Engine::new();
        let columns = OwnedColumns::of([Some(&divided)]);
        load_into(&mut loaded, &columns, &OwnedEdgeColumns::of([])).expect("a valid load");
        // By `addNode`.
        let mut added = Engine::new();
        added
            .add(&divided, (None, None, None))
            .expect("a valid node");
        // By `updateNode` of the node added undivided.
        let mut updated = Engine::new();
        let slot = updated
            .add(&plain, (None, None, None))
            .expect("a valid node");
        let patch = NodePatch::deserialize(Value::Object(vec![
            ("divide".to_owned(), divide),
            ("regions".to_owned(), regions),
        ]))
        .expect("a patch of the right shape");
        updated.update(slot, "act", &patch).expect("a valid patch");
        let laid = laid_out(&loaded);
        prop_assert_eq!(laid.len(), cases.len() + 1);
        prop_assert_eq!(&laid_out(&added), &laid);
        prop_assert_eq!(&laid_out(&updated), &laid);
        compared.set(compared.get() + 1);
        Ok(())
    });
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    // The cases run, and before them the seeds `proptest-regressions/properties.txt` keeps for
    // this file, which proptest replays and which pass as any case does: so at least the cases.
    assert!(compared.get() >= 1_000, "{compared:?}");
}

/// What a node of nested graph data is: a node that holds nothing, a container, a node divided
/// into regions, or a border node (ARCH-engine-edits-nested-graph,
/// ARCH-regions-are-container-slots, ARCH-border-nodes-and-companions).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Plain,
    Container,
    Divided,
    Border,
}

/// A node of the nested graph data `nested_data` builds before it is placed: its kind; which of the
/// nodes before it it lies in or rides, by a pick, and whether it lies on the canvas; its position
/// and width; its node shape; per region, the pick of the region before it that it lies in; and,
/// as a border node, its side and its offset as a fraction of 250 world units, now and then past
/// its side.
type Drawn = (
    Kind,
    (prop::sample::Index, bool),
    [f64; 3],
    Value,
    Vec<Option<prop::sample::Index>>,
    (Value, f64),
);

/// The four sides of a node's box a border node may sit on.
const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

/// A node of nested graph data before it is placed, of any kind, mostly in what it may lie in.
fn drawn() -> impl Strategy<Value = Drawn> {
    let kind = prop::sample::select(vec![
        Kind::Plain,
        Kind::Container,
        Kind::Container,
        Kind::Divided,
        Kind::Border,
    ]);
    let side = prop::sample::select(SIDES.map(|s| Value::Text(s.to_owned())).to_vec());
    (
        kind,
        (any::<prop::sample::Index>(), prop::bool::weighted(0.25)),
        [0.0..60.0f64, 0.0..60.0f64, 60.0..200.0f64],
        node_shape(false),
        prop::collection::vec(
            proptest::option::weighted(0.4, any::<prop::sample::Index>()),
            1..=3,
        ),
        (side, 0.0..1.0f64),
    )
}

/// Nested graph data of no value refused, built of `drawn` nodes `c0`, `c1`, … in order: a node
/// that is no border node lies on the canvas, or in a container or a region of one before it, so
/// at any depth; a border node rides one before it that is no border node; and what it builds of
/// them for the node generated beside it to name.
#[derive(Clone, Debug, Default)]
struct Nested {
    nodes: Vec<Value>,
    edges: Vec<Value>,
    /// Each container and each region that holds no region, by its identifier, with the depth of
    /// what it holds: a node on the canvas is at depth 0.
    holders: Vec<(String, usize)>,
    /// Each node a border node may ride, with its depth.
    riders: Vec<(String, usize)>,
    /// Each border node, which no border node may ride.
    borders: Vec<String>,
    /// Each node that is no container and each region that holds regions, which hold no node.
    closed: Vec<String>,
    /// Each identifier with its slot in a load of the nodes alone.
    slots: Vec<(String, u32)>,
}

/// The region `k` of the node `owner`, `{owner}r{k}`, `of` the region it lies in: 30 along its
/// division, but the second 80, so that regions grow what they divide now and then.
fn region_of(owner: &str, k: usize, of: Option<usize>, holds: bool) -> Value {
    let text = |s: &str| Value::Text(s.to_owned());
    let mut fields = vec![
        ("id".to_owned(), text(&format!("{owner}r{k}"))),
        (
            "size".to_owned(),
            Value::Number(if k == 1 { 80.0 } else { 30.0 }),
        ),
        ("line".to_owned(), text("solid")),
    ];
    if holds {
        fields.push(("divide".to_owned(), text("down")));
    }
    if let Some(of) = of {
        fields.push(("of".to_owned(), Value::Number(of as f64)));
    }
    Value::Object(fields)
}

/// The regions of the node `owner`, each lying in the one its pick names among those before it.
fn regions_drawn(owner: &str, picks: &[Option<prop::sample::Index>]) -> (Vec<Value>, Vec<bool>) {
    let of: Vec<Option<usize>> = picks
        .iter()
        .enumerate()
        .map(|(k, pick)| pick.filter(|_| k > 0).map(|pick| pick.index(k)))
        .collect();
    let mut holds = vec![false; of.len()];
    for &parent in of.iter().flatten() {
        holds[parent] = true;
    }
    let regions = (0..of.len())
        .map(|k| region_of(owner, k, of[k], holds[k]))
        .collect();
    (regions, holds)
}

/// The nested graph data of the nodes `drawn`, each placed in order as `Nested` says, and the
/// edges `edges` between them.
fn place_drawn(drawn: Vec<Drawn>, edges: Vec<EdgeDrawn>) -> Nested {
    let mut nested = Nested::default();
    let text = |s: &str| Value::Text(s.to_owned());
    let mut depth_of = Vec::new();
    let mut region_slots = Vec::new();
    for (i, (kind, (pick, canvas), [x, y, width], shape, picks, (side, along))) in
        drawn.into_iter().enumerate()
    {
        let id = format!("c{i}");
        let mut fields = vec![
            ("id".to_owned(), text(&id)),
            ("width".to_owned(), Value::Number(width)),
            ("shape".to_owned(), shape),
            ("content".to_owned(), Value::List(Vec::new())),
        ];
        let kind = if kind == Kind::Border && nested.riders.is_empty() {
            Kind::Plain
        } else {
            kind
        };
        let depth = if kind == Kind::Border {
            let (on, depth) = nested.riders[pick.index(nested.riders.len())].clone();
            fields.push(("attachedTo".to_owned(), text(&on)));
            fields.push(("side".to_owned(), side));
            fields.push(("offset".to_owned(), Value::Number(along * 250.0)));
            depth
        } else {
            fields.push(("x".to_owned(), Value::Number(x)));
            fields.push(("y".to_owned(), Value::Number(y)));
            match nested.holders.get(pick.index(nested.holders.len().max(1))) {
                Some((holder, depth)) if !canvas => {
                    fields.push(("container".to_owned(), text(holder)));
                    *depth
                }
                _ => 0,
            }
        };
        depth_of.push(depth);
        nested.slots.push((id.clone(), i as u32));
        match kind {
            Kind::Container => {
                fields.push(("isContainer".to_owned(), Value::Bool(true)));
                nested.holders.push((id.clone(), depth + 1));
            }
            Kind::Divided => {
                let (regions, holds) = regions_drawn(&id, &picks);
                fields.push(("divide".to_owned(), text("across")));
                fields.push(("regions".to_owned(), Value::List(regions)));
                nested.closed.push(id.clone());
                for (k, holds) in holds.into_iter().enumerate() {
                    let region = format!("{id}r{k}");
                    region_slots.push(region.clone());
                    if holds {
                        nested.closed.push(region);
                    } else {
                        nested.holders.push((region, depth + 1));
                    }
                }
            }
            Kind::Plain | Kind::Border => nested.closed.push(id.clone()),
        }
        if kind == Kind::Border {
            nested.borders.push(id);
        } else {
            nested.riders.push((id, depth));
        }
        nested.nodes.push(Value::Object(fields));
    }
    let count = nested.nodes.len() as u32;
    nested
        .slots
        .extend((count..).zip(region_slots).map(|(slot, id)| (id, slot)));
    let ids: Vec<String> = (0..count).map(|i| format!("c{i}")).collect();
    nested.edges = edges_drawn(&ids, edges);
    nested
}

/// The edges `edges` draw between the nodes `ids`, an end on an edge on one whose ends both lie on
/// nodes (API-edges-dock-nodes-or-edges, *Ends*).
fn edges_drawn(ids: &[String], edges: Vec<EdgeDrawn>) -> Vec<Value> {
    let mut docked = Vec::new();
    let mut drawn = Vec::new();
    for (m, ends) in edges.into_iter().enumerate() {
        let (edge, on_nodes) = edge_drawn(m, ids, &docked, ends);
        if on_nodes {
            docked.push(m);
        }
        drawn.push(edge);
    }
    drawn
}

/// An end of an edge as `nested_data` draws it: on a node by a pick and on a side of it, or, where
/// the flag says so and an edge comes before it, on one of those by a pick, at a parameter.
type EndDrawn = (prop::sample::Index, Value, bool, f64);
type EdgeDrawn = (EndDrawn, EndDrawn);

/// An end of an edge as `EndDrawn` says, on any side of a node, the outline among them.
fn end_drawn() -> impl Strategy<Value = EndDrawn> {
    let side = prop::sample::select(
        ["top", "right", "bottom", "left", "outline"]
            .map(|s| Value::Text(s.to_owned()))
            .to_vec(),
    );
    (
        any::<prop::sample::Index>(),
        side,
        prop::bool::weighted(0.4),
        0.0..=1.0f64,
    )
}

/// The edge `e{m}` between the nodes `ids` and the edges `docked` before it, whose ends lie on
/// nodes, as `ends` draw it, and whether its own ends lie on nodes (API-edges-dock-nodes-or-edges,
/// *Ends*).
fn edge_drawn(
    m: usize,
    ids: &[String],
    docked: &[usize],
    (source, target): EdgeDrawn,
) -> (Value, bool) {
    let mut on_nodes = true;
    let mut fields = vec![
        ("id".to_owned(), Value::Text(format!("e{m}"))),
        ("color".to_owned(), Value::Number(0.0)),
        ("arrow".to_owned(), Value::Text("end".to_owned())),
    ];
    for ((pick, side, on_edge, t), names) in [(source, SOURCE), (target, TARGET)] {
        if on_edge && !docked.is_empty() {
            on_nodes = false;
            let edge = Value::Text(format!("e{}", docked[pick.index(docked.len())]));
            fields.push((names[1].to_owned(), edge));
            fields.push((names[2].to_owned(), Value::Number(t)));
        } else {
            let node = Value::Text(ids[pick.index(ids.len())].clone());
            fields.push((names[0].to_owned(), node));
            fields.push((names[3].to_owned(), side));
        }
    }
    (Value::Object(fields), on_nodes)
}

/// Nested graph data of one to six nodes, containers at any depth, regions, border nodes, node
/// shapes, and up to four edges, ends on edges among them, none of a value refused.
fn nested_data() -> impl Strategy<Value = Nested> {
    (
        prop::collection::vec(drawn(), 1..=6),
        prop::collection::vec((end_drawn(), end_drawn()), 0..=4),
    )
        .prop_map(|(drawn, edges)| place_drawn(drawn, edges))
}

/// What the node taken beside nested graph data, as a border node, names by its `attachedTo`: a
/// node a border node may ride, a border node, which none may ride, or a value of another type,
/// each by the pick beside it.
#[derive(Clone, Copy, Debug)]
enum Ride {
    Node,
    Border,
    Mistyped,
}

/// What the node taken beside nested graph data names as its container: none, a container or a
/// region that holds no region by a pick, a node or a region that holds none by a pick, an
/// identifier no node has, or a value of another type.
#[derive(Clone, Debug)]
enum Lies {
    Canvas,
    In(prop::sample::Index),
    Closed(prop::sample::Index),
    Missing,
    Mistyped,
}

/// A field of the node taken, or none where it is left out.
type Taken = Vec<(&'static str, Option<Value>)>;

/// A field holding what `value` makes, given where `usual` says so but now and then, by `odd`,
/// left out where it is usually given or given where it is usually left out.
fn given_now_and_then(
    value: BoxedStrategy<Value>,
    usual: bool,
    odd: f64,
) -> BoxedStrategy<Option<Value>> {
    (prop::bool::weighted(odd), value)
        .prop_map(move |(flip, value)| (usual != flip).then_some(value))
        .boxed()
}

/// Where the node taken lies: a border node mostly nowhere, any other mostly in a container or a
/// region, now and then in a node that holds none, in one no node is, or of another type.
fn taken_lies(border: bool) -> BoxedStrategy<Lies> {
    let pick = any::<prop::sample::Index>;
    if border {
        return prop_oneof![30 => Just(Lies::Canvas), 1 => pick().prop_map(Lies::In)].boxed();
    }
    prop_oneof![
        8 => Just(Lies::Canvas),
        16 => pick().prop_map(Lies::In),
        2 => pick().prop_map(Lies::Closed),
        1 => Just(Lies::Missing),
        1 => Just(Lies::Mistyped),
    ]
    .boxed()
}

/// The division and the regions of the node taken: of a node of `kind` divided, mostly regions as
/// a patch gives them; of any other, mostly none, now and then an empty list, which is none, of a
/// border node too, nulls, or a region.
fn taken_division(kind: Kind) -> BoxedStrategy<(Option<Value>, Option<Value>)> {
    if kind == Kind::Divided {
        return (patch_value("divide"), regions_value("t"))
            .prop_map(|(divide, regions)| (Some(divide), Some(regions)))
            .boxed();
    }
    let one = Value::List(vec![region_of("t", 0, None, false)]);
    prop_oneof![
        8 => Just((None, None)),
        2 => Just((None, Some(Value::List(Vec::new())))),
        1 => Just((Some(Value::Null), Some(Value::Null))),
        1 => Just((None, Some(one))),
    ]
    .boxed()
}

/// The fields of a node of `kind` taken beside nested graph data, every field of a node among them,
/// each mostly of a value its kind accepts and now and then of one the bridge refuses, or left out
/// or given against its kind; with where it lies and what it rides, as `Ride` says, by a pick.
fn taken_fields(
    kind: Kind,
) -> impl Strategy<Value = (Kind, Taken, Lies, (prop::sample::Index, Ride))> {
    let border = kind == Kind::Border;
    let id = prop_oneof![
        30 => Just(Value::Text("t".to_owned())),
        1 => Just(Value::Text(long_id("t", 257))),
        1 => Just(Value::Number(1.0)),
    ];
    let coordinate = || {
        let value = prop_oneof![
            20 => (0.0..60.0f64).prop_map(Value::Number),
            1 => num(),
            1 => Just(Value::Null),
            1 => Just(Value::Bool(false)),
        ];
        given_now_and_then(value.boxed(), !border, 0.04)
    };
    let mark = if kind == Kind::Container {
        let odd = Value::Text("yes".to_owned());
        prop_oneof![20 => Just(Some(Value::Bool(true))), 1 => Just(Some(odd))].boxed()
    } else {
        given_now_and_then(flag(true), false, if border { 0.05 } else { 0.3 })
    };
    let attachment = (
        given_now_and_then(patch_value("side"), border, 0.05),
        given_now_and_then(patch_value("offset"), border, 0.05),
        any::<prop::sample::Index>(),
        prop_oneof![20 => Just(Ride::Node), 5 => Just(Ride::Border), 1 => Just(Ride::Mistyped)],
    );
    let sizing = (
        size(),
        given_now_and_then(given_height(true), false, 0.3),
        node_shape(true),
        given_now_and_then(outline(true), false, 0.3),
        given_now_and_then(flag(true), false, if border { 0.05 } else { 0.3 }),
    );
    let lying = (taken_lies(border), mark, taken_division(kind));
    let fields = (
        (id, coordinate(), coordinate()),
        sizing,
        lying,
        attachment,
        patch_value("content"),
    );
    fields.prop_map(
        move |(
            (id, x, y),
            (width, height, shape, outline, resizable),
            (lies, mark, (divide, regions)),
            (side, offset, rides, ride),
            content,
        )| {
            let fields = vec![
                ("id", Some(id)),
                ("x", x),
                ("y", y),
                ("width", Some(width)),
                ("height", height),
                ("shape", Some(shape)),
                ("outline", outline),
                ("isContainer", mark),
                ("resizable", resizable),
                ("divide", divide),
                ("regions", regions),
                ("side", side),
                ("offset", offset),
                ("content", Some(content)),
            ];
            (kind, fields, lies, (rides, ride))
        },
    )
}

/// A node taken beside nested graph data, of any kind, its fields as `taken_fields` makes them.
fn taken_node() -> impl Strategy<Value = (Kind, Taken, Lies, (prop::sample::Index, Ride))> {
    prop::sample::select(vec![
        Kind::Plain,
        Kind::Container,
        Kind::Divided,
        Kind::Divided,
        Kind::Border,
        Kind::Border,
    ])
    .prop_flat_map(taken_fields)
}

/// The fields of the node taken, `fields`, placed in `nested`: its container as `lies` names it,
/// and, as a border node, the node `rides` picks, or a value of another type; with the depth it
/// lies at, where it lies in or rides a node of `nested`.
fn placed_taken(
    nested: &Nested,
    kind: Kind,
    mut fields: Taken,
    lies: &Lies,
    (rides, ride): (prop::sample::Index, Ride),
) -> (Value, Option<usize>) {
    let text = |s: &str| Some(Value::Text(s.to_owned()));
    let mut depth = None;
    let container = match lies {
        Lies::Canvas => None,
        Lies::In(pick) if !nested.holders.is_empty() => {
            let (holder, at) = &nested.holders[pick.index(nested.holders.len())];
            depth = Some(*at);
            text(holder)
        }
        Lies::Closed(pick) if !nested.closed.is_empty() => {
            text(&nested.closed[pick.index(nested.closed.len())])
        }
        Lies::In(_) | Lies::Closed(_) => None,
        Lies::Missing => text("zz"),
        Lies::Mistyped => Some(Value::Number(1.0)),
    };
    fields.push(("container", container));
    if kind == Kind::Border {
        let (on, at) = &nested.riders[rides.index(nested.riders.len())];
        depth = Some(*at);
        let on = match ride {
            Ride::Border if !nested.borders.is_empty() => {
                text(&nested.borders[rides.index(nested.borders.len())])
            }
            Ride::Node | Ride::Border => text(on),
            Ride::Mistyped => Some(Value::Number(0.0)),
        };
        fields.push(("attachedTo", on));
    }
    let fields = fields
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_owned(), value?)))
        .collect();
    (Value::Object(fields), depth)
}

/// The columns of a load of `nodes` and `edges`, each an object, as the snapshot of `api` builds
/// them (API-bridge-counts-index-builds).
fn columns_of(nodes: &[Value], edges: &[Value]) -> (OwnedColumns, OwnedEdgeColumns) {
    let nodes: Vec<NodeInput> = nodes
        .iter()
        .map(|node| NodeInput::deserialize(node.clone()).expect("a node is an object"))
        .collect();
    let edges: Vec<EdgeCells> = edges
        .iter()
        .map(|edge| EdgeCells::deserialize(edge.clone()).expect("an edge is an object"))
        .collect();
    (
        OwnedColumns::of(nodes.iter().map(Some)),
        OwnedEdgeColumns::of(edges.iter().map(Some)),
    )
}

/// An engine that holds a load of `nested`, which refuses no value.
fn engine_of(nested: &Nested) -> Engine {
    let mut engine = Engine::new();
    let (nodes, edges) = columns_of(&nested.nodes, &nested.edges);
    load_into(&mut engine, &nodes, &edges).expect("nested data of no value refused loads");
    engine
}

/// The slots of a node's container, of the node it rides, and of the leader it rides as a
/// companion, each none where it names none.
type Nest = (Option<u32>, Option<u32>, Option<u32>);

/// The slots `api` hands `addNode` beside `node`, as it resolves them against the identifiers of
/// `nested`: its container's, past every slot where none has that identifier, and the slot of the
/// node it rides and of its leader; each none where the field holds no string.
fn nest_of(nested: &Nested, node: &Value) -> Nest {
    let fields = fields_of(node).expect("a node is an object");
    let slot = |name: &str| match get(fields, name) {
        Some(Value::Text(id)) => Some(
            nested
                .slots
                .iter()
                .find(|(of, _)| of == id)
                .map_or(u32::MAX, |&(_, slot)| slot),
        ),
        _ => None,
    };
    (slot("container"), slot("attachedTo"), slot("rides"))
}

/// What a node's box and marks are: its box in the world, whether it is a region and a container,
/// its division, its place as a border node, its node shape and outline, its given height, and
/// whether it is resizable.
type Described = (
    [f32; 4],
    bool,
    bool,
    Option<comb_engine::graph::Axis>,
    Option<comb_engine::graph::Place>,
    comb_engine::shape::NodeShape,
    comb_engine::shape::Outline,
    Option<f32>,
    bool,
);

/// What `engine` holds of the node in `slot` and its regions, at every depth, as `Described` says,
/// and the code units of content it holds.
fn described(engine: &Engine, slot: u32) -> (Vec<Described>, u64) {
    let graph = &engine.graph;
    let nodes = std::iter::once(slot)
        .chain(graph.regions_of(slot))
        .map(|slot| {
            let i = slot as usize * 2;
            let (at, size) = (graph.positions(), graph.sizes());
            (
                [at[i], at[i + 1], size[i], size[i + 1]],
                graph.is_region(slot),
                graph.is_container(slot),
                graph.divided(slot),
                graph.place_of(slot),
                graph.shape(slot),
                graph.outline(slot),
                graph.given_height(slot),
                graph.is_resizable(slot),
            )
        })
        .collect();
    (nodes, engine.content.units())
}

/// What a load, `addNode`, or `updateNode` makes of a node: as `described` gives it, or its
/// refusal as `at_index_zero` names it.
type Outcome = Result<(Vec<Described>, u64), GraphDataProblem>;

/// Whether `a` and `b`, two outcomes of a node as `described` and `at_index_zero` give them, are
/// alike: refused alike, or accepted alike with each box within two units in the last place of an
/// `f32` at its far corner, and a region's extent, taken between two such positions, with it.
///
/// The tolerance stays (the human's decision of 2026-11-29). A load sums a nested node's world
/// position along its chain of containers in `f64`, from the relative positions the data gives,
/// and rounds it once. The engine keeps rounded world positions alone: no relative position as the
/// data gives it survives a load, since `Graph::relative` holds the difference of two rounded
/// ones, and inside a region a load rounds twice, at the divided node's corner and once `arrange`
/// lays the region out. So `addNode` adds the node's relative position to its container's rounded
/// position. `c0` at x 36.97017357083728, `c1` in it at 30.714950300637238, and a node in `c1` at
/// 39.63817071127154: `addNode` puts the node at 107.32329, a load at 107.323296.
///
/// The bound, at any depth: `addNode` starts from the container's position, which the load already
/// rounded once from the same unrounded sum `S`, and rounds once more, so that it differs from the
/// load by at most half a unit of `S` and a unit of the result; inside a region, where the load
/// keeps `kept(S + r) - kept(S)` as the relative position `r`, by at most a unit of `S` and a unit
/// of the result. Neither grows with the depth, since both start from the one rounded position of
/// the container. A unit of `S` is no larger than a unit of the box's far corner where the places
/// along the chain are not negative, as `nested_data` and `taken_node` draw them, so that two
/// units at the far corner hold at depths 1, 2, 3, and more. A chain whose sum passes far beyond
/// the node's own corner, by negative places, would need a unit of that sum instead.
fn alike(a: &Outcome, b: &Outcome) -> bool {
    let (Ok((a, units)), Ok((b, other))) = (a, b) else {
        return a == b;
    };
    let near = |p: &[f32; 4], q: &[f32; 4]| {
        let far = (p[0].abs() + p[2].abs())
            .max(p[1].abs() + p[3].abs())
            .max(1.0);
        p.iter()
            .zip(q)
            .all(|(p, q)| (p - q).abs() <= 2.0 * f32::EPSILON * far)
    };
    let boxed = |d: &Described| {
        let mut d = *d;
        d.0 = [0.0; 4];
        d
    };
    units == other
        && a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(p, q)| boxed(p) == boxed(q) && near(&p.0, &q.0))
}

/// `problem` as `addNode` or `updateNode` names it, the only node of its batch at index 0.
fn at_index_zero(problem: GraphDataProblem) -> GraphDataProblem {
    match problem {
        GraphDataProblem::InvalidField {
            list,
            id,
            field,
            expected,
            ..
        } => GraphDataProblem::InvalidField {
            list,
            index: 0,
            id,
            field,
            expected,
        },
        GraphDataProblem::InvalidContentShape {
            id,
            row,
            column,
            expected,
            ..
        } => GraphDataProblem::InvalidContentShape {
            index: 0,
            id,
            row,
            column,
            expected,
        },
        GraphDataProblem::IdTooLong {
            list, field, limit, ..
        } => GraphDataProblem::IdTooLong {
            list,
            index: 0,
            field,
            limit,
        },
        problem => problem,
    }
}

/// The fields of `updateNode`'s patch, in the order a load reads them.
const PATCHABLE: [&str; 8] = [
    "height",
    "outline",
    "resizable",
    "divide",
    "regions",
    "side",
    "offset",
    "content",
];

/// The node taken, `node`, split into the node `addNode` adds before the patch, which keeps what a
/// patch cannot set, of no content, and, as a border node, on the top side at its start; and the
/// patch of the rest of its fields, in a load's order, each left out where it is null, which a
/// patch refuses and a load reads as none, but the division and the regions, which a patch takes
/// null in too. None where the patch cannot say what the node gives: a border node whose side or
/// offset is left out or null.
fn split_for_update(node: &Value) -> Option<(Value, Value)> {
    let fields = fields_of(node).expect("a node is an object");
    let border = matches!(get(fields, "attachedTo"), Some(Value::Text(_)));
    let present = |name| !matches!(get(fields, name), None | Some(Value::Null));
    if border && !(present("side") && present("offset")) {
        return None;
    }
    let mut base: Vec<(String, Value)> = fields
        .iter()
        .filter(|(name, _)| !PATCHABLE.contains(&name.as_str()))
        .cloned()
        .collect();
    base.push(("content".to_owned(), Value::List(Vec::new())));
    if border {
        base.push(("side".to_owned(), Value::Text("top".to_owned())));
        base.push(("offset".to_owned(), Value::Number(0.0)));
    }
    let patch = PATCHABLE
        .iter()
        .filter_map(|&name| {
            let value = get(fields, name)?;
            let nulled = matches!(value, Value::Null) && !matches!(name, "divide" | "regions");
            (!nulled).then(|| (name.to_owned(), value.clone()))
        })
        .collect();
    Some((Value::Object(base), Value::Object(patch)))
}

/// The cases the property below rests on, counted per clause.
#[derive(Default)]
struct TakenCases {
    /// The node taken lies in a node of the data, divided into regions, accepted.
    nested_divided: Cell<u32>,
    /// It lies at depth 2 or more, accepted.
    deep: Cell<u32>,
    /// It lies in a region, accepted.
    in_region: Cell<u32>,
    /// It is a border node riding a node that lies in another, accepted.
    nested_border: Cell<u32>,
    /// It is a border node of an empty list of regions, accepted.
    border_without_regions: Cell<u32>,
    /// It is accepted.
    accepted: Cell<u32>,
    /// It is no border node and gives a side or an offset, which the rule of its attachment
    /// refuses.
    side_of_no_border: Cell<u32>,
    /// It is refused by the rule of its container.
    container_refused: Cell<u32>,
    /// It is refused by the rule of its attachment.
    attachment_refused: Cell<u32>,
    /// It rides a border node, which the rule of its attachment refuses.
    on_a_border: Cell<u32>,
    /// The data hold an edge with an end on an edge.
    end_on_edge: Cell<u32>,
    /// `updateNode` is compared, and accepts the patch or refuses it.
    updated: Cell<u32>,
    update_refused: Cell<u32>,
}

/// What the outcome of a load, `loaded`, of the node taken, `node`, of `kind`, beside `nested`,
/// where it lies in a container or rides a node as `nest` names them, at `depth`, settles, counted
/// in `cases` by clause.
fn count_taken(
    nested: &Nested,
    (kind, node, depth, nest): (Kind, &Value, Option<usize>, Nest),
    loaded: &Outcome,
    cases: &TakenCases,
) {
    let fields = fields_of(node).expect("a node is an object");
    let gives = |name| get(fields, name).is_some();
    let border = matches!(get(fields, "attachedTo"), Some(Value::Text(_)));
    let tally = |cell: &Cell<u32>, so: bool| cell.set(cell.get() + u32::from(so));
    let side = gives("side") || gives("offset");
    tally(&cases.side_of_no_border, !border && side);
    let on_edge = nested.edges.iter().any(|edge| {
        fields_of(edge).is_some_and(|edge| {
            get(edge, "sourceEdge").is_some() || get(edge, "targetEdge").is_some()
        })
    });
    tally(&cases.end_on_edge, on_edge);
    let on_a_border = matches!(get(fields, "attachedTo"),
        Some(Value::Text(on)) if nested.borders.contains(on));
    tally(&cases.on_a_border, on_a_border && loaded.is_err());
    match loaded {
        Ok(_) => {
            tally(&cases.accepted, true);
            let deep = depth.unwrap_or_default();
            let (lies_in, rides) = (nest.0.is_some(), nest.1.is_some());
            let regions = matches!(get(fields, "regions"), Some(Value::List(l)) if !l.is_empty());
            tally(
                &cases.nested_divided,
                lies_in && kind == Kind::Divided && regions,
            );
            tally(&cases.deep, lies_in && deep >= 2);
            let region =
                matches!(get(fields, "container"), Some(Value::Text(c)) if c.contains('r'));
            tally(&cases.in_region, lies_in && region);
            tally(&cases.nested_border, rides && deep >= 1);
            tally(&cases.border_without_regions, rides && gives("regions"));
        }
        Err(GraphDataProblem::InvalidContainer { .. }) => tally(&cases.container_refused, true),
        Err(GraphDataProblem::InvalidAttachment { .. }) => tally(&cases.attachment_refused, true),
        Err(_) => {}
    }
}

/// The node taken, `node`, added to a load of `nested` without what a patch can set, where it lies
/// in a container or rides a node as `nest` names them, and given the rest by `updateNode`: held
/// to `loaded`, the outcome of a load of it beside `nested`, and counted in `cases`.
fn updated_alike(
    nested: &Nested,
    (node, nest): (&Value, Nest),
    loaded: &Outcome,
    cases: &TakenCases,
) -> Result<(), TestCaseError> {
    let Some((base, patch)) = split_for_update(node) else {
        return Ok(());
    };
    let mut engine = engine_of(nested);
    let base = NodeInput::deserialize(base).expect("a node is an object");
    let Ok(slot) = engine.add(&base, nest) else {
        // What a patch cannot set refuses the node before its patch.
        prop_assert!(
            loaded.is_err(),
            "the node without its patch refused, loaded"
        );
        return Ok(());
    };
    let Some(Value::Text(id)) = get(fields_of(node).expect("a node is an object"), "id") else {
        unreachable!("a node added has an identifier")
    };
    let patch = NodePatch::deserialize(patch).expect("a patch is an object");
    let updated = engine
        .update(slot, id, &patch)
        .map(|()| described(&engine, slot))
        .map_err(|refusal| match refusal {
            CallRefusal::Data(problem) => problem,
            refusal => panic!("{refusal:?}"),
        });
    match (&updated, loaded) {
        (Ok(_), Ok(_)) => {
            prop_assert!(
                alike(&updated, loaded),
                "updated {updated:?}, loaded {loaded:?}"
            );
            cases.updated.set(cases.updated.get() + 1);
        }
        // Refused alike, not by one problem: the node before its patch passed what the patch
        // cannot set, and a patch is checked in its fields' order.
        (Err(_), Err(_)) => cases.update_refused.set(cases.update_refused.get() + 1),
        _ => prop_assert!(false, "updated {updated:?}, loaded {loaded:?}"),
    }
    Ok(())
}

/// One case of the property below: the node taken, `node`, of `kind`, at `depth` where it lies in
/// or rides a node of `nested`, loaded with `nested`, added to a load of `nested` by `addNode`, and
/// added without what a patch can set and given that by `updateNode`.
fn taken_case(
    nested: &Nested,
    kind: Kind,
    node: &Value,
    depth: Option<usize>,
    cases: &TakenCases,
) -> Result<(), TestCaseError> {
    let count = nested.nodes.len() as u32;
    let mut all = nested.nodes.clone();
    all.push(node.clone());
    let (nodes, edges) = columns_of(&all, &nested.edges);
    let mut full = Engine::new();
    let loaded = load_into(&mut full, &nodes, &edges)
        .map(|_| described(&full, count))
        .map_err(at_index_zero);
    let nest = nest_of(nested, node);
    let mut engine = engine_of(nested);
    let input = NodeInput::deserialize(node.clone()).expect("a node is an object");
    let added = engine
        .add(&input, nest)
        .map(|slot| described(&engine, slot));
    prop_assert!(alike(&added, &loaded), "added {added:?}, loaded {loaded:?}");
    count_taken(nested, (kind, node, depth, nest), &loaded, cases);
    updated_alike(nested, (node, nest), &loaded, cases)
}

#[test]
fn a_node_of_nested_data_is_refused_alike_by_a_load_by_add_node_and_by_update_node() {
    // Verifies: ARCH-engine-edits-nested-graph, ARCH-regions-are-container-slots
    // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, Q-7
    let cases = TakenCases::default();
    let mut config = ProptestConfig::with_cases(4_000);
    config.source_file = Some(file!());
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let result = runner.run(
        &(nested_data(), taken_node()),
        |(nested, (kind, fields, lies, rides))| {
            let (node, depth) = placed_taken(&nested, kind, fields, &lies, rides);
            taken_case(&nested, kind, &node, depth, &cases)
        },
    );
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    // Each clause well below what a run of 4,000 cases counts: the nesting with regions and with
    // border nodes, at depth, in a region, a border node of no regions, a side of a node that is
    // no border node, the refusals of the rules of a container and an attachment, ends on edges,
    // and `updateNode` accepting and refusing.
    let floors = [
        ("in a node, divided", &cases.nested_divided, 80),
        ("at depth 2", &cases.deep, 80),
        ("in a region", &cases.in_region, 100),
        ("riding a node in another", &cases.nested_border, 60),
        (
            "a border node of no regions",
            &cases.border_without_regions,
            50,
        ),
        ("accepted", &cases.accepted, 600),
        ("a side of no border node", &cases.side_of_no_border, 150),
        ("container refused", &cases.container_refused, 50),
        ("attachment refused", &cases.attachment_refused, 60),
        ("riding a border node", &cases.on_a_border, 40),
        ("an end on an edge", &cases.end_on_edge, 1_000),
        ("updated", &cases.updated, 600),
        ("update refused", &cases.update_refused, 400),
    ];
    for (clause, count, floor) in floors {
        assert!(count.get() >= floor, "{clause}: {}", count.get());
    }
}

/// The fields of `NodePatch`, and an identifier, a width, a position, and an empty name, which it
/// does not know.
const PATCH_KEYS: [&str; 12] = [
    "content",
    "height",
    "resizable",
    "outline",
    "divide",
    "regions",
    "side",
    "offset",
    "id",
    "width",
    "x",
    "",
];

/// A value of the field `key` of a patch: mostly one a node of its kind accepts, now and then null,
/// which a patch refuses where a load reads none but of the division and the regions, one the
/// bridge refuses, or a value of another type.
fn patch_value(key: &'static str) -> BoxedStrategy<Value> {
    let text = |s: &str| Value::Text(s.to_owned());
    match key {
        "content" => prop_oneof![
            4 => Just(Value::List(Vec::new())),
            4 => Just(titled("p")),
            3 => content(true),
        ]
        .boxed(),
        "height" => given_height(true),
        "resizable" => flag(true),
        "outline" => outline(true),
        "divide" => prop_oneof![
            10 => Just(text("across")),
            10 => Just(text("down")),
            2 => Just(Value::Null),
            1 => Just(text("sideways")),
            1 => Just(Value::Number(1.0)),
        ]
        .boxed(),
        "regions" => regions_value("p"),
        "side" => prop_oneof![
            20 => prop::sample::select(SIDES.map(text).to_vec()),
            1 => Just(text("middle")),
            1 => Just(Value::Number(1.0)),
            1 => Just(Value::Null),
        ]
        .boxed(),
        "offset" => prop_oneof![
            20 => (0.0..80.0f64).prop_map(Value::Number),
            1 => num(),
            1 => Just(Value::Null),
            1 => Just(text("1")),
        ]
        .boxed(),
        _ => anything().boxed(),
    }
}

/// Regions of the node `owner`, `{owner}r0`, …: mostly up to three, each in one before it or in
/// the node, now and then the first with a field of another type; now and then none, null, or a
/// value of another type.
fn regions_value(owner: &'static str) -> BoxedStrategy<Value> {
    let picks = prop::collection::vec(
        proptest::option::weighted(0.4, any::<prop::sample::Index>()),
        1..=3,
    );
    let mistyped = proptest::option::weighted(0.1, 0_usize..6);
    let list = (picks, mistyped).prop_map(move |(picks, mistyped)| {
        let (mut regions, holds) = regions_drawn(owner, &picks);
        if let Some(field) = mistyped {
            let case = (None, 30.0, false, false, holds[0]);
            regions[0] = region_value(0, &case, holds[0], Some(field));
        }
        Value::List(regions)
    });
    prop_oneof![
        10 => list,
        3 => Just(Value::List(Vec::new())),
        1 => Just(Value::Null),
        1 => Just(Value::Number(1.0)),
    ]
    .boxed()
}

/// A patch of `updateNode`: mostly up to four fields of `NodePatch`, each once, in any order, now
/// and then one of a name it does not know among them, and now and then a value of any shape at
/// all.
fn patch() -> impl Strategy<Value = Value> {
    let known = prop::sample::subsequence(PATCH_KEYS[..8].to_vec(), 0..=4).prop_shuffle();
    let unknown = proptest::option::weighted(
        0.08,
        (
            prop::sample::select(PATCH_KEYS[8..].to_vec()),
            any::<prop::sample::Index>(),
        ),
    );
    let entries = (known, unknown)
        .prop_flat_map(|(mut keys, unknown)| {
            if let Some((key, at)) = unknown {
                keys.insert(at.index(keys.len() + 1), key);
            }
            keys.into_iter()
                .map(|key| patch_value(key).prop_map(move |value| (key.to_owned(), value)))
                .collect::<Vec<_>>()
        })
        .prop_map(Value::Object);
    prop_oneof![20 => entries, 1 => anything()]
}

/// The node `target`, a node of nested graph data, as a load reads it once `patch` is given to it,
/// as `updateNode` gives it: each field the patch sets in place of the node's; null, where a patch
/// refuses it, as a value of another type; the division and the regions, where the patch sets
/// either, as it sets them, a division alone dividing the node into none and regions alone in the
/// node's division; and the side of a border node, set alone, at the offset `held` the engine
/// held before the patch, which `nodeUpdated` tells the host application with it (README,
/// `updateNode`; ARCH-border-nodes-and-companions). None where the patch names a field it does not
/// know.
fn patched_node(target: &Value, patch: &[(String, Value)], held: Option<f64>) -> Option<Value> {
    let mut fields = fields_of(target).expect("a node is an object").to_vec();
    if patch
        .iter()
        .any(|(key, _)| !PATCH_KEYS[..8].contains(&key.as_str()))
    {
        return None;
    }
    let sets = |name: &str| patch.iter().any(|(key, _)| key == name);
    if sets("divide") && !sets("regions") {
        fields.retain(|(name, _)| name != "regions");
    }
    if let Some(held) = held.filter(|_| sets("side") && !sets("offset")) {
        fields.retain(|(name, _)| name != "offset");
        fields.push(("offset".to_owned(), Value::Number(held)));
    }
    for (key, value) in patch {
        let nulled = matches!(value, Value::Null) && !matches!(key.as_str(), "divide" | "regions");
        let value = if nulled {
            Value::Text("null".to_owned())
        } else {
            value.clone()
        };
        fields.retain(|(name, _)| name != key);
        fields.push((key.clone(), value));
    }
    Some(Value::Object(fields))
}

/// The cases the property below rests on, counted per field of a patch: given to a node and
/// accepted, and refused; and a patch refused by a name it does not know, and one of no object.
#[derive(Default)]
struct PatchCases {
    accepted: [Cell<u32>; 8],
    refused: [Cell<u32>; 8],
    unknown: Cell<u32>,
    no_object: Cell<u32>,
}

/// The index of the node of `nested` that `pick` names, among those nothing lies in where the
/// patch `divides` the node anew, as such a patch moves what the node holds; among all nodes
/// otherwise.
fn patch_target(nested: &Nested, pick: prop::sample::Index, divides: bool) -> usize {
    let named = |value: Option<&Value>, id: &str| matches!(value, Some(Value::Text(c)) if c == id || c.starts_with(&format!("{id}r")));
    let free: Vec<usize> = (0..nested.nodes.len())
        .filter(|&i| {
            let id = format!("c{i}");
            let lies_in =
                |node: &Value| named(fields_of(node).and_then(|n| get(n, "container")), &id);
            !divides || !nested.nodes.iter().any(lies_in)
        })
        .collect();
    free[pick.index(free.len())]
}

/// One case of the property below: `patch` given by `updateNode` to the node of `nested` that
/// `pick` names, as `patch_target` chooses it, and a load of `nested` with that node as the patch
/// makes it.
fn patch_case(
    nested: &Nested,
    pick: prop::sample::Index,
    patch: Value,
    cases: &PatchCases,
) -> Result<(), TestCaseError> {
    let entries = match &patch {
        Value::Object(entries) => entries.clone(),
        _ => Vec::new(),
    };
    let patch = match NodePatch::deserialize(patch).map_err(unshaped) {
        Ok(patch) => patch,
        Err(error) => {
            prop_assert!(!messages(&error).into_iter().any(names_rust));
            cases.no_object.set(cases.no_object.get() + 1);
            return Ok(());
        }
    };
    let divides = entries
        .iter()
        .any(|(key, _)| key == "divide" || key == "regions");
    let index = patch_target(nested, pick, divides);
    let target = &nested.nodes[index];
    let id = format!("c{index}");
    let mut engine = engine_of(nested);
    let held = engine
        .graph
        .place_of(index as u32)
        .map(|place| place.offset);
    let updated = engine
        .update(index as u32, &id, &patch)
        .map(|()| described(&engine, index as u32))
        .map_err(|refusal| match refusal {
            CallRefusal::Data(problem) => problem,
            refusal => panic!("{refusal:?}"),
        });
    if let Err(error) = &updated {
        prop_assert!(!messages(error).into_iter().any(names_rust));
    }
    let Some(node) = patched_node(target, &entries, held) else {
        prop_assert!(
            updated.is_err(),
            "a patch of a field it does not know accepted"
        );
        cases.unknown.set(cases.unknown.get() + 1);
        return Ok(());
    };
    let mut nodes = nested.nodes.clone();
    nodes[index] = node;
    let (columns, edges) = columns_of(&nodes, &nested.edges);
    let mut full = Engine::new();
    let loaded = load_into(&mut full, &columns, &edges)
        .map(|_| described(&full, index as u32))
        .map_err(at_index_zero);
    prop_assert_eq!(
        updated.is_ok(),
        loaded.is_ok(),
        "updated {:?}, loaded {:?}",
        updated,
        loaded
    );
    if updated.is_ok() {
        prop_assert!(
            alike(&updated, &loaded),
            "updated {:?}, loaded {:?}",
            updated,
            loaded
        );
    }
    let counts = if updated.is_ok() {
        &cases.accepted
    } else {
        &cases.refused
    };
    for (key, _) in &entries {
        let at = PATCH_KEYS
            .iter()
            .position(|k| k == key)
            .expect("a field of NodePatch");
        counts[at].set(counts[at].get() + 1);
    }
    Ok(())
}

#[test]
fn a_patch_of_any_field_is_accepted_and_refused_alike_with_a_load_of_the_node_it_makes() {
    // Verifies: API-edits-report-companion-moves, ARCH-regions-are-container-slots
    // Verifies: ARCH-border-nodes-and-companions, REN-node-content-and-outline-hits, Q-7
    let cases = PatchCases::default();
    let mut config = ProptestConfig::with_cases(4_000);
    config.source_file = Some(file!());
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let strategy = (nested_data(), any::<prop::sample::Index>(), patch());
    let result = runner.run(&strategy, |(nested, pick, patch)| {
        patch_case(&nested, pick, patch, &cases)
    });
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    // Each field of a patch given to a node and accepted, and refused, a patch of a field it does
    // not know, and one of no object, each well below what a run of 4,000 cases counts.
    for (key, (accepted, refused)) in PATCH_KEYS
        .iter()
        .zip(cases.accepted.iter().zip(&cases.refused))
    {
        assert!(
            accepted.get() >= 20 && refused.get() >= 200,
            "{key}: {accepted:?} {refused:?}"
        );
    }
    assert!(cases.unknown.get() >= 150, "unknown: {:?}", cases.unknown);
    assert!(
        cases.no_object.get() >= 40,
        "no object: {:?}",
        cases.no_object
    );
}

/// `nested` with, now and then by `picks`, a node placed near the world's limit, at a fraction of
/// it from -1 to 1 on each axis, relative to what it lies in, and where the second fraction passes
/// one half, as wide as what it passes it by, and a region of a divided node of a
/// fraction of it up to 0.6 along its division; each pick in turn, one per node and one per region.
fn near_the_limit(mut nested: Nested, picks: &[Option<[f64; 2]>]) -> Nested {
    use comb_engine::geometry::WORLD_LIMIT;
    let mut picks = picks.iter().cycle();
    for node in &mut nested.nodes {
        let Value::Object(fields) = node else {
            continue;
        };
        if let Some(Some([fx, fy])) = picks.next() {
            for (name, value) in fields.iter_mut() {
                match name.as_str() {
                    "x" => *value = Value::Number(fx * WORLD_LIMIT),
                    "y" => *value = Value::Number(fy * WORLD_LIMIT),
                    // Now and then as wide as a fraction of the limit, at its corner in what it
                    // lies in, which a region's move carries past the limit.
                    "width" if *fy > 0.5 => *value = Value::Number((fy - 0.5) * WORLD_LIMIT),
                    _ => {}
                }
            }
        }
        for (name, value) in fields.iter_mut() {
            if name != "regions" {
                continue;
            }
            let Value::List(regions) = value else {
                continue;
            };
            for region in regions {
                let Value::Object(region) = region else {
                    continue;
                };
                if let Some(Some([fraction, _])) = picks.next() {
                    for (name, value) in region.iter_mut() {
                        if name == "size" {
                            *value = Value::Number(fraction.abs().max(0.01) * 0.6 * WORLD_LIMIT);
                        }
                    }
                }
            }
        }
    }
    nested
}

/// Whether the far side of every node `engine` holds, its regions among them, lies within the
/// world's limit, as the engine keeps it (ARCH-one-workspace-per-example, *World*).
fn every_node_within(engine: &Engine) -> bool {
    use comb_engine::geometry::WORLD_LIMIT;
    let graph = &engine.graph;
    (0..graph.positions().len() / 2).all(|i| {
        let slot = i as u32;
        let (at, size) = (&graph.positions()[i * 2..], &graph.sizes()[i * 2..]);
        !graph.holds_node(slot)
            || (0..2).all(|k| {
                f64::from(at[k]).abs() <= WORLD_LIMIT
                    && f64::from(size[k]) <= WORLD_LIMIT - f64::from(at[k])
            })
    })
}

/// Whether `a` and `b`, coordinates near `scale`, agree within two steps of `f32` there, as a
/// layout rounds them: a node's place is the sum of its container's and its relative position,
/// rounded once to `f32` (half a step), and that relative position is the difference of two `f32`
/// world positions, each rounded once from its sum (half a step each), so that the two agree within
/// one and a half steps of the largest of them, the half left for its data's position, rounded to
/// `f32` once; a step at `scale` is at most `scale` × 2^-23. `scale` takes in where each of those
/// roundings happens: a load rounds the two world positions where it first sums them, a region at
/// the corner of the node it divides (`load_world`), before the regions move. A node a layout cut
/// at the world's limit lies far from where its layout puts it.
fn near_alike(a: f64, b: f64, scale: f64) -> bool {
    (a - b).abs() <= scale * 2_f64.powi(-22) + 1e-3
}

/// The world position of the node in `slot` of `engine`, and of what it lies in, the origin for the
/// canvas.
fn at_and_origin(engine: &Engine, slot: u32) -> ([f64; 2], [f64; 2]) {
    let graph = &engine.graph;
    let at = |s: u32| [0, 1].map(|k| f64::from(graph.positions()[s as usize * 2 + k]));
    let container = graph.container(slot);
    let origin = if container == comb_engine::graph::CANVAS {
        [0.0; 2]
    } else {
        at(container)
    };
    (at(slot), origin)
}

/// Whether each node of `nested` that a load laid out in `engine` lies where its data puts it,
/// at its position relative to what it lies in, uncut: each region where its layout puts it, and
/// what it holds with it (ARCH-one-workspace-per-example, *World*). A border node, which rides its
/// node, is left out.
fn laid_as_given(engine: &Engine, nested: &Nested) -> bool {
    nested.nodes.iter().enumerate().all(|(i, node)| {
        let Some(fields) = fields_of(node) else {
            return true;
        };
        let number = |name: &str| match get(fields, name) {
            Some(Value::Number(v)) => Some(*v),
            _ => None,
        };
        let (Some(x), Some(y)) = (number("x"), number("y")) else {
            return true;
        };
        if get(fields, "attachedTo").is_some() {
            return true;
        }
        let (at, origin) = at_and_origin(engine, i as u32);
        let first = load_world(engine, nested, i as u32);
        let container = engine.graph.container(i as u32);
        let first_origin = if container == comb_engine::graph::CANVAS {
            [0.0; 2]
        } else {
            load_world(engine, nested, container)
        };
        [x, y].into_iter().zip(0..).all(|(given, k)| {
            let scale = [at[k], origin[k], given, first[k], first_origin[k]]
                .into_iter()
                .fold(0.0_f64, |m, v| m.max(v.abs()));
            near_alike(at[k] - origin[k], given, scale)
        })
    })
}

/// The world position a load first gives the node in `slot` of `engine`, of the data `nested`:
/// the sum of the positions its data and those of its containers give, up to the canvas, each
/// region at the corner of the node it divides, before a division lays its regions out
/// (`world_of` in `graph_data/load.rs`).
fn load_world(engine: &Engine, nested: &Nested, slot: u32) -> [f64; 2] {
    let graph = &engine.graph;
    let mut world = [0.0; 2];
    let mut at = slot;
    while at != comb_engine::graph::CANVAS {
        if let Some(fields) = nested.nodes.get(at as usize).and_then(fields_of) {
            for (k, name) in ["x", "y"].into_iter().enumerate() {
                if let Some(Value::Number(v)) = get(fields, name) {
                    world[k] += v;
                }
            }
        }
        at = graph.container(at);
    }
    world
}

/// Whether each border node `engine` holds lies where it rides, uncut: where `border_laid` puts
/// it at its place on its node's box (ARCH-border-nodes-and-companions).
fn borders_uncut(engine: &Engine) -> bool {
    let graph = &engine.graph;
    (0..graph.positions().len() / 2).all(|i| {
        let slot = i as u32;
        let Some(place) = graph.place_of(slot).filter(|_| graph.holds_node(slot)) else {
            return true;
        };
        let size = [graph.sizes()[i * 2], graph.sizes()[i * 2 + 1]];
        let (at, _) = graph.border_laid(place.on, (place.side, place.offset), size);
        at == [graph.positions()[i * 2], graph.positions()[i * 2 + 1]]
    })
}

/// Where each node of `nested`, no region, lies in `engine`, and relative to what it lies in.
type Placed = Vec<Option<([f64; 2], [f64; 2])>>;

/// The places of the nodes of `nested` in `engine`, each none for a border node, a region, or a
/// slot free.
fn placed(engine: &Engine, nested: &Nested) -> Placed {
    let graph = &engine.graph;
    (0..nested.nodes.len() as u32)
        .map(|slot| {
            let open = graph.holds_node(slot) && !graph.is_region(slot) && !graph.is_border(slot);
            open.then(|| at_and_origin(engine, slot))
        })
        .collect()
}

/// Whether each node `before` places that `engine` still holds keeps its world position, or its
/// position relative to what it lies in, where a region it lies in moved: uncut either way.
fn moved_uncut(engine: &Engine, nested: &Nested, before: &Placed) -> bool {
    placed(engine, nested)
        .iter()
        .zip(before)
        .all(|(after, before)| match (after, before) {
            (Some((at, origin)), Some((was, was_origin))) => {
                let world =
                    (0..2).all(|k| near_alike(at[k], was[k], at[k].abs().max(was[k].abs())));
                let relative = (0..2).all(|k| {
                    let scale = [at[k], origin[k], was[k], was_origin[k]]
                        .into_iter()
                        .fold(0.0_f64, |m, v| m.max(v.abs()));
                    near_alike(at[k] - origin[k], was[k] - was_origin[k], scale)
                });
                world || relative
            }
            _ => true,
        })
}

/// The boxes of the nodes `engine` holds, by slot, to tell a call that changed nothing.
fn boxes_of(engine: &Engine) -> (Vec<f32>, Vec<f32>, u32) {
    let graph = &engine.graph;
    (
        graph.positions().to_vec(),
        graph.sizes().to_vec(),
        graph.nodes_in_use(),
    )
}

/// The cases the property below rests on: loads, patches, and additions near the world's limit,
/// accepted and refused as beyond it, and the fonts handed over after a load and accepted. The
/// generated data reaches no font refused as beyond it; a test of `set_font` in `lib.rs` does.
#[derive(Default)]
struct NearCases {
    loaded: Cell<u32>,
    load_beyond: Cell<u32>,
    patched: Cell<u32>,
    patch_beyond: Cell<u32>,
    added: Cell<u32>,
    add_beyond: Cell<u32>,
    fonts: Cell<u32>,
    led: Cell<u32>,
    lead_beyond: Cell<u32>,
}

/// What the property below does to a load near the world's limit: the node it patches and the
/// container or region it adds into, by a pick; whether the patch sets content or regions; the
/// picks of those regions, and where each lies near the limit.
type NearEdit = (
    prop::sample::Index,
    bool,
    Vec<Option<prop::sample::Index>>,
    Vec<Option<[f64; 2]>>,
);

/// What the property below does to a border node of a load near the world's limit: the border
/// node it picks as a leader, the side its patch sets by a pick, and two fractions: of the room
/// its leader has to the world's limit for the width of the companion it adds, and of 250 for the
/// offset the patch sets.
type NearLead = (prop::sample::Index, prop::sample::Index, [f64; 2]);

/// One case of the property below: `nested` near the world's limit by `picks` loaded, then
/// patched and added to as `near_patch`, `near_add`, and `near_lead` say.
fn near_case(
    nested: Nested,
    picks: &[Option<[f64; 2]>],
    (edit, lead): (&NearEdit, &NearLead),
    cases: &NearCases,
) -> Result<(), TestCaseError> {
    let nested = near_the_limit(nested, picks);
    let mut engine = Engine::new();
    let (nodes, edges) = columns_of(&nested.nodes, &nested.edges);
    match load_into(&mut engine, &nodes, &edges) {
        Ok(_) => cases.loaded.set(cases.loaded.get() + 1),
        Err(GraphDataProblem::BeyondWorld { .. }) => {
            cases.load_beyond.set(cases.load_beyond.get() + 1);
            return Ok(());
        }
        Err(problem) => panic!("nested data refused but as beyond the world: {problem:?}"),
    }
    prop_assert!(
        every_node_within(&engine),
        "a load left a node past the world"
    );
    prop_assert!(laid_as_given(&engine, &nested), "a load cut a node");
    prop_assert!(borders_uncut(&engine), "a load cut a border node");
    near_fonts(&nested, cases)?;
    near_patch(&mut engine, &nested, edit, cases)?;
    near_add(&mut engine, &nested, picks, edit, cases)?;
    near_lead(&mut engine, &nested, lead, cases)
}

/// `nested`, near the world's limit, each node of a node shape that holds content of one title,
/// loaded, and the fonts then handed over one role after another at line heights of `MAX_METRIC`
/// and of 0 (REN-node-content-and-outline-hits; ARCH-one-workspace-per-example, *World*): an
/// accepted font leaves every node, its regions and border nodes among them, within the limit and
/// uncut, each node at its world position or its position relative to what it lies in as the font
/// before left it, and each border node where it rides; a font refused as `fontBeyondWorld` leaves
/// the fonts and every box as they were. A load the limit refuses hands nothing over. A smoke test:
/// the generated data reaches no font the limit refuses, so that it would pass without the check
/// of `setFont`; the tests of `set_font` in `lib.rs` reach the refusal.
fn near_fonts(nested: &Nested, cases: &NearCases) -> Result<(), TestCaseError> {
    let mut titled_nested = nested.clone();
    for node in &mut titled_nested.nodes {
        if filled(node) {
            continue;
        }
        let Value::Object(fields) = node else {
            continue;
        };
        for (name, value) in fields.iter_mut() {
            if name == "content" {
                *value = titled("t");
            }
        }
    }
    let mut engine = Engine::new();
    let (nodes, edges) = columns_of(&titled_nested.nodes, &titled_nested.edges);
    match load_into(&mut engine, &nodes, &edges) {
        Ok(_) => {}
        Err(GraphDataProblem::BeyondWorld { .. }) => return Ok(()),
        Err(problem) => panic!("titled data refused but as beyond the world: {problem:?}"),
    }
    let roles = [RoleCode::Title, RoleCode::Body, RoleCode::Caption].map(|role| role as u8);
    for line in [MAX_METRIC, 0.0] {
        for role in roles {
            let before = (boxes_of(&engine), engine.fonts.clone());
            let places = placed(&engine, nested);
            match engine.set_font(role, &[], &[], line, line) {
                Ok(()) => {
                    prop_assert!(
                        every_node_within(&engine),
                        "a font left a node past the world"
                    );
                    prop_assert!(moved_uncut(&engine, nested, &places), "a font cut a node");
                    prop_assert!(borders_uncut(&engine), "a font cut a border node");
                    cases.fonts.set(cases.fonts.get() + 1);
                }
                Err(CallRefusal::Number(NumberError::FontBeyondWorld { .. })) => {
                    prop_assert!(
                        (boxes_of(&engine), engine.fonts.clone()) == before,
                        "a refused font changed the graph"
                    );
                }
                Err(refusal) => panic!("a font refused but as beyond the world: {refusal:?}"),
            }
        }
    }
    Ok(())
}

/// A divided node of `nested`, loaded into `engine`, by the pick of `edit`, patched with content
/// or with regions near the limit by `edit` that keep those of its regions whose identifiers they
/// share: accepted with every node within the limit, or refused with the graph as it was, past the
/// limit naming the node patched.
fn near_patch(
    engine: &mut Engine,
    nested: &Nested,
    (target, content, regions, near): &NearEdit,
    cases: &NearCases,
) -> Result<(), TestCaseError> {
    let divided: Vec<usize> = (0..nested.nodes.len())
        .filter(|&i| engine.graph.holds_regions(i as u32))
        .collect();
    if divided.is_empty() {
        return Ok(());
    }
    let index = divided[target.index(divided.len())];
    let id = format!("c{index}");
    let (value, kept) = if *content {
        let value = Value::Object(vec![("content".to_owned(), titled("p"))]);
        (value, Vec::new())
    } else {
        let (list, _) = regions_drawn(&id, regions);
        let node = Value::Object(vec![("regions".to_owned(), Value::List(list))]);
        let node = near_the_limit(
            Nested {
                nodes: vec![node],
                ..Nested::default()
            },
            near,
        );
        let Value::Object(mut fields) = node.nodes[0].clone() else {
            unreachable!("an object built above")
        };
        fields.push(("divide".to_owned(), Value::Text("across".to_owned())));
        let kept = (0..regions.len())
            .map(|k| {
                let region = format!("{id}r{k}");
                nested
                    .slots
                    .iter()
                    .find(|(named, _)| *named == region)
                    .map_or(u32::MAX, |&(_, slot)| slot)
            })
            .collect();
        (Value::Object(fields), kept)
    };
    let patch = NodePatch::deserialize(value).expect("a patch is an object");
    let before = boxes_of(engine);
    let places = placed(engine, nested);
    match engine.update_with(index as u32, &id, &patch, &kept) {
        Ok(_) => {
            prop_assert!(moved_uncut(engine, nested, &places), "a patch cut a node");
            prop_assert!(borders_uncut(engine), "a patch cut a border node");
            cases.patched.set(cases.patched.get() + 1);
        }
        Err(refusal) => {
            prop_assert!(
                boxes_of(engine) == before,
                "a refused patch changed the graph"
            );
            if let CallRefusal::Data(GraphDataProblem::BeyondWorld { id: named, .. }) = refusal {
                prop_assert_eq!(named, id);
                cases.patch_beyond.set(cases.patch_beyond.get() + 1);
            }
        }
    }
    prop_assert!(
        every_node_within(engine),
        "a patch left a node past the world"
    );
    Ok(())
}

/// A node divided down into regions near the limit by `edit`, at a place near it by `picks`,
/// added into a container or region of `nested`, loaded into `engine`, by the pick of `edit`:
/// accepted with every node within the limit, or refused past it with the graph as it was.
fn near_add(
    engine: &mut Engine,
    nested: &Nested,
    picks: &[Option<[f64; 2]>],
    (target, _, regions, near): &NearEdit,
    cases: &NearCases,
) -> Result<(), TestCaseError> {
    use comb_engine::geometry::WORLD_LIMIT;
    let Some((holder, _)) = nested
        .holders
        .get(target.index(nested.holders.len().max(1)))
    else {
        return Ok(());
    };
    let Some(&(_, slot)) = nested.slots.iter().find(|(id, _)| id == holder) else {
        return Ok(());
    };
    // A patch may have taken the holder's slot away or divided what now holds it.
    if !engine.graph.is_container(slot) || engine.graph.holds_regions(slot) {
        return Ok(());
    }
    let [fx, fy] = picks.iter().flatten().next().copied().unwrap_or([0.5, 0.5]);
    let (list, _) = regions_drawn("t", regions);
    let node = Value::Object(vec![
        ("id".to_owned(), Value::Text("t".to_owned())),
        ("x".to_owned(), Value::Number(fx * WORLD_LIMIT)),
        ("y".to_owned(), Value::Number(fy * WORLD_LIMIT)),
        ("width".to_owned(), Value::Number(100.0)),
        ("shape".to_owned(), Value::Text("rectangle".to_owned())),
        ("content".to_owned(), Value::List(Vec::new())),
        ("divide".to_owned(), Value::Text("down".to_owned())),
        ("regions".to_owned(), Value::List(list)),
    ]);
    let node = near_the_limit(
        Nested {
            nodes: vec![node],
            ..Nested::default()
        },
        near,
    );
    let input = NodeInput::deserialize(node.nodes[0].clone()).expect("a node is an object");
    let before = boxes_of(engine);
    match engine.add(&input, (Some(slot), None, None)) {
        Ok(_) => cases.added.set(cases.added.get() + 1),
        Err(GraphDataProblem::BeyondWorld { .. }) => {
            prop_assert!(
                boxes_of(engine) == before,
                "a refused node changed the graph"
            );
            cases.add_beyond.set(cases.add_beyond.get() + 1);
        }
        Err(problem) => panic!("a node refused but as beyond the world: {problem:?}"),
    }
    prop_assert!(
        every_node_within(engine),
        "an added node lies past the world"
    );
    Ok(())
}

/// A leader that `near_lead` patches: its identifier, its slot, the slot of the node it rides,
/// its place, the side its patch sets, and the room its centre has to the world's limit now and
/// once patched.
type Leader = (
    String,
    u32,
    u32,
    comb_engine::graph::Place,
    comb_engine::geometry::Side,
    [f64; 2],
);

/// A border node of `nested`, loaded into `engine`, by the pick of `lead`, and the side its patch
/// sets: half the time, by the sign of the width's fraction in `lead`, the side that puts it
/// nearest the world's limit, and a border node that side puts nearer it, where there is one;
/// none where `engine` holds no border node of `nested`.
fn near_leader(
    engine: &Engine,
    nested: &Nested,
    (pick, side, [width, offset]): &NearLead,
) -> Option<Leader> {
    use comb_engine::geometry::WORLD_LIMIT;
    let slot_of = |id: &str| {
        nested
            .slots
            .iter()
            .find(|(named, _)| named == id)
            .map(|s| s.1)
    };
    // The room the centre of a border node on the node in `on` has to the limit at a place.
    let room = |on, (side, offset)| {
        let (at, _) = engine.graph.border_laid(on, (side, offset), [0.0, 0.0]);
        at.iter()
            .map(|&k| WORLD_LIMIT - f64::from(k).abs())
            .fold(f64::INFINITY, f64::min)
    };
    let to_offset = offset * 250.0;
    let leaders: Vec<Leader> = nested
        .nodes
        .iter()
        .filter_map(|node| {
            let Value::Object(fields) = node else {
                return None;
            };
            let (Some(Value::Text(id)), Some(Value::Text(on))) =
                (get(fields, "id"), get(fields, "attachedTo"))
            else {
                return None;
            };
            let (slot, on) = (slot_of(id)?, slot_of(on)?);
            // A patch may have taken a slot away.
            if !engine.graph.is_border(slot) || !engine.graph.holds_node(on) {
                return None;
            }
            let place = engine.graph.place_of(slot)?;
            let to = if *width < 0.0 {
                SIDES_PLACED
                    .into_iter()
                    .min_by(|&a, &b| room(on, (a, to_offset)).total_cmp(&room(on, (b, to_offset))))
                    .expect("four sides")
            } else {
                SIDES_PLACED[side.index(4)]
            };
            let rooms = [
                room(on, (place.side, place.offset)),
                room(on, (to, to_offset)),
            ];
            Some((id.clone(), slot, on, place, to, rooms))
        })
        .collect();
    let nearer: Vec<&Leader> = leaders
        .iter()
        .filter(|each| each.5[1] < each.5[0])
        .collect();
    let among: Vec<&Leader> = if *width < 0.0 && !nearer.is_empty() {
        nearer
    } else {
        leaders.iter().collect()
    };
    among
        .get(pick.index(among.len().max(1)))
        .map(|&leader| leader.clone())
}

/// The leader `near_leader` picks of `nested`, loaded into `engine`, given a companion, and then
/// patched to the side it picks and the offset `lead` picks, which carries the companion along
/// (ARCH-border-nodes-and-companions, *Leader moves*): accepted with every node within the limit
/// and every border node uncut, or refused with the graph as it was, past the limit naming the
/// leader patched. The companion is as wide as twice the room the leader's centre has to the
/// limit where it is, by the width's fraction in `lead`, or, where the patch puts it nearer,
/// between there and here: one that fits now, and that such a patch carries past the limit.
fn near_lead(
    engine: &mut Engine,
    nested: &Nested,
    lead: &NearLead,
    cases: &NearCases,
) -> Result<(), TestCaseError> {
    use comb_engine::geometry::WORLD_LIMIT;
    let Some((id, slot, on, place, to, rooms)) = near_leader(engine, nested, lead) else {
        return Ok(());
    };
    let (_, _, [width, offset]) = lead;
    // A width past the limit is refused on its own, before its place.
    let [now, then] = rooms.map(|room| room.min(WORLD_LIMIT / 2.0));
    let reach = if then < now {
        then + (now - then) * width.abs()
    } else {
        now * width.abs()
    };
    let companion = Value::Object(vec![
        ("id".to_owned(), Value::Text("k".to_owned())),
        ("width".to_owned(), Value::Number(reach * 2.0)),
        ("shape".to_owned(), Value::Text("rectangle".to_owned())),
        ("content".to_owned(), Value::List(Vec::new())),
        ("attachedTo".to_owned(), Value::Text(format!("c{on}"))),
        (
            "side".to_owned(),
            Value::Text(side_name(place.side).to_owned()),
        ),
        ("offset".to_owned(), Value::Number(place.offset)),
        ("rides".to_owned(), Value::Text(id.clone())),
    ]);
    let input = NodeInput::deserialize(companion).expect("a node is an object");
    match engine.add(&input, (None, Some(on), Some(slot))) {
        Ok(_) => {}
        Err(GraphDataProblem::BeyondWorld { .. }) => return Ok(()),
        Err(problem) => panic!("a companion refused but as beyond the world: {problem:?}"),
    }
    let patch = Value::Object(vec![
        ("side".to_owned(), Value::Text(side_name(to).to_owned())),
        ("offset".to_owned(), Value::Number(offset * 250.0)),
    ]);
    let patch = NodePatch::deserialize(patch).expect("a patch is an object");
    let before = boxes_of(engine);
    match engine.update_with(slot, &id, &patch, &[]) {
        Ok(_) => {
            prop_assert!(borders_uncut(engine), "a leader's patch cut a border node");
            cases.led.set(cases.led.get() + 1);
        }
        Err(refusal) => {
            prop_assert!(
                boxes_of(engine) == before,
                "a refused patch changed the graph"
            );
            let CallRefusal::Data(GraphDataProblem::BeyondWorld { id: named, .. }) = refusal else {
                panic!("a leader's patch refused but as beyond the world: {refusal:?}");
            };
            prop_assert_eq!(named, id);
            cases.lead_beyond.set(cases.lead_beyond.get() + 1);
        }
    }
    prop_assert!(
        every_node_within(engine),
        "a leader's patch left a node past the world"
    );
    Ok(())
}

/// The sides of `SIDES`, in its order, as the engine places a border node on them.
const SIDES_PLACED: [comb_engine::geometry::Side; 4] = [
    comb_engine::geometry::Side::Top,
    comb_engine::geometry::Side::Right,
    comb_engine::geometry::Side::Bottom,
    comb_engine::geometry::Side::Left,
];

/// The name of `side` in graph data.
fn side_name(side: comb_engine::geometry::Side) -> &'static str {
    use comb_engine::geometry::Side;
    match side {
        Side::Top => "top",
        Side::Right => "right",
        Side::Bottom => "bottom",
        Side::Left => "left",
    }
}

#[test]
fn divided_nodes_near_the_world_s_limit_leave_every_node_within_it_after_every_accepted_call() {
    // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots, Q-7
    // Verifies: REN-node-content-and-outline-hits
    let cases = NearCases::default();
    let mut config = ProptestConfig::with_cases(2_000);
    config.source_file = Some(file!());
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let pick = proptest::option::weighted(0.5, [-1.0..=1.0f64, -1.0..=1.0f64]);
    let strategy = (
        nested_data(),
        prop::collection::vec(pick, 1..=24),
        (
            any::<prop::sample::Index>(),
            prop::bool::weighted(0.3),
            prop::collection::vec(
                proptest::option::weighted(0.4, any::<prop::sample::Index>()),
                1..=3,
            ),
            prop::collection::vec(
                proptest::option::weighted(0.7, [-1.0..=1.0f64, -1.0..=1.0f64]),
                1..=3,
            ),
        ),
        (
            any::<prop::sample::Index>(),
            any::<prop::sample::Index>(),
            [-1.0..=1.0f64, -1.0..=1.0f64],
        ),
    );
    let result = runner.run(&strategy, |(nested, picks, edit, lead)| {
        near_case(nested, &picks, (&edit, &lead), &cases)
    });
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    // Each kind of call near the limit accepted and refused, well below what 2,000 cases count.
    // A patch refused as beyond the limit is the rarest: 3,000 runs counted from 20 to 62, a mean
    // of 39.9 and a deviation of 6.1, so that its floor of 8 lies five deviations below the mean
    // and fails a generator that stops making it, not a seed proptest draws at random.
    // A leader's patch refused as beyond it: 150 runs counted from 11 to 40, a mean of 23.6 and a
    // deviation of 4.7, so that its floor of 5 lies four deviations below the mean; one accepted,
    // from 434 to 572, a mean of 510.9 and a deviation of 20.0, floored at 300.
    let floors = [
        ("loaded", &cases.loaded, 400),
        ("load beyond", &cases.load_beyond, 100),
        ("patched", &cases.patched, 100),
        ("patch beyond", &cases.patch_beyond, 8),
        ("added", &cases.added, 100),
        ("add beyond", &cases.add_beyond, 20),
        ("fonts", &cases.fonts, 2_000),
        ("led", &cases.led, 300),
        ("lead beyond", &cases.lead_beyond, 5),
    ];
    for (clause, count, floor) in floors {
        assert!(count.get() >= floor, "{clause}: {}", count.get());
    }
}

/// A number from 1 to 1e33, its exponent drawn evenly, so that sizes span every order of magnitude
/// between.
fn magnitude() -> impl Strategy<Value = f64> {
    (0.0..=33.0f64).prop_map(|e| 10f64.powf(e))
}

/// A divided node of the property below, `d{n}`: its place and width, each signed now and then,
/// its direction, and its regions, each of a size by `magnitude`, in the region its pick names
/// among those before it; and, where the pick says, a node at a place by `magnitude` relative to
/// the last region that holds none.
type Spread = (
    [f64; 3],
    bool,
    Vec<(f64, Option<prop::sample::Index>, bool)>,
    Option<[f64; 2]>,
);

fn spread() -> impl Strategy<Value = Spread> {
    let signed = || (magnitude(), any::<bool>()).prop_map(|(m, minus)| if minus { -m } else { m });
    (
        (signed(), signed(), magnitude()).prop_map(|(x, y, width)| [x, y, width]),
        any::<bool>(),
        prop::collection::vec(
            (
                magnitude(),
                proptest::option::weighted(0.5, any::<prop::sample::Index>()),
                any::<bool>(),
            ),
            1..=8,
        ),
        proptest::option::weighted(0.5, [magnitude(), magnitude()]),
    )
}

/// The nodes of the graph data `spreads` describe: each divided node, then each node held.
fn spread_nodes(spreads: &[Spread]) -> Vec<Value> {
    let text = |s: &str| Value::Text(s.to_owned());
    let axis = |down: bool| text(if down { "down" } else { "across" });
    let mut nodes = Vec::new();
    let mut held = Vec::new();
    for (n, ([x, y, width], down, regions, inner)) in spreads.iter().enumerate() {
        let owner = format!("d{n}");
        let of: Vec<Option<usize>> = regions
            .iter()
            .enumerate()
            .map(|(k, (_, pick, _))| pick.filter(|_| k > 0).map(|pick| pick.index(k)))
            .collect();
        let mut holds = vec![false; of.len()];
        for &parent in of.iter().flatten() {
            holds[parent] = true;
        }
        let list = regions
            .iter()
            .enumerate()
            .map(|(k, &(size, _, down))| {
                let mut fields = vec![
                    ("id".to_owned(), text(&format!("{owner}r{k}"))),
                    ("size".to_owned(), Value::Number(size)),
                    ("line".to_owned(), text("solid")),
                ];
                if holds[k] {
                    fields.push(("divide".to_owned(), axis(down)));
                }
                if let Some(of) = of[k] {
                    fields.push(("of".to_owned(), Value::Number(of as f64)));
                }
                Value::Object(fields)
            })
            .collect();
        nodes.push(Value::Object(vec![
            ("id".to_owned(), text(&owner)),
            ("x".to_owned(), Value::Number(*x)),
            ("y".to_owned(), Value::Number(*y)),
            ("width".to_owned(), Value::Number(*width)),
            ("shape".to_owned(), text("rectangle")),
            ("content".to_owned(), Value::List(Vec::new())),
            ("divide".to_owned(), axis(*down)),
            ("regions".to_owned(), Value::List(list)),
        ]));
        if let (Some([x, y]), Some(leaf)) = (inner, (0..holds.len()).rev().find(|&k| !holds[k])) {
            held.push(Value::Object(vec![
                ("id".to_owned(), text(&format!("h{n}"))),
                ("x".to_owned(), Value::Number(*x)),
                ("y".to_owned(), Value::Number(*y)),
                ("width".to_owned(), Value::Number(10.0)),
                ("shape".to_owned(), text("rectangle")),
                ("content".to_owned(), Value::List(Vec::new())),
                ("container".to_owned(), text(&format!("{owner}r{leaf}"))),
            ]));
        }
    }
    nodes.extend(held);
    nodes
}

/// The cases the property below rests on, counted per clause.
#[derive(Default)]
struct SpreadCases {
    /// A load accepted.
    loaded: Cell<u32>,
    /// A region laid out 0 wide or high: its two sides round to one `f32`.
    collapsed: Cell<u32>,
    /// A region whose low side, as the engine keeps it, lies past the far side of its region
    /// unrounded, which an extent taken from that side alone made negative.
    rounded_past: Cell<u32>,
}

/// One case of the property below: the graph data `spreads` describe, loaded.
fn spread_case(spreads: &[Spread], cases: &SpreadCases) -> Result<(), TestCaseError> {
    let (nodes, edges) = columns_of(&spread_nodes(spreads), &[]);
    let mut engine = Engine::new();
    match load_into(&mut engine, &nodes, &edges) {
        Ok(_) => {}
        // Sizes of 1e33 at most, places as far, lie far within the world's limit.
        Err(problem) => panic!("refused: {problem:?}"),
    }
    cases.loaded.set(cases.loaded.get() + 1);
    let graph = &engine.graph;
    let tally = |cell: &Cell<u32>, so: bool| cell.set(cell.get() + u32::from(so));
    let boxed = |slot: u32| {
        let i = slot as usize * 2;
        let (at, size) = (&graph.positions()[i..i + 2], &graph.sizes()[i..i + 2]);
        let far = [0, 1].map(|k| f64::from(at[k]) + f64::from(size[k]));
        ([at[0], at[1]], [size[0], size[1]], far)
    };
    for slot in 0..graph.positions().len() as u32 / 2 {
        let (at, size, far) = boxed(slot);
        prop_assert!(size.iter().all(|&s| s >= 0.0), "{slot} of size {size:?}");
        if !graph.is_region(slot) {
            continue;
        }
        // Its low side lies at or after the low side of what it divides, both `f32`. Its far side,
        // `x + width` or `y + height`, is no `f32` the engine keeps: its extent, rounded on its
        // own, and the extent of what it divides, grown to what its regions need and rounded, may
        // carry it past the far side of what it divides by those roundings, and no more.
        let (outer_at, outer_size, outer_far) = boxed(graph.container(slot));
        let rounding = |k: usize| {
            let spans = [at[k], size[k], outer_at[k], outer_size[k]];
            f64::from(f32::EPSILON) * spans.iter().map(|&v| f64::from(v).abs()).sum::<f64>()
        };
        prop_assert!(
            (0..2).all(|k| at[k] >= outer_at[k] && far[k] <= outer_far[k] + rounding(k)),
            "region {slot} at {at:?} to {far:?} passes {outer_at:?} to {outer_far:?}"
        );
        tally(&cases.collapsed, size.contains(&0.0));
        tally(
            &cases.rounded_past,
            (0..2).any(|k| f64::from(at[k]) > outer_far[k]),
        );
    }
    Ok(())
}

#[test]
fn region_trees_whose_sizes_span_1e0_to_1e33_load_into_boxes_of_no_negative_extent_within_what_they_divide()
 {
    // Verifies: ARCH-regions-are-container-slots, ARCH-one-workspace-per-example
    // Verifies: ARCH-engine-edits-nested-graph
    let cases = SpreadCases::default();
    let mut config = ProptestConfig::with_cases(2_000);
    config.source_file = Some(file!());
    let mut runner = TestRunner::new(proptest::test_runner::contextualize_config(config));
    let result = runner.run(&prop::collection::vec(spread(), 1..=3), |spreads| {
        spread_case(&spreads, &cases)
    });
    if let Err(error) = result {
        panic!("{error}\n{runner}");
    }
    let floors = [
        ("loaded", &cases.loaded, 1_000),
        ("collapsed", &cases.collapsed, 1_000),
        ("rounded past", &cases.rounded_past, 100),
    ];
    for (clause, count, floor) in floors {
        assert!(count.get() >= floor, "{clause}: {}", count.get());
    }
}
