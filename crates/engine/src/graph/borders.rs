//! Border nodes (ARCH-border-nodes-and-companions): a node attached to the outline of another,
//! which is no border node, at a side of that node's box and an offset along it. The engine keeps
//! its world position from its place, the node's box, and its node shape, and places it again in
//! the same call as anything moves, resizes, or reshapes that node. A border node lies in no
//! container's list of what it holds: it follows its node wherever that node lies, so that it lies
//! in the same container, and goes with it. A border node may ride another of the same node as a
//! companion, which a slide of its leader takes to the leader's side at the difference of offsets
//! it had, and whose own slide keeps it on that side (ARCH-border-nodes-and-companions,
//! *Companion*, *Leader moves*, *Companion drag*).

use super::{CANVAS, Graph, Laid, SlotError};
use crate::geometry::{Point, Side, WORLD_LIMIT};
use crate::shape::{along, held, side_length};

/// `value`, a coordinate past the world's limit by at most a border node's size, as the `f32` the
/// engine keeps.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a coordinate within a few times the world's limit, far within f32"
)]
const fn kept(value: f64) -> f32 {
    value as f32
}

/// Why a border node was not attached, placed, or slid: a slot that holds no node, or a node the
/// call cannot take as a border node (ARCH-border-nodes-and-companions, *Attachment*). Each is the
/// shell's own mistake, which the bridge refuses in the graph data first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachError {
    Slot(SlotError),
    /// The node is attached to itself or to a border node, is a container, lies in a container,
    /// or has border nodes of its own; or, for a place or a slide, is no border node; or a
    /// companion would ride a leader it may not, or leave its leader's side.
    NotBorder {
        slot: u32,
    },
    /// An offset or a point that is not finite.
    NonFinite,
}

impl From<SlotError> for AttachError {
    fn from(error: SlotError) -> Self {
        Self::Slot(error)
    }
}

/// Where a border node sits: the slot of the node it is attached to, the side of that node's box,
/// and the offset along it from the side's start, held within the side's length when `attach`,
/// `set_place`, or `slide` set it; a resize keeps it as it is and holds it within the side's
/// length only where it places the border node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub on: u32,
    pub side: Side,
    pub offset: f64,
}

/// What a slide of a border node did: its new place, and the companions it took along whose
/// side or offset changed, in the order they ride it (ARCH-border-nodes-and-companions, *Leader
/// moves*).
#[derive(Clone, Debug, PartialEq)]
pub struct Slid {
    pub place: Place,
    pub moved: Vec<u32>,
}

/// Grows `list` with `fill` until it holds index `i`.
fn grow_to<T: Clone>(list: &mut Vec<T>, i: usize, fill: T) {
    if list.len() <= i {
        list.resize(i + 1, fill);
    }
}

impl Graph {
    /// Where the border node in `slot` sits, or none where it is no border node.
    pub fn place_of(&self, slot: u32) -> Option<Place> {
        self.places.get(slot as usize).copied().flatten()
    }

    /// Whether the node in `slot` is a border node.
    pub fn is_border(&self, slot: u32) -> bool {
        self.place_of(slot).is_some()
    }

    /// The border nodes attached to the node in `slot`, in the order they were attached.
    pub(crate) fn borders(&self, slot: u32) -> &[u32] {
        self.borders.get(slot as usize).map_or(&[], Vec::as_slice)
    }

    /// The border node the border node in `slot` rides as a companion, or none.
    pub fn leader_of(&self, slot: u32) -> Option<u32> {
        self.leaders.get(slot as usize).copied().flatten()
    }

    /// The companions that ride the border node in `slot`, in the order they were made to ride.
    pub fn companions(&self, slot: u32) -> &[u32] {
        self.companions
            .get(slot as usize)
            .map_or(&[], Vec::as_slice)
    }

    /// The difference between each companion's offset and the offset of the border node in
    /// `slot` it rides, in the order of `companions`: what a slide of that border node keeps.
    pub(crate) fn gaps(&self, slot: u32) -> Vec<f64> {
        let Some(leader) = self.place_of(slot) else {
            return Vec::new();
        };
        self.companions(slot)
            .iter()
            .filter_map(|&c| self.place_of(c).map(|place| place.offset - leader.offset))
            .collect()
    }

    /// Whether a border node attached to the node in `on` at `side` may ride the node in `leader`
    /// as a companion: the leader is a border node of that node, on that side, and rides none
    /// itself (ARCH-border-nodes-and-companions, *Companion*). What a load or `addNode` asks
    /// before it adds the companion.
    pub fn may_ride(&self, on: u32, side: Side, leader: u32) -> bool {
        self.place_of(leader)
            .is_some_and(|led| led.on == on && led.side == side)
            && self.leader_of(leader).is_none()
    }

