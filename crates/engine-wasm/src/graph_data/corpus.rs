//! The corpus of graph data the shell's writer and the tests' writer share
//! (API-bridge-hands-node-shape-parts, *Columns*): per case its graph data, the columns
//! `packages/comb/src/bridge/columns.ts` writes of it, and the refusal of its load, none for one
//! the bridge accepts. `bun run corpus` writes them into `corpus.rs.in`, and a test of
//! `packages/comb/src/bridge/corpus.test.ts` fails where that file is stale.

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::node_columns::Refused;
use super::properties::Value;
use super::snapshot::OwnedRegions;
use super::tests::load_into;
use super::{ContentData, EdgeField, GraphDataProblem, NodeField, OwnedColumns, OwnedEdgeColumns};

/// A value of graph data as the corpus writes it, which a constant holds.
#[derive(Clone, Copy)]
enum Data {
    Bool(bool),
    Number(f64),
    Text(&'static str),
    List(&'static [Data]),
    Object(&'static [(&'static str, Data)]),
}

impl Data {
    /// The value as JavaScript hands it over.
    fn value(self) -> Value {
        match self {
            Self::Bool(b) => Value::Bool(b),
            Self::Number(n) => Value::Number(n),
            Self::Text(s) => Value::Text(s.to_owned()),
            Self::List(items) => Value::List(items.iter().map(|item| item.value()).collect()),
            Self::Object(fields) => Value::Object(
                fields
                    .iter()
                    .map(|&(name, value)| (name.to_owned(), value.value()))
                    .collect(),
            ),
        }
    }
}

/// A case of the corpus: its name, its graph data, the columns of its nodes and its edges as the
/// shell writes them, and the refusal of its load as the bridge throws it, none for a load it
/// accepts.
struct Case {
    name: &'static str,
    items: Data,
    nodes: fn() -> OwnedColumns,
    edges: fn() -> OwnedEdgeColumns,
    refusal: Option<Data>,
}

/// A string column of `values`, its pieces as the shell cut them.
fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|&value| value.to_owned()).collect()
}

include!("corpus.rs.in");

/// The case named `name`.
fn case(name: &str) -> &'static Case {
    CASES
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("the corpus holds no case {name:?}"))
}

/// The refusal of the load of `case`'s columns, none where the bridge crate accepts it.
fn refusal_of(case: &Case) -> Option<GraphDataProblem> {
    let mut engine = crate::Engine::new();
    load_into(&mut engine, &(case.nodes)(), &(case.edges)()).err()
}

/// The refusal `case` expects, as the bridge throws it.
fn expected(case: &Case) -> Option<GraphDataProblem> {
    case.refusal.map(|refusal| {
        GraphDataProblem::deserialize(refusal.value())
            .unwrap_or_else(|error| panic!("{}: a refusal of another shape: {error}", case.name))
    })
}

/// The columns the tests write of `graph`, as `properties` hands a load over: each item that is
/// an object read as the node of `addNode` or the edge the tests write, none for any other.
fn written(graph: Data) -> (OwnedColumns, OwnedEdgeColumns) {
    fn list(graph: &Value, name: &str) -> Vec<Value> {
        let Value::Object(fields) = graph else {
            panic!("graph data of the corpus is an object");
        };
        match fields.iter().find(|(field, _)| field == name) {
            Some((_, Value::List(items))) => items.clone(),
            _ => panic!("graph data of the corpus holds the list {name}"),
        }
    }
    fn read<T: DeserializeOwned>(items: Vec<Value>) -> Vec<Option<T>> {
        let item = |item: Value| {
            matches!(item, Value::Object(_)).then(|| {
                T::deserialize(item).unwrap_or_else(|error| panic!("an item refused: {error}"))
            })
        };
        items.into_iter().map(item).collect()
    }
    let graph = graph.value();
    let nodes: Vec<Option<super::NodeInput>> = read(list(&graph, "nodes"));
    let edges: Vec<Option<super::EdgeCells>> = read(list(&graph, "edges"));
    (
        OwnedColumns::of(nodes.iter().map(Option::as_ref)),
        OwnedEdgeColumns::of(edges.iter().map(Option::as_ref)),
    )
}

