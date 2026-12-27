//! The regions a node is divided into (ARCH-regions-are-container-slots,
//! API-edits-report-companion-moves): as the host application hands them over to `addNode` and
//! `updateNode`, as a load's columns carry them (API-bridge-counts-index-builds), checked, and
//! handed to the engine's division as its parts.

use std::collections::HashSet;
use std::fmt;

use comb_engine::graph::{Axis, DivideError, Part, divided_layout};
use comb_engine::shape::NodeShape;
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use tsify::Tsify;
use wasm_bindgen::prelude::wasm_bindgen;

use super::checks::{Naming, dash_of, divided, id_length, within_world};
use super::problem::{A_DIVIDE, A_REGION_LIST};
use super::{Field, GraphDataProblem, GraphList, MAX_TEXT, Pair, utf16_length};

/// The direction a node or a region is divided in: `across` for regions side by side, `down` for
/// regions one above the other.
#[derive(Tsify, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Divide {
    Across,
    Down,
}

impl From<Axis> for Divide {
    fn from(axis: Axis) -> Self {
        match axis {
            Axis::Across => Self::Across,
            Axis::Down => Self::Down,
        }
    }
}

impl From<Divide> for Axis {
    fn from(divide: Divide) -> Self {
        match divide {
            Divide::Across => Self::Across,
            Divide::Down => Self::Down,
        }
    }
}

/// The code of a node's division in its column of a load (API-bridge-counts-index-builds,
/// *Codes*): none, across, or down, which the shell writes by name.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivideCode {
    None = 0,
    Across = 1,
    Down = 2,
}

/// The division a code of a load's columns names, by the variants of `DivideCode`: none for
/// `None` and for a code none has.
pub(crate) fn divide_of(code: u8) -> Option<Axis> {
    [
        (DivideCode::Across, Axis::Across),
        (DivideCode::Down, Axis::Down),
    ]
    .into_iter()
    .find(|&(of, _)| of as u8 == code)
    .map(|(_, axis)| axis)
}

/// The line after a region, between it and the next: solid, or dashed by a dash and a gap in
/// world units.
#[derive(Tsify, Clone, Copy, Debug, PartialEq)]
#[tsify(type = "\"solid\" | [number, number]")]
pub enum Line {
    Solid,
    Dashed(Pair),
}

impl<'de> Deserialize<'de> for Line {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(LineVisitor)
    }
}

struct LineVisitor;

impl<'de> Visitor<'de> for LineVisitor {
    type Value = Line;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("\"solid\" or a list of two numbers")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Line, E> {
        if value == "solid" {
            Ok(Line::Solid)
        } else {
            Err(E::invalid_value(de::Unexpected::Str(value), &self))
        }
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, seq: A) -> Result<Line, A::Error> {
        Pair::deserialize(de::value::SeqAccessDeserializer::new(seq)).map(Line::Dashed)
    }
}

/// A region as `api` hands it over (API-edits-report-companion-moves, *Graph data of nesting*): its
/// identifier, its name, its size along the direction of the division it lies in, the line after
/// it, its own division, and `of`, the index in the same list of the region it lies in, none for
/// one that divides the node itself. `api` flattens the host application's tree of regions into
/// this list, each region after the one it lies in, so that a tree of any depth crosses, and is
/// read and dropped, without a walk that recurses.
#[derive(Tsify, Deserialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RegionInput {
    #[tsify(type = "string")]
    pub id: Field<String>,
    #[tsify(type = "string", optional)]
    pub name: Field<Option<String>>,
    #[tsify(type = "number")]
    pub size: Field<f64>,
    #[tsify(type = "Line")]
    pub line: Field<Line>,
    #[tsify(type = "Divide", optional)]
    pub divide: Field<Option<Divide>>,
    #[tsify(type = "number", optional)]
    pub of: Field<Option<u32>>,
}

/// A region read, each of its fields of the type it expects, and the index of the region it lies
/// in among the regions of its node, none for one of the node itself; `check_regions` holds it to
/// the rules.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Region {
    pub id: String,
    pub name: Option<String>,
    pub size: f64,
    pub dash: Option<[f64; 2]>,
    pub divide: Option<Axis>,
    pub parent: Option<usize>,
}

impl Region {
    /// The code units of its name, which count against the budget of content.
    pub(crate) fn name_units(&self) -> u64 {
        self.name
            .as_deref()
            .map_or(0, |name| utf16_length(name) as u64)
    }
}

/// The regions of a node read from what `addNode` or `updateNode` hands over, with its division,
/// or none where it has none; a field of another type, or a region that lies in none before it,
/// is refused as `invalidField` naming the node at `index` and its field `regions` or `divide`.
pub(crate) fn regions_of(
    id: &str,
    index: usize,
    divide: &Field<Option<Divide>>,
    regions: &Field<Option<Vec<RegionInput>>>,
) -> Result<(Option<Axis>, Vec<Region>), GraphDataProblem> {
    let refused = |field: &str, expected: &str| GraphDataProblem::InvalidField {
        list: GraphList::Nodes,
        index: super::slot(index).unwrap_or(u32::MAX),
        id: Some(id.to_owned()),
        field: field.to_owned(),
        expected: expected.to_owned(),
    };
    let Field(Some(divide)) = divide else {
        return Err(refused("divide", A_DIVIDE));
    };
    let Field(Some(regions)) = regions else {
        return Err(refused("regions", A_REGION_LIST));
    };
    let read = regions
        .as_deref()
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(at, input)| read_region(at, input))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| refused("regions", A_REGION_LIST))?;
    Ok((divide.map(Axis::from), read))
}

/// `input` at `at` of its list read, or none where a field of it holds a value of another type,
/// or it lies in no region before it.
fn read_region(at: usize, input: &RegionInput) -> Option<Region> {
    let parent = input.of.0?.map(|of| of as usize);
    if parent.is_some_and(|of| of >= at) {
        return None;
    }
    Some(Region {
        id: input.id.0.clone()?,
        name: input.name.0.clone()?,
        size: input.size.0?,
        dash: match input.line.0? {
            Line::Solid => None,
            Line::Dashed(Pair(dash)) => Some(dash),
        },
        divide: input.divide.0?.map(Axis::from),
        parent,
    })
}