    /// Makes the border node in `slot` ride the border node in `leader` as a companion
    /// (ARCH-border-nodes-and-companions, *Companion*). A slot that holds no node refuses the
    /// call; so does a node that is no border node, rides one already, or has companions of its
    /// own, and a leader `may_ride` refuses. The graph then stays as it was.
    pub fn ride_with(&mut self, slot: u32, leader: u32) -> Result<(), AttachError> {
        self.nodes_held(&[slot, leader])?;
        let refused = AttachError::NotBorder { slot };
        let Some(own) = self.place_of(slot) else {
            return Err(refused);
        };
        if slot == leader
            || !self.may_ride(own.on, own.side, leader)
            || self.leader_of(slot).is_some()
            || !self.companions(slot).is_empty()
        {
            return Err(refused);
        }
        grow_to(&mut self.leaders, slot as usize, None);
        self.leaders[slot as usize] = Some(leader);
        grow_to(&mut self.companions, leader as usize, Vec::new());
        self.companions[leader as usize].push(slot);
        Ok(())
    }

    /// Attaches the node in `slot` to the node in `on` at `side` and `offset`, held within the
    /// side's length, and places it there, its edges with it; returns the offset held
    /// (ARCH-border-nodes-and-companions, *Attachment*, *Place*). A slot that holds no node, a node
    /// attached to itself or to a border node, and one that is a container, lies in a container,
    /// or has border nodes of its own, refuse the call, as does an offset that is not finite; the
    /// graph then stays as it was.
    pub fn attach(
        &mut self,
        slot: u32,
        on: u32,
        side: Side,
        offset: f64,
    ) -> Result<f64, AttachError> {
        self.nodes_held(&[slot, on])?;
        if !offset.is_finite() {
            return Err(AttachError::NonFinite);
        }
        let refused = slot == on
            || self.is_border(on)
            || self.is_border(slot)
            || self.is_container(slot)
            || self.container(slot) != CANVAS
            || !self.borders(slot).is_empty();
        if refused {
            return Err(AttachError::NotBorder { slot });
        }
        let i = slot as usize;
        let offset = self.held_on(on, side, offset);
        grow_to(&mut self.places, i, None);
        self.places[i] = Some(Place { on, side, offset });
        grow_to(&mut self.borders, on as usize, Vec::new());
        self.borders[on as usize].push(slot);
        self.ride_one(slot);
        self.keep_index();
        Ok(offset)
    }

    /// Gives the border node in `slot` the side `side` and the offset `offset`, held within that
    /// side's length, and places it there; returns its place and the companions it moved
    /// (`updateNode`, API-edits-report-companion-moves). Each companion of a leader takes its side
    /// and keeps the difference of offsets it had, held within the side's length
    /// (ARCH-border-nodes-and-companions, *Leader moves*). A slot that holds no border node, an
    /// offset that is not finite, or a companion given a side other than its leader's refuses the
    /// call, which then changes nothing.
    pub fn set_place(&mut self, slot: u32, side: Side, offset: f64) -> Result<Slid, AttachError> {
        self.nodes_held(&[slot])?;
        let Some(place) = self.place_of(slot) else {
            return Err(AttachError::NotBorder { slot });
        };
        if !offset.is_finite() {
            return Err(AttachError::NonFinite);
        }
        let led = self.leader_of(slot);
        if led.is_some_and(|leader| !self.may_ride(place.on, side, leader)) {
            return Err(AttachError::NotBorder { slot });
        }
        let gaps = self.gaps(slot);
        let offset = self.held_on(place.on, side, offset);
        let place = Place {
            side,
            offset,
            ..place
        };
        self.places[slot as usize] = Some(place);
        self.ride_one(slot);
        let moved = self.carry(slot, place, &gaps);
        self.keep_index();
        Ok(Slid { place, moved })
    }

    /// Places each companion of the border node in `slot`, now at `place`, on its side at its
    /// offset plus the companion's difference in `gaps`, one per companion read before the move,
    /// held within the side's length, and returns those whose place changed.
    fn carry(&mut self, slot: u32, place: Place, gaps: &[f64]) -> Vec<u32> {
        let mut moved = Vec::new();
        let companions = self.companions(slot).to_vec();
        for (&companion, &gap) in companions.iter().zip(gaps) {
            let at = self.carried(place, gap);
            if self.place_of(companion) != Some(at) {
                self.places[companion as usize] = Some(at);
                self.ride_one(companion);
                moved.push(companion);
            }
        }
        moved
    }