/// The columns the tests' writer cannot write as the shell does, per case: it reads a node as
/// `addNode` takes it, whose node shape, outline, and side hold none both for a value of another
/// type and for a string that names none. The shell writes 0 for the first and names the field,
/// the tests' writer the code of none, which the bridge refuses alike.
const UNTOLD: [(&str, &[&str]); 3] = [
    ("a node's Shape", &["shape", "refused"]),
    ("a node's Outline", &["outline", "refused"]),
    ("a node's Side", &["side", "refused"]),
];

/// Where `written` and `shell`, each columns printed one field per line, differ outside the
/// fields `untold`: the field and the line of each at the first line where they do, or their
/// counts of lines; none where they agree.
fn difference(written: &str, shell: &str, untold: &[&str]) -> Option<String> {
    // The refusal, printed last, on as many lines as it names values.
    let told = |columns: &str| match columns.find("\n    refused: ") {
        Some(at) if untold.contains(&"refused") => columns[..at].to_owned(),
        _ => columns.to_owned(),
    };
    let (written, shell) = (told(written), told(shell));
    let mut field = "";
    for (ours, theirs) in written.lines().zip(shell.lines()) {
        if let Some((name, _)) = ours.trim().split_once(": ")
            && ours.len() - ours.trim_start().len() == 4
        {
            field = name;
        }
        if ours != theirs && !untold.contains(&field) {
            return Some(format!(
                "{field}: the tests write {ours:?}, the shell {theirs:?}"
            ));
        }
    }
    let counts = (written.lines().count(), shell.lines().count());
    (counts.0 != counts.1).then(|| format!("columns of {} and {} lines", counts.0, counts.1))
}

#[test]
fn the_tests_write_the_columns_the_shell_writes_of_each_case() {
    // Verifies: API-bridge-hands-node-shape-parts
    let differences: Vec<String> = CASES
        .iter()
        .flat_map(|case| {
            let (nodes, edges) = written(case.items);
            let (shell_nodes, shell_edges) = ((case.nodes)(), (case.edges)());
            let untold = UNTOLD
                .iter()
                .find(|(name, _)| *name == case.name)
                .map_or(&[][..], |&(_, fields)| fields);
            [
                difference(
                    &format!("{:#?}", nodes.view()),
                    &format!("{:#?}", shell_nodes.view()),
                    untold,
                ),
                difference(
                    &format!("{:#?}", edges.view()),
                    &format!("{:#?}", shell_edges.view()),
                    untold,
                ),
            ]
            .into_iter()
            .flatten()
            .map(|difference| format!("{}: {difference}", case.name))
        })
        .collect();
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn a_load_of_the_columns_the_shell_writes_of_each_case_is_refused_as_the_case_says() {
    // Verifies: API-bridge-hands-node-shape-parts
    assert!(CASES.iter().any(|case| case.refusal.is_none()));
    for case in CASES {
        assert_eq!(refusal_of(case), expected(case), "{}", case.name);
    }
}

#[test]
fn the_corpus_holds_a_case_per_field_the_shell_refuses_by_its_type() {
    // Verifies: API-bridge-hands-node-shape-parts
    let named = |field: String| CASES.iter().any(|case| case.name.ends_with(&field));
    for field in NodeField::ALL {
        assert!(
            named(format!("a node's {field:?}")),
            "no case of a node's {field:?}"
        );
    }
    for field in EdgeField::ALL {
        assert!(
            named(format!("an edge's {field:?}")),
            "no case of an edge's {field:?}"
        );
    }
}

#[test]
fn a_node_that_is_no_border_node_and_gives_side_or_offset_is_refused_by_that_field() {
    // Verifies: API-bridge-hands-node-shape-parts, ARCH-border-nodes-ride-sides
    for (name, field) in [
        ("a node that is no border node and gives side", "side"),
        ("a node that is no border node and gives offset", "offset"),
    ] {
        let case = case(name);
        let bits = (case.nodes)().given;
        let bit = if field == "side" {
            super::GivenBit::Side
        } else {
            super::GivenBit::Offset
        };
        assert!(bits.iter().any(|&given| given & bit as u8 != 0), "{name}");
        let refused = Some(super::checks::invalid_attachment("b", field));
        assert_eq!(refusal_of(case), refused, "{name}");
    }
}