/// Holds the regions of the node `id` at `index` of a load, or 0 for an edit, divided by
/// `divide`, to the rules of a load, in their order, each region's fields in their order: regions
/// need a division of what they lie in (`invalidField` of `divide`); an identifier no longer than
/// `MAX_ID` and shared with no node or region of the load (`duplicateNode`); a size above 0 as
/// `f32` (`invalidSize`, naming the region); a name no longer than `MAX_TEXT`; and a dash and a gap
/// a line's dash pattern holds. Returns the identifiers' code units. `taken` holds the
/// identifiers the graph or the load holds already, and takes the regions'.
pub(crate) fn check_regions(
    id: &str,
    index: usize,
    divide: Option<Axis>,
    regions: &[Region],
    taken: &mut HashSet<String>,
) -> Result<usize, GraphDataProblem> {
    let refused = |field: &str, expected: &str| GraphDataProblem::InvalidField {
        list: GraphList::Nodes,
        index: super::slot(index).unwrap_or(u32::MAX),
        id: Some(id.to_owned()),
        field: field.to_owned(),
        expected: expected.to_owned(),
    };
    let mut units = 0;
    for region in regions {
        let within = region
            .parent
            .map_or(divide, |parent| regions[parent].divide);
        if within.is_none() {
            return Err(refused("divide", A_DIVIDE));
        }
        units += id_length("nodes", index, "regions", &region.id)?;
        if !taken.insert(region.id.clone()) {
            return Err(GraphDataProblem::DuplicateNode {
                node: region.id.clone(),
            });
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "checked as f32 below, so that what f32 cannot hold is refused"
        )]
        let size = region.size as f32;
        if !size.is_finite() || size <= 0.0 {
            return Err(GraphDataProblem::InvalidSize {
                node: region.id.clone(),
            });
        }
        if region
            .name
            .as_deref()
            .is_some_and(|name| utf16_length(name) > MAX_TEXT)
        {
            return Err(refused("regions", A_REGION_LIST));
        }
        if let Some(dash) = region.dash
            && dash_of(&region.id, dash).is_err()
        {
            return Err(refused("regions", A_REGION_LIST));
        }
    }
    Ok(units)
}

/// The parts of the engine's division of `regions`, which passed `check_regions`, each keeping
/// the region in the slot `kept` names at its index, where it names one
/// (ARCH-regions-are-container-slots).
pub(crate) fn parts_of(regions: &[Region], kept: &[u32]) -> Vec<Part> {
    regions
        .iter()
        .enumerate()
        .map(|(index, region)| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a size `check_regions` held to f32"
            )]
            let size = region.size as f32;
            Part {
                size,
                named: region.name.is_some(),
                divide: region.divide,
                of: region.parent,
                keeps: kept.get(index).copied().filter(|&slot| slot != u32::MAX),
            }
        })
        .collect()
}

/// Refuses as `beyondWorld` the division of the node `id` by `divide` into `regions` that would
/// lay out, for the node at the world position `at` and `size` wide and high, of node shape `shape`
/// and content `content`, a box past the world's limit: the node's box, grown by its regions, named
/// by its own field, then each region's, which `f32` may round past the node's, named as `naming`
/// says: by the region's identifier and its own field, as a load names a box, or by the node's and
/// the axis passed, as `addNode` names the node it hands over (`divided_layout`,
/// ARCH-regions-are-container-slots, *Division*; `within_world`, ARCH-one-workspace-per-example,
/// *World*; the human's decision of 2026-11-28). It changes nothing: the box of a node `addNode`
/// adds, which holds nothing yet, and of each node a load divides, before its layout, which the
/// load holds to the limit again from the boxes its divisions lay out.
pub(crate) fn within_world_divided(
    id: &str,
    divide: Option<Axis>,
    [at, size]: [[f32; 2]; 2],
    (shape, content): (NodeShape, Option<f64>),
    (regions, naming): (&[Region], Naming),
) -> Result<(), GraphDataProblem> {
    let Some(divide) = divided(divide, regions) else {
        return Ok(());
    };
    let parts = parts_of(regions, &[]);
    let layout =
        divided_layout(shape, content, (divide, &parts), [at, size]).map_err(division_problem)?;
    within_world(id, layout.node.0, layout.node.1, Naming::Own)?;
    for (region, (at, size)) in regions.iter().zip(layout.regions) {
        match naming {
            Naming::Own => within_world(&region.id, at, size, Naming::Own)?,
            Naming::Axis => within_world(id, at, size, Naming::Axis)?,
        }
    }
    Ok(())
}

/// The problem of a division `addNode` or `updateNode` hands the engine: past the limit of node
/// slots, which each checks first as `tooMany`, a malformed call, a graph that holds more items
/// than the engine can number; a slot that holds no node or a part out of place, which their checks
/// leave no room for, a malformed call refused, never a panic that would trap the engine
/// (API-shell-mistake-refused-as-shells).
pub(crate) fn division_problem(error: DivideError) -> GraphDataProblem {
    match error {
        DivideError::TooManySlots(error) => GraphDataProblem::from(error),
        DivideError::Slot(_) | DivideError::Region { .. } | DivideError::Part { .. } => {
            super::malformed("regions the engine could not divide the node into")
        }
    }
}

/// The regions of a load as columns (API-bridge-counts-index-builds), region `k` in the node
/// slot after the nodes and the regions before it, each listed after what it divides: its
/// identifier, as the nodes' are, the slot of the node or region it divides, its size, its own
/// division as a code, the dash and the gap of the line after it where it is dashed, and its name
/// where it has one, as the identifiers are.
#[cfg_attr(test, derive(Debug))]
pub struct RegionColumns<'a> {
    pub ids: &'a [String],
    pub id_bounds: &'a [u32],
    pub of: &'a [u32],
    pub size: &'a [f64],
    pub divide: &'a [u8],
    pub has_dash: &'a [u8],
    pub dash: &'a [f64],
    pub gap: &'a [f64],
    pub named: &'a [u8],
    pub names: &'a [String],
    pub name_bounds: &'a [u32],
}