    /// Slides the border node in `slot` to the point of its node's outline nearest the world point
    /// `point`, by the side its node shape places it there from (`NodeShape::side_of`), and takes
    /// its companions along at the differences of offsets they have
    /// (ARCH-border-nodes-and-companions, *Drag*, *Leader moves*). A slot that holds no border
    /// node, or a point that is not finite, refuses the call, which then changes nothing.
    #[cfg(test)]
    pub(crate) fn slide(&mut self, slot: u32, point: Point) -> Result<Slid, AttachError> {
        let gaps = self.gaps(slot);
        self.slide_kept(slot, point, &gaps)
    }

    /// Slides the border node in `slot` as `slide` does, and places each of its companions on its
    /// new side at its new offset plus the companion's difference in `gaps`, held within the
    /// side's length: the differences a drag read at its press, so that a companion held at a
    /// side's end gets its difference back within the same drag. A companion past the end of
    /// `gaps` keeps the difference it has. A companion itself slides only along its leader's
    /// side, to the point of it nearest `point`, and moves nothing else
    /// (ARCH-border-nodes-and-companions, *Companion drag*). A difference that is not finite
    /// refuses the call as a point does.
    pub fn slide_kept(
        &mut self,
        slot: u32,
        point: Point,
        gaps: &[f64],
    ) -> Result<Slid, AttachError> {
        self.nodes_held(&[slot])?;
        let Some(place) = self.place_of(slot) else {
            return Err(AttachError::NotBorder { slot });
        };
        if !(point.x.is_finite() && point.y.is_finite()) || !gaps.iter().all(|g| g.is_finite()) {
            return Err(AttachError::NonFinite);
        }
        let kept = self.gaps(slot);
        let (side, offset) = self.slid_to(slot, place, point);
        let place = Place {
            side,
            offset,
            ..place
        };
        self.places[slot as usize] = Some(place);
        self.ride_one(slot);
        let gaps = if gaps.len() < kept.len() {
            [gaps, &kept[gaps.len()..]].concat()
        } else {
            gaps.to_vec()
        };
        let moved = self.carry(slot, place, &gaps);
        self.keep_index();
        Ok(Slid { place, moved })
    }

    /// The side and the offset the border node in `slot` at `place` slides to towards the world
    /// point `point`: the point of its node's outline nearest it, by the side its node shape
    /// places it there from (`NodeShape::side_of`); for a companion, the point of its own side
    /// nearest it, along that side, held within the side's length.
    fn slid_to(&self, slot: u32, place: Place, point: Point) -> (Side, f64) {
        let box_ = self.node_bounds(place.on);
        let (width, height) = (box_.max_x - box_.min_x, box_.max_y - box_.min_y);
        let (x, y) = (point.x - box_.min_x, point.y - box_.min_y);
        if self.leader_of(slot).is_some() {
            return (place.side, along(width, height, place.side, (x, y)));
        }
        let shape = self.shape(place.on);
        let (x, y) = shape.nearest(width, height, x, y);
        shape.side_of(width, height, x, y)
    }

    /// `offset` held within the length of `side` of the node in `on`.
    fn held_on(&self, on: u32, side: Side, offset: f64) -> f64 {
        let i = on as usize * 2;
        let (width, height) = (f64::from(self.sizes[i]), f64::from(self.sizes[i + 1]));
        held(offset, side_length(width, height, side))
    }

    /// Places the border nodes of the node in `slot` again from its box, as `ride_one` places one,
    /// their edges with them.
    pub(super) fn ride(&mut self, slot: u32) {
        let Some(list) = self.borders.get_mut(slot as usize) else {
            return;
        };
        if list.is_empty() {
            return;
        }
        let borders = std::mem::take(list);
        for &border in &borders {
            self.ride_one(border);
        }
        self.borders[slot as usize] = borders;
    }

    /// Puts the border node in `slot` where its place says on its node's outline, centred there,
    /// cut where it meets the world's limit, and takes its box into the index and places its
    /// edges again.
    fn ride_one(&mut self, slot: u32) {
        self.position_border(slot);
        let bounds = self.node_bounds(slot);
        self.node_grid.set(slot, &bounds);
        let edges = std::mem::take(&mut self.incident[slot as usize]);
        for &edge in &edges {
            self.place_edge(edge);
        }
        self.incident[slot as usize] = edges;
    }

    /// The box, world position and size as the engine keeps them, a border node of `size` takes
    /// on the node in `on` at `side` and `offset`, held within the side's length as `attach` and
    /// `set_place` hold it: centred on that point of the node's outline, uncut, so that a caller
    /// holds it to the world's limit before it attaches or places the border node
    /// (ARCH-border-nodes-and-companions, *Place*; ARCH-one-workspace-per-example, *World*).
    pub fn border_laid(&self, on: u32, (side, offset): (Side, f64), size: [f32; 2]) -> Laid {
        let offset = self.held_on(on, side, offset);
        let at = self.border_at((on, self.laid(on)), (side, offset), size);
        (at.map(kept), size)
    }

