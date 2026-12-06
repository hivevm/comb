//! Border nodes in graph data (ARCH-border-nodes-and-companions): the checks of a node with
//! `attachedTo`, `side`, and `offset`, of a load and of `addNode`, beside the rule of its
//! attachment in `checks`, and their attachment in the engine once the graph holds the node they
//! ride.

use comb_engine::graph::{CANVAS, Graph};

use super::GraphDataProblem;
use super::checks::{Naming, invalid_attachment, within_world};
use super::item::Border;
use super::problem::malformed;

/// Checks the border node `id` of place `border`, which the rule of its attachment passed, by its
/// offset: one that is not finite is refused as `nonFiniteCoordinate`.
pub(super) fn check_border(id: &str, border: &Border) -> Result<(), GraphDataProblem> {
    if !border.offset.is_finite() {
        return Err(GraphDataProblem::NonFiniteCoordinate {
            node: id.to_owned(),
        });
    }
    Ok(())
}

/// Checks what the border node `node` in `slot` is attached to: `on`, the slot of a node, or
/// none where `attached_to`, the identifier its data names, names no node; `is_border` says
/// whether a slot holds a border node. One naming no node is refused as `missingNode`, one
/// attached to itself or to a border node as `invalidAttachment`.
pub(super) fn check_target(
    node: &str,
    slot: u32,
    on: Option<u32>,
    attached_to: &str,
    is_border: impl Fn(u32) -> bool,
) -> Result<u32, GraphDataProblem> {
    let Some(on) = on else {
        return Err(GraphDataProblem::MissingNode {
            edge: None,
            border_node: Some(node.to_owned()),
            node: attached_to.to_owned(),
        });
    };
    if on == slot || is_border(on) {
        return Err(invalid_attachment(node, "attachedTo"));
    }
    Ok(on)
}

/// Attaches the node in `slot` at its place `border` to the node in `on`, which the checks above
/// passed, and returns the offset the engine held within the side's length.
pub(super) fn attached(
    graph: &mut Graph,
    slot: u32,
    on: u32,
    border: &Border,
) -> Result<f64, GraphDataProblem> {
    graph
        .attach(slot, on, border.side, border.offset)
        .map_err(|_| malformed("a border node rides a node the checks did not pass"))
}

/// Makes the border node `id` in `slot` ride the node in `leader`, `CANVAS` where its `rides`
/// names no node, as a companion (ARCH-border-nodes-and-companions, *Companion*). A leader the
/// engine refuses, of no node, no border node, another node or side, or one that rides itself, is
/// refused as `invalidAttachment` by `rides`.
pub(super) fn rode(
    graph: &mut Graph,
    id: &str,
    slot: u32,
    leader: u32,
) -> Result<(), GraphDataProblem> {
    if leader == CANVAS {
        return Err(invalid_attachment(id, "rides"));
    }
    graph
        .ride_with(slot, leader)
        .map_err(|_| invalid_attachment(id, "rides"))
}

/// Refuses as `beyondWorld`, naming the node `id` and the axis passed, a border node of `size`
/// whose box on the node in `on` at the place `border` lies past the world's limit: the box the
/// engine computes, uncut, before it attaches or places the border node, which it would cut at
/// the limit (`Graph::border_laid`, ARCH-border-nodes-and-companions; `within_world`,
/// ARCH-one-workspace-per-example, *World*; the human's decision of 2026-11-28). A load, `addNode`,
/// and `updateNode` ask it before a border node rides.
pub(super) fn border_within(
    graph: &Graph,
    id: &str,
    (on, border): (u32, &Border),
    size: [f32; 2],
) -> Result<(), GraphDataProblem> {
    let (at, size) = graph.border_laid(on, (border.side, border.offset), size);
    within_world(id, at, size, Naming::Axis)
}