impl RegionColumns<'_> {
    /// The regions of the load, read back into the regions of the nodes they divide: per node of
    /// `divides`, the division each node of the load has as its code, the node's regions in their
    /// order, each with the index of the region it lies in among them; or none where the columns
    /// do not fit together or a region names no slot before it.
    pub(crate) fn trees(&self, divides: &[u8]) -> Option<Vec<(Option<Axis>, Vec<Region>)>> {
        let count = self.of.len();
        let fits = [self.size.len(), self.divide.len(), self.has_dash.len()]
            .into_iter()
            .chain([self.dash.len(), self.gap.len(), self.named.len()])
            .all(|len| len == count)
            && self.id_bounds.len() == count + 1;
        if !fits {
            return None;
        }
        let ids = super::values(self.ids, self.id_bounds).ok()?;
        let named = self.named.iter().filter(|&&n| n == 1).count();
        let names = if named == 0 {
            Vec::new()
        } else {
            super::values(self.names, self.name_bounds).ok()?
        };
        if names.len() != named {
            return None;
        }
        let nodes = divides.len();
        let mut names = names.into_iter().map(str::to_owned);
        let mut trees: Vec<(Option<Axis>, Vec<Region>)> = divides
            .iter()
            .map(|&code| (divide_of(code), Vec::new()))
            .collect();
        // Per region the node it divides at its outermost and its index among that node's.
        let mut placed: Vec<(usize, usize)> = Vec::with_capacity(count);
        for k in 0..count {
            let of = self.of[k] as usize;
            if of >= nodes + k {
                return None;
            }
            let (node, parent) = if of < nodes {
                (of, None)
            } else {
                let (node, at) = placed[of - nodes];
                (node, Some(at))
            };
            let list = &mut trees[node].1;
            placed.push((node, list.len()));
            list.push(Region {
                id: (*ids.get(k)?).to_owned(),
                name: (self.named[k] == 1).then(|| names.next()).flatten(),
                size: self.size[k],
                dash: (self.has_dash[k] == 1).then(|| [self.dash[k], self.gap[k]]),
                divide: divide_of(self.divide[k]),
                parent,
            });
        }
        Some(trees)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{add, added, batch, load_columns};
    use super::super::{EdgeCells, OwnedColumns, OwnedEdgeColumns, graph_of, load_of};
    use super::*;
    use comb_engine::content::Fonts;
    use comb_engine::graph::Graph;

    #[test]
    fn divide_of_reads_every_variant_of_divide_code_and_none_for_a_code_none_has() {
        // Verifies: API-bridge-counts-index-builds
        // The shell writes a division by the name of its variant; the engine reads it by the same
        // variant, so that a renumbered `DivideCode` divides as it did.
        let cases = [
            (DivideCode::None, None),
            (DivideCode::Across, Some(Axis::Across)),
            (DivideCode::Down, Some(Axis::Down)),
        ];
        for (code, axis) in cases {
            assert_eq!(divide_of(code as u8), axis, "{code:?}");
        }
        assert_eq!(divide_of(3), None);
    }

    /// A region `id` of `size`, solid, unnamed unless `name`, divided by `divide`, in the region at
    /// `of` of its list, or in the node for none.
    pub(crate) fn region(
        id: &str,
        size: f64,
        name: Option<&str>,
        divide: Option<Divide>,
        of: Option<u32>,
    ) -> RegionInput {
        RegionInput {
            id: id.to_owned().into(),
            name: name.map(str::to_owned).into(),
            size: size.into(),
            line: Line::Solid.into(),
            divide: divide.into(),
            of: of.into(),
        }
    }

    /// An activity divided across into three named partitions of 100, 150, and 100, the middle
    /// one divided down into one of 80 and a named one of 60, dashed.
    fn partitions() -> (Option<Divide>, Vec<RegionInput>) {
        let mut lower = region("p2b", 60.0, Some("Lower"), None, Some(1));
        lower.line = Line::Dashed(Pair([6.0, 4.0])).into();
        (
            Some(Divide::Across),
            vec![
                region("p1", 100.0, Some("One"), None, None),
                region("p2", 150.0, Some("Two"), Some(Divide::Down), None),
                region("p2a", 80.0, None, None, Some(1)),
                lower,
                region("p3", 100.0, Some("Three"), None, None),
            ],
        )
    }

    /// The activity `act` at (0, 0) 300 wide, divided into `partitions`, and the node `x` in the
    /// first partition at (10, 40) relative to it, as a load's columns.
    fn activity_columns() -> OwnedColumns {
        let (divide, regions) = partitions();
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.width = 300.0.into();
            n.divide = divide.into();
            n.regions = Some(regions).into();
        });
        let x = added(10.0, 40.0, |n| n.id = "x".to_owned().into());
        // The first region takes the slot after the two nodes.
        OwnedColumns::of([Some(&act), Some(&x)]).nested(&[None, Some(2)], &[false, false])
    }

    fn rect(graph: &Graph, slot: u32) -> [f32; 4] {
        let at = &graph.positions()[slot as usize * 2..];
        let size = &graph.sizes()[slot as usize * 2..];
        [at[0], at[1], at[0] + size[0], at[1] + size[1]]
    }

    #[test]
    fn a_load_takes_the_regions_as_slots_after_the_nodes_that_tile_the_part_below_the_content() {
        // Verifies: ARCH-regions-are-container-slots, API-bridge-counts-index-builds
        let graph = load_columns(&activity_columns()).unwrap();
        let top = graph.top(0);
        assert!(top > 0.0);
        assert_eq!(graph.regions_of(0), [2, 3, 4, 5, 6]);
        assert_eq!(rect(&graph, 0), [0.0, 0.0, 350.0, top + 164.0]);
        assert_eq!(rect(&graph, 2), [0.0, top, 100.0, top + 164.0]);
        assert_eq!(rect(&graph, 3), [100.0, top, 250.0, top + 164.0]);
        assert_eq!(rect(&graph, 4), [100.0, top + 24.0, 250.0, top + 104.0]);
        assert_eq!(rect(&graph, 5), [100.0, top + 104.0, 250.0, top + 164.0]);
        assert_eq!(rect(&graph, 6), [250.0, top, 350.0, top + 164.0]);
        // A node may name a region of a later slot than the first, which moves it along.
        let in_third = activity_columns().nested(&[None, Some(6)], &[false, false]);
        let in_third = load_columns(&in_third).unwrap();
        assert_eq!(in_third.container(1), 6);
        assert_eq!(&rect(&in_third, 1)[..2], [260.0, top + 40.0]);
        // The node in the first partition, at its position relative to it.
        assert_eq!(graph.container(1), 2);
        assert_eq!(&rect(&graph, 1)[..2], [10.0, top + 40.0]);
    }

    #[test]
    fn the_regions_of_an_actor_or_an_hourglass_lie_below_its_drawing_and_its_content() {
        // Verifies: ARCH-regions-are-container-slots, REN-node-shapes-cover-uml
        // The activity 300 wide as an actor or an hourglass: its drawing 48 high, its title of 38
        // with its padding below it, so its regions begin at 86; without content, at 48.
        use crate::NodeShape as S;
        for shape in [S::Actor, S::Hourglass] {
            for (content, top) in [(true, 86.0), (false, 48.0)] {
                let (divide, regions) = partitions();
                let act = added(0.0, 0.0, |n| {
                    n.id = "act".to_owned().into();
                    n.width = 300.0.into();
                    n.shape = shape.into();
                    if !content {
                        n.content = crate::graph_data::ContentInput::new().into();
                    }
                    n.divide = divide.into();
                    n.regions = Some(regions).into();
                });
                let x = added(10.0, 40.0, |n| n.id = "x".to_owned().into());
                let columns = OwnedColumns::of([Some(&act), Some(&x)])
                    .nested(&[None, Some(2)], &[false, false]);
                let graph = load_columns(&columns).unwrap();
                assert_eq!(graph.top(0), top, "{shape:?} {content}");
                assert_eq!(rect(&graph, 2)[1], top, "{shape:?} {content}");
            }
        }
    }

    #[test]
    fn a_node_in_a_divided_node_an_edge_to_a_region_and_regions_out_of_rule_are_refused() {
        // Verifies: ARCH-regions-are-container-slots, API-edits-report-companion-moves
        let in_divided = activity_columns().nested(&[None, Some(0)], &[false, false]);
        assert_eq!(
            load_columns(&in_divided).err(),
            Some(GraphDataProblem::InvalidContainer {
                node: "x".into(),
                field: "container".into(),
                expected: super::super::problem::AN_UNDIVIDED.into(),
            })
        );
        // An edge to a region names no node of the graph.
        let edge = EdgeCells::from(&batch(&[], &[("e", "x", "p1")]).edges[0]);
        let loaded = load_of(
            &activity_columns().view(),
            &OwnedEdgeColumns::of([Some(&edge)]).view(),
            &Fonts::default(),
        );
        assert_eq!(
            loaded.err(),
            Some(GraphDataProblem::MissingNode {
                edge: Some("e".into()),
                border_node: None,
                node: "p1".into(),
            })
        );
        let with = |change: fn(&mut Vec<RegionInput>) -> Option<Divide>| {
            let (_, mut regions) = partitions();
            let divide = change(&mut regions);
            let mut data = batch(&[("act", 0.0, 0.0)], &[]);
            data.nodes[0].divide = divide.into();
            data.nodes[0].regions = Some(regions).into();
            graph_of(&data).err()
        };
        assert_eq!(
            with(|r| {
                r[4].id = "act".to_owned().into();
                Some(Divide::Across)
            }),
            Some(GraphDataProblem::DuplicateNode { node: "act".into() })
        );
        assert_eq!(
            with(|r| {
                r[1].size = 0.0.into();
                Some(Divide::Across)
            }),
            Some(GraphDataProblem::InvalidSize { node: "p2".into() })
        );
        assert!(matches!(
            with(|_| None),
            Some(GraphDataProblem::InvalidField { field, .. }) if field == "divide"
        ));
        assert!(matches!(
            with(|r| {
                r[0].size = Field(None);
                Some(Divide::Across)
            }),
            Some(GraphDataProblem::InvalidField { field, .. }) if field == "regions"
        ));
    }

    #[test]
    fn a_node_added_with_regions_is_divided_and_one_added_into_a_divided_node_is_refused() {
        // Verifies: ARCH-regions-are-container-slots
        let mut graph = Graph::default();
        let (divide, regions) = partitions();
        let act = added(0.0, 0.0, |n| {
            n.divide = divide.into();
            n.regions = Some(regions).into();
        });
        let slot = add(&mut graph, &act).unwrap();
        assert_eq!(graph.regions_of(slot), [1, 2, 3, 4, 5]);
        assert!(graph.holds_regions(slot));
        let into = add_node_to_divided(&mut graph, slot);
        assert!(matches!(
            into,
            Err(GraphDataProblem::InvalidContainer { .. })
        ));
        assert!(add_node_to_divided(&mut graph, 1).is_ok());
    }

    fn add_node_to_divided(graph: &mut Graph, container: u32) -> Result<u32, GraphDataProblem> {
        let node = added(10.0, 10.0, |n| n.id = "x".to_owned().into());
        super::super::add_node_to(
            graph,
            &node,
            (Some(container), None, None),
            &Fonts::default(),
            0,
        )
        .map(|added| added.slot)
    }

    #[test]
    fn an_update_that_leaves_a_region_out_removes_its_content_and_keeps_that_of_a_region_it_keeps()
    {
        // Verifies: ARCH-regions-are-container-slots, API-edits-report-companion-moves
        let mut engine = crate::Engine::new();
        let (divide, regions) = partitions();
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.divide = divide.into();
            n.regions = Some(regions).into();
        });
        let slot = engine.add(&act, (None, None, None)).unwrap();
        let [p1, p3] = [1, 5];
        let x = added(10.0, 40.0, |n| n.id = "x".to_owned().into());
        let x = engine.add(&x, (Some(p1), None, None)).unwrap();
        let y = added(10.0, 40.0, |n| n.id = "y".to_owned().into());
        let y = engine.add(&y, (Some(p3), None, None)).unwrap();
        // Keeps the third partition first and leaves the others out.
        let regions = vec![
            region("p3", 120.0, Some("Three"), None, None),
            region("p4", 50.0, None, None, None),
        ];
        let patch = super::super::NodePatch(vec![(
            "regions".to_owned(),
            super::super::PatchValue::Regions(Some(regions).into()),
        )]);
        let removed = engine
            .update_with(slot, "act", &patch, &[p3, u32::MAX])
            .unwrap();
        let nodes = &removed.nodes;
        assert!(nodes.contains(&x) && !nodes.contains(&y));
        let regions = engine.graph.regions_of(slot);
        assert_eq!(regions.len(), 2);
        // The node takes the patch's sizes, the last region the rest of its width.
        let [first, last] = [
            rect(&engine.graph, regions[0]),
            rect(&engine.graph, regions[1]),
        ];
        assert_eq!(first[2] - first[0], 120.0);
        assert_eq!(last[2], rect(&engine.graph, slot)[2]);
        // What the kept partition holds lies in it at its position relative to it.
        assert_eq!(engine.graph.container(y), regions[0]);
        let at = rect(&engine.graph, y);
        assert_eq!([at[0] - first[0], at[1] - first[1]], [10.0, 40.0]);
    }

    #[test]
    fn an_update_that_divides_a_container_moves_each_node_it_held_into_the_region_at_its_position()
    {
        // Verifies: ARCH-regions-are-container-slots, API-edits-report-companion-moves
        // A load and `addNode` refuse a node in a divided node (`AN_UNDIVIDED`), and a node added
        // holds nothing, so `updateNode` alone divides a node that holds nodes. The maintainer's
        // decisions of 2026-11-25: each goes, where it lay, into the region whose box holds its
        // position, here `x` into `p1` and `y`, at (300, 100), into `p3`, from 250 to 350 across
        // and from the content's 64 down; one beside every region, `z`, into the first, `p1`.
        let mut engine = crate::Engine::new();
        let c = added(0.0, 0.0, |n| {
            n.id = "c".to_owned().into();
            n.is_container = Some(true).into();
        });
        let c = engine.add(&c, (None, None, None)).unwrap();
        let held =
            [("x", 10.0, 100.0), ("y", 300.0, 100.0), ("z", 900.0, 100.0)].map(|(id, x, y)| {
                let node = added(x, y, |n| n.id = id.to_owned().into());
                engine.add(&node, (Some(c), None, None)).unwrap()
            });
        let before = held.map(|s| rect(&engine.graph, s));
        let (divide, regions) = partitions();
        let patch = super::super::NodePatch(vec![
            (
                "divide".to_owned(),
                super::super::PatchValue::Divide(Field(Some(divide))),
            ),
            (
                "regions".to_owned(),
                super::super::PatchValue::Regions(Some(regions).into()),
            ),
        ]);
        let kept = [u32::MAX; 5];
        let removed = engine.update_with(c, "c", &patch, &kept).unwrap();
        assert_eq!(removed.nodes, [], "nothing goes");
        let regions = engine.graph.regions_of(c);
        assert_eq!(regions.len(), 5);
        let p3 = rect(&engine.graph, regions[4]);
        assert_eq!([p3[0], p3[2]], [250.0, 350.0]);
        // `c` holds its regions alone: what lies directly in it is what is no region.
        let direct = (0..engine.graph.nodes_in_use())
            .filter(|&s| engine.graph.container(s) == c && !engine.graph.is_region(s));
        assert_eq!(direct.count(), 0);
        let containers = held.map(|s| engine.graph.container(s));
        assert_eq!(containers, [regions[0], regions[4], regions[0]]);
        assert_eq!(held.map(|s| rect(&engine.graph, s)), before);
    }

    #[test]
    fn an_update_that_divides_a_container_and_sets_its_content_moves_what_it_held_below_that_content()
     {
        // Verifies: ARCH-regions-are-container-slots, API-edits-report-companion-moves
        // As above, the patch giving `c` four rows of content too: its regions lie below that
        // content, and what it held lands where it lay, the engine handed the content before it
        // divides `c`, so that no later layout moves what landed.
        use super::super::tests::{content, text};
        use crate::RoleCode;
        let mut engine = crate::Engine::new();
        let c = added(0.0, 0.0, |n| {
            n.id = "c".to_owned().into();
            n.is_container = Some(true).into();
        });
        let c = engine.add(&c, (None, None, None)).unwrap();
        let held = [("x", 10.0, 100.0), ("y", 300.0, 100.0)].map(|(id, x, y)| {
            let node = added(x, y, |n| n.id = id.to_owned().into());
            engine.add(&node, (Some(c), None, None)).unwrap()
        });
        let before = held.map(|s| rect(&engine.graph, s));
        let top = engine.graph.top(c);
        let (divide, regions) = partitions();
        let title = text(RoleCode::Title, "c");
        let patch = super::super::NodePatch(vec![
            (
                "divide".to_owned(),
                super::super::PatchValue::Divide(Field(Some(divide))),
            ),
            (
                "regions".to_owned(),
                super::super::PatchValue::Regions(Some(regions).into()),
            ),
            (
                "content".to_owned(),
                content(&[&[title], &[title], &[title], &[title]]).into(),
            ),
        ]);
        engine.update_with(c, "c", &patch, &[u32::MAX; 5]).unwrap();
        let regions = engine.graph.regions_of(c);
        assert!(engine.graph.top(c) > top);
        assert_eq!(rect(&engine.graph, regions[0])[1], engine.graph.top(c));
        assert_eq!(
            held.map(|s| engine.graph.container(s)),
            [regions[0], regions[4]]
        );
        assert_eq!(held.map(|s| rect(&engine.graph, s)), before);
    }

    #[test]
    fn a_chain_of_regions_ten_thousand_deep_loads_lays_out_resizes_and_drops_without_a_walk_that_recurses()
     {
        // Verifies: ARCH-regions-are-container-slots
        // Each region divides the next, across and down in turn, each named.
        let depth = 10_000;
        let regions: Vec<RegionInput> = (0..depth)
            .map(|k| {
                let divide = [Divide::Down, Divide::Across][k % 2];
                let of = k.checked_sub(1).map(|p| p as u32);
                let inner = (k + 1 < depth).then_some(divide);
                region(&format!("r{k}"), 10.0, Some("n"), inner, of)
            })
            .collect();
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.divide = Some(Divide::Across).into();
            n.regions = Some(regions).into();
        });
        let batch = super::super::GraphBatch {
            nodes: vec![act],
            edges: Vec::new(),
        };
        let mut graph = graph_of(&batch).unwrap();
        assert_eq!(graph.regions_of(0).len(), depth);
        let [w, h] = [graph.sizes()[0], graph.sizes()[1]].map(f64::from);
        // Each band of 24 at the start of a named region stacks along both axes.
        assert!(w >= 12.0 * depth as f64 && h >= 12.0 * depth as f64);
        let at = comb_engine::geometry::Rect::new(0.0, 0.0, w, h);
        graph.set_sizing(0, None, true).unwrap();
        graph
            .resize(
                0,
                comb_engine::graph::Handle::BottomRight,
                &at,
                [50.0, 50.0],
            )
            .unwrap();
        drop(graph);
    }

    /// The engine with the activity `act` of `partitions` added, not marked a container, 300 wide.
    fn engine_with_activity() -> (crate::Engine, u32) {
        let mut engine = crate::Engine::new();
        let (divide, regions) = partitions();
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.width = 300.0.into();
            n.divide = divide.into();
            n.regions = Some(regions).into();
        });
        let slot = engine.add(&act, (None, None, None)).unwrap();
        (engine, slot)
    }

    /// A patch of `updateNode` of `fields`.
    fn patch(fields: Vec<(&str, super::super::PatchValue)>) -> super::super::NodePatch {
        super::super::NodePatch(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
    }

    #[test]
    fn a_node_is_refused_in_a_divided_region_by_a_load_and_by_add_node() {
        // Verifies: ARCH-regions-are-container-slots
        // `p2`, slot 3 of the load, holds `p2a` and `p2b`.
        let in_divided = activity_columns().nested(&[None, Some(3)], &[false, false]);
        assert!(matches!(
            load_columns(&in_divided),
            Err(GraphDataProblem::InvalidContainer { node, expected, .. })
                if node == "x" && expected == super::super::problem::AN_UNDIVIDED
        ));
        // Added, `p2` is slot 2.
        let (mut engine, _) = engine_with_activity();
        let x = added(0.0, 0.0, |n| n.id = "x".to_owned().into());
        assert!(matches!(
            engine.add(&x, (Some(2), None, None)),
            Err(GraphDataProblem::InvalidContainer { .. })
        ));
        assert!(engine.add(&x, (Some(3), None, None)).is_ok());
    }

    #[test]
    fn an_update_into_no_regions_leaves_the_node_undivided_no_container_and_as_wide_as_its_data() {
        // Verifies: ARCH-regions-are-container-slots, API-edits-report-companion-moves
        use super::super::PatchValue;
        for fields in [
            vec![("regions", PatchValue::Regions(Some(Vec::new()).into()))],
            vec![("divide", PatchValue::Divide(Some(Divide::Down).into()))],
        ] {
            let (mut engine, slot) = engine_with_activity();
            assert_eq!(engine.graph.sizes()[0], 350.0);
            engine
                .update_with(slot, "act", &patch(fields), &[])
                .unwrap();
            assert!(engine.graph.regions_of(slot).is_empty());
            assert!(!engine.graph.holds_regions(slot));
            assert!(!engine.graph.is_container(slot));
            assert_eq!(engine.graph.sizes()[0], 300.0);
        }
    }

    #[test]
    fn no_regions_leave_the_node_undivided_by_a_load_by_add_node_and_by_update_node() {
        // Verifies: ARCH-regions-are-container-slots, API-bridge-counts-index-builds
        use super::super::PatchValue;
        // A division across into no regions, 300 wide, not marked a container.
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.width = 300.0.into();
            n.divide = Some(Divide::Across).into();
            n.regions = Some(Vec::new()).into();
        });
        let undivided = |graph: &Graph, slot: u32| {
            assert!(graph.regions_of(slot).is_empty());
            assert_eq!(graph.divided(slot), None);
            assert!(!graph.is_container(slot));
            assert_eq!(graph.sizes()[slot as usize * 2], 300.0);
        };
        let loaded = load_columns(&OwnedColumns::of([Some(&act)])).unwrap();
        undivided(&loaded, 0);
        let mut engine = crate::Engine::new();
        let slot = engine.add(&act, (None, None, None)).unwrap();
        undivided(&engine.graph, slot);
        let (mut engine, slot) = engine_with_activity();
        let fields = vec![
            ("divide", PatchValue::Divide(Some(Divide::Across).into())),
            ("regions", PatchValue::Regions(Some(Vec::new()).into())),
        ];
        engine
            .update_with(slot, "act", &patch(fields), &[])
            .unwrap();
        undivided(&engine.graph, slot);
    }

    #[test]
    fn an_update_lays_the_regions_out_from_the_data_width_as_a_load_of_the_merged_data_does() {
        // Verifies: ARCH-regions-are-container-slots
        use super::super::PatchValue;
        let (mut engine, slot) = engine_with_activity();
        let fewer = vec![
            region("p1", 100.0, None, None, None),
            region("p3", 50.0, None, None, None),
        ];
        let fields = vec![("regions", PatchValue::Regions(Some(fewer).into()))];
        engine
            .update_with(slot, "act", &patch(fields), &[])
            .unwrap();
        // 300 wide again as its data gives, not 350 as it grew to: the last region the rest.
        assert_eq!(engine.graph.sizes()[0], 300.0);
        let last = *engine.graph.regions_of(slot).last().unwrap();
        assert_eq!(engine.graph.sizes()[last as usize * 2], 200.0);
    }

    #[test]
    fn region_names_count_against_the_budget_of_content_in_a_load_add_node_and_update_node() {
        // Verifies: ARCH-regions-are-container-slots, API-bridge-counts-index-builds
        use super::super::{PatchValue, TEST_BUDGET};
        // The titles of `act` and `x` hold 2 code units, the names of the regions 16.
        TEST_BUDGET.set(Some(16));
        let past = |error: Result<_, GraphDataProblem>| matches!(error, Err(GraphDataProblem::ContentBudgetExceeded { node, .. }) if node == "act");
        assert!(past(load_columns(&activity_columns()).map(drop)));
        let mut engine = crate::Engine::new();
        let (divide, regions) = partitions();
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.divide = divide.into();
            n.regions = Some(regions).into();
        });
        assert!(past(engine.add(&act, (None, None, None)).map(drop)));
        TEST_BUDGET.set(Some(18));
        assert!(load_columns(&activity_columns()).is_ok());
        let slot = engine.add(&act, (None, None, None)).unwrap();
        // A patch whose names hold 18 code units, beside the title's 1, where those it replaces
        // held 16.
        let named = vec![region("q", 10.0, Some("123456789012345678"), None, None)];
        let fields = vec![("regions", PatchValue::Regions(Some(named).into()))];
        assert!(matches!(
            engine.update_with(slot, "act", &patch(fields), &[]),
            Err(crate::CallRefusal::Data(
                GraphDataProblem::ContentBudgetExceeded { .. }
            ))
        ));
        TEST_BUDGET.set(None);
    }

    #[test]
    fn regions_whose_sizes_reach_past_the_world_are_refused_by_a_load_add_node_and_update_node() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        use super::super::PatchValue;
        use comb_engine::geometry::WORLD_LIMIT;
        // Five regions across of 1e38 each, which `f32` holds, whose sum it does not; `x` in the
        // fifth. They grow the node across, past the limit of its width.
        let far = || -> Vec<RegionInput> {
            (1..=5)
                .map(|k| region(&format!("p{k}"), 1e38, None, None, None))
                .collect()
        };
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.divide = Some(Divide::Across).into();
            n.regions = Some(far()).into();
        });
        let beyond = || GraphDataProblem::BeyondWorld {
            list: GraphList::Nodes,
            id: "act".into(),
            field: "width".into(),
            limit: WORLD_LIMIT,
        };
        let x = added(10.0, 40.0, |n| n.id = "x".to_owned().into());
        let columns =
            OwnedColumns::of([Some(&act), Some(&x)]).nested(&[None, Some(6)], &[false, false]);
        assert_eq!(load_columns(&columns).err(), Some(beyond()));
        let mut engine = crate::Engine::new();
        assert_eq!(engine.add(&act, (None, None, None)), Err(beyond()));
        assert_eq!(engine.graph.nodes_in_use(), 0);
        // Patched onto an undivided node, the graph as it was.
        let plain = added(0.0, 0.0, |n| n.id = "act".to_owned().into());
        let slot = engine.add(&plain, (None, None, None)).unwrap();
        let before = engine.graph.sizes().to_vec();
        let fields = vec![
            ("divide", PatchValue::Divide(Some(Divide::Across).into())),
            ("regions", PatchValue::Regions(Some(far()).into())),
        ];
        assert_eq!(
            engine.update_with(slot, "act", &patch(fields), &[]),
            Err(crate::CallRefusal::Data(beyond()))
        );
        assert_eq!(engine.graph.sizes(), before);
        assert!(engine.graph.regions_of(slot).is_empty());
        // Regions that fit the world, at its edge, are taken.
        let near = vec![region("p1", WORLD_LIMIT / 4.0, None, None, None)];
        let fields = vec![
            ("divide", PatchValue::Divide(Some(Divide::Across).into())),
            ("regions", PatchValue::Regions(Some(near).into())),
        ];
        assert!(engine.update_with(slot, "act", &patch(fields), &[]).is_ok());
        assert!(engine.graph.sizes().iter().all(|size| size.is_finite()));
    }

    #[test]
    fn a_division_is_refused_past_the_world_on_the_axis_it_grows_along_and_taken_within_it() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        use comb_engine::geometry::WORLD_LIMIT;
        let mut engine = crate::Engine::new();
        let far: Vec<RegionInput> = (1..=5)
            .map(|k| region(&format!("p{k}"), 1e38, None, None, None))
            .collect();
        // Five such regions down grow the node past the limit of its height.
        let down = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.divide = Some(Divide::Down).into();
            n.regions = Some(far).into();
        });
        let height = GraphDataProblem::BeyondWorld {
            list: GraphList::Nodes,
            id: "act".into(),
            field: "height".into(),
            limit: WORLD_LIMIT,
        };
        assert_eq!(engine.add(&down, (None, None, None)), Err(height));
        // Each region counts along the division and across it at most once: two of a quarter of
        // the limit down, at 0.6 of it across; across into two, each down into four of a fifth.
        let quarter = WORLD_LIMIT / 4.0;
        let fifth = WORLD_LIMIT / 5.0;
        let mut nested = vec![
            region("a", 100.0, Some("A"), Some(Divide::Down), None),
            region("b", 100.0, Some("B"), Some(Divide::Down), None),
        ];
        for of in [0, 1] {
            for k in 0..4 {
                nested.push(region(&format!("{of}{k}"), fifth, None, None, Some(of)));
            }
        }
        for (x, divide, regions) in [
            (
                WORLD_LIMIT * 0.6,
                Divide::Down,
                vec![
                    region("p", quarter, None, None, None),
                    region("q", quarter, None, None, None),
                ],
            ),
            (0.0, Divide::Across, nested),
        ] {
            let fits = added(x, 0.0, |n| {
                n.id = "fits".to_owned().into();
                n.divide = Some(divide).into();
                n.regions = Some(regions).into();
            });
            let mut engine = crate::Engine::new();
            assert!(engine.add(&fits, (None, None, None)).is_ok(), "{x}");
            assert!(engine.graph.sizes().iter().all(|size| size.is_finite()));
        }
    }

    /// The far side of each node of `graph` lies within the world's limit, as the engine keeps it.
    fn all_within(graph: &Graph) -> bool {
        use comb_engine::geometry::WORLD_LIMIT;
        (0..graph.positions().len() / 2).all(|i| {
            let at = &graph.positions()[i * 2..];
            let size = &graph.sizes()[i * 2..];
            (0..2).all(|k| f64::from(size[k]) <= WORLD_LIMIT - f64::from(at[k]))
        })
    }

    #[test]
    fn a_load_whose_node_in_a_region_lies_past_the_world_once_laid_out_is_refused() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        use comb_engine::geometry::WORLD_LIMIT;
        // `act` across into `count` regions of `size`; in the last, `in` at (-0.99, -0.99) of the
        // limit relative to it, across into two of 0.98 of it. Checked while the regions lie at
        // `act`'s origin, `in` lies within; once they are laid out, its far side lies past it.
        let columns = |count: u32, size: f64| {
            let act = added(0.0, 0.0, |n| {
                n.id = "act".to_owned().into();
                n.divide = Some(Divide::Across).into();
                n.regions = Some(
                    (1..=count)
                        .map(|k| region(&format!("p{k}"), size, None, None, None))
                        .collect(),
                )
                .into();
            });
            let inner = added(-0.99 * WORLD_LIMIT, -0.99 * WORLD_LIMIT, |n| {
                n.id = "in".to_owned().into();
                n.divide = Some(Divide::Across).into();
                n.regions = Some(vec![
                    region("q1", 0.98 * WORLD_LIMIT, None, None, None),
                    region("q2", 0.98 * WORLD_LIMIT, None, None, None),
                ])
                .into();
            });
            // `in` lies in the last region, in the slot after the two nodes and the others.
            OwnedColumns::of([Some(&act), Some(&inner)])
                .nested(&[None, Some(count + 1)], &[false, false])
        };
        // The probe of the backlog: five regions of a fifth of the limit, the fifth at 0.8 of it,
        // `in`'s far side at about 1.77 of it; the fifth's own far side rounds past the limit in
        // `f32` already, which refuses it first.
        let probe = load_columns(&columns(5, WORLD_LIMIT / 5.0)).err();
        assert!(
            matches!(probe, Some(GraphDataProblem::BeyondWorld { .. })),
            "{probe:?}"
        );
        // Four of a quarter, which `f32` holds exactly: `in`'s far side at about 1.72 of the limit.
        assert_eq!(
            load_columns(&columns(4, WORLD_LIMIT / 4.0)).err(),
            Some(GraphDataProblem::BeyondWorld {
                list: GraphList::Nodes,
                id: "in".into(),
                field: "width".into(),
                limit: WORLD_LIMIT,
            })
        );
        // Regions of 30 put the last at 120 and `in`'s far side within; the load is taken, every
        // node within the limit.
        let graph = load_columns(&columns(5, 30.0)).unwrap();
        assert!(all_within(&graph));
    }

    #[test]
    fn a_load_whose_node_in_a_region_would_be_cut_at_the_world_s_limit_is_refused() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        use comb_engine::geometry::WORLD_LIMIT;
        // `act` across into four regions of a quarter of the limit; in the fourth, at its corner,
        // `in` half the limit wide. Laid out, the fourth lies at 0.75 of the limit and `in`'s far
        // side at 1.25 of it: refused, never cut to the limit (the human's decision of
        // 2026-11-28).
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.divide = Some(Divide::Across).into();
            n.regions = Some(
                (1..=4)
                    .map(|k| region(&format!("p{k}"), WORLD_LIMIT / 4.0, None, None, None))
                    .collect(),
            )
            .into();
        });
        let inner = added(0.0, 0.0, |n| {
            n.id = "in".to_owned().into();
            n.width = (WORLD_LIMIT / 2.0).into();
        });
        let columns =
            OwnedColumns::of([Some(&act), Some(&inner)]).nested(&[None, Some(5)], &[false, false]);
        assert_eq!(
            load_columns(&columns).err(),
            Some(GraphDataProblem::BeyondWorld {
                list: GraphList::Nodes,
                id: "in".into(),
                field: "width".into(),
                limit: WORLD_LIMIT,
            })
        );
    }

    #[test]
    fn a_division_whose_region_rounds_past_the_world_is_refused_by_a_load_add_node_and_update_node()
    {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        use super::super::PatchValue;
        use comb_engine::geometry::WORLD_LIMIT;
        // A node whose far side lies within the limit, across into a first region and a last that
        // takes the rest: the last region's left rounds down in `f32` and its width up, so that its
        // far side lies 2^96 past the limit (the human's decision of 2026-11-28).
        let [x, width, first] = [
            -1.234_933_488_974_289e36,
            2.564_161_484_759_204_8e36,
            1.097_840_186_264_984_6e35,
        ];
        assert!(width <= WORLD_LIMIT - x);
        let regions = || {
            vec![
                region("p1", first, None, None, None),
                region("p2", 8.0, None, None, None),
            ]
        };
        let act = added(x, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.width = width.into();
            n.divide = Some(Divide::Across).into();
            n.regions = Some(regions()).into();
        });
        let beyond = |id: &str| GraphDataProblem::BeyondWorld {
            list: GraphList::Nodes,
            id: id.into(),
            field: "width".into(),
            limit: WORLD_LIMIT,
        };
        assert_eq!(
            load_columns(&OwnedColumns::of([Some(&act)])).err(),
            Some(beyond("p2"))
        );
        let mut engine = crate::Engine::new();
        assert_eq!(engine.add(&act, (None, None, None)), Err(beyond("act")));
        assert_eq!(engine.graph.nodes_in_use(), 0);
        let plain = added(x, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.width = width.into();
        });
        let slot = engine.add(&plain, (None, None, None)).unwrap();
        let before = (
            engine.graph.positions().to_vec(),
            engine.graph.sizes().to_vec(),
        );
        let fields = vec![
            ("divide", PatchValue::Divide(Some(Divide::Across).into())),
            ("regions", PatchValue::Regions(Some(regions()).into())),
        ];
        assert_eq!(
            engine.update_with(slot, "act", &patch(fields), &[]),
            Err(crate::CallRefusal::Data(beyond("act")))
        );
        assert_eq!(
            (
                engine.graph.positions().to_vec(),
                engine.graph.sizes().to_vec()
            ),
            before
        );
    }

    /// Whether each region of the node in `slot` of `graph` is 0 or more wide and high and lies in
    /// the box of what it divides, the node's or its region's, its far sides as the engine keeps
    /// them, in `f32`.
    fn regions_within(graph: &Graph, slot: u32) -> bool {
        let boxed = |s: u32| {
            let (at, size) = (
                &graph.positions()[s as usize * 2..],
                &graph.sizes()[s as usize * 2..],
            );
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a far side as the engine keeps it, in f32"
            )]
            let far = |k: usize| (f64::from(at[k]) + f64::from(size[k])) as f32;
            ([at[0], at[1]], [size[0], size[1]], [far(0), far(1)])
        };
        graph.regions_of(slot).into_iter().all(|region| {
            let (at, size, far) = boxed(region);
            let (outer_at, _, outer_far) = boxed(graph.container(region));
            (0..2).all(|k| size[k] >= 0.0 && at[k] >= outer_at[k] && far[k] <= outer_far[k])
        })
    }

    #[test]
    fn a_region_whose_low_side_rounds_past_the_node_s_far_side_is_laid_out_no_less_than_0_wide() {
        // Verifies: ARCH-regions-are-container-slots, ARCH-one-workspace-per-example
        use super::super::PatchValue;
        use comb_engine::geometry::WORLD_LIMIT;
        // A node 0.1 of the limit wide at half of it, across into a region of 0.1 of the limit and
        // one of 10: the second's low side lies 0.1 of the limit right of the node's, its high side
        // 10 past that, and in `f32` both round past the node's far side. Laid out from those
        // rounded sides, the second region is 0 or more wide (the human's decision of 2026-11-29).
        let regions = || {
            vec![
                region("p1", 0.1 * WORLD_LIMIT, None, None, None),
                region("p2", 10.0, None, None, None),
            ]
        };
        let node = |divided: bool| {
            added(0.5 * WORLD_LIMIT, 0.0, |n| {
                n.id = "act".to_owned().into();
                n.width = (0.1 * WORLD_LIMIT).into();
                if divided {
                    n.divide = Some(Divide::Across).into();
                    n.regions = Some(regions()).into();
                }
            })
        };
        let graph = load_columns(&OwnedColumns::of([Some(&node(true))])).unwrap();
        assert_eq!(graph.regions_of(0).len(), 2);
        assert!(regions_within(&graph, 0), "loaded {:?}", graph.sizes());
        let mut engine = crate::Engine::new();
        let slot = engine.add(&node(true), (None, None, None)).unwrap();
        assert!(
            regions_within(&engine.graph, slot),
            "added {:?}",
            engine.graph.sizes()
        );
        let mut engine = crate::Engine::new();
        let slot = engine.add(&node(false), (None, None, None)).unwrap();
        let fields = vec![
            ("divide", PatchValue::Divide(Some(Divide::Across).into())),
            ("regions", PatchValue::Regions(Some(regions()).into())),
        ];
        engine
            .update_with(slot, "act", &patch(fields), &[])
            .unwrap();
        assert_eq!(engine.graph.regions_of(slot).len(), 2);
        assert!(
            regions_within(&engine.graph, slot),
            "updated {:?}",
            engine.graph.sizes()
        );
    }

    #[test]
    fn an_update_whose_kept_region_moves_its_content_past_the_world_is_refused() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        use super::super::PatchValue;
        use comb_engine::geometry::WORLD_LIMIT;
        let mut engine = crate::Engine::new();
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.divide = Some(Divide::Across).into();
            n.regions = Some(vec![
                region("p1", 100.0, None, None, None),
                region("p2", 100.0, None, None, None),
            ])
            .into();
        });
        let slot = engine.add(&act, (None, None, None)).unwrap();
        let p2 = engine.graph.regions_of(slot)[1];
        let x = added(0.9 * WORLD_LIMIT, 0.0, |n| n.id = "x".to_owned().into());
        engine.add(&x, (Some(p2), None, None)).unwrap();
        assert!(all_within(&engine.graph));
        let before = (
            engine.graph.positions().to_vec(),
            engine.graph.sizes().to_vec(),
        );
        // A first region of half the limit moves `p2`, which the patch keeps, and `x` in it, to
        // about 1.4 of the limit: refused, naming the node patched and the axis passed.
        let patched = |first: f64| {
            let regions = vec![
                region("q", first, None, None, None),
                region("p2", 100.0, None, None, None),
            ];
            patch(vec![("regions", PatchValue::Regions(Some(regions).into()))])
        };
        assert_eq!(
            engine.update_with(slot, "act", &patched(WORLD_LIMIT / 2.0), &[u32::MAX, p2]),
            Err(crate::CallRefusal::Data(GraphDataProblem::BeyondWorld {
                list: GraphList::Nodes,
                id: "act".into(),
                field: "width".into(),
                limit: WORLD_LIMIT,
            }))
        );
        assert_eq!(
            (
                engine.graph.positions().to_vec(),
                engine.graph.sizes().to_vec()
            ),
            before
        );
        assert_eq!(engine.graph.regions_of(slot), [1, 2]);
        // A first region of a twentieth of it moves `x` within the limit, which is taken.
        assert!(
            engine
                .update_with(slot, "act", &patched(WORLD_LIMIT / 20.0), &[u32::MAX, p2])
                .is_ok()
        );
        assert!(all_within(&engine.graph));
    }

    #[test]
    fn a_division_whose_need_rounds_past_the_world_as_the_engine_keeps_it_is_refused() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        use comb_engine::geometry::WORLD_LIMIT;
        // At y = 2^70, down into 2^120 - 2^96 and 2^95 + 2^90: their sum lies below the limit
        // less 2^70 in f64, but the nearest f32, which the engine keeps, lies past it.
        let [two_70, two_90, two_95, two_96, two_120] =
            [70, 90, 95, 96, 120].map(|e| 2_f64.powi(e));
        let act = added(0.0, two_70, |n| {
            n.id = "act".to_owned().into();
            n.divide = Some(Divide::Down).into();
            n.regions = Some(vec![
                region("p", two_120 - two_96, None, None, None),
                region("q", two_95 + two_90, None, None, None),
            ])
            .into();
        });
        let mut engine = crate::Engine::new();
        assert_eq!(
            engine.add(&act, (None, None, None)),
            Err(GraphDataProblem::BeyondWorld {
                list: GraphList::Nodes,
                id: "act".into(),
                field: "height".into(),
                limit: WORLD_LIMIT,
            })
        );
    }

    #[test]
    fn an_update_of_a_region_slot_is_refused_and_changes_nothing() {
        // Verifies: ARCH-regions-are-container-slots, API-edits-report-companion-moves
        use super::super::PatchValue;
        let (mut engine, slot) = engine_with_activity();
        let region = engine.graph.regions_of(slot)[0];
        let sizes = engine.graph.sizes().to_vec();
        let fields = vec![("height", PatchValue::Height(Field(Some(90.0))))];
        assert!(matches!(
            engine.update_with(region, "p1", &patch(fields), &[]),
            Err(crate::CallRefusal::Data(GraphDataProblem::Malformed { .. }))
        ));
        assert_eq!(engine.graph.sizes(), sizes);
    }

    #[test]
    fn regions_count_against_the_limit_of_nodes_of_a_load() {
        // Verifies: ARCH-regions-are-container-slots, API-bridge-counts-index-builds
        // Two nodes and as many regions as a load holds nodes, refused before they are read.
        let mut columns = activity_columns();
        columns.regions.of = vec![0; super::super::MAX_ITEMS as usize - 1];
        assert!(matches!(
            load_columns(&columns),
            Err(GraphDataProblem::TooMany { list, .. }) if list == "nodes"
        ));
    }

    #[test]
    fn move_line_refuses_a_free_slot_and_a_region_or_node_with_no_line_after_it() {
        // Verifies: ARCH-regions-are-container-slots
        use crate::LineRefusal;
        let (mut engine, slot) = engine_with_activity();
        let regions = engine.graph.regions_of(slot);
        // Free, past every slot.
        assert_eq!(
            engine.move_line(99, 0.0),
            Err(LineRefusal::NoNode { slot: 99 })
        );
        // The last partition, and the activity itself, have no line after them.
        let last = *regions.last().unwrap();
        assert_eq!(
            engine.move_line(last, 0.0),
            Err(LineRefusal::NoLine { slot: last })
        );
        assert_eq!(
            engine.move_line(slot, 0.0),
            Err(LineRefusal::NoLine { slot })
        );
        // The first partition's line moves.
        assert!(engine.move_line(regions[0], 120.0).is_ok());
    }
}