    /// The box of each companion of the border node in `slot` once that border node sits at `side`
    /// and `offset`, in the order of `companions`: where `set_place` would carry it, at its
    /// difference of offsets held within the side's length, uncut, so that a caller holds it to
    /// the world's limit before it places the border node (ARCH-border-nodes-and-companions,
    /// *Leader moves*; ARCH-one-workspace-per-example, *World*). An empty list for a slot that
    /// holds no border node.
    pub fn companions_laid(&self, slot: u32, (side, offset): (Side, f64)) -> Vec<Laid> {
        let Some(place) = self.place_of(slot) else {
            return Vec::new();
        };
        let leader = Place {
            side,
            offset: self.held_on(place.on, side, offset),
            ..place
        };
        self.companions(slot)
            .iter()
            .zip(self.gaps(slot))
            .map(|(&companion, gap)| {
                let i = companion as usize * 2;
                let size = [self.sizes[i], self.sizes[i + 1]];
                let at = self.carried(leader, gap);
                self.border_laid(place.on, (at.side, at.offset), size)
            })
            .collect()
    }

    /// The place a companion at the difference of offsets `gap` takes beside a leader at `place`:
    /// on its side, held within the side's length (ARCH-border-nodes-and-companions, *Leader
    /// moves*). What `carry` moves a companion to and `companions_laid` lays it out at.
    fn carried(&self, place: Place, gap: f64) -> Place {
        Place {
            offset: self.held_on(place.on, place.side, place.offset + gap),
            ..place
        }
    }

    /// Pushes onto `laid` the box of each border node of the node in `on`, with its slot, where it
    /// rides once that node's box is `on_box`, uncut: what `ride` would write
    /// (ARCH-border-nodes-and-companions, *Moves and resizes*).
    pub(super) fn riders_laid(&self, on: u32, on_box: Laid, laid: &mut Vec<(u32, Laid)>) {
        for &border in self.borders(on) {
            let Some(Place { side, offset, .. }) = self.place_of(border) else {
                continue;
            };
            let i = border as usize * 2;
            let size = [self.sizes[i], self.sizes[i + 1]];
            let at = self.border_at((on, on_box), (side, offset), size);
            laid.push((border, (at.map(kept), size)));
        }
    }

    /// The box of the node in `slot`, as the engine keeps it.
    fn laid(&self, slot: u32) -> Laid {
        let i = slot as usize * 2;
        (
            [self.positions[i], self.positions[i + 1]],
            [self.sizes[i], self.sizes[i + 1]],
        )
    }

    /// The world position, uncut, of a border node of `size` on the node in `on`, whose box is
    /// `on_box`, at `side` and `offset`: centred on that point of the node's outline. The one
    /// computation of a border node's place, which `position_border` writes, cut at the limit.
    fn border_at(
        &self,
        (on, (at, size_on)): (u32, Laid),
        (side, offset): (Side, f64),
        size: [f32; 2],
    ) -> [f64; 2] {
        let low = at.map(f64::from);
        // The extents as `node_bounds` gives them, from its sides.
        let [width, height] = [0, 1].map(|k| (low[k] + f64::from(size_on[k])) - low[k]);
        let (x, y) = self.shape(on).on_side(width, height, side, offset);
        let centre = [low[0] + x, low[1] + y];
        [0, 1].map(|axis| centre[axis] - f64::from(size[axis]) / 2.0)
    }