/// The slot `attached` names for a load of `count` nodes: none for `CANVAS`, which names no node;
/// a slot past the nodes, which the snapshot never hands over, is malformed.
pub(super) fn target_of(attached: u32, count: usize) -> Result<Option<u32>, GraphDataProblem> {
    if attached == CANVAS {
        return Ok(None);
    }
    if attached as usize >= count {
        return Err(malformed("a border node rides a slot past the nodes"));
    }
    Ok(Some(attached))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{add, batch, load_columns};
    use super::super::{
        Divide, Field, GraphList, NodeInput, NodePatch, OwnedColumns, OwnedEdgeColumns, PatchValue,
        RegionInput, Side, add_node_to, graph_of,
        problem::{A_BORDER_SIDE, A_NUMBER},
    };
    use super::*;
    use comb_engine::content::Fonts;

    /// A node `n` as a border node of `on` on `side` at `offset`, of no position, 10 wide.
    fn pin(id: &str, on: &str, side: Side, offset: f64) -> NodeInput {
        let mut node = batch(&[(id, 0.0, 0.0)], &[]).nodes.remove(0);
        node.x = Field::absent();
        node.y = Field::absent();
        node.width = 10.0.into();
        node.attached_to = Some(on.to_owned()).into();
        node.side = Some(side).into();
        node.offset = Some(offset).into();
        node
    }

    /// The load of the action `a`, at (100, 50), 100 wide, and of `nodes` after it.
    fn load(nodes: &[NodeInput]) -> Result<Graph, GraphDataProblem> {
        let a = batch(&[("a", 100.0, 50.0)], &[]).nodes.remove(0);
        let columns = OwnedColumns::of(std::iter::once(Some(&a)).chain(nodes.iter().map(Some)));
        load_columns(&columns)
    }

    fn invalid(field: &str) -> Result<(), GraphDataProblem> {
        Err(GraphDataProblem::InvalidAttachment {
            node: "p".into(),
            field: field.into(),
        })
    }

    #[test]
    fn a_loaded_border_node_rides_its_node_at_its_offset_held_within_its_side() {
        // Verifies: ARCH-border-nodes-and-companions, API-bridge-counts-index-builds
        let graph = load(&[pin("p", "a", Side::Right, 1e9)]).unwrap();
        let place = graph.place_of(1).unwrap();
        let height = f64::from(graph.sizes()[1]);
        assert_eq!((place.on, place.offset), (0, height));
        // Centred on the right side's far end.
        let at = &graph.positions()[2..4];
        let size = graph.sizes()[3];
        assert_eq!(at[0], 200.0 - 5.0);
        assert_eq!(f64::from(at[1] + size / 2.0), 50.0 + height);
        // As `addNode` adds one.
        let mut graph = graph_of(&batch(&[("a", 100.0, 50.0)], &[])).unwrap();
        let node = pin("p", "a", Side::Top, -4.0);
        let slot = add_node_to(
            &mut graph,
            &node,
            (None, Some(0), None),
            &Fonts::default(),
            0,
        )
        .unwrap()
        .slot;
        assert_eq!(graph.place_of(slot).unwrap().offset, 0.0);
        let size = graph.sizes()[slot as usize * 2 + 1];
        assert_eq!(graph.positions()[2], 95.0);
        assert_eq!(graph.positions()[3] + size / 2.0, 50.0);
    }

    #[test]
    fn a_companion_loaded_through_the_columns_rides_its_leader_and_goes_with_its_slide() {
        // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
        let a = || batch(&[("a", 0.0, 0.0)], &[]).nodes.remove(0);
        let companion = |rides: Option<&str>| NodeInput {
            rides: rides.map(str::to_owned).into(),
            ..pin("n", "a", Side::Top, 70.0)
        };
        let columns = |rides: Option<&str>| {
            let nodes = [a(), pin("p", "a", Side::Top, 40.0), companion(rides)];
            OwnedColumns::of(nodes.iter().map(Some))
        };
        let graph = load_columns(&columns(Some("p"))).unwrap();
        assert_eq!(graph.companions(1), [2]);
        // A load without `rides` makes no companion.
        let graph = load_columns(&columns(None)).unwrap();
        assert!(graph.companions(1).is_empty());
        // The slide of `loadGraph`'s engine takes the companion along and names it.
        let mut engine = crate::Engine::new();
        super::super::tests::load_into(&mut engine, &columns(Some("p")), &OwnedEdgeColumns::of([]))
            .unwrap();
        let place = engine.border_place(1).unwrap();
        assert_eq!(place.companions, [2]);
        let slid = engine.slid(1, 50.0, -5.0, &[30.0]).unwrap();
        assert_eq!((slid.offset, slid.moved), (50.0, vec![2]));
        assert_eq!(engine.border_place(2).unwrap().offset, 80.0);
        // A `rides` that names no node, or a node that is no border node, is refused by it.
        let refused = |rides| load_columns(&columns(Some(rides))).err();
        let by_rides = Some(GraphDataProblem::InvalidAttachment {
            node: "n".into(),
            field: "rides".into(),
        });
        assert_eq!(refused("z"), by_rides);
        assert_eq!(refused("a"), by_rides);
    }

    #[test]
    fn a_companion_that_rides_wrongly_is_refused_by_a_load_and_by_add_node_by_rides() {
        // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, Q-7
        let node = |id: &str, x| batch(&[(id, x, 0.0)], &[]).nodes.remove(0);
        // Node `a` with pin `p` on top, `q` on its left, `r` riding `p`; node `b` with pin `s`.
        let r = NodeInput {
            rides: Some("p".to_owned()).into(),
            ..pin("r", "a", Side::Top, 10.0)
        };
        let graph = [
            node("a", 0.0),
            pin("p", "a", Side::Top, 40.0),
            pin("q", "a", Side::Left, 40.0),
            r,
            node("b", 400.0),
            pin("s", "b", Side::Top, 40.0),
        ];
        let companion = |rides: &str| NodeInput {
            rides: Some(rides.to_owned()).into(),
            ..pin("n", "a", Side::Top, 70.0)
        };
        let by_rides = Err(GraphDataProblem::InvalidAttachment {
            node: "n".into(),
            field: "rides".into(),
        });
        // No node, no border node, a border node of another node, one that rides, another side.
        for rides in ["z", "a", "s", "r", "q"] {
            let wrong = companion(rides);
            let nodes = graph.iter().chain([&wrong]).map(Some);
            assert_eq!(load_columns(&OwnedColumns::of(nodes)).map(drop), by_rides);
            let mut loaded = load_columns(&OwnedColumns::of(graph.iter().map(Some))).unwrap();
            let slot = ["a", "p", "q", "r", "b", "s"]
                .iter()
                .position(|&id| id == rides)
                .map_or(u32::MAX, |k| k as u32);
            let nest = (None, Some(0), Some(slot));
            let added = add_node_to(&mut loaded, &wrong, nest, &Fonts::default(), 0);
            assert_eq!(added.map(drop), by_rides);
            assert_eq!((loaded.nodes_in_use(), loaded.companions(1)), (6, &[3][..]));
        }
        // A node that is no border node rides none.
        let plain = NodeInput {
            rides: Some("p".to_owned()).into(),
            ..node("n", 800.0)
        };
        let nodes = graph.iter().chain([&plain]).map(Some);
        assert_eq!(load_columns(&OwnedColumns::of(nodes)).map(drop), by_rides);
        let mut loaded = load_columns(&OwnedColumns::of(graph.iter().map(Some))).unwrap();
        let added = add_node_to(
            &mut loaded,
            &plain,
            (None, None, Some(1)),
            &Fonts::default(),
            0,
        );
        assert_eq!(added.map(drop), by_rides);
        // Its leader right, `addNode` makes it ride.
        let slot = add_node_to(
            &mut loaded,
            &companion("p"),
            (None, Some(0), Some(1)),
            &Fonts::default(),
            0,
        )
        .unwrap()
        .slot;
        assert_eq!(loaded.companions(1), [3, slot]);
        // A `rides` of the wrong type is refused by its field, as a load refuses it.
        let typed = NodeInput {
            rides: super::super::field::Field(None),
            ..pin("t", "a", Side::Top, 90.0)
        };
        let nest = (None, Some(0), None);
        let added = add_node_to(&mut loaded, &typed, nest, &Fonts::default(), 0);
        assert!(matches!(
            added.map(drop),
            Err(GraphDataProblem::InvalidField { ref field, .. }) if field == "rides"
        ));
        assert_eq!(loaded.nodes_in_use(), 7);
    }

    #[test]
    fn update_node_takes_a_leader_s_companion_along_and_keeps_a_companion_on_its_side() {
        // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
        let a = batch(&[("a", 0.0, 0.0)], &[]).nodes.remove(0);
        let n = NodeInput {
            rides: Some("p".to_owned()).into(),
            ..pin("n", "a", Side::Top, 70.0)
        };
        let nodes = [a, pin("p", "a", Side::Top, 40.0), n];
        let mut engine = crate::Engine::new();
        let columns = OwnedColumns::of(nodes.iter().map(Some));
        super::super::tests::load_into(&mut engine, &columns, &OwnedEdgeColumns::of([])).unwrap();
        let patch = |fields: Vec<(&str, PatchValue)>| {
            NodePatch(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
        };
        let left = patch(vec![("side", PatchValue::Side(Side::Left.into()))]);
        engine.update(1, "p", &left).unwrap();
        let place = |engine: &crate::Engine, slot| engine.graph.place_of(slot).unwrap();
        let side = comb_engine::geometry::Side::Left;
        assert_eq!(
            (place(&engine, 2).side, place(&engine, 2).offset),
            (side, 64.0)
        );
        // A companion given another side is refused by its side, and stays.
        let top = patch(vec![("side", PatchValue::Side(Side::Top.into()))]);
        let by_side = GraphDataProblem::InvalidAttachment {
            node: "n".into(),
            field: "side".into(),
        };
        assert_eq!(
            engine.update(2, "n", &top),
            Err(crate::CallRefusal::Data(by_side))
        );
        assert_eq!(place(&engine, 2).side, side);
        // Its offset alone it may take; a patch that sets `rides` is refused as unknown.
        let offset = patch(vec![("offset", PatchValue::Offset(10.0.into()))]);
        engine.update(2, "n", &offset).unwrap();
        assert_eq!(
            (place(&engine, 2).offset, place(&engine, 1).offset),
            (10.0, 40.0)
        );
        let rides = patch(vec![("rides", PatchValue::Other)]);
        let unknown = GraphDataProblem::UnknownPatchField {
            node: "n".into(),
            field: "rides".into(),
        };
        assert_eq!(
            engine.update(2, "n", &rides),
            Err(crate::CallRefusal::Data(unknown))
        );
        assert_eq!(engine.graph.companions(1), [2]);
    }

    #[test]
    fn a_border_node_past_the_world_where_it_rides_is_refused_by_a_load_add_node_and_update_node() {
        // Verifies: ARCH-border-nodes-and-companions, ARCH-one-workspace-per-example
        use comb_engine::geometry::WORLD_LIMIT;
        // `a`, its right side on the limit; `p`, 2^99 wide, centred on that side, half of it past
        // the limit: refused, never cut (the human's decision of 2026-11-28).
        let edge = 2_f64.powi(100);
        let a = batch(&[("a", WORLD_LIMIT - edge, 0.0)], &[])
            .nodes
            .remove(0);
        let a = NodeInput {
            width: edge.into(),
            ..a
        };
        let wide = |side: Side| NodeInput {
            width: (edge / 2.0).into(),
            ..pin("p", "a", side, 0.5)
        };
        let beyond = || GraphDataProblem::BeyondWorld {
            list: GraphList::Nodes,
            id: "p".into(),
            field: "width".into(),
            limit: WORLD_LIMIT,
        };
        let columns = OwnedColumns::of([Some(&a), Some(&wide(Side::Right))]);
        assert_eq!(load_columns(&columns).err(), Some(beyond()));
        let mut graph = load_columns(&OwnedColumns::of([Some(&a)])).unwrap();
        assert_eq!(
            add_node_to(
                &mut graph,
                &wide(Side::Right),
                (None, Some(0), None),
                &Fonts::default(),
                0
            )
            .err(),
            Some(beyond())
        );
        assert_eq!(graph.nodes_in_use(), 1);
        // On the left side it lies within; moved to the right side, it is refused, and stays.
        let mut engine = crate::Engine::new();
        engine.add(&a, (None, None, None)).unwrap();
        let slot = engine
            .add(&wide(Side::Left), (None, Some(0), None))
            .unwrap();
        let before = engine.graph.positions().to_vec();
        let right = NodePatch(vec![(
            "side".to_owned(),
            PatchValue::Side(Side::Right.into()),
        )]);
        assert_eq!(
            engine.update(slot, "p", &right),
            Err(crate::CallRefusal::Data(beyond()))
        );
        assert_eq!(engine.graph.positions(), before);
        assert_eq!(
            engine.graph.place_of(slot).map(|place| place.side),
            Some(comb_engine::geometry::Side::Left)
        );
    }

    #[test]
    fn an_update_moving_a_leader_carries_its_companion_past_the_world_and_is_refused() {
        // Verifies: ARCH-border-nodes-and-companions, ARCH-one-workspace-per-example
        use comb_engine::geometry::WORLD_LIMIT;
        let [e97, e99, e100] = [97, 99, 100].map(|e| 2_f64.powi(e));
        // `a`, 2^100 wide, its right side 2^97 within the limit; `p`, 10 wide, on its top side,
        // and `c`, 2^99 wide, riding `p`. On the right side `p` lies within the limit and `c`'s
        // right half, 2^98, past it: refused, naming the node patched by the axis, as for a node
        // its edit would move (the human's decisions of 2026-11-28 and 2026-12-06).
        let mut engine = crate::Engine::new();
        let a = NodeInput {
            width: e100.into(),
            ..batch(&[("a", WORLD_LIMIT - e100 - e97, 0.0)], &[])
                .nodes
                .remove(0)
        };
        engine.add(&a, (None, None, None)).unwrap();
        let p = engine
            .add(&pin("p", "a", Side::Top, 0.0), (None, Some(0), None))
            .unwrap();
        let c = NodeInput {
            width: e99.into(),
            rides: Some("p".to_owned()).into(),
            ..pin("c", "a", Side::Top, 0.0)
        };
        engine.add(&c, (None, Some(0), Some(p))).unwrap();
        let before = boxes(&engine);
        let right = NodePatch(vec![(
            "side".to_owned(),
            PatchValue::Side(Side::Right.into()),
        )]);
        let p_beyond = crate::CallRefusal::Data(GraphDataProblem::BeyondWorld {
            list: GraphList::Nodes,
            id: "p".into(),
            field: "width".into(),
            limit: WORLD_LIMIT,
        });
        assert_eq!(engine.update(p, "p", &right), Err(p_beyond));
        assert_eq!(boxes(&engine), before);
        assert_eq!(
            engine.graph.place_of(p).map(|place| place.side),
            Some(comb_engine::geometry::Side::Top)
        );
        // Dragged to the right side, which cuts `c` at the limit, `p` takes a patch of its height,
        // which moves no companion, and is not refused for `c`.
        let right_side = comb_engine::geometry::Point {
            x: WORLD_LIMIT - e97,
            y: 0.0,
        };
        let gaps = [0.0];
        engine.graph.slide_kept(p, right_side, &gaps).unwrap();
        let taller = NodePatch(vec![("height".to_owned(), PatchValue::Height(20.0.into()))]);
        assert_eq!(engine.update(p, "p", &taller), Ok(()));
    }

    /// The refusal as `beyondWorld` of the node `a`, by `field`, as `updateNode` names it.
    fn a_beyond(field: &str) -> crate::CallRefusal {
        crate::CallRefusal::Data(GraphDataProblem::BeyondWorld {
            list: GraphList::Nodes,
            id: "a".into(),
            field: field.into(),
            limit: comb_engine::geometry::WORLD_LIMIT,
        })
    }

    /// The positions and sizes `engine` keeps, to tell a call that changed nothing.
    fn boxes(engine: &crate::Engine) -> (Vec<f32>, Vec<f32>) {
        (
            engine.graph.positions().to_vec(),
            engine.graph.sizes().to_vec(),
        )
    }

    #[test]
    fn a_patch_growing_a_node_carries_its_border_node_past_the_world_and_is_refused() {
        // Verifies: ARCH-border-nodes-and-companions, ARCH-one-workspace-per-example
        use comb_engine::geometry::WORLD_LIMIT;
        let [e97, e98, e99, e100] = [97, 98, 99, 100].map(|e| 2_f64.powi(e));
        // `a`, 2^98 high, its bottom 2^99 + 2^98 within the limit; `p`, a circle 2^99 wide,
        // centred on that bottom. A height of 2^100 - 2^97 puts `a`'s bottom 2^97 within the
        // limit and `p`'s half below it past: refused, naming the node patched (the human's
        // decision of 2026-11-28).
        let mut engine = crate::Engine::new();
        let a = NodeInput {
            height: e98.into(),
            ..batch(&[("a", 0.0, WORLD_LIMIT - e100)], &[])
                .nodes
                .remove(0)
        };
        engine.add(&a, (None, None, None)).unwrap();
        let p = NodeInput {
            width: e99.into(),
            shape: super::super::NodeShape::Circle.into(),
            content: super::super::tests::content(&[]).into(),
            ..pin("p", "a", Side::Bottom, 0.5)
        };
        engine.add(&p, (None, Some(0), None)).unwrap();
        let before = boxes(&engine);
        let taller = NodePatch(vec![(
            "height".to_owned(),
            PatchValue::Height((e100 - e97).into()),
        )]);
        assert_eq!(engine.update(0, "a", &taller), Err(a_beyond("height")));
        assert_eq!(boxes(&engine), before);
    }

    #[test]
    fn regions_moving_a_node_carry_its_border_node_past_the_world_and_are_refused() {
        // Verifies: ARCH-border-nodes-and-companions, ARCH-one-workspace-per-example
        use comb_engine::geometry::WORLD_LIMIT;
        let [e97, e99, e100] = [97, 99, 100].map(|e| 2_f64.powi(e));
        // `act` across into `q1` and `q2`; `x`, 2^100 wide, at `q2`'s corner, `r`, a circle 2^99
        // wide, centred on `x`'s right side. A first region of `L - 2^100 - 2^97` puts `x`'s right
        // side 2^97 within the limit and `r`'s right half past it: refused.
        let mut engine = crate::Engine::new();
        let region = |id: &str, size: f64| RegionInput {
            id: id.to_owned().into(),
            name: None.into(),
            size: size.into(),
            line: super::super::Line::Solid.into(),
            divide: None.into(),
            of: None.into(),
        };
        let act = NodeInput {
            divide: Some(Divide::Across).into(),
            regions: Some(vec![region("q1", 100.0), region("q2", 100.0)]).into(),
            ..batch(&[("a", 0.0, 0.0)], &[]).nodes.remove(0)
        };
        engine.add(&act, (None, None, None)).unwrap();
        let q2 = engine.graph.regions_of(0)[1];
        let x = NodeInput {
            width: e100.into(),
            ..batch(&[("x", 0.0, 0.0)], &[]).nodes.remove(0)
        };
        let x = engine.add(&x, (Some(q2), None, None)).unwrap();
        let r = NodeInput {
            width: e99.into(),
            shape: super::super::NodeShape::Circle.into(),
            content: super::super::tests::content(&[]).into(),
            ..pin("r", "x", Side::Right, 0.5)
        };
        engine.add(&r, (None, Some(x), None)).unwrap();
        let before = boxes(&engine);
        let regions = NodePatch(vec![(
            "regions".to_owned(),
            PatchValue::Regions(
                Some(vec![
                    region("q0", WORLD_LIMIT - e100 - e97),
                    region("q2", 100.0),
                ])
                .into(),
            ),
        )]);
        assert_eq!(
            engine.update_with(0, "a", &regions, &[u32::MAX, q2]),
            Err(a_beyond("width"))
        );
        assert_eq!(boxes(&engine), before);
    }

    #[test]
    fn an_empty_list_of_regions_is_no_regions_of_a_border_node_in_a_load_add_node_and_update_node()
    {
        // Verifies: ARCH-border-nodes-and-companions
        let mut p = pin("p", "a", Side::Top, 0.0);
        p.regions = Some(Vec::new()).into();
        let mut graph = load(&[p]).unwrap();
        let mut q = pin("q", "a", Side::Top, 0.0);
        q.regions = Some(Vec::new()).into();
        let added = add_node_to(&mut graph, &q, (None, Some(0), None), &Fonts::default(), 0);
        assert!(added.is_ok());
        // Through `updateNode`, which refuses a list with a region by its rule of attachment.
        let mut engine = crate::Engine::new();
        let a = batch(&[("a", 100.0, 50.0)], &[]).nodes.remove(0);
        engine.add(&a, (None, None, None)).unwrap();
        let slot = engine
            .add(&pin("p", "a", Side::Top, 0.0), (None, Some(0), None))
            .unwrap();
        let regions = |list: Vec<RegionInput>| {
            NodePatch(vec![
                (
                    "divide".to_owned(),
                    PatchValue::Divide(Some(Divide::Across).into()),
                ),
                ("regions".to_owned(), PatchValue::Regions(Some(list).into())),
            ])
        };
        assert!(engine.update(slot, "p", &regions(Vec::new())).is_ok());
        assert!(engine.graph.regions_of(slot).is_empty());
        let one = RegionInput {
            id: "r".to_owned().into(),
            name: None.into(),
            size: 10.0.into(),
            line: super::super::Line::Solid.into(),
            divide: None.into(),
            of: None.into(),
        };
        assert_eq!(
            engine.update(slot, "p", &regions(vec![one])),
            Err(crate::CallRefusal::Data(invalid("regions").unwrap_err()))
        );
    }

    #[test]
    fn a_border_node_that_cannot_be_one_is_refused_naming_it_and_its_field() {
        // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, Q-7
        type Change = fn(&mut NodeInput);
        let cases: [(Change, Result<(), GraphDataProblem>); 9] = [
            (
                |n| n.attached_to = Some("p".to_owned()).into(),
                invalid("attachedTo"),
            ),
            (
                |n| n.attached_to = Some("q".to_owned()).into(),
                invalid("attachedTo"),
            ),
            (|n| n.resizable = Some(true).into(), invalid("resizable")),
            (
                |n| n.is_container = Some(true).into(),
                invalid("isContainer"),
            ),
            (|n| n.x = 4.0.into(), invalid("x")),
            (|n| n.y = 4.0.into(), invalid("y")),
            (
                |n| n.container = Some("a".to_owned()).into(),
                invalid("container"),
            ),
            (
                |n| n.offset = Some(f64::NAN).into(),
                Err(GraphDataProblem::NonFiniteCoordinate { node: "p".into() }),
            ),
            (
                |n| n.attached_to = Some("z".to_owned()).into(),
                Err(GraphDataProblem::MissingNode {
                    edge: None,
                    border_node: Some("p".into()),
                    node: "z".into(),
                }),
            ),
        ];
        for (change, problem) in cases {
            let mut p = pin("p", "a", Side::Top, 0.0);
            change(&mut p);
            assert_eq!(
                load(&[pin("q", "a", Side::Left, 0.0), p]).map(drop),
                problem
            );
        }
        // A side or an offset left out or of another type, by its field; the outline is no side.
        let field = |field: &str, expected: &str| GraphDataProblem::InvalidField {
            list: GraphList::Nodes,
            index: 1,
            id: Some("p".into()),
            field: field.into(),
            expected: expected.into(),
        };
        let mut p = pin("p", "a", Side::Top, 0.0);
        p.side = Field(None);
        assert_eq!(load(&[p]).map(drop), Err(field("side", A_BORDER_SIDE)));
        let mut p = pin("p", "a", Side::Top, 0.0);
        p.offset = Field::absent();
        assert_eq!(load(&[p]).map(drop), Err(field("offset", A_NUMBER)));
        // `addNode` refuses as a load does, and names a node the graph does not hold.
        let mut graph = load(&[pin("q", "a", Side::Left, 0.0)]).unwrap();
        let mut p = pin("p", "a", Side::Top, 0.0);
        p.resizable = Some(true).into();
        assert_eq!(
            add_node_to(&mut graph, &p, (None, Some(0), None), &Fonts::default(), 0).map(drop),
            invalid("resizable")
        );
        let p = pin("p", "q", Side::Top, 0.0);
        assert_eq!(
            add_node_to(&mut graph, &p, (None, Some(1), None), &Fonts::default(), 0).map(drop),
            invalid("attachedTo")
        );
        assert_eq!(
            add(&mut graph, &pin("p", "z", Side::Top, 0.0)).map(drop),
            Err(GraphDataProblem::MissingNode {
                edge: None,
                border_node: Some("p".into()),
                node: "z".into(),
            })
        );
        assert_eq!(graph.nodes_in_use(), 2);
    }

    #[test]
    fn a_border_node_s_position_not_finite_is_refused_by_its_attachment_as_a_load_refuses_it() {
        // Verifies: ARCH-border-nodes-and-companions, Q-7
        // A border node has no position of its own: one given is refused by the rule of its
        // attachment, whatever number it is, in a load and by `addNode` alike.
        for x in [f64::NAN, f64::INFINITY, 1e39] {
            let mut p = pin("p", "a", Side::Top, 0.0);
            p.x = x.into();
            assert_eq!(load(&[p]).map(drop), invalid("x"));
            let mut p = pin("p", "a", Side::Top, 0.0);
            p.x = x.into();
            let mut graph = load(&[]).unwrap();
            let added = add_node_to(&mut graph, &p, (None, Some(0), None), &Fonts::default(), 0);
            assert_eq!(added.map(drop), invalid("x"));
        }
    }

    /// Adds `node` to `engine` into `container` or onto the node `on`, riding no leader.
    fn put(engine: &mut crate::Engine, node: &NodeInput, nest: (Option<u32>, Option<u32>)) -> u32 {
        engine.add(node, (nest.0, nest.1, None)).unwrap()
    }

    #[test]
    fn the_boxes_laid_out_computes_are_those_set_content_lays_out() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-border-nodes-and-companions
        // Verifies: ARCH-regions-are-container-slots
        // A container holding a node, a divided node holding a node in its second region and a
        // divided node in its first, each ridden by a border node on its bottom, the node in the
        // second region too, and the nested divided node holding a node in its region: given
        // content 200 high, each node's box, its regions', and those of the nodes `laid_out` says
        // it moves, the border nodes they carry among them, are those `set_content` then lays
        // out, and every other node keeps its box.
        let region = |id: &str| RegionInput {
            id: id.to_owned().into(),
            name: None.into(),
            size: 40.0.into(),
            line: super::super::Line::Solid.into(),
            divide: None.into(),
            of: None.into(),
        };
        let mut engine = crate::Engine::new();
        let mut held = batch(&[("box", 10.0, 20.0)], &[]).nodes.remove(0);
        held.width = 200.0.into();
        held.is_container = Some(true).into();
        let container = put(&mut engine, &held, (None, None));
        let inner = batch(&[("in", 5.0, 70.0)], &[]).nodes.remove(0);
        put(&mut engine, &inner, (Some(container), None));
        let pin_p = pin("p", "box", Side::Bottom, 0.5);
        put(&mut engine, &pin_p, (None, Some(container)));
        let mut act = batch(&[("act", 400.0, 20.0)], &[]).nodes.remove(0);
        act.divide = Some(Divide::Down).into();
        act.regions = Some(vec![region("r0"), region("r1")]).into();
        let divided = put(&mut engine, &act, (None, None));
        let [r0, r1] = [0, 1].map(|k| engine.graph.regions_of(divided)[k]);
        let in2_node = batch(&[("in2", 3.0, 4.0)], &[]).nodes.remove(0);
        let in2 = put(&mut engine, &in2_node, (Some(r1), None));
        let pin_q = pin("q", "act", Side::Bottom, 0.5);
        put(&mut engine, &pin_q, (None, Some(divided)));
        let pin_q2 = pin("q2", "in2", Side::Bottom, 0.5);
        let q2 = put(&mut engine, &pin_q2, (None, Some(in2)));
        let mut nest = batch(&[("nest", 2.0, 3.0)], &[]).nodes.remove(0);
        nest.divide = Some(Divide::Across).into();
        nest.regions = Some(vec![region("n0"), region("n1")]).into();
        let nested = put(&mut engine, &nest, (Some(r0), None));
        let n1 = engine.graph.regions_of(nested)[1];
        let in3_node = batch(&[("in3", 1.0, 2.0)], &[]).nodes.remove(0);
        let in3 = put(&mut engine, &in3_node, (Some(n1), None));
        let box_of = |engine: &crate::Engine, slot: u32| {
            let i = slot as usize * 2;
            let graph = &engine.graph;
            (
                [graph.positions()[i], graph.positions()[i + 1]],
                [graph.sizes()[i], graph.sizes()[i + 1]],
            )
        };
        for slot in [container, divided, nested] {
            let count = (engine.graph.positions().len() / 2) as u32;
            let before: Vec<_> = (0..count).map(|s| box_of(&engine, s)).collect();
            let layout = engine
                .graph
                .laid_out(slot, (Some(200.0), None), None)
                .unwrap();
            assert!(!layout.moved.is_empty());
            if slot == divided {
                // What its regions hold moves, at every depth, with the border node it carries.
                let moved: Vec<u32> = layout.moved.iter().map(|&(moved, _)| moved).collect();
                for held in [in2, nested, n1, in3, q2] {
                    assert!(moved.contains(&held), "{held} in {moved:?}");
                }
            }
            engine.graph.set_content(slot, Some(200.0)).unwrap();
            let mut expected = before;
            expected[slot as usize] = layout.node;
            for (&region, &laid) in engine.graph.regions_of(slot).iter().zip(&layout.regions) {
                expected[region as usize] = laid;
            }
            for &(moved, laid) in &layout.moved {
                expected[moved as usize] = laid;
            }
            let now: Vec<_> = (0..count).map(|s| box_of(&engine, s)).collect();
            assert_eq!(now, expected, "the node in slot {slot}");
        }
    }
}