    /// Writes the world position of the border node in `slot` from its place, no more: the caller
    /// takes it into the index and places its edges.
    pub(super) fn position_border(&mut self, slot: u32) {
        let Some(Place { on, side, offset }) = self.place_of(slot) else {
            return;
        };
        let i = slot as usize * 2;
        let size = [self.sizes[i], self.sizes[i + 1]];
        let at = self.border_at((on, self.laid(on)), (side, offset), size);
        for axis in 0..2 {
            let size = f64::from(size[axis]);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "cut to within the world's limit, far within f32, before it is rounded"
            )]
            let cut = at[axis].clamp(-WORLD_LIMIT, (WORLD_LIMIT - size).max(-WORLD_LIMIT)) as f32;
            self.positions[i + axis] = cut;
        }
    }

    /// Forgets that the node in `slot` is a border node or has any, as its slot is freed or
    /// taken again: a border node leaves its node's list, and a node's list is emptied.
    pub(super) fn forget_borders(&mut self, slot: u32) {
        let i = slot as usize;
        if let Some(leader) = self.leader_of(slot) {
            if let Some(list) = self.companions.get_mut(leader as usize) {
                list.retain(|&s| s != slot);
            }
            self.leaders[i] = None;
        }
        if let Some(list) = self.companions.get_mut(i) {
            for companion in std::mem::take(list) {
                self.leaders[companion as usize] = None;
            }
        }
        if let Some(Place { on, .. }) = self.place_of(slot) {
            if let Some(list) = self.borders.get_mut(on as usize) {
                list.retain(|&s| s != slot);
            }
            self.places[i] = None;
        }
        if let Some(list) = self.borders.get_mut(i) {
            list.clear();
        }
    }

    /// The nodes in `nodes`, the border nodes of each, and the companions of each border node
    /// among them, each once, in that order: what goes with a removal of them
    /// (ARCH-border-nodes-and-companions, *Removal* and *Companion removal*).
    pub(super) fn with_borders(&self, mut nodes: Vec<u32>) -> Vec<u32> {
        let mut seen: std::collections::HashSet<u32> = nodes.iter().copied().collect();
        let mut k = 0;
        while k < nodes.len() {
            let node = nodes[k];
            for &border in self.borders(node).iter().chain(self.companions(node)) {
                if seen.insert(border) {
                    nodes.push(border);
                }
            }
            k += 1;
        }
        nodes
    }
}

#[cfg(test)]
mod tests {
    use super::super::{EdgeSpec, End, Level, Target, Visible};
    use super::*;
    use crate::geometry::Rect;
    use crate::geometry::Sides;
    use crate::stroke::EdgeStyle;

    /// An action, 0, at (0, 0) 200 × 100, a pin, 1, 10 × 10 on its right side at 40, and a node,
    /// 2, added after the action where the pin lies.
    fn action_with_pin() -> Graph {
        let mut graph = Graph::new(Vec::new(), Vec::new(), Vec::new()).unwrap();
        let action = graph.add_node(0.0, 0.0, 200.0, 100.0).unwrap();
        let pin = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        assert_eq!(graph.attach(pin, action, Side::Right, 40.0), Ok(40.0));
        let other = graph.add_node(150.0, 0.0, 100.0, 100.0).unwrap();
        assert_eq!((action, pin, other), (0, 1, 2));
        graph
    }

    fn found(graph: &mut Graph) -> (Vec<u32>, Vec<u32>) {
        let mut out = Visible::default();
        let all = Rect::new(-10_000.0, -10_000.0, 10_000.0, 10_000.0);
        graph.query(&all, Level::Near, 1.0, 0.0, &mut out);
        (out.containers, out.nodes)
    }

    #[test]
    fn a_border_node_is_centred_on_its_side_and_drawn_and_hit_directly_after_its_node() {
        // Verifies: ARCH-border-nodes-and-companions, ARCH-engine-edits-nested-graph
        let mut graph = action_with_pin();
        assert_eq!(&graph.positions()[2..4], [195.0, 35.0]);
        // After its action, below the node added after it, which its action lies below too.
        assert_eq!(found(&mut graph).1, vec![0, 1, 2]);
        let at = Point::new(197.0, 40.0);
        assert_eq!(
            graph.hit_at(at, 1.0, Level::Far, false, None),
            Some(Target::Node(2))
        );
        // A node added after both lies above them; the pin of a node added later follows it.
        let late = graph.add_node(1000.0, 0.0, 100.0, 100.0).unwrap();
        let pin = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        graph.attach(pin, late, Side::Top, 0.0).unwrap();
        let other_pin = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        graph.attach(other_pin, 0, Side::Left, 0.0).unwrap();
        assert_eq!(found(&mut graph).1, vec![0, 1, other_pin, 2, late, pin]);
        // A border node of a container lies above every container, at its container's rank.
        let container = graph
            .add_node_in(CANVAS, true, [-500.0, -500.0, 100.0, 100.0])
            .unwrap();
        let on_container = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        graph
            .attach(on_container, container, Side::Bottom, 50.0)
            .unwrap();
        let (containers, nodes) = found(&mut graph);
        assert_eq!(containers, vec![container]);
        assert_eq!(nodes.last(), Some(&on_container));
        assert_eq!(
            graph.hit_at(Point::new(-450.0, -400.0), 1.0, Level::Far, false, None),
            Some(Target::Node(on_container))
        );
    }

    #[test]
    fn a_border_node_moves_with_its_node_into_a_container_and_keeps_its_place_through_a_resize() {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = action_with_pin();
        let container = graph
            .add_node_in(CANVAS, true, [-500.0, -500.0, 2000.0, 2000.0])
            .unwrap();
        graph.move_into(0, container).unwrap();
        // It lies in no container's list, follows its action, and is drawn after it.
        assert_eq!(graph.held(container), [0]);
        graph.translate(&[container], 10.0, 20.0).unwrap();
        assert_eq!(&graph.positions()[2..4], [205.0, 55.0]);
        assert_eq!(found(&mut graph).1, vec![2, 0, 1]);
        // A shrink holds its offset within the side, a growth gives it back. The action holds no
        // content, so it may be as low as 8.
        let from = Rect::new(10.0, 20.0, 210.0, 120.0);
        let to = graph
            .resize(0, crate::graph::Handle::Bottom, &from, [0.0, -80.0])
            .unwrap();
        assert_eq!(to.max_y, 40.0);
        assert_eq!(&graph.positions()[2..4], [205.0, 35.0]);
        let from = to;
        graph
            .resize(0, crate::graph::Handle::Bottom, &from, [0.0, 80.0])
            .unwrap();
        assert_eq!(&graph.positions()[2..4], [205.0, 55.0]);
        assert_eq!(graph.place_of(1).unwrap().offset, 40.0);
        // A move or a drop of the border node itself moves nothing.
        graph.translate(&[1], 100.0, 100.0).unwrap();
        graph.move_into(1, container).unwrap();
        assert_eq!(&graph.positions()[2..4], [205.0, 55.0]);
        assert_eq!(graph.container(1), CANVAS);
    }

    #[test]
    fn an_action_moved_into_a_container_above_a_later_node_keeps_each_pin_directly_after_it() {
        // Verifies: ARCH-engine-edits-nested-graph
        // The action, 0, its pin on the right, 1, the node above both, 2, and a second pin, 3,
        // on the action's bottom at 180, added after that node; both pins reach into it.
        let mut graph = action_with_pin();
        let second = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        assert_eq!(graph.attach(second, 0, Side::Bottom, 180.0), Ok(180.0));
        let pins = [
            (1, Point::new(197.0, 40.0)),
            (second, Point::new(180.0, 97.0)),
        ];
        // Each pin directly after the action, though the second was added after the node above.
        assert_eq!(found(&mut graph).1, vec![0, 1, second, 2]);
        for (_, at) in pins {
            assert_eq!(
                graph.hit_at(at, 1.0, Level::Near, false, None),
                Some(Target::Node(2))
            );
        }
        let container = graph
            .add_node_in(CANVAS, true, [-500.0, -500.0, 2000.0, 2000.0])
            .unwrap();
        graph.move_into(0, container).unwrap();
        // The action takes the next rank and lies above the node, its pins directly after it.
        assert_eq!(found(&mut graph), (vec![container], vec![2, 0, 1, second]));
        for (pin, at) in pins {
            assert_eq!(
                graph.hit_at(at, 1.0, Level::Near, false, None),
                Some(Target::Node(pin))
            );
        }
        let beside = Point::new(170.0, 50.0);
        assert_eq!(
            graph.hit_at(beside, 1.0, Level::Near, false, None),
            Some(Target::Node(0))
        );
    }

    /// The action of `action_with_pin`, its pin, 1, moved to its top side at 40, and a companion,
    /// 3, 10 × 10, riding the pin on the top side at 70.
    fn pin_with_companion() -> Graph {
        let mut graph = action_with_pin();
        graph.set_place(1, Side::Top, 40.0).unwrap();
        let companion = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        graph.attach(companion, 0, Side::Top, 70.0).unwrap();
        graph.ride_with(companion, 1).unwrap();
        assert_eq!(companion, 3);
        graph
    }

    fn at(graph: &Graph, slot: u32) -> (Side, f64, [f32; 2]) {
        let place = graph.place_of(slot).unwrap();
        let i = slot as usize * 2;
        (
            place.side,
            place.offset,
            [graph.positions()[i], graph.positions()[i + 1]],
        )
    }

    #[test]
    fn a_leader_s_slide_takes_its_companion_to_its_side_at_the_difference_of_offsets() {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = pin_with_companion();
        assert_eq!(
            (graph.leader_of(3), graph.companions(1)),
            (Some(1), &[3][..])
        );
        assert_eq!(graph.gaps(1), [30.0]);
        // Along the top side: the companion keeps 30 past the pin, in the same call.
        let slid = graph.slide(1, Point::new(100.0, -5.0)).unwrap();
        assert_eq!((slid.place.side, slid.place.offset), (Side::Top, 100.0));
        assert_eq!(slid.moved, [3]);
        assert_eq!(at(&graph, 3), (Side::Top, 130.0, [125.0, -5.0]));
        // Round the corner: the companion takes the pin's side.
        let slid = graph.slide(1, Point::new(205.0, 30.0)).unwrap();
        assert_eq!((slid.place.side, slid.place.offset), (Side::Right, 30.0));
        assert_eq!(slid.moved, [3]);
        assert_eq!(at(&graph, 3), (Side::Right, 60.0, [195.0, 55.0]));
    }

    #[test]
    fn a_companion_held_at_a_side_s_end_gets_its_difference_back_from_the_press() {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = pin_with_companion();
        graph.slide(1, Point::new(205.0, 30.0)).unwrap();
        // Near the side's end, the companion is held within its length.
        graph.slide(1, Point::new(205.0, 90.0)).unwrap();
        assert_eq!(at(&graph, 3), (Side::Right, 100.0, [195.0, 95.0]));
        // A slide that leaves the companion where it lies returns none moved.
        assert_eq!(graph.slide(1, Point::new(205.0, 95.0)).unwrap().moved, []);
        // The difference read at the press gives it back within the drag; a plain slide keeps
        // the difference it was held to.
        let slid = graph
            .slide_kept(1, Point::new(205.0, 30.0), &[30.0])
            .unwrap();
        assert_eq!(slid.moved, [3]);
        assert_eq!(at(&graph, 3), (Side::Right, 60.0, [195.0, 55.0]));
        // A border node that is no leader moves alone, and none moves for a refused difference.
        assert_eq!(graph.slide(3, Point::new(205.0, 10.0)).unwrap().moved, []);
        assert_eq!(at(&graph, 1).1, 30.0);
        assert_eq!(
            graph.slide_kept(1, Point::new(0.0, 0.0), &[f64::NAN]),
            Err(AttachError::NonFinite)
        );
        assert_eq!(at(&graph, 1).1, 30.0);
    }

    #[test]
    fn a_companion_rides_only_a_leader_of_its_node_and_side_and_is_forgotten_with_its_slot() {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = pin_with_companion();
        let refused = |slot| Err(AttachError::NotBorder { slot });
        // No border node, itself, a second leader, a leader that rides, one with companions.
        assert_eq!(graph.ride_with(2, 1), refused(2));
        assert_eq!(graph.ride_with(1, 2), refused(1));
        assert_eq!(graph.ride_with(1, 1), refused(1));
        assert_eq!(graph.ride_with(3, 1), refused(3));
        let other = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        graph.attach(other, 0, Side::Top, 10.0).unwrap();
        assert_eq!(graph.ride_with(other, 3), refused(other));
        assert_eq!(graph.ride_with(1, other), refused(1));
        // Another side, another node.
        graph.set_place(other, Side::Left, 10.0).unwrap();
        assert_eq!(graph.ride_with(other, 1), refused(other));
        let elsewhere = graph.add_node(500.0, 0.0, 100.0, 100.0).unwrap();
        let on_elsewhere = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        graph
            .attach(on_elsewhere, elsewhere, Side::Top, 40.0)
            .unwrap();
        assert_eq!(graph.ride_with(on_elsewhere, 1), refused(on_elsewhere));
        assert_eq!(graph.companions(1), [3]);
        // Removing the companion forgets it; a slot taken again rides none until it is made to. A
        // leader removed takes it along.
        assert_eq!(graph.remove_nodes(&[3]).unwrap().0, vec![3]);
        assert!(graph.companions(1).is_empty());
        let again = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        assert_eq!((again, graph.leader_of(again)), (3, None));
        graph.attach(again, 0, Side::Top, 0.0).unwrap();
        graph.ride_with(again, 1).unwrap();
        graph.remove_nodes(&[1]).unwrap();
        assert!(!graph.holds_node(again) && graph.leader_of(again).is_none());
    }

    #[test]
    fn a_companion_s_slide_keeps_to_its_leader_s_side_and_moves_it_alone() {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = pin_with_companion();
        let pin = at(&graph, 1);
        // Towards the right side: the companion stays on the top side, nearest the pointer.
        let slid = graph.slide(3, Point::new(260.0, 30.0)).unwrap();
        assert_eq!((slid.place.side, slid.place.offset), (Side::Top, 200.0));
        assert!(slid.moved.is_empty());
        assert_eq!(at(&graph, 3), (Side::Top, 200.0, [195.0, -5.0]));
        assert_eq!(at(&graph, 1), pin);
        // Below the node, along the top side still; its difference changes with it.
        graph.slide(3, Point::new(15.0, 300.0)).unwrap();
        assert_eq!(at(&graph, 3).0, Side::Top);
        assert_eq!(graph.gaps(1), [15.0 - 40.0]);
        // A border node that rides none still goes round the corner.
        let slid = graph.slide(1, Point::new(260.0, 30.0)).unwrap();
        assert_eq!(slid.place.side, Side::Right);
    }

    #[test]
    fn a_leader_s_new_place_takes_its_companion_along_and_a_companion_keeps_to_its_side() {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = pin_with_companion();
        // Onto the left side: the companion takes it at the same difference, 30.
        let set = graph.set_place(1, Side::Left, 20.0).unwrap();
        assert_eq!(
            (set.place.side, set.place.offset, set.moved),
            (Side::Left, 20.0, vec![3])
        );
        assert_eq!(at(&graph, 3), (Side::Left, 50.0, [-5.0, 45.0]));
        // Near the side's end the companion is held within its length.
        graph.set_place(1, Side::Left, 90.0).unwrap();
        assert_eq!(at(&graph, 3).1, 100.0);
        // An offset that leaves the companion where it lies moves none.
        assert!(
            graph
                .set_place(1, Side::Left, 90.0)
                .unwrap()
                .moved
                .is_empty()
        );
        // A companion takes another offset on its side alone, never another side.
        let set = graph.set_place(3, Side::Left, 10.0).unwrap();
        assert!(set.moved.is_empty());
        assert_eq!(at(&graph, 1).1, 90.0);
        assert_eq!(
            graph.set_place(3, Side::Top, 10.0),
            Err(AttachError::NotBorder { slot: 3 })
        );
        assert_eq!(at(&graph, 3).0, Side::Left);
    }

    #[test]
    fn removing_a_leader_removes_its_companions_and_the_edges_at_them() {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = pin_with_companion();
        let edge = graph
            .add_edge(EdgeSpec {
                sides: Sides::default(),
                source: End::Node(2),
                target: End::Node(3),
                labels: Vec::new(),
                style: EdgeStyle::unstyled(),
            })
            .unwrap();
        assert_eq!(graph.removal(&[1]).unwrap(), (vec![1, 3], vec![edge]));
        // A companion goes alone, its leader stays.
        assert_eq!(graph.removal(&[3]).unwrap(), (vec![3], vec![edge]));
        assert_eq!(graph.remove_nodes(&[1]).unwrap(), (vec![1, 3], vec![edge]));
        assert!(!graph.holds_node(3) && graph.holds_node(0));
        assert!(graph.borders(0).is_empty());
    }

    #[test]
    fn a_border_node_is_removed_alone_or_with_its_node_and_its_slot_taken_again_is_none() {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = action_with_pin();
        assert_eq!(graph.removal(&[0]).unwrap().0, vec![0, 1]);
        assert_eq!(graph.removal(&[1, 0]).unwrap().0, vec![1, 0]);
        assert_eq!(graph.remove_nodes(&[1]).unwrap().0, vec![1]);
        assert!(graph.borders(0).is_empty());
        let again = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        assert_eq!(again, 1);
        assert!(!graph.is_border(again));
        graph.attach(again, 0, Side::Top, 10.0).unwrap();
        assert_eq!(graph.remove_nodes(&[0]).unwrap().0, vec![0, 1]);
        let taken = graph.add_node(0.0, 0.0, 10.0, 10.0).unwrap();
        assert!(!graph.is_border(taken) && graph.borders(taken).is_empty());
    }

    #[test]
    fn a_border_node_on_itself_on_a_border_node_or_that_holds_nodes_is_refused_and_nothing_changes()
    {
        // Verifies: ARCH-border-nodes-and-companions
        let mut graph = action_with_pin();
        let refused = |slot| Err(AttachError::NotBorder { slot });
        assert_eq!(graph.attach(2, 2, Side::Top, 0.0), refused(2));
        assert_eq!(graph.attach(2, 1, Side::Top, 0.0), refused(2));
        assert_eq!(graph.attach(0, 2, Side::Top, 0.0), refused(0));
        let container = graph
            .add_node_in(CANVAS, true, [0.0, 0.0, 10.0, 10.0])
            .unwrap();
        assert_eq!(
            graph.attach(container, 2, Side::Top, 0.0),
            refused(container)
        );
        assert_eq!(
            graph.attach(2, 0, Side::Top, f64::NAN),
            Err(AttachError::NonFinite)
        );
        assert_eq!(
            graph.attach(2, 99, Side::Top, 0.0),
            Err(AttachError::Slot(SlotError::NoNode { slot: 99 }))
        );
        assert_eq!(
            graph.set_place(2, Side::Top, 0.0),
            Err(AttachError::NotBorder { slot: 2 })
        );
        assert_eq!(
            graph.slide(2, Point::new(0.0, 0.0)),
            Err(AttachError::NotBorder { slot: 2 })
        );
        assert_eq!(
            graph.slide(1, Point::new(f64::INFINITY, 0.0)),
            Err(AttachError::NonFinite)
        );
        assert!(!graph.is_border(2) && graph.borders(0) == [1]);
        assert_eq!(&graph.positions()[2..4], [195.0, 35.0]);
    }
}
