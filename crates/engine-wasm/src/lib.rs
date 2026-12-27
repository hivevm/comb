//! The bridge between the shell and the engine (API-bridge-counts-index-builds).
//!
//! Structured data crosses through serde-wasm-bindgen as `Ts<T>`, with TypeScript types tsify
//! generates; the graph data of a load crosses as columns, each a string in pieces or one typed
//! array; node positions and the results of a viewport query cross as buffers the engine owns,
//! which the shell reads as typed-array views created anew after every call.
//!
//! This root holds the exports and their conversions; the reading and checking of graph data,
//! which the bridge alone does (ARCH-one-workspace-per-example), is the module `graph_data`, and
//! what the bridge keeps of node content between calls, and draws of it, the module `kept`.

#![cfg_attr(
    test,
    allow(
        clippy::cast_possible_truncation,
        reason = "test code narrows the fixtures it builds; the lint holds the code that ships"
    )
)]

mod graph_data;
mod kept;

use comb_engine::content::{Cell, Font, Fonts, Placed, drawn_at};
use comb_engine::geometry::Point;
use comb_engine::geometry::Rect;
use comb_engine::graph::{
    AttachError, Axis, CANVAS, Graph, Handle, Level, LineError, MeshAt, MoveError, MoveIntoError,
    PositionError, SlotError as GraphSlotError, Target, Visible,
};
use comb_engine::shape::{Outline, Paint, Part as DrawnPart, Primitive};
use comb_engine::stroke::{Detail, Mesh};
use serde::{Deserialize, Serialize};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

pub use graph_data::{
    Arrow, ArrowCode, ContentElement, DirectionCode, Divide, DivideCode, EdgeField, EdgeInput,
    EdgePatch, ElementHit, ElementKind, Field, GivenBit, GraphDataProblem, GraphList, KindCode,
    LabelInput, Line, MAX_COLUMNS, MAX_CONTENT_UNITS, MAX_ID, MAX_ID_UNITS, MAX_ITEMS, MAX_ROWS,
    MAX_SEGMENTS, MAX_TEXT, NodeContent, NodeField, NodeInput, NodePatch, NodeShape, NodeShapeCode,
    OutlineCode, Pair, RegionInput, RoleCode, Segment, Side, SideCode, TextRole, Trend,
    TrendDirection,
};

use kept::{ContentStore, Drawn};

use graph_data::{
    COLUMN_LIMIT, ContentData, EdgeColumns, EdgeRefusal, ID_LIMIT, LABEL_LIMIT, Naming,
    NodeColumns, NodeRefusal, ROW_LIMIT, RegionColumns, SEGMENT_LIMIT, TEXT_LIMIT, add_edge_to,
    add_node_to, edge_refused_of, height_of, load_of, malformed, numbered, refused_of, slot,
    unshaped, update_edge_in, update_node_in, within_world,
};

/// A number the shell computed that an export cannot take: the shell's own mistake, never one of
/// graph data, so that a host application never meets it (API-shell-mistake-refused-as-shells). Its
/// kind names the number.
#[derive(Tsify, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum NumberError {
    /// A world point of `hit` or `moveLabel` with a coordinate that is NaN or infinite.
    NonFinitePoint,
    /// A screen pixel of `query` or `hit` that is not a finite number above zero.
    InvalidPixel,
    /// A delta of `translate` that is NaN or infinite.
    NonFiniteDelta,
    /// A font of `setFont` whose role names none, or whose metrics do not pair up or are not
    /// finite numbers from 0 to 1,024.
    InvalidFont,
    /// A font of `setFont` that would lay the node or region in `slot` out past the world's
    /// limit, `field` naming the axis passed, `width` or `height` (ARCH-one-workspace-per-example,
    /// *World*).
    FontBeyondWorld { slot: u32, field: String },
    /// A height of `giveHeight` that is NaN, infinite, or not above 0
    /// (API-bridge-counts-index-builds).
    InvalidHeight,
    /// A height of `giveHeight` that would put the far side of the node in `slot`, its `y` plus
    /// the height, past the world's limit, as a load refuses it as `beyondWorld` naming `height`
    /// (API-bridge-counts-index-builds, ARCH-one-workspace-per-example, *World*).
    HeightBeyondWorld { slot: u32 },
}

/// The refusal of `translate`'s delta, under the name it had before `NumberError` held it. A slot
/// that holds no node is refused with a `SlotError`, as every export that takes slots refuses one.
pub type TranslateError = NumberError;

/// Why `hit`, `query`, or `moveLabel` was refused, as the shell receives it: a problem of graph
/// data, a slot that holds nothing, or a number the shell computed
/// (API-shell-mistake-refused-as-shells).
#[derive(Debug, PartialEq)]
pub enum CallRefusal {
    Data(GraphDataProblem),
    Slot(SlotError),
    Number(NumberError),
}

impl From<GraphDataProblem> for CallRefusal {
    fn from(problem: GraphDataProblem) -> Self {
        Self::Data(problem)
    }
}

impl From<GraphSlotError> for CallRefusal {
    fn from(error: GraphSlotError) -> Self {
        Self::Slot(error.into())
    }
}

impl From<SlotError> for CallRefusal {
    fn from(error: SlotError) -> Self {
        Self::Slot(error)
    }
}

impl From<NodeRefusal> for CallRefusal {
    fn from(refusal: NodeRefusal) -> Self {
        match refusal {
            NodeRefusal::Data(problem) => Self::Data(problem),
            NodeRefusal::Slot(error) => Self::Slot(error.into()),
        }
    }
}

impl From<NumberError> for CallRefusal {
    fn from(error: NumberError) -> Self {
        Self::Number(error)
    }
}

/// Why `translate` was refused, as the shell receives it: a slot that holds no node, crossing as
/// `SlotError`, or a delta that is not finite, crossing as `TranslateError`.
#[derive(Debug, PartialEq)]
pub enum TranslateRefusal {
    Slot(SlotError),
    Delta(TranslateError),
}

/// Why the engine refused a call that names slots: a slot that holds no node or no edge, beyond
/// the slots or free. The shell's own mistake, never one of graph data, since `api` refuses an
/// identifier the graph does not hold before it names a slot (ARCH-one-workspace-per-example).
#[derive(Tsify, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SlotError {
    /// A slot that holds no node.
    #[serde(rename_all = "camelCase")]
    NoNode { slot: u32 },
    /// A slot that holds no edge.
    #[serde(rename_all = "camelCase")]
    NoEdge { slot: u32 },
}

impl From<GraphSlotError> for SlotError {
    fn from(error: GraphSlotError) -> Self {
        match error {
            GraphSlotError::NoNode { slot } => Self::NoNode { slot },
            GraphSlotError::NoEdge { slot } => Self::NoEdge { slot },
        }
    }
}

/// A container the shell named for a move of a node that cannot take it: the shell's own mistake,
/// never one of graph data, since `api` asks the engine for the container a drop lands in
/// (ARCH-engine-edits-nested-graph, *Moving into a container*).
#[derive(Tsify, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ContainerError {
    /// A slot that holds no node, a node that is no container, or a node or a region divided into
    /// regions, which holds its regions alone.
    #[serde(rename_all = "camelCase")]
    NoContainer { slot: u32 },
    /// The node itself, or a node it holds at any depth.
    #[serde(rename_all = "camelCase")]
    InItself { slot: u32 },
}

/// Why `moveInto` was refused, as the shell receives it: a slot that holds no node, crossing as
/// `SlotError`, or a container that cannot take the node, crossing as `ContainerError`.
#[derive(Debug, PartialEq)]
pub enum MoveIntoRefusal {
    Slot(SlotError),
    Container(ContainerError),
}

impl From<MoveIntoError> for MoveIntoRefusal {
    fn from(error: MoveIntoError) -> Self {
        match error {
            MoveIntoError::Slot(error) => Self::Slot(error.into()),
            MoveIntoError::NoContainer { slot } => {
                Self::Container(ContainerError::NoContainer { slot })
            }
            MoveIntoError::InItself { slot } => Self::Container(ContainerError::InItself { slot }),
        }
    }
}

impl From<MoveIntoRefusal> for JsValue {
    fn from(refusal: MoveIntoRefusal) -> Self {
        match refusal {
            MoveIntoRefusal::Slot(error) => thrown(error),
            MoveIntoRefusal::Container(error) => thrown(error),
        }
    }
}

/// A region the shell named for a drag of the line after it that has no line after it: the
/// shell's own mistake, never one of graph data, since `api` asks the engine's hit test for the
/// line a press lands on (ARCH-regions-are-container-slots, *Lines*).
#[derive(Tsify, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LineRefusal {
    /// A slot that holds no node.
    #[serde(rename_all = "camelCase")]
    NoNode { slot: u32 },
    /// A slot that holds no region with a region after it in what it divides.
    #[serde(rename_all = "camelCase")]
    NoLine { slot: u32 },
}

impl From<LineError> for LineRefusal {
    fn from(error: LineError) -> Self {
        match error {
            LineError::Slot(GraphSlotError::NoNode { slot }) => Self::NoNode { slot },
            LineError::NoLine { slot } => Self::NoLine { slot },
            LineError::Slot(GraphSlotError::NoEdge { .. }) => {
                unreachable!("`move_line` checks the node slots it names alone, never an edge slot")
            }
        }
    }
}

impl From<LineRefusal> for JsValue {
    fn from(refusal: LineRefusal) -> Self {
        thrown(refusal)
    }
}

impl From<MoveError> for TranslateRefusal {
    fn from(error: MoveError) -> Self {
        match error {
            MoveError::Slot(error) => Self::Slot(error.into()),
            MoveError::Position(PositionError::NonFinite) => {
                Self::Delta(TranslateError::NonFiniteDelta)
            }
        }
    }
}

/// An error as the shell receives it: the generated value, or a message where it cannot be
/// built.
fn thrown<T: Tsify + Serialize>(error: T) -> JsValue
where
    T::JsType: Into<JsValue>,
{
    error
        .into_ts()
        .map_or_else(|_| JsValue::from_str("comb: bridge error"), Into::into)
}

impl From<GraphDataProblem> for JsValue {
    fn from(error: GraphDataProblem) -> Self {
        thrown(error)
    }
}

impl From<TranslateRefusal> for JsValue {
    fn from(refusal: TranslateRefusal) -> Self {
        match refusal {
            TranslateRefusal::Slot(error) => thrown(error),
            TranslateRefusal::Delta(error) => thrown(error),
        }
    }
}

impl From<SlotError> for JsValue {
    fn from(error: SlotError) -> Self {
        thrown(error)
    }
}

impl From<CallRefusal> for JsValue {
    fn from(refusal: CallRefusal) -> Self {
        match refusal {
            CallRefusal::Data(problem) => problem.into(),
            CallRefusal::Slot(error) => thrown(error),
            CallRefusal::Number(error) => thrown(error),
        }
    }
}

impl From<EdgeRefusal> for JsValue {
    fn from(refusal: EdgeRefusal) -> Self {
        match refusal {
            EdgeRefusal::Data(problem) => problem.into(),
            EdgeRefusal::Slot(error) => SlotError::from(error).into(),
        }
    }
}

/// `value` as the shell receives it, as its generated type (API-bridge-counts-index-builds,
/// *Exports*).
fn handed<T: Tsify + Serialize>(value: &T) -> Result<Ts<T>, CallRefusal> {
    Ts::from_rust(value).map_err(|_| malformed("the answer could not be handed back").into())
}

/// The size of a screen pixel, in world units, a query and a hit test take, or its refusal as the
/// shell's mistake where it is no finite number above zero, before any edge is flattened
/// (API-shell-mistake-refused-as-shells).
fn checked_pixel(pixel: f64) -> Result<f64, NumberError> {
    if pixel.is_finite() && pixel > 0.0 {
        Ok(pixel)
    } else {
        Err(NumberError::InvalidPixel)
    }
}

/// The world point `(x, y)` a hit test or a label's move takes, or its refusal as the shell's
/// mistake where a coordinate is NaN or infinite, before anything is hit or moved
/// (API-shell-mistake-refused-as-shells).
fn checked_point(x: f64, y: f64) -> Result<Point, NumberError> {
    if x.is_finite() && y.is_finite() {
        Ok(Point::new(x, y))
    } else {
        Err(NumberError::NonFinitePoint)
    }
}

/// The most UTF-16 code units of a text of node content or a label text, `MAX_TEXT`: the shell
/// hands over no more than one beyond it, so that a text of any length costs at most that much to
/// check.
#[wasm_bindgen(js_name = textLimit)]
pub fn text_limit() -> u32 {
    TEXT_LIMIT
}

/// The most UTF-16 code units of an identifier, `MAX_ID`: the shell hands over no more than one
/// beyond it.
#[wasm_bindgen(js_name = idLimit)]
pub fn id_limit() -> u32 {
    ID_LIMIT
}

/// The most UTF-16 code units of all identifiers of one load, `MAX_ID_UNITS`: the shell stops
/// reading a graph whose identifiers hold more, and hands over their count.
#[wasm_bindgen(js_name = idBudget)]
pub fn id_budget() -> u32 {
    MAX_ID_UNITS
}

/// Checks how many UTF-16 code units the identifiers of one load hold together.
#[wasm_bindgen(js_name = checkIdBudget)]
pub fn check_id_budget(units: f64) -> Result<(), GraphDataProblem> {
    graph_data::check_id_budget(units)
}

/// Checks how many nodes and edges a graph holds, before the shell copies any of them: at most
/// `MAX_ITEMS` of each. A count that is no whole number from 0 is no list's length.
#[wasm_bindgen(js_name = checkGraphSize)]
pub fn check_graph_size(nodes: f64, edges: f64) -> Result<(), GraphDataProblem> {
    graph_data::check_graph_size(nodes, edges)
}

/// The most UTF-16 code units of the strings of all content of one load, `MAX_CONTENT_UNITS`: the
/// shell stops reading a graph whose content holds more, and hands over their count.
#[wasm_bindgen(js_name = contentBudget)]
pub fn content_budget() -> u32 {
    MAX_CONTENT_UNITS
}

/// Checks how many UTF-16 code units the strings of content of one load hold together, `units`,
/// as the shell counted them while it read them, and names the node `node` whose string passed
/// the budget (API-bridge-counts-index-builds).
#[wasm_bindgen(js_name = checkContentBudget)]
pub fn check_content_budget(units: f64, node: &str) -> Result<(), GraphDataProblem> {
    graph_data::check_content_budget(node, units)
}

/// The space between a badge's text and its pill's left and right sides, in world units: the
/// engine's, by which the shell places the text on the pill the engine laid out
/// (REN-node-content-and-outline-hits).
#[wasm_bindgen(js_name = badgePaddingX)]
pub fn badge_padding_x() -> f64 {
    comb_engine::content::BADGE_PADDING_X
}

/// The space between a badge's text and its pill's top and bottom, in world units, as
/// `badgePaddingX`.
#[wasm_bindgen(js_name = badgePaddingY)]
pub fn badge_padding_y() -> f64 {
    comb_engine::content::BADGE_PADDING_Y
}

/// The thickness of the band a named region's name stands in, in world units: the engine's, by
/// which the shell draws the band the engine laid the region's regions out beside
/// (ARCH-regions-are-container-slots, *Name band*).
#[wasm_bindgen(js_name = bandThickness)]
pub fn band_thickness() -> f64 {
    comb_engine::graph::BAND
}

/// The most edge labels of one edge, `MAX_LABELS`: the shell hands over no more than one beyond
/// it (API-edges-dock-nodes-or-edges, *Edge labels*).
#[wasm_bindgen(js_name = labelLimit)]
pub fn label_limit() -> u32 {
    LABEL_LIMIT
}

/// The most rows of a node's content, `MAX_ROWS`: the shell hands over no more than one beyond
/// it.
#[wasm_bindgen(js_name = rowLimit)]
pub fn row_limit() -> u32 {
    ROW_LIMIT
}

/// The most columns of a row of a node's content, `MAX_COLUMNS`: the shell hands over no more
/// than one beyond it.
#[wasm_bindgen(js_name = columnLimit)]
pub fn column_limit() -> u32 {
    COLUMN_LIMIT
}

/// The most segments of a progress bar of a node's content, `MAX_SEGMENTS`: the shell hands over
/// no more than one beyond it.
#[wasm_bindgen(js_name = segmentLimit)]
pub fn segment_limit() -> u32 {
    SEGMENT_LIMIT
}

/// What a press hits (REN-node-content-and-outline-hits): a connector by the slot of its node and
/// its side, a label by the slot of its edge, a node by its slot and the element of its content
/// drawn there, where one is (REN-node-content-and-outline-hits), an edge by its slot, or nothing;
/// one generated value (API-bridge-counts-index-builds).
#[derive(Tsify, Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Hit {
    None,
    Connector {
        slot: u32,
        side: Side,
    },
    /// The edge label at `label`, its place in the list of labels of the edge in `slot`.
    Label {
        slot: u32,
        label: u32,
    },
    Node {
        slot: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[tsify(optional)]
        element: Option<ElementHit>,
    },
    Edge {
        slot: u32,
    },
    /// The line after the region in `slot`, between it and the next region of a division in the
    /// direction `divide` (REN-node-content-and-outline-hits, *Line between regions*).
    Line {
        slot: u32,
        divide: Divide,
    },
    /// A resize handle of the selected node in `slot` (REN-node-content-and-outline-hits).
    Handle {
        slot: u32,
        handle: ResizeHandle,
    },
}

/// A resize handle of a selected node, at a corner or the middle of a side
/// (API-edits-report-companion-moves, *Resizing*), as a hit names it and `resizeNode` takes it.
#[derive(Tsify, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ResizeHandle {
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
}

impl From<Handle> for ResizeHandle {
    fn from(handle: Handle) -> Self {
        match handle {
            Handle::TopLeft => Self::TopLeft,
            Handle::Top => Self::Top,
            Handle::TopRight => Self::TopRight,
            Handle::Right => Self::Right,
            Handle::BottomRight => Self::BottomRight,
            Handle::Bottom => Self::Bottom,
            Handle::BottomLeft => Self::BottomLeft,
            Handle::Left => Self::Left,
        }
    }
}

impl From<ResizeHandle> for Handle {
    fn from(handle: ResizeHandle) -> Self {
        match handle {
            ResizeHandle::TopLeft => Self::TopLeft,
            ResizeHandle::Top => Self::Top,
            ResizeHandle::TopRight => Self::TopRight,
            ResizeHandle::Right => Self::Right,
            ResizeHandle::BottomRight => Self::BottomRight,
            ResizeHandle::Bottom => Self::Bottom,
            ResizeHandle::BottomLeft => Self::BottomLeft,
            ResizeHandle::Left => Self::Left,
        }
    }
}

/// The parts the shell draws of a node's node shape, in the node's own coordinates, which
/// `shapeOf` hands back (API-bridge-counts-index-builds): each a primitive and how it is
/// painted.
#[derive(Tsify, Serialize, Debug, PartialEq)]
pub struct NodeShapeParts(pub Vec<ShapePart>);

/// The node slots and the edge slots of a removal, as `removalOf`, `removeNodes`, and `updateNode`
/// hand them back (API-bridge-counts-index-builds, *Exports*).
#[derive(Tsify, Serialize, Debug, Default, PartialEq, Eq)]
pub struct Removal {
    pub nodes: Vec<u32>,
    pub edges: Vec<u32>,
}

#[cfg(test)]
impl InnerRect {
    /// The rectangle `x, y, width, height`.
    const fn of([x, y, width, height]: [f64; 4]) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

#[cfg(test)]
impl NodeBox {
    /// The box `x, y, width, height`.
    const fn of([x, y, width, height]: [f64; 4]) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

impl Removal {
    /// The removal of the nodes `nodes` and the edges `edges`.
    fn of(nodes: &[u32], edges: &[u32]) -> Self {
        Self {
            nodes: nodes.to_vec(),
            edges: edges.to_vec(),
        }
    }
}

/// The rectangle a node lays its content out in, relative to its top-left corner, as `innerOf`
/// hands it back (API-bridge-counts-index-builds).
#[derive(Tsify, Serialize, Clone, Copy, Debug, PartialEq)]
pub struct InnerRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The box of a node in world coordinates, `x, y` its top-left corner, as `resizeNode` takes the
/// box it had at the press (API-edits-report-companion-moves, *Resizing*).
#[derive(Tsify, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct NodeBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Where a border node sits, as `borderOf` hands it back (ARCH-border-nodes-and-companions): the
/// slot of the node it rides, its side, and its offset along that side; and the slots of the
/// companions that ride it, in the order they ride it (ARCH-border-nodes-and-companions,
/// *Companion*).
#[derive(Tsify, Serialize, Clone, Debug, PartialEq)]
pub struct BorderPlace {
    pub on: u32,
    pub side: Side,
    pub offset: f64,
    pub companions: Vec<u32>,
}

/// The side and the offset a border node slid to, and the slots of the companions it took along
/// whose side or offset changed, as `slide` hands them back (ARCH-border-nodes-and-companions,
/// *Drag*, *Leader moves*).
#[derive(Tsify, Serialize, Clone, Debug, PartialEq)]
pub struct SidePlace {
    pub side: Side,
    pub offset: f64,
    pub moved: Vec<u32>,
}

/// A point in world coordinates, as `labelPoint` hands back the point of an edge label.
#[derive(Tsify, Serialize, Clone, Copy, Debug, PartialEq)]
pub struct WorldPoint {
    pub x: f64,
    pub y: f64,
}

/// The path parameter of an edge label and its distance along the normal there, as `moveLabel`
/// hands them back (G-6).
#[derive(Tsify, Serialize, Clone, Copy, Debug, PartialEq)]
pub struct LabelPlace {
    pub t: f64,
    pub offset: f64,
}

/// A part of a node shape's drawing: a content node shape's outline, which the shell fills and
/// borders or dashes; a line inside it, which the shell strokes in the border where it draws the
/// outline; a primitive filled in the near-black of a node's texts; or one stroked in it, `width`
/// wide.
#[derive(Tsify, Serialize, Debug, PartialEq)]
#[serde(tag = "paint", rename_all = "camelCase")]
pub enum ShapePart {
    Outline {
        primitive: ShapePrimitive,
    },
    Inside {
        primitive: ShapePrimitive,
    },
    Fill {
        primitive: ShapePrimitive,
    },
    Stroke {
        primitive: ShapePrimitive,
        width: f64,
    },
}

/// A primitive of a node shape's drawing, which the shell draws as the PixiJS primitive of its
/// kind: an ellipse and a circle about their centre `(x, y)`, a polygon of the points `x0, y0, x1,
/// y1, …`, closed or an open line.
#[derive(Tsify, Serialize, Debug, PartialEq)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ShapePrimitive {
    RoundedRectangle {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        radius: f64,
    },
    Rectangle {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    },
    Ellipse {
        x: f64,
        y: f64,
        half_width: f64,
        half_height: f64,
    },
    Circle {
        x: f64,
        y: f64,
        radius: f64,
    },
    Polygon {
        points: Vec<f64>,
        closed: bool,
    },
}

impl From<Primitive> for ShapePrimitive {
    fn from(primitive: Primitive) -> Self {
        match primitive {
            Primitive::RoundedRectangle {
                x,
                y,
                width,
                height,
                radius,
            } => Self::RoundedRectangle {
                x,
                y,
                width,
                height,
                radius,
            },
            Primitive::Rectangle {
                x,
                y,
                width,
                height,
            } => Self::Rectangle {
                x,
                y,
                width,
                height,
            },
            Primitive::Ellipse {
                x,
                y,
                half_width,
                half_height,
            } => Self::Ellipse {
                x,
                y,
                half_width,
                half_height,
            },
            Primitive::Circle { x, y, radius } => Self::Circle { x, y, radius },
            Primitive::Polygon { points, closed } => Self::Polygon { points, closed },
        }
    }
}

impl From<DrawnPart> for ShapePart {
    fn from(DrawnPart { paint, primitive }: DrawnPart) -> Self {
        let primitive = primitive.into();
        match paint {
            Paint::Outline => Self::Outline { primitive },
            Paint::Inside => Self::Inside { primitive },
            Paint::Fill => Self::Fill { primitive },
            Paint::Stroke(width) => Self::Stroke { primitive, width },
        }
    }
}

/// A rectangle in world coordinates, as a query asks for it.
#[derive(Tsify, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RectInput {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

/// One of the engine's two edge meshes, which `meshPtr` and `meshLen` read
/// (REN-moving-layer-follows-pinned-pixijs): the last query's, which `query` writes, or the moving
/// layer's, of the edges at the nodes a drag moves and of those an edit at the far level added,
/// which `meshAt` writes.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshOf {
    Query,
    Moving,
}

/// A buffer of an edge mesh, which `meshPtr` and `meshLen` read of the mesh a `MeshOf` names.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshBuffer {
    Positions,
    Distances,
    Colors,
    Dashes,
    Indices,
}

/// The level of detail a query serves (REN-virtualized-nested-scene).
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailLevel {
    Near,
    Middle,
    Far,
}

impl From<DetailLevel> for Level {
    fn from(level: DetailLevel) -> Self {
        match level {
            DetailLevel::Near => Self::Near,
            DetailLevel::Middle => Self::Middle,
            DetailLevel::Far => Self::Far,
        }
    }
}

/// The detail of a query's edge mesh (REN-virtualized-nested-scene): complete, or coarsened where
/// an edge was drawn as its chord, or left out, for the mesh budget or for memory.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshDetail {
    Complete,
    Coarsened,
}

impl From<Detail> for MeshDetail {
    fn from(detail: Detail) -> Self {
        match detail {
            Detail::Complete => Self::Complete,
            Detail::Coarsened => Self::Coarsened,
        }
    }
}

/// A trap on demand, in test mode only (API-trapped-engine-is-lost), so that the shell's tests
/// provoke the loss of the engine without depending on a trap the checks may close. The feature
/// `test-mode` builds it into the engine the tests run; the production build carries none of it,
/// and scripts/check-bundle.sh fails an engine file that names its export.
#[cfg(feature = "test-mode")]
mod trap {
    use std::sync::atomic::{AtomicBool, Ordering};

    static ARMED: AtomicBool = AtomicBool::new(false);

    /// Arms the trap: the next call of an `Engine` traps while it holds the engine. Exported
    /// without the glue, so that both builds share one glue.
    #[unsafe(no_mangle)]
    pub extern "C" fn comb_test_mode_trap() {
        ARMED.store(true, Ordering::Relaxed);
    }

    /// Traps, a WebAssembly `unreachable`, where the trap is armed.
    pub fn spring() {
        if ARMED.swap(false, Ordering::Relaxed) {
            std::process::abort();
        }
    }
}

/// Without the feature `test-mode`, no trap.
#[cfg(not(feature = "test-mode"))]
mod trap {
    #[inline(always)]
    pub const fn spring() {}
}

/// The engine's state as the shell sees it: the loaded graph, the content of its nodes and the
/// fonts it is laid out in (REN-node-content-and-outline-hits), and what the last query found.
#[wasm_bindgen]
#[derive(Default)]
pub struct Engine {
    graph: Graph,
    visible: Visible,
    ends: Vec<f32>,
    fonts: Fonts,
    /// The content of the nodes the graph holds and the code units of its strings
    /// (REN-node-content-and-outline-hits).
    content: ContentStore,
    /// Of the nodes the last query found at the near or middle level, in its order, the
    /// boundaries of each one's elements in `placed`.
    content_bounds: Vec<u32>,
    placed: Vec<Placed>,
    /// `x, y, width, height` of each element of `placed`, as the shell reads them.
    content_rects: Vec<f32>,
    /// The role and the drawn text of each element of `placed`.
    drawn: Drawn,
    /// Of the nodes the last query found at the near or middle level, in its order, the
    /// boundaries of each one's dash segments in `dashes`, and each segment's two ends `x0, y0,
    /// x1, y1` relative to its node (REN-node-shapes-cover-uml, *Outline*).
    dash_bounds: Vec<u32>,
    dashes: Vec<f32>,
    /// The edges at the nodes a drag moves and those an edit at the far level added, and their
    /// mesh, which `meshAt` writes (REN-moving-layer-follows-pinned-pixijs).
    moving_edges: Vec<u32>,
    moving: Mesh,
    /// The slots of the edges `drawnEdges` computed the ends of.
    drawn_edges: Vec<u32>,
}

#[wasm_bindgen]
impl Engine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the graph with a load, node slot `i` for its node `i` and edge slot `i` for its
    /// edge `i`, and returns the number of node slots. The nodes and the edges cross as columns
    /// (API-bridge-counts-index-builds), each in slot order, and serde-wasm-bindgen converts
    /// nothing of a load. Of the nodes: the identifiers as pieces of at most 2^28 UTF-16 code
    /// units, each ending where a value ends, with the boundaries across all pieces in UTF-16 code
    /// units, the numbers as `Float64Array`, a height its data gives with a byte that says whether
    /// it does, whether it is resizable as a byte, the node shapes as the codes of `NodeShapeCode`,
    /// the outlines as the codes of `OutlineCode` with the dash and the gap of a dashed one,
    /// per border node the slot it is attached to, its side, and its offset, per node which of its
    /// `x`, `y`, `container`, `side`, and `offset` it gives, with the identifier the first border
    /// node attached to no node names
    /// (ARCH-border-nodes-and-companions), per node whether it names a leader by `rides` and that
    /// leader's slot (ARCH-border-nodes-and-companions), the content as the columns of
    /// `ContentColumns`, a byte per row saying whether it is a separator among them, its texts
    /// in pieces as the identifiers are,
    /// with per text whether it is a text, and the first value the shell refused by its type, the
    /// index of its node, the code of its `NodeField`, and for a shape of content its row and
    /// column, or none. Each node is as high as its content lays out to in the fonts `setFont`
    /// handed over (REN-node-content-and-outline-hits). Of the edges: the identifiers, sources,
    /// targets, and label texts each as pieces with their boundaries, per label text whether it is
    /// a text; whether a label, its background, and a dash are present, as bytes; the label's `t`
    /// and offset, the background, the colour, and the dash and gap as `Float64Array`; the
    /// arrowhead and the sides as the codes of `ArrowCode` and `SideCode`; and the first value the
    /// shell refused by its type, the index of its edge and the code of its `EdgeField`, or none. A
    /// refused load leaves the loaded graph as it was.
    #[wasm_bindgen(js_name = loadGraph)]
    #[expect(
        clippy::too_many_arguments,
        reason = "one parameter per column, each a type wasm-bindgen hands over in one copy, \
                  or one per piece (API-bridge-counts-index-builds)"
    )]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "wasm-bindgen hands a list of strings over as an owned `Vec<String>` only"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one parameter per column, each named once more where the columns are gathered"
    )]
    pub fn load_graph(
        &mut self,
        ids: Vec<String>,
        id_bounds: &[u32],
        x: &[f64],
        y: &[f64],
        width: &[f64],
        has_height: &[u8],
        height: &[f64],
        shape: &[u8],
        outline: &[u8],
        outline_dash: &[f64],
        outline_gap: &[f64],
        has_container: &[u8],
        container: &[u32],
        is_container: &[u8],
        resizable: &[u8],
        divide: &[u8],
        region_ids: Vec<String>,
        region_id_bounds: &[u32],
        region_of: &[u32],
        region_size: &[f64],
        region_divide: &[u8],
        region_has_dash: &[u8],
        region_dash: &[f64],
        region_gap: &[f64],
        region_named: &[u8],
        region_names: Vec<String>,
        region_name_bounds: &[u32],
        has_attached: &[u8],
        attached: &[u32],
        side: &[u8],
        offset: &[f64],
        given: &[u8],
        attached_missing: Option<String>,
        has_rides: &[u8],
        rides: &[u32],
        row_bounds: Vec<u32>,
        element_bounds: Vec<u32>,
        separators: Vec<u8>,
        kinds: Vec<u8>,
        weights: Vec<f64>,
        roles: Vec<u8>,
        directions: Vec<u8>,
        colors: Vec<f64>,
        segment_bounds: Vec<u32>,
        fractions: Vec<f64>,
        segment_colors: Vec<f64>,
        texts: Vec<String>,
        text_bounds: Vec<u32>,
        text_valid: Vec<u8>,
        names: Vec<String>,
        name_bounds: Vec<u32>,
        name_valid: Vec<u8>,
        refused_at: Option<u32>,
        refused_field: Option<u32>,
        refused_row: Option<u32>,
        refused_column: Option<u32>,
        edge_ids: Vec<String>,
        edge_id_bounds: &[u32],
        sources: Vec<String>,
        source_bounds: &[u32],
        source_on_edge: &[u8],
        source_t: &[f64],
        targets: Vec<String>,
        target_bounds: &[u32],
        target_on_edge: &[u8],
        target_t: &[f64],
        label_bounds: &[u32],
        label_ids: Vec<String>,
        label_id_bounds: &[u32],
        label_texts: Vec<String>,
        label_text_bounds: &[u32],
        label_texts_valid: &[u8],
        label_t: &[f64],
        label_offset: &[f64],
        has_background: &[u8],
        background: &[f64],
        color: &[f64],
        has_dash: &[u8],
        dash: &[f64],
        gap: &[f64],
        arrow: &[u8],
        lightning: &[u8],
        source_side: &[u8],
        target_side: &[u8],
        edge_refused_at: Option<u32>,
        edge_refused_field: Option<u32>,
        edge_refused_label: Option<u32>,
    ) -> Result<u32, GraphDataProblem> {
        trap::spring();
        let refused = refused_of(refused_at, refused_field, refused_row, refused_column)?;
        let edges = EdgeColumns {
            ids: &edge_ids,
            id_bounds: edge_id_bounds,
            sources: &sources,
            source_bounds,
            source_on_edge,
            source_t,
            targets: &targets,
            target_bounds,
            target_on_edge,
            target_t,
            label_bounds,
            label_ids: &label_ids,
            label_id_bounds,
            label_texts: &label_texts,
            label_text_bounds,
            label_texts_valid,
            label_t,
            label_offset,
            has_background,
            background,
            color,
            has_dash,
            dash,
            gap,
            arrow,
            lightning,
            source_side,
            target_side,
            refused: edge_refused_of(edge_refused_at, edge_refused_field, edge_refused_label)?,
        };
        // The content's columns, which the engine keeps as they crossed, owned without a copy.
        let content = ContentData {
            row_bounds,
            element_bounds,
            separators,
            kinds,
            weights,
            roles,
            directions,
            colors,
            segment_bounds,
            fractions,
            segment_colors,
            texts,
            text_bounds,
            text_valid,
            names,
            name_bounds,
            name_valid,
            ..ContentData::default()
        };
        let nodes = NodeColumns {
            ids: &ids,
            id_bounds,
            x,
            y,
            width,
            has_height,
            height,
            shape,
            outline,
            outline_dash,
            outline_gap,
            has_container,
            container,
            is_container,
            resizable,
            divide,
            regions: RegionColumns {
                ids: &region_ids,
                id_bounds: region_id_bounds,
                of: region_of,
                size: region_size,
                divide: region_divide,
                has_dash: region_has_dash,
                dash: region_dash,
                gap: region_gap,
                named: region_named,
                names: &region_names,
                name_bounds: region_name_bounds,
            },
            has_attached,
            attached,
            side,
            offset,
            given,
            attached_missing: attached_missing.as_deref(),
            has_rides,
            rides,
            content: content.view(),
            refused,
        };
        let loaded = load_of(&nodes, &edges, &self.fonts)?;
        self.take_load(loaded, content, x.len(), region_of.len())
    }

    /// The texts the last `query` placed, as the shell draws them, one after another, which the
    /// boundaries of `contentTextBounds…` cut: each text, or as much of it as fits followed by an
    /// ellipsis, and an icon's registered name whole, which the shell draws as the image
    /// registered under it (REN-node-content-and-outline-hits). One copy per query, of the texts of
    /// the nodes it found alone.
    #[wasm_bindgen(js_name = contentTexts)]
    pub fn content_texts(&mut self) -> String {
        trap::spring();
        self.drawn.texts.clone()
    }

    /// The content of the node in `slot`, as the host application's type describes it: built when
    /// inspection or a change Comb tells asks for it, since the shell keeps none
    /// (REN-node-content-and-outline-hits). A slot that holds no node throws a `SlotError`.
    pub fn content(&mut self, slot: u32) -> Result<Ts<NodeContent>, CallRefusal> {
        trap::spring();
        if !self.graph.holds_node(slot) {
            return Err(CallRefusal::Slot(SlotError::NoNode { slot }));
        }
        Ts::from_rust(&self.content.content_of(slot))
            .map_err(|_| malformed("the content could not be handed back").into())
    }

    /// The inner rectangle of the node in `slot`, relative to its top-left corner, that its content
    /// is laid out in, a frame's tab: for inspection, which reports it (REN-node-shapes-cover-uml).
    /// A slot that holds no node throws a `SlotError`.
    #[wasm_bindgen(js_name = innerOf)]
    pub fn inner_of(&mut self, slot: u32) -> Result<Ts<InnerRect>, CallRefusal> {
        trap::spring();
        handed(&self.inner_rect(slot)?)
    }

    /// The parts the shell draws of the node shape of the node in `slot`, at the size the engine
    /// holds, in the node's own coordinates: for each view the shell draws anew
    /// (API-bridge-counts-index-builds). A slot that holds no node throws a `SlotError`.
    #[wasm_bindgen(js_name = shapeOf)]
    pub fn shape_of(&mut self, slot: u32) -> Result<Ts<NodeShapeParts>, CallRefusal> {
        trap::spring();
        let parts = self.parts_of(slot)?;
        Ts::from_rust(&parts).map_err(|_| malformed("the parts could not be handed back").into())
    }

    /// Hands over the metrics of the font the shell draws the texts of the role `role`, a
    /// `RoleCode`, with: the advance of the glyph of each code point of `codes` in `advances`,
    /// that of every other character, `fallback`, and its line height, all in world units. Every
    /// layout from then on uses it; the shell hands each over once, before the first load
    /// (REN-node-content-and-outline-hits). A role that names none, or metrics that do not pair up
    /// or are not finite numbers from 0 to 1,024, are refused with a `NumberError` `invalidFont`; a
    /// font that would lay a node or a region out past the world's limit with one
    /// `fontBeyondWorld`, naming its slot and the axis passed (ARCH-one-workspace-per-example,
    /// *World*). A refused font changes nothing.
    #[wasm_bindgen(js_name = setFont)]
    pub fn set_font(
        &mut self,
        role: u8,
        codes: &[u32],
        advances: &[f64],
        fallback: f64,
        line_height: f64,
    ) -> Result<(), CallRefusal> {
        trap::spring();
        let role = graph_data::role_of(role).ok_or(NumberError::InvalidFont)?;
        let font = Font::new(codes, advances, fallback, line_height)
            .map_err(|_| NumberError::InvalidFont)?;
        let fonts = self.fonts.clone();
        self.fonts.set(role, font);
        match self.laid_out_heights() {
            Ok(graph) => {
                self.graph = graph;
                Ok(())
            }
            Err(refusal) => {
                self.fonts = fonts;
                Err(refusal.into())
            }
        }
    }

    /// Checks the node `addNode` hands over as a load checks a node, its strings of content
    /// counted against the budget on from those the graph holds, and adds it into the container
    /// in the slot `container`, which the shell resolved, or onto the canvas for none, drawn and
    /// hit above every other node of its kind, and returns the slot the engine chose for it: the
    /// free slot freed last, or a new one after the highest (ARCH-engine-edits-nested-graph). A
    /// border node rides the node in the slot `attached`, which the shell resolved from its
    /// `attachedTo`, or names none (ARCH-border-nodes-and-companions), and a companion the border
    /// node in the slot `rides`, which the shell resolved from its `rides`, `u32::MAX` for an
    /// identifier the graph does not hold (ARCH-border-nodes-and-companions). A refused node leaves
    /// the graph as it was.
    #[wasm_bindgen(js_name = addNode)]
    pub fn add_node(
        &mut self,
        node: Ts<NodeInput>,
        container: Option<u32>,
        attached: Option<u32>,
        rides: Option<u32>,
    ) -> Result<u32, GraphDataProblem> {
        trap::spring();
        let node = node.to_rust().map_err(unshaped)?;
        self.add(&node, (container, attached, rides))
    }

    /// The height, in world units, the content of the node `heightOf` hands over lays out to at
    /// its width in the fonts the shell handed over, checked as `addNode` checks a node, named
    /// `""` and at the origin, and added to nothing (REN-node-content-and-outline-hits).
    #[wasm_bindgen(js_name = heightOf)]
    pub fn height_of(&self, node: Ts<NodeInput>) -> Result<f64, GraphDataProblem> {
        trap::spring();
        let node = node.to_rust().map_err(unshaped)?;
        Ok(f64::from(height_of(&node, &self.fonts)?))
    }

    /// Checks the patch `updateNode` hands over for the node `id` in `slot` and gives the node its
    /// new content and the height it lays out to, its edges re-placed
    /// (REN-node-content-and-outline-hits); the store merges the patch. `kept` names per region of
    /// the patch, depth first, the slot of the node's region of its identifier, which `api`
    /// resolved, or `u32::MAX`. It returns what went with the regions left out, and an empty
    /// `Removal` for a patch that sets no regions. A refused patch changes nothing; a slot that
    /// holds no node throws a `SlotError`.
    #[wasm_bindgen(js_name = updateNode)]
    pub fn update_node(
        &mut self,
        slot: u32,
        id: &str,
        patch: Ts<NodePatch>,
        kept: &[u32],
    ) -> Result<Ts<Removal>, CallRefusal> {
        trap::spring();
        let patch = patch.to_rust().map_err(unshaped)?;
        handed(&self.update_with(slot, id, &patch, kept)?)
    }

    /// Checks the edge `addEdge` hands over as a load checks an edge, refuses one from a node to
    /// itself unless `allow_loops` allows loops (API-edges-dock-nodes-or-edges), adds it between
    /// the node slots `source` and `target`, which the shell resolved, and returns the slot the
    /// engine chose for it (ARCH-engine-edits-nested-graph). A refused edge leaves the graph as
    /// it was; a slot of an end that holds no node throws a `SlotError`.
    #[wasm_bindgen(js_name = addEdge)]
    pub fn add_edge(
        &mut self,
        edge: Ts<EdgeInput>,
        source: u32,
        target: u32,
        allow_loops: bool,
    ) -> Result<u32, EdgeRefusal> {
        trap::spring();
        let edge = edge.to_rust().map_err(unshaped)?;
        add_edge_to(&mut self.graph, &edge, source, target, allow_loops)
    }

    /// Checks the patch `updateEdge` hands over for the edge `id` in `slot`, reading it once, as a
    /// load checks those fields, and gives the edge its new style and label placement; the store
    /// merges the patch, the rest of which the engine does not keep. A refused patch changes
    /// nothing; a slot that holds no edge throws a `SlotError`.
    #[wasm_bindgen(js_name = updateEdge)]
    pub fn update_edge(
        &mut self,
        slot: u32,
        id: &str,
        patch: Ts<EdgePatch>,
    ) -> Result<(), EdgeRefusal> {
        trap::spring();
        let patch = patch.to_rust().map_err(unshaped)?;
        update_edge_in(&mut self.graph, slot, id, patch)
    }

    /// Records the half width and half height of the pill of the label at `label` of the list of
    /// labels of the edge in `slot`, in world units, as the shell draws it; a label it has not
    /// measured is not hit (REN-node-content-and-outline-hits). A slot that holds no edge with a
    /// label there refuses it.
    #[wasm_bindgen(js_name = setLabelSize)]
    pub fn set_label_size(
        &mut self,
        slot: u32,
        label: u32,
        half_width: f64,
        half_height: f64,
    ) -> Result<(), SlotError> {
        trap::spring();
        Ok(self
            .graph
            .set_label_size(slot, label, half_width, half_height)?)
    }

    /// The world point of the label at `label` of the edge in `slot`, or none where it holds no
    /// edge with a label there.
    #[wasm_bindgen(js_name = labelPoint)]
    pub fn label_point(
        &mut self,
        slot: u32,
        label: u32,
    ) -> Result<Option<Ts<WorldPoint>>, CallRefusal> {
        trap::spring();
        self.label_at(slot, label).as_ref().map(handed).transpose()
    }

    /// Places the label at `label` of the edge in `slot` at the world point `(x, y)`, at the path
    /// parameter nearest it and its distance along the normal there, and returns the two (G-6);
    /// the edge's other labels stay. A slot that holds no edge with a label there
    /// refuses it with a `SlotError`, and a point that is not finite with a `NumberError`, before
    /// anything moves.
    #[wasm_bindgen(js_name = moveLabel)]
    pub fn move_label(
        &mut self,
        slot: u32,
        label: u32,
        x: f64,
        y: f64,
    ) -> Result<Ts<LabelPlace>, CallRefusal> {
        trap::spring();
        handed(&self.label_moved(slot, label, x, y)?)
    }

    /// The slots of the edges at the nodes in `slots`, in ascending order, as a removal of them
    /// would take along, named before anything is removed (ARCH-engine-edits-nested-graph). A
    /// slot that holds no node refuses the call.
    #[wasm_bindgen(js_name = edgesAt)]
    pub fn edges_at(&mut self, slots: &[u32]) -> Result<Vec<u32>, SlotError> {
        trap::spring();
        Ok(self.graph.edges_at(slots)?)
    }

    /// The node slots and the edge slots a removal of the nodes in `slots` would take along, named
    /// before anything is removed: the nodes, everything they hold at every depth, and every edge
    /// at any of them (ARCH-engine-edits-nested-graph). A slot that holds no node refuses the call.
    #[wasm_bindgen(js_name = removalOf)]
    pub fn removal_of(&mut self, slots: &[u32]) -> Result<Ts<Removal>, CallRefusal> {
        trap::spring();
        handed(&self.removal_named(slots)?)
    }

    /// Removes the nodes in `slots`, everything they hold at every depth, and every edge at any of
    /// them, and returns the slots of those nodes and edges; the slots go onto the free lists
    /// (ARCH-engine-edits-nested-graph). A slot that holds no node refuses the call, which then
    /// changes nothing.
    #[wasm_bindgen(js_name = removeNodes)]
    pub fn remove_nodes(&mut self, slots: &[u32]) -> Result<Ts<Removal>, CallRefusal> {
        trap::spring();
        handed(&self.nodes_removed(slots)?)
    }

    /// The slots of the edges in `slots`, in the order first named, and of every other edge that
    /// ends on one of them, in ascending order, as a removal of them would take along, named before
    /// anything is removed (API-edges-dock-nodes-or-edges, *Ends*). A slot that holds no edge
    /// refuses the call.
    #[wasm_bindgen(js_name = edgeRemovalOf)]
    pub fn edge_removal_of(&mut self, slots: &[u32]) -> Result<Vec<u32>, SlotError> {
        trap::spring();
        Ok(self.graph.edge_removal(slots)?)
    }

    /// Removes the edges in `slots` and every edge that ends on one of them, and returns the slots
    /// of all of them as `edgeRemovalOf` names them; the slots go onto the free list
    /// (ARCH-engine-edits-nested-graph, API-edges-dock-nodes-or-edges). A slot that holds no edge
    /// refuses the call, which then changes nothing.
    #[wasm_bindgen(js_name = removeEdges)]
    pub fn remove_edges(&mut self, slots: &[u32]) -> Result<Vec<u32>, SlotError> {
        trap::spring();
        Ok(self.graph.remove_edges(slots)?)
    }

    /// Moves the nodes in `slots` by `(dx, dy)`, their edges with them. A slot that holds no node
    /// throws a `SlotError`, and a delta that is not finite a `NumberError` `nonFiniteDelta`, which
    /// `TranslateError` names; either way nothing moves.
    pub fn translate(&mut self, slots: &[u32], dx: f32, dy: f32) -> Result<(), TranslateRefusal> {
        trap::spring();
        self.graph
            .translate(slots, dx, dy)
            .map_err(TranslateRefusal::from)
    }

    /// Puts the node in `slot` at the world position `(x, y)`, everything it holds with it: a drag
    /// taken back puts the node exactly where it lay at the press
    /// (API-edits-report-companion-moves, *Vetoes*). A slot that holds no node throws a
    /// `SlotError`, and a point that is not finite a `NumberError` `nonFinitePoint`; either way
    /// nothing moves.
    pub fn place(&mut self, slot: u32, x: f64, y: f64) -> Result<(), CallRefusal> {
        trap::spring();
        self.graph.place(slot, x, y).map_err(|error| match error {
            MoveError::Slot(error) => error.into(),
            MoveError::Position(PositionError::NonFinite) => NumberError::NonFinitePoint.into(),
        })
    }

    /// Resizes the node in `slot`, whose box was `from` at the press, by a
    /// drag of `handle` by `(dx, dy)` world units (API-edits-report-companion-moves, *Resizing*):
    /// the sides the handle pulls move by the drag, never so far that the node is less than 8
    /// world units a side, lower than its content needs, an actor and an hourglass their drawing
    /// and their content at the new width, or leaves out a box of the nodes that lie directly in
    /// it; a circle, a ringed circle, a crossed circle, and a cross stay as high as wide. The
    /// nodes it holds keep their world positions, and its height becomes the one its data gives;
    /// the buffers hold the box it now has. A slot that holds no node throws a `SlotError`, and a
    /// box or a drag that is not finite a `NumberError` `nonFinitePoint`; either way nothing
    /// changes.
    #[wasm_bindgen(js_name = resizeNode)]
    pub fn resize_node(
        &mut self,
        slot: u32,
        handle: Ts<ResizeHandle>,
        from: Ts<NodeBox>,
        dx: f64,
        dy: f64,
    ) -> Result<(), CallRefusal> {
        trap::spring();
        let handle: ResizeHandle = handle.to_rust().map_err(unshaped)?;
        let from = from.to_rust().map_err(unshaped)?;
        self.resize(slot, handle.into(), &from, [dx, dy])
    }

    /// The height the node in `slot` is given, by its data, a patch, or a resize, none where it is
    /// given none or the slot holds no node: what a resize released on the box it began at gives
    /// back through `giveHeight` (API-bridge-counts-index-builds).
    #[wasm_bindgen(js_name = givenHeight)]
    pub fn given_height(&self, slot: u32) -> Option<f32> {
        trap::spring();
        self.graph
            .holds_node(slot)
            .then(|| self.graph.given_height(slot))
            .flatten()
    }

    /// How often the engine built its spatial index since the graph was made, the load's build
    /// included; it wraps at 2^32. The benchmark reads it before and after a gesture to count the
    /// rebuilds the gesture's edits cost (ARCH-engine-edits-nested-graph).
    #[wasm_bindgen(js_name = indexBuilds)]
    pub fn index_builds(&self) -> u32 {
        trap::spring();
        self.graph.index_builds()
    }

    /// Gives the node in `slot` the height `given`, or none, as the height its data gives, its box
    /// and whether it is resizable as they are: a resize released on the box it began at gives
    /// back the height `givenHeight` read at the press, so that it changes nothing the host
    /// application is not told (API-bridge-counts-index-builds). A slot that holds no node throws a
    /// `SlotError`; a height that is NaN, infinite, or not above 0 a `NumberError`
    /// `invalidHeight`; and one that puts the node's far side past the world's limit a
    /// `NumberError` `heightBeyondWorld`, by the check a load refuses it by. Each changes nothing.
    #[wasm_bindgen(js_name = giveHeight)]
    pub fn give_height(&mut self, slot: u32, given: Option<f32>) -> Result<(), CallRefusal> {
        trap::spring();
        if !self.graph.holds_node(slot) {
            return Err(CallRefusal::Slot(SlotError::NoNode { slot }));
        }
        if let Some(height) = given {
            if !(height.is_finite() && height > 0.0) {
                return Err(NumberError::InvalidHeight.into());
            }
            let at = slot as usize * 2;
            let place = [self.graph.positions()[at], self.graph.positions()[at + 1]];
            let width = self.graph.sizes()[at];
            within_world("", place, [width, height], Naming::Own)
                .map_err(|_| NumberError::HeightBeyondWorld { slot })?;
        }
        let resizable = self.graph.is_resizable(slot);
        self.graph.set_sizing(slot, given, resizable)?;
        Ok(())
    }

    /// The regions of the node or region in `slot`, at every depth, each followed by its own, in
    /// the order of each division (ARCH-regions-are-container-slots); none for a slot that holds
    /// no node.
    #[wasm_bindgen(js_name = regionsOf)]
    pub fn regions_of(&self, slot: u32) -> Vec<u32> {
        trap::spring();
        if self.graph.holds_node(slot) {
            self.graph.regions_of(slot)
        } else {
            Vec::new()
        }
    }

    /// The size of the region in `slot` along the direction of its division, as the engine holds
    /// it apart from its extent, which the last region of a division stretches to the rest: what
    /// `api` tells the host application of a region's size (ARCH-regions-are-container-slots); none
    /// for a slot that holds no region.
    #[wasm_bindgen(js_name = regionSize)]
    pub fn region_size(&self, slot: u32) -> Option<f64> {
        trap::spring();
        self.graph.region_size(slot).map(f64::from)
    }

    /// The slot of the container or region the node in `slot` lies in, none for one on the canvas
    /// or a slot that holds no node (ARCH-engine-edits-nested-graph): where the engine chose a
    /// node's container, as a division moves what a node or a kept region held into its regions
    /// (ARCH-regions-are-container-slots), `api` reads it here.
    #[wasm_bindgen(js_name = containerOf)]
    pub fn container_of(&self, slot: u32) -> Option<u32> {
        trap::spring();
        let container = self.graph.container(slot);
        (self.graph.holds_node(slot) && container != CANVAS).then_some(container)
    }

    /// Moves the line after the region in `slot` to the world coordinate `to` along the direction
    /// of its division, as far as the regions beside it allow, and returns where it now stands
    /// (ARCH-regions-are-container-slots, *Lines*). A slot that holds no node, or no region with a
    /// region after it, throws a `LineRefusal`, the shell's own mistake; either way, and for a
    /// coordinate that is not finite, nothing moves.
    #[wasm_bindgen(js_name = moveLine)]
    pub fn move_line(&mut self, slot: u32, to: f64) -> Result<f64, LineRefusal> {
        trap::spring();
        Ok(self.graph.move_line(slot, to)?)
    }

    /// `name` as the band of a region `length` world units long draws it in the font of the role
    /// `title`: whole where it fits within the band's padding at both ends, else cut and followed
    /// by an ellipsis (ARCH-regions-are-container-slots, *Name band*).
    #[wasm_bindgen(js_name = bandName)]
    pub fn band_name(&self, name: &str, length: f64) -> String {
        trap::spring();
        let font = self.fonts.of(comb_engine::content::Role::Title);
        let room = (length - 2.0 * comb_engine::content::PADDING_X).max(0.0);
        let (end, cut) = comb_engine::content::cut(name, room, font);
        // The code units `cut` keeps, as whole characters.
        let mut units = 0;
        let mut drawn: String = name
            .chars()
            .take_while(|c| {
                units += c.len_utf16();
                units <= end as usize
            })
            .collect();
        if cut {
            drawn.push(comb_engine::content::ELLIPSIS);
        }
        drawn
    }

    /// Where the border node in `slot` sits: the slot of the node it rides, its side, and its
    /// offset along that side as the engine keeps it, held within the side's length when it was
    /// given; none for a slot that holds no border node (ARCH-border-nodes-and-companions).
    #[wasm_bindgen(js_name = borderOf)]
    pub fn border_of(&self, slot: u32) -> Result<Option<Ts<BorderPlace>>, CallRefusal> {
        trap::spring();
        self.border_place(slot).as_ref().map(handed).transpose()
    }

    /// Slides the border node in `slot` to the point of its node's outline nearest the world point
    /// `(x, y)`, onto the side of the box nearest that point, takes each of its companions to that
    /// side at its offset plus the companion's difference in `gaps`, held within the side's
    /// length, and returns its side, its offset, and the companions whose place changed
    /// (ARCH-border-nodes-and-companions, *Drag*, *Leader moves*). `gaps` holds the difference
    /// between each companion's offset and the leader's, in the order `borderOf` lists the
    /// companions, as a drag read them at its press; a companion past its end keeps the difference
    /// it has. A slot that holds no border node throws a `SlotError`, and a point or a difference
    /// that is not finite a `NumberError` `nonFinitePoint`; either way nothing moves.
    pub fn slide(
        &mut self,
        slot: u32,
        x: f64,
        y: f64,
        gaps: &[f64],
    ) -> Result<Ts<SidePlace>, CallRefusal> {
        trap::spring();
        handed(&self.slid(slot, x, y, gaps)?)
    }

    /// The slot of the container a drop of the node in `dragged` at the world point `(x, y)` lands
    /// in: of the containers whose outline holds the point, neither the node nor one it holds at
    /// any depth, the topmost; none for the canvas (API-edits-report-companion-moves, *Vetoes*). A
    /// slot that holds no node throws a `SlotError`, and a point that is not finite a
    /// `NumberError` `nonFinitePoint`.
    #[wasm_bindgen(js_name = containerAt)]
    pub fn container_at(
        &mut self,
        x: f64,
        y: f64,
        dragged: u32,
    ) -> Result<Option<u32>, CallRefusal> {
        trap::spring();
        let point = checked_point(x, y)?;
        Ok(self.graph.container_at(point, dragged)?)
    }

    /// Puts the node in `slot` into the container in the slot `container`, or onto the canvas for
    /// none, at the world position it has, and gives it the next rank, so that it is drawn and hit
    /// above every other node of its kind (ARCH-engine-edits-nested-graph, *Moving into a
    /// container*). A slot that holds no node throws a `SlotError`, and a container that holds no
    /// container, is divided into regions, or is the node or one it holds, a `ContainerError`;
    /// either way the graph stays as it was.
    #[wasm_bindgen(js_name = moveInto)]
    pub fn move_into(&mut self, slot: u32, container: Option<u32>) -> Result<(), MoveIntoRefusal> {
        trap::spring();
        Ok(self.graph.move_into(slot, container.unwrap_or(CANVAS))?)
    }

    /// Finds the nodes and edges that meet the rectangle and builds the mesh of the edges for
    /// `level`, where a screen pixel is `pixel` world units, within the mesh budget; at the near
    /// level also the edge labels within `label_reach` of it. Returns the detail of the mesh; the
    /// results are read through the `visible…` and `mesh…` buffers. A pixel that is not a finite
    /// number above zero is refused with a `NumberError` before any edge is flattened.
    pub fn query(
        &mut self,
        rect: Ts<RectInput>,
        level: DetailLevel,
        pixel: f64,
        label_reach: f64,
    ) -> Result<MeshDetail, CallRefusal> {
        trap::spring();
        let rect = rect.to_rust().map_err(unshaped)?;
        self.query_rect(&rect, level, pixel, label_reach)
    }

    /// Meshes every edge at the node slots `slots` and of the edge slots `also`, found by the last
    /// query or not, each once, in ascending slot order, as the last query meshed the edges it
    /// found, in `rect` at `level` where a screen pixel is `pixel` world units, relative to the
    /// last query's origin, within the mesh budget, and returns the mesh's detail: what a drag
    /// redraws of the nodes it moves and an edit of what it added, in the moving layer each frame
    /// (REN-moving-layer-follows-pinned-pixijs). The edges and their mesh are read through
    /// `movingEdges…`, `meshPtr`, and `meshLen`. A slot of `slots` that holds no node or of `also`
    /// that holds no edge throws a `SlotError`, and a pixel is checked as `query` checks it.
    #[wasm_bindgen(js_name = meshAt)]
    pub fn mesh_at(
        &mut self,
        slots: &[u32],
        also: &[u32],
        rect: Ts<RectInput>,
        level: DetailLevel,
        pixel: f64,
    ) -> Result<MeshDetail, CallRefusal> {
        trap::spring();
        let rect = rect.to_rust().map_err(unshaped)?;
        let at = MeshAt {
            rect: Rect::new(rect.min_x, rect.min_y, rect.max_x, rect.max_y),
            level: level.into(),
            pixel: checked_pixel(pixel)?,
            origin: self.visible.origin,
        };
        self.graph
            .mesh_at(slots, also, &at, &mut self.moving_edges, &mut self.moving)?;
        Ok(self.moving.detail.into())
    }

    /// Computes the ends of the edges the last query found and of those the last `meshAt` meshed,
    /// each once, in ascending slot order, read through the `drawnEdges…` and `edgeEnds…`
    /// buffers: for inspection, not for drawing (REN-moving-layer-follows-pinned-pixijs).
    #[wasm_bindgen(js_name = drawnEdges)]
    pub fn drawn_edges(&mut self) {
        trap::spring();
        self.drawn_edges.clear();
        self.drawn_edges.extend_from_slice(&self.visible.edges);
        self.drawn_edges.extend_from_slice(&self.moving_edges);
        self.drawn_edges.sort_unstable();
        self.drawn_edges.dedup();
        self.graph.edge_ends(&self.drawn_edges, &mut self.ends);
    }

    /// Where the buffer starts that `drawnEdges` writes the slots of the edges it computed the
    /// ends of into.
    #[wasm_bindgen(js_name = drawnEdgesPtr)]
    pub fn drawn_edges_ptr(&self) -> *const u32 {
        self.drawn_edges.as_ptr()
    }

    /// How many edge slots the last `drawnEdges` wrote.
    #[wasm_bindgen(js_name = drawnEdgesLen)]
    pub fn drawn_edges_len(&self) -> usize {
        self.drawn_edges.len()
    }

    /// What a press at the world point `(x, y)` hits where a screen pixel is `pixel` world units,
    /// at `level`: at the near and middle level, a resize handle of the node in `selected`, the
    /// selected node, where it is resizable, within 6 screen pixels; else where `connectors` asks
    /// for them, at the near and middle level, a connector
    /// within 8 screen pixels, of the node drawn on top; else, at the near level, the label whose
    /// measured pill holds the point; else the node drawn on top there, else the edge drawn on top
    /// within 4 screen pixels of its path, else nothing (REN-node-content-and-outline-hits). Of a
    /// node, the element of its content whose rectangle holds the point, of those drawn at `level`:
    /// at the near level every element, at the middle level the texts of role title, at the far
    /// level none (REN-node-content-and-outline-hits). A pixel is checked as `query` checks it, and
    /// a point that is not finite is refused, both with a `NumberError`.
    pub fn hit(
        &mut self,
        x: f64,
        y: f64,
        pixel: f64,
        level: DetailLevel,
        connectors: bool,
        selected: Option<u32>,
    ) -> Result<Ts<Hit>, CallRefusal> {
        trap::spring();
        let point = checked_point(x, y)?;
        let pixel = checked_pixel(pixel)?;
        let hit = self.hit_of(point, pixel, level, connectors, selected);
        Ts::from_rust(&hit).map_err(|_| malformed("the hit could not be handed back").into())
    }
}

impl Engine {
    /// Takes the load `loaded` of `nodes` nodes and `regions` regions, its content's columns
    /// `content`, and returns its number of node slots.
    fn take_load(
        &mut self,
        loaded: graph_data::Loaded,
        mut content: ContentData,
        nodes: usize,
        regions: usize,
    ) -> Result<u32, GraphDataProblem> {
        self.graph = loaded.graph;
        content.spans = loaded.spans;
        content.name_spans = loaded.name_spans;
        content.index_strings();
        self.content = ContentStore::of_load(content, loaded.units);
        // A region holds no content, and its name counts as content does
        // (ARCH-regions-are-container-slots).
        let slots = (nodes..nodes + regions).map(numbered);
        self.content
            .set_regions(slots.zip(loaded.names.iter().copied()));
        self.visible = Visible::default();
        slot(nodes + regions)
    }

    /// `resizeNode` of the handle read.
    fn resize(
        &mut self,
        slot: u32,
        handle: Handle,
        from: &NodeBox,
        by: [f64; 2],
    ) -> Result<(), CallRefusal> {
        let &NodeBox {
            x,
            y,
            width,
            height,
        } = from;
        if !self.graph.holds_node(slot) {
            return Err(CallRefusal::Slot(SlotError::NoNode { slot }));
        }
        // Never lower than its content needs at the width the drag leaves, from the content the
        // engine holds (`Graph::resize`).
        let from = Rect::new(x, y, x + width, y + height);
        self.graph
            .resize(slot, handle, &from, by)
            .map_err(|error| match error {
                MoveError::Slot(error) => CallRefusal::from(error),
                MoveError::Position(PositionError::NonFinite) => NumberError::NonFinitePoint.into(),
            })?;
        Ok(())
    }

    /// What a press at `point` hits, a resize handle of the node in `selected` first, as `hit`
    /// names it, from one call of the engine's hit test (REN-node-content-and-outline-hits).
    fn hit_of(
        &mut self,
        point: Point,
        pixel: f64,
        level: DetailLevel,
        connectors: bool,
        selected: Option<u32>,
    ) -> Hit {
        match self
            .graph
            .hit_at(point, pixel, level.into(), connectors, selected)
        {
            Some(Target::Handle(slot, handle)) => Hit::Handle {
                slot,
                handle: handle.into(),
            },
            Some(Target::Connector(slot, side)) => Hit::Connector {
                slot,
                side: side.into(),
            },
            Some(Target::Label(slot, label)) => Hit::Label { slot, label },
            Some(Target::Node(slot)) => Hit::Node {
                slot,
                element: self.element_at(slot, point, level),
            },
            Some(Target::Edge(slot)) => Hit::Edge { slot },
            Some(Target::Line(slot)) => {
                let divide = self.graph.divided(self.graph.container(slot));
                Hit::Line {
                    slot,
                    divide: if divide == Some(Axis::Down) {
                        Divide::Down
                    } else {
                        Divide::Across
                    },
                }
            }
            None => Hit::None,
        }
    }

    /// The edge mesh `meshPtr` and `meshLen` read of `of`.
    fn mesh_of(&self, of: MeshOf) -> &Mesh {
        match of {
            MeshOf::Query => &self.visible.mesh,
            MeshOf::Moving => &self.moving,
        }
    }

    /// `addNode` of `node`, read: its strings of content counted on from those the graph holds.
    fn add(
        &mut self,
        node: &NodeInput,
        nest: (Option<u32>, Option<u32>, Option<u32>),
    ) -> Result<u32, GraphDataProblem> {
        let units = self.content.units();
        let added = add_node_to(&mut self.graph, node, nest, &self.fonts, units)?;
        self.content.set(added.slot, added.content);
        let regions = self.graph.regions_of(added.slot);
        self.content
            .set_regions(regions.into_iter().zip(added.names));
        Ok(added.slot)
    }

    /// `updateNode` of the node `id` in `slot` by `patch`, read: its strings of content counted on
    /// from those the graph holds besides the node's.
    #[cfg(test)]
    fn update(&mut self, slot: u32, id: &str, patch: &NodePatch) -> Result<(), CallRefusal> {
        self.update_with(slot, id, patch, &[]).map(drop)
    }

    /// `updateNode` of the node `id` in `slot` by `patch`, read, the regions it keeps named by
    /// `kept`: checked and given to the graph by `graph_data`, to the store here, and answered as
    /// the export answers.
    fn update_with(
        &mut self,
        slot: u32,
        id: &str,
        patch: &NodePatch,
        kept: &[u32],
    ) -> Result<Removal, CallRefusal> {
        let held = self.content.held_by(&self.graph, slot);
        let updated = update_node_in(&mut self.graph, &self.fonts, slot, id, patch, kept, held)?;
        let divided = self.content.take(slot, updated);
        Ok(divided.map_or_else(Removal::default, |went| {
            Removal::of(&went.nodes, &went.edges)
        }))
    }

    /// The element of the content of the node in `slot` whose rectangle holds `point`, of those
    /// drawn at `level`, by the rule the query places them by (`drawn_at`,
    /// REN-node-content-and-outline-hits).
    fn element_at(&self, slot: u32, point: Point, level: DetailLevel) -> Option<ElementHit> {
        // The far level draws no element (`drawn_at`): no node is laid out for nothing.
        if level == DetailLevel::Far {
            return None;
        }
        let at = slot as usize * 2;
        let [x, y] = [0, 1].map(|axis| f64::from(self.graph.positions()[at + axis]));
        let size = [self.graph.sizes()[at], self.graph.sizes()[at + 1]];
        let (content, node) = self.content.of(slot);
        let (mut cells, mut rows, mut placed) = (Vec::new(), Vec::new(), Vec::new());
        content.element_at(
            node,
            (self.graph.shape(slot), size),
            &self.fonts,
            (point.x - x, point.y - y),
            level.into(),
            &mut cells,
            &mut rows,
            &mut placed,
        )
    }

    /// `query` of a rectangle already converted.
    fn query_rect(
        &mut self,
        rect: &RectInput,
        level: DetailLevel,
        pixel: f64,
        label_reach: f64,
    ) -> Result<MeshDetail, CallRefusal> {
        let pixel = checked_pixel(pixel)?;
        let rect = Rect::new(rect.min_x, rect.min_y, rect.max_x, rect.max_y);
        self.graph
            .query(&rect, level.into(), pixel, label_reach, &mut self.visible);
        // A query ends the moving layer it was meshed against, until the next `meshAt`.
        self.moving_edges.clear();
        self.moving.clear();
        self.lay_out_found(level);
        self.lay_dashes(level, &rect);
        Ok(self.visible.mesh.detail.into())
    }

    /// A copy of the graph in which every node, no region, is given its content as it lays out in
    /// the fonts as they are now, in slot order, as `set_content` gives it: its height, its edges
    /// and its place in the index moved along where it changed, and its regions laid out below its
    /// content (REN-node-content-and-outline-hits). Before each node is given its content, the
    /// boxes that gives are held to the world's limit (`Graph::laid_out`, `within_world`): its own,
    /// a border node's where it rides (`Graph::border_laid`), its regions', and those of the nodes
    /// it moves and the border nodes they carry. A box past it refuses the hand-over as
    /// `fontBeyondWorld`, naming the box's slot and the axis passed, and the graph is left as it
    /// was (ARCH-one-workspace-per-example, *World*; the human's decision of 2026-11-28). Each
    /// node is checked on the copy as the nodes before it laid it out, so that a node a region
    /// moves is held where it then lies.
    fn laid_out_heights(&self) -> Result<Graph, NumberError> {
        let mut graph = self.graph.clone();
        let slots = graph_data::numbered(graph.sizes().len() / 2);
        for slot in 0..slots {
            // A region takes its box from the node it divides (ARCH-regions-are-container-slots).
            if !graph.holds_node(slot) || graph.is_region(slot) {
                continue;
            }
            let (content, node) = self.content.of(slot);
            let laid = graph_data::content_of(content.laid(node, &self.fonts));
            let layout = graph
                .laid_out(slot, (laid, graph.given_height(slot)), None)
                .unwrap_or_else(|_| unreachable!("a node, as checked above no region"));
            let own = match graph.place_of(slot) {
                Some(place) => {
                    graph.border_laid(place.on, (place.side, place.offset), layout.node.1)
                }
                None => layout.node,
            };
            let regions = graph.regions_of(slot).into_iter().zip(layout.regions);
            let boxes = [(slot, own)].into_iter().chain(regions).chain(layout.moved);
            for (at_slot, (at, size)) in boxes {
                within_world("", at, size, Naming::Axis).map_err(|problem| match problem {
                    GraphDataProblem::BeyondWorld { field, .. } => NumberError::FontBeyondWorld {
                        slot: at_slot,
                        field,
                    },
                    _ => unreachable!("within_world refuses as beyondWorld alone"),
                })?;
            }
            graph.set_content(slot, laid).unwrap_or_else(|_| {
                unreachable!("a node, as checked above no region, takes content")
            });
        }
        Ok(graph)
    }

    /// Lays out the content of the nodes the last query found, at the near and the middle level,
    /// and places into the buffers of placed elements those drawn at `level` (`drawn_at`): at the
    /// middle level the texts of role title alone, at the rectangles the near level gives them; at
    /// the far level, which draws none, the buffers hold no node
    /// (REN-node-content-and-outline-hits, REN-virtualized-nested-scene).
    fn lay_out_found(&mut self, level: DetailLevel) {
        self.content_bounds.clear();
        self.placed.clear();
        self.drawn.clear();
        if level != DetailLevel::Far {
            self.content_bounds.push(0);
            let mut cells: Vec<Cell> = Vec::new();
            let mut rows = Vec::new();
            let mut laid = Vec::new();
            let sizes = self.graph.sizes();
            let level = level.into();
            // The containers first, then the other nodes, as the shell binds them.
            let found = self.visible.containers.iter().chain(&self.visible.nodes);
            for &slot in found {
                let at = slot as usize * 2;
                let frame = (self.graph.shape(slot), [sizes[at], sizes[at + 1]]);
                let (content, node) = self.content.of(slot);
                let fonts = &self.fonts;
                laid.clear();
                content.lay_out(node, frame, fonts, &mut cells, &mut rows, &mut laid);
                self.drawn.draw(content, node, &cells, &laid, level, fonts);
                let drawn = cells.iter().zip(&laid);
                let drawn = drawn.filter(|(cell, _)| drawn_at(&cell.element, level));
                self.placed.extend(drawn.map(|(_, at)| *at));
                self.content_bounds
                    .push(graph_data::numbered(self.placed.len()));
            }
        }
        self.content_rects.clear();
        for placed in &self.placed {
            let rect = [placed.x, placed.y, placed.width, placed.height];
            self.content_rects.extend(rect);
        }
    }
}

impl Engine {
    /// The inner rectangle of the node in `slot`, as `innerOf` hands it back.
    fn inner_rect(&mut self, slot: u32) -> Result<InnerRect, CallRefusal> {
        if !self.graph.holds_node(slot) {
            return Err(CallRefusal::Slot(SlotError::NoNode { slot }));
        }
        let at = slot as usize * 2;
        let size = [self.graph.sizes()[at], self.graph.sizes()[at + 1]];
        let (content, node) = self.content.of(slot);
        let (mut cells, mut rows) = (Vec::new(), Vec::new());
        let frame = (self.graph.shape(slot), size);
        let inner = content.inner(node, frame, &self.fonts, &mut cells, &mut rows);
        Ok(InnerRect {
            x: inner.x,
            y: inner.y,
            width: inner.width,
            height: inner.height,
        })
    }

    /// Where the border node in `slot` sits, as `borderOf` hands it back.
    fn border_place(&self, slot: u32) -> Option<BorderPlace> {
        if !self.graph.holds_node(slot) {
            return None;
        }
        self.graph.place_of(slot).map(|place| BorderPlace {
            on: place.on,
            side: place.side.into(),
            offset: place.offset,
            companions: self.graph.companions(slot).to_vec(),
        })
    }

    /// `slide` of the border node in `slot` towards the world point `(x, y)`, its companions at
    /// `gaps`, as it hands it back.
    fn slid(&mut self, slot: u32, x: f64, y: f64, gaps: &[f64]) -> Result<SidePlace, CallRefusal> {
        let point = checked_point(x, y)?;
        match self.graph.slide_kept(slot, point, gaps) {
            Ok(slid) => Ok(SidePlace {
                side: slid.place.side.into(),
                offset: slid.place.offset,
                moved: slid.moved,
            }),
            Err(AttachError::Slot(error)) => Err(error.into()),
            Err(AttachError::NotBorder { slot }) => Err(GraphSlotError::NoNode { slot }.into()),
            Err(AttachError::NonFinite) => Err(NumberError::NonFinitePoint.into()),
        }
    }

    /// The world point of the label at `label` of the edge in `slot`, as `labelPoint` hands it
    /// back.
    fn label_at(&self, slot: u32, label: u32) -> Option<WorldPoint> {
        self.graph
            .label_point(slot, label)
            .map(|p| WorldPoint { x: p.x, y: p.y })
    }

    /// `moveLabel` of the label at `label` of the edge in `slot` to `(x, y)`, as it hands it back.
    fn label_moved(
        &mut self,
        slot: u32,
        label: u32,
        x: f64,
        y: f64,
    ) -> Result<LabelPlace, CallRefusal> {
        let point = checked_point(x, y)?;
        let placed = self.graph.move_label(slot, label, point)?;
        Ok(LabelPlace {
            t: placed.t,
            offset: placed.offset,
        })
    }

    /// What a removal of the nodes in `slots` would take along, as `removalOf` hands it back.
    fn removal_named(&self, slots: &[u32]) -> Result<Removal, SlotError> {
        let (nodes, edges) = self.graph.removal(slots)?;
        Ok(Removal::of(&nodes, &edges))
    }

    /// `removeNodes` of the nodes in `slots`, as it hands back what it removed.
    fn nodes_removed(&mut self, slots: &[u32]) -> Result<Removal, SlotError> {
        let (nodes, edges) = self.graph.remove_nodes(slots)?;
        self.content.remove(&nodes);
        Ok(Removal::of(&nodes, &edges))
    }

    /// The parts of the node shape of the node in `slot`, as `shapeOf` hands them back, a frame's
    /// tab laid out as `innerOf` lays it out.
    fn parts_of(&self, slot: u32) -> Result<NodeShapeParts, CallRefusal> {
        if !self.graph.holds_node(slot) {
            return Err(CallRefusal::Slot(SlotError::NoNode { slot }));
        }
        let at = slot as usize * 2;
        let [width, height] = [0, 1].map(|axis| f64::from(self.graph.sizes()[at + axis]));
        let shape = self.graph.shape(slot);
        let (content, node) = self.content.of(slot);
        let (mut cells, mut rows) = (Vec::new(), Vec::new());
        let tab = content.tab(node, shape, &self.fonts, &mut cells, &mut rows);
        let mut parts = Vec::new();
        shape.parts(width, height, tab, &mut parts);
        Ok(NodeShapeParts(parts.into_iter().map(Into::into).collect()))
    }

    /// Lays the dashes of the dashed outlines of the nodes the last query found, at the near and
    /// the middle level, within `rect`, the query's rectangle, into the buffers of dashes, each
    /// node's in the order the shell binds them; at the far level, which draws no outline, the
    /// buffers hold no node (REN-node-shapes-cover-uml, *Outline*).
    fn lay_dashes(&mut self, level: DetailLevel, rect: &Rect) {
        self.dash_bounds.clear();
        self.dashes.clear();
        if level == DetailLevel::Far {
            return;
        }
        self.dash_bounds.push(0);
        let (mut points, mut segments) = (Vec::new(), Vec::new());
        let found = self.visible.containers.iter().chain(&self.visible.nodes);
        for &slot in found {
            if let Outline::Dashed(pattern) = self.graph.outline(slot) {
                let at = slot as usize * 2;
                let [x, y] = [0, 1].map(|axis| f64::from(self.graph.positions()[at + axis]));
                let size = [0, 1].map(|axis| f64::from(self.graph.sizes()[at + axis]));
                let clip = [
                    rect.min_x - x,
                    rect.min_y - y,
                    rect.max_x - x,
                    rect.max_y - y,
                ];
                segments.clear();
                self.graph.shape(slot).dashes(
                    (size[0], size[1]),
                    pattern.map(f64::from),
                    clip,
                    &mut points,
                    &mut segments,
                );
                self.dashes.extend(segments.iter().flatten());
            }
            self.dash_bounds
                .push(graph_data::numbered(self.dashes.len() / 4));
        }
    }
}

/// The buffers the shell reads, each as a pointer into WebAssembly memory and a length in values.
#[wasm_bindgen]
impl Engine {
    /// Where the positions buffer starts, which `loadGraph` and `translate` write: `x, y` per node
    /// slot.
    #[wasm_bindgen(js_name = positionsPtr)]
    pub fn positions_ptr(&self) -> *const f32 {
        self.graph.positions().as_ptr()
    }

    /// How many values the positions buffer holds: two per node slot.
    #[wasm_bindgen(js_name = positionsLen)]
    pub fn positions_len(&self) -> usize {
        self.graph.positions().len()
    }

    /// Where the sizes buffer starts, which `loadGraph`, `addNode`, and `updateNode` write:
    /// `width, height` per node slot, the height the node's content lays out to
    /// (REN-node-content-and-outline-hits).
    #[wasm_bindgen(js_name = sizesPtr)]
    pub fn sizes_ptr(&self) -> *const f32 {
        self.graph.sizes().as_ptr()
    }

    /// How many values the sizes buffer holds: two per node slot.
    #[wasm_bindgen(js_name = sizesLen)]
    pub fn sizes_len(&self) -> usize {
        self.graph.sizes().len()
    }

    /// Where the buffer starts that `query` writes, at the near and the middle level, the
    /// boundaries of the placed elements of each node it found into, one more than it found, in
    /// the order of the found node slots; at the far level it holds none.
    #[wasm_bindgen(js_name = contentBoundsPtr)]
    pub fn content_bounds_ptr(&self) -> *const u32 {
        self.content_bounds.as_ptr()
    }

    /// How many boundaries the buffer of placed elements' boundaries holds.
    #[wasm_bindgen(js_name = contentBoundsLen)]
    pub fn content_bounds_len(&self) -> usize {
        self.content_bounds.len()
    }

    /// Where the buffer starts that `query` writes, at the near and the middle level, the
    /// boundaries of the dash segments of each node it found into, one more than it found, in the
    /// order of the found node slots, none for a node whose outline is not dashed; at the far
    /// level it holds none (REN-node-shapes-cover-uml, *Outline*).
    #[wasm_bindgen(js_name = dashBoundsPtr)]
    pub fn dash_bounds_ptr(&self) -> *const u32 {
        self.dash_bounds.as_ptr()
    }

    /// How many boundaries the buffer of dash segments' boundaries holds.
    #[wasm_bindgen(js_name = dashBoundsLen)]
    pub fn dash_bounds_len(&self) -> usize {
        self.dash_bounds.len()
    }

    /// Where the buffer starts that `query` writes each dash segment's two ends into, `x0, y0, x1,
    /// y1` relative to its node's top-left corner, laid along its node's outline clockwise from the
    /// point nearest the top left corner of its box, within the query's rectangle.
    #[wasm_bindgen(js_name = dashesPtr)]
    pub fn dashes_ptr(&self) -> *const f32 {
        self.dashes.as_ptr()
    }

    /// How many values the buffer of dash segments holds: four per segment.
    #[wasm_bindgen(js_name = dashesLen)]
    pub fn dashes_len(&self) -> usize {
        self.dashes.len()
    }

    /// Where the buffer starts that `query` writes each placed element's rectangle into, `x, y,
    /// width, height` relative to its node's top-left corner, its node's elements in the order of
    /// its rows and theirs.
    #[wasm_bindgen(js_name = contentRectsPtr)]
    pub fn content_rects_ptr(&self) -> *const f32 {
        self.content_rects.as_ptr()
    }

    /// How many values the buffer of placed elements' rectangles holds: four per element.
    #[wasm_bindgen(js_name = contentRectsLen)]
    pub fn content_rects_len(&self) -> usize {
        self.content_rects.len()
    }

    /// Where the buffer starts that `query` writes, per placed element, the code of its
    /// `KindCode` into, which says how the shell draws it (REN-node-content-and-outline-hits).
    #[wasm_bindgen(js_name = contentKindsPtr)]
    pub fn content_kinds_ptr(&self) -> *const u8 {
        self.drawn.kinds.as_ptr()
    }

    /// How many values the buffer of kinds holds: one per placed element.
    #[wasm_bindgen(js_name = contentKindsLen)]
    pub fn content_kinds_len(&self) -> usize {
        self.drawn.kinds.len()
    }

    /// Where the buffer starts that `query` writes, per placed element, the code of the
    /// `RoleCode` whose font draws its text into, body for an action, and for an icon, whose line
    /// it lies in.
    #[wasm_bindgen(js_name = contentRolesPtr)]
    pub fn content_roles_ptr(&self) -> *const u8 {
        self.drawn.roles.as_ptr()
    }

    /// How many values the buffer of roles holds: one per placed element.
    #[wasm_bindgen(js_name = contentRolesLen)]
    pub fn content_roles_len(&self) -> usize {
        self.drawn.roles.len()
    }

    /// Where the buffer starts that `query` writes, per placed element, its colour as `0xRRGGBB`
    /// into: a badge's pill's, 0 for an element of no colour (REN-node-content-and-outline-hits).
    #[wasm_bindgen(js_name = contentColorsPtr)]
    pub fn content_colors_ptr(&self) -> *const u32 {
        self.drawn.colors.as_ptr()
    }

    /// How many values the buffer of colours holds: one per placed element.
    #[wasm_bindgen(js_name = contentColorsLen)]
    pub fn content_colors_len(&self) -> usize {
        self.drawn.colors.len()
    }

    /// Where the buffer starts that `query` writes, per placed element, the boundaries of the
    /// pieces of its bar in `contentBars…` into: one more than there are placed elements, a
    /// progress bar's segments and then its track, and no piece of another kind
    /// (REN-node-content-and-outline-hits).
    #[wasm_bindgen(js_name = contentBarBoundsPtr)]
    pub fn content_bar_bounds_ptr(&self) -> *const u32 {
        self.drawn.bar_bounds.as_ptr()
    }

    /// How many boundaries the buffer of the bars' boundaries holds.
    #[wasm_bindgen(js_name = contentBarBoundsLen)]
    pub fn content_bar_bounds_len(&self) -> usize {
        self.drawn.bar_bounds.len()
    }

    /// Where the buffer starts that `query` writes each piece of a bar into, its rectangle
    /// `x, y, width, height` relative to its node.
    #[wasm_bindgen(js_name = contentBarsPtr)]
    pub fn content_bars_ptr(&self) -> *const f32 {
        self.drawn.bars.as_ptr()
    }

    /// How many values the buffer of the bars' pieces holds: four per piece.
    #[wasm_bindgen(js_name = contentBarsLen)]
    pub fn content_bars_len(&self) -> usize {
        self.drawn.bars.len()
    }

    /// Where the buffer starts that `query` writes each piece's colour as `0xRRGGBB` into: a
    /// segment's, and 0 for a track, whose colour is the shell's.
    #[wasm_bindgen(js_name = contentBarColorsPtr)]
    pub fn content_bar_colors_ptr(&self) -> *const u32 {
        self.drawn.bar_colors.as_ptr()
    }

    /// How many values the buffer of the pieces' colours holds: one per piece.
    #[wasm_bindgen(js_name = contentBarColorsLen)]
    pub fn content_bar_colors_len(&self) -> usize {
        self.drawn.bar_colors.len()
    }

    /// Where the buffer starts that `query` writes, per placed element, the boundaries of its parts
    /// in `contentParts…` into: one more than there are placed elements, a metric's caption, value,
    /// and trend's text, and no part of another kind (REN-node-content-and-outline-hits).
    #[wasm_bindgen(js_name = contentPartBoundsPtr)]
    pub fn content_part_bounds_ptr(&self) -> *const u32 {
        self.drawn.part_bounds.as_ptr()
    }

    /// How many boundaries the buffer of the parts' boundaries holds.
    #[wasm_bindgen(js_name = contentPartBoundsLen)]
    pub fn content_part_bounds_len(&self) -> usize {
        self.drawn.part_bounds.len()
    }

    /// Where the buffer starts that `query` writes each part's rectangle into, `x, y, width,
    /// height` relative to its node.
    #[wasm_bindgen(js_name = contentPartsPtr)]
    pub fn content_parts_ptr(&self) -> *const f32 {
        self.drawn.parts.as_ptr()
    }

    /// How many values the buffer of the parts' rectangles holds: four per part.
    #[wasm_bindgen(js_name = contentPartsLen)]
    pub fn content_parts_len(&self) -> usize {
        self.drawn.parts.len()
    }

    /// Where the buffer starts that `query` writes where each part's text ends in `contentTexts`
    /// into, in UTF-16 code units: each part's text starts where the one before it in its element
    /// ends, the first where its element's text starts.
    #[wasm_bindgen(js_name = contentPartEndsPtr)]
    pub fn content_part_ends_ptr(&self) -> *const u32 {
        self.drawn.part_ends.as_ptr()
    }

    /// How many values the buffer of the parts' ends holds: one per part.
    #[wasm_bindgen(js_name = contentPartEndsLen)]
    pub fn content_part_ends_len(&self) -> usize {
        self.drawn.part_ends.len()
    }

    /// Where the buffer starts that `query` writes, per placed element, the boundaries of its
    /// arrows in `contentArrows…` into: one more than there are placed elements, a metric's one
    /// where its column holds it, and none of another kind (REN-node-content-and-outline-hits).
    #[wasm_bindgen(js_name = contentArrowBoundsPtr)]
    pub fn content_arrow_bounds_ptr(&self) -> *const u32 {
        self.drawn.arrow_bounds.as_ptr()
    }

    /// How many boundaries the buffer of the arrows' boundaries holds.
    #[wasm_bindgen(js_name = contentArrowBoundsLen)]
    pub fn content_arrow_bounds_len(&self) -> usize {
        self.drawn.arrow_bounds.len()
    }

    /// Where the buffer starts that `query` writes each arrow's triangle into, three points `x, y`
    /// relative to its node, drawn in its element's colour.
    #[wasm_bindgen(js_name = contentArrowsPtr)]
    pub fn content_arrows_ptr(&self) -> *const f32 {
        self.drawn.arrows.as_ptr()
    }

    /// How many values the buffer of the arrows holds: six per arrow.
    #[wasm_bindgen(js_name = contentArrowsLen)]
    pub fn content_arrows_len(&self) -> usize {
        self.drawn.arrows.len()
    }

    /// Where the buffer starts that `query` writes the boundaries of the drawn texts in
    /// `contentTexts`, in UTF-16 code units, into: one more than there are placed elements.
    #[wasm_bindgen(js_name = contentTextBoundsPtr)]
    pub fn content_text_bounds_ptr(&self) -> *const u32 {
        self.drawn.bounds.as_ptr()
    }

    /// How many boundaries the buffer of drawn texts' boundaries holds.
    #[wasm_bindgen(js_name = contentTextBoundsLen)]
    pub fn content_text_bounds_len(&self) -> usize {
        self.drawn.bounds.len()
    }

    /// Where the buffer starts that `query` writes the containers it found into, in the order they
    /// are drawn (ARCH-engine-edits-nested-graph).
    #[wasm_bindgen(js_name = visibleContainersPtr)]
    pub fn visible_containers_ptr(&self) -> *const u32 {
        self.visible.containers.as_ptr()
    }

    /// How many containers the last query found.
    #[wasm_bindgen(js_name = visibleContainersLen)]
    pub fn visible_containers_len(&self) -> usize {
        self.visible.containers.len()
    }

    /// Where the buffer starts that `query` writes the node slots it found into, the containers
    /// apart, by rank.
    #[wasm_bindgen(js_name = visibleNodesPtr)]
    pub fn visible_nodes_ptr(&self) -> *const u32 {
        self.visible.nodes.as_ptr()
    }

    /// How many node slots the last `query` wrote.
    #[wasm_bindgen(js_name = visibleNodesLen)]
    pub fn visible_nodes_len(&self) -> usize {
        self.visible.nodes.len()
    }

    /// Where the buffer starts that `query` writes the edge slots it found into.
    #[wasm_bindgen(js_name = visibleEdgesPtr)]
    pub fn visible_edges_ptr(&self) -> *const u32 {
        self.visible.edges.as_ptr()
    }

    /// How many edge slots the last `query` wrote.
    #[wasm_bindgen(js_name = visibleEdgesLen)]
    pub fn visible_edges_len(&self) -> usize {
        self.visible.edges.len()
    }

    /// Where the buffer starts that `drawnEdges` writes into: per edge slot the query before it
    /// found, `x, y` of its source end, then of its target end.
    #[wasm_bindgen(js_name = edgeEndsPtr)]
    pub fn edge_ends_ptr(&self) -> *const f32 {
        self.ends.as_ptr()
    }

    /// How many values the last `drawnEdges` wrote: four per edge, `x, y` of each of its two ends.
    #[wasm_bindgen(js_name = edgeEndsLen)]
    pub fn edge_ends_len(&self) -> usize {
        self.ends.len()
    }

    /// Where the buffer starts that `query` writes the edge slots of the labels it found into.
    #[wasm_bindgen(js_name = visibleLabelsPtr)]
    pub fn visible_labels_ptr(&self) -> *const u32 {
        self.visible.labels.as_ptr()
    }

    /// How many label slots the last `query` wrote.
    #[wasm_bindgen(js_name = visibleLabelsLen)]
    pub fn visible_labels_len(&self) -> usize {
        self.visible.labels.len()
    }

    /// Where the buffer starts that `query` writes the point of each label it found into: `x, y`
    /// per label slot, relative to the origin.
    #[wasm_bindgen(js_name = labelPointsPtr)]
    pub fn label_points_ptr(&self) -> *const f32 {
        self.visible.label_points.as_ptr()
    }

    /// How many values of label points the last `query` wrote: two per label slot.
    #[wasm_bindgen(js_name = labelPointsLen)]
    pub fn label_points_len(&self) -> usize {
        self.visible.label_points.len()
    }

    /// The `x` of the origin the last `query` wrote its vertex positions and label points
    /// relative to (API-bridge-counts-index-builds).
    #[wasm_bindgen(js_name = originX)]
    pub fn origin_x(&self) -> f64 {
        self.visible.origin.x
    }

    /// The `y` of the origin the last `query` wrote its vertex positions and label points
    /// relative to (API-bridge-counts-index-builds).
    #[wasm_bindgen(js_name = originY)]
    pub fn origin_y(&self) -> f64 {
        self.visible.origin.y
    }

    /// Where the buffer starts that `query` writes, per edge it found, in its order, the first of
    /// its vertex indices into (REN-moving-layer-follows-pinned-pixijs).
    #[wasm_bindgen(js_name = meshEdgeStartsPtr)]
    pub fn mesh_edge_starts_ptr(&self) -> *const u32 {
        self.visible.mesh.edge_starts.as_ptr()
    }

    /// How many edges the last `query` wrote the first vertex index of.
    #[wasm_bindgen(js_name = meshEdgeStartsLen)]
    pub fn mesh_edge_starts_len(&self) -> usize {
        self.visible.mesh.edge_starts.len()
    }

    /// Where the buffer starts that `meshAt` writes the slots of the edges it meshed into.
    #[wasm_bindgen(js_name = movingEdgesPtr)]
    pub fn moving_edges_ptr(&self) -> *const u32 {
        self.moving_edges.as_ptr()
    }

    /// How many edge slots the last `meshAt` wrote.
    #[wasm_bindgen(js_name = movingEdgesLen)]
    pub fn moving_edges_len(&self) -> usize {
        self.moving_edges.len()
    }

    /// Where the buffer `buffer` of the edge mesh `of` starts: the last query's, which `query`
    /// writes, or the moving layer's, which `meshAt` writes
    /// (REN-moving-layer-follows-pinned-pixijs).
    /// Fresh per read, since growing memory moves it (API-bridge-counts-index-builds).
    #[wasm_bindgen(js_name = meshPtr)]
    pub fn mesh_ptr(&self, of: MeshOf, buffer: MeshBuffer) -> *const u8 {
        let mesh = self.mesh_of(of);
        match buffer {
            MeshBuffer::Positions => mesh.positions.as_ptr().cast(),
            MeshBuffer::Distances => mesh.distances.as_ptr().cast(),
            MeshBuffer::Colors => mesh.colors.as_ptr().cast(),
            MeshBuffer::Dashes => mesh.dashes.as_ptr().cast(),
            MeshBuffer::Indices => mesh.indices.as_ptr().cast(),
        }
    }

    /// How many values the buffer `buffer` of that edge mesh holds: two per vertex of positions
    /// and of dashes, one of distances and of colours, three indices per triangle.
    #[wasm_bindgen(js_name = meshLen)]
    pub fn mesh_len(&self, of: MeshOf, buffer: MeshBuffer) -> usize {
        let mesh = self.mesh_of(of);
        match buffer {
            MeshBuffer::Positions => mesh.positions.len(),
            MeshBuffer::Distances => mesh.distances.len(),
            MeshBuffer::Colors => mesh.colors.len(),
            MeshBuffer::Dashes => mesh.dashes.len(),
            MeshBuffer::Indices => mesh.indices.len(),
        }
    }
}

// The tests of the exports: a query of a loaded graph, and the budget a load's limit must fit.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use comb_engine::stroke::MESH_BUDGET;
    use graph_data::tests::batch;
    use graph_data::{GraphBatch, graph_of};

    /// What the crate exports, by its names in TypeScript: the functions and methods, the
    /// constructor as `new Engine()`, and the enumerations.
    #[derive(Debug, Default, PartialEq)]
    struct Exported {
        calls: Vec<String>,
        enums: Vec<String>,
    }

    /// `name` in camel case, as wasm-bindgen names a function without a `js_name`.
    fn camel(name: &str) -> String {
        let mut parts = name.split('_');
        let first = parts.next().unwrap_or_default().to_owned();
        parts.fold(first, |mut camel, part| {
            let mut chars = part.chars();
            camel.extend(chars.next().map(|c| c.to_ascii_uppercase()));
            camel.push_str(chars.as_str());
            camel
        })
    }

    /// What a `wasm_bindgen` attribute names of the item it stands on.
    enum Named {
        Bare,
        As(String),
        Constructor,
    }

    /// What the attribute `#[wasm_bindgen` followed by `rest` names, at `at`; it panics on one it
    /// cannot read.
    fn named_by(rest: &str, at: &str) -> Named {
        match rest {
            "]" => Named::Bare,
            "(constructor)]" => Named::Constructor,
            _ => match rest
                .strip_prefix("(js_name = ")
                .and_then(|name| name.strip_suffix(")]"))
            {
                Some(name) => Named::As(name.to_owned()),
                None => panic!("an attribute this test cannot read at {at}"),
            },
        }
    }

    /// Records in `into` what the item on the line `line`, under `item` or no attribute, exports,
    /// at `at`, and whether it begins an exported `impl Engine` in `in_engine`; it panics on an
    /// item under an attribute it does not know and on a private method of an exported block.
    fn record(
        item: Option<Named>,
        line: &str,
        in_engine: &mut bool,
        into: &mut Exported,
        at: &str,
    ) {
        let (trimmed, free) = (line.trim(), !line.starts_with(' '));
        let function = trimmed
            .strip_prefix("pub fn ")
            .map(|rest| rest.split(['(', '<']).next().unwrap_or_default().to_owned());
        match (item, function) {
            (None, Some(name)) if *in_engine && !free => into.calls.push(camel(&name)),
            (None, _) => {
                let private = *in_engine && !free && trimmed.starts_with("fn ");
                assert!(!private, "a method this test cannot place at {at}");
            }
            (Some(Named::As(js)), Some(_)) => into.calls.push(js),
            (Some(Named::Bare), Some(name)) => into.calls.push(camel(&name)),
            (Some(Named::Constructor), Some(_)) if *in_engine => {
                into.calls.push("new Engine()".to_owned());
            }
            (Some(Named::Bare), None) if line == "impl Engine {" => *in_engine = true,
            (Some(Named::Bare), None) if line == "pub struct Engine {" => {}
            (Some(Named::Bare), None) if trimmed.starts_with("pub enum ") => {
                let name = trimmed["pub enum ".len()..].trim_end_matches([' ', '{']);
                into.enums.push(name.to_owned());
            }
            (Some(_), _) => panic!("an item under an attribute this test cannot read at {at}"),
        }
    }

    /// The exports of the source `source` of the file `file`: every item under a `wasm_bindgen`
    /// attribute, and every public method of an `impl Engine` under one. It panics on an attribute
    /// it cannot read and on an item under one it does not know, so that no export goes unread.
    fn exports_of(file: &str, source: &str, into: &mut Exported) {
        let (mut pending, mut in_engine, mut in_attribute) = (None, false, false);
        for (index, line) in source.lines().enumerate() {
            let at = format!("{file}:{}: {line:?}", index + 1);
            let trimmed = line.trim();
            // Another attribute over several lines, which ends at its closing line.
            if in_attribute {
                in_attribute = !trimmed.ends_with(")]");
            } else if let Some(rest) = trimmed.strip_prefix("#[wasm_bindgen") {
                assert!(pending.is_none(), "two attributes on one item at {at}");
                pending = Some(named_by(rest, &at));
            } else if trimmed.starts_with("#[") {
                in_attribute = !trimmed.ends_with(']');
            } else if !trimmed.is_empty() && !trimmed.starts_with("///") {
                if line == "}" {
                    in_engine = false;
                }
                record(pending.take(), line, &mut in_engine, into, &at);
            }
        }
        assert!(
            pending.is_none(),
            "an attribute on nothing at the end of {file}"
        );
    }

    /// The exports of every source file of the crate, in the order of their paths.
    fn exports() -> Exported {
        fn files(directory: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
            let entries = std::fs::read_dir(directory).expect("the crate's sources");
            for entry in entries {
                let path = entry.expect("an entry of the crate's sources").path();
                if path.is_dir() {
                    files(&path, found);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    found.push(path);
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut paths = Vec::new();
        files(&root, &mut paths);
        paths.sort();
        let mut exported = Exported::default();
        for path in paths {
            let source = std::fs::read_to_string(&path).expect("a source of the crate");
            exports_of(&path.display().to_string(), &source, &mut exported);
        }
        exported
    }

    /// The clause of the ADR of the bridge that begins with `start` and ends where `end` begins.
    fn clause<'a>(adr: &'a str, start: &str, end: &str) -> &'a str {
        let from = adr.find(start).expect("the clause");
        let to = from + adr[from..].find(end).expect("the clause after it");
        &adr[from..to]
    }

    /// The names `text` holds in backticks.
    fn spans(text: &str) -> Vec<&str> {
        text.split('`').skip(1).step_by(2).collect()
    }

    #[test]
    fn the_reader_of_exports_reads_bare_named_and_enumerated_exports() {
        // Verifies: API-bridge-counts-index-builds
        let mut exported = Exported::default();
        let source = [
            "#[wasm_bindgen]",
            "pub fn a_free() {}",
            "#[wasm_bindgen(js_name = bName)]",
            "pub fn b_name() {}",
            "#[wasm_bindgen]",
            "#[derive(Clone)]",
            "pub enum ACode {",
            "}",
            "#[wasm_bindgen]",
            "impl Engine {",
            "    pub fn c_method(&self) {}",
            "}",
            "impl Engine {",
            "    pub fn d_private(&self) {}",
            "}",
        ]
        .join("\n");
        exports_of("fixture", &source, &mut exported);
        let calls = ["aFree", "bName", "cMethod"].map(str::to_owned).to_vec();
        let enums = vec!["ACode".to_owned()];
        assert_eq!(exported, Exported { calls, enums });
    }

    #[test]
    #[should_panic(expected = "an attribute this test cannot read")]
    fn the_reader_of_exports_fails_on_an_attribute_it_cannot_read() {
        let source = [
            "#[wasm_bindgen]",
            "impl Engine {",
            "    #[wasm_bindgen(getter)]",
            "}",
        ];
        exports_of("fixture", &source.join("\n"), &mut Exported::default());
    }

    #[test]
    #[should_panic(expected = "an item under an attribute this test cannot read")]
    fn the_reader_of_exports_fails_on_an_item_it_cannot_read() {
        let source = ["#[wasm_bindgen]", "pub struct Other;"].join("\n");
        exports_of("fixture", &source, &mut Exported::default());
    }

    /// The names the clauses `named`, *Exports*, and `codes`, *Codes*, give an export that the
    /// crate does not export, of its `calls` and its `enums`: a call, a buffer, and a code's
    /// enumeration.
    fn unexported(named: &str, codes: &str, calls: &[String], enums: &[String]) -> Vec<String> {
        let called = spans(named)
            .into_iter()
            .filter_map(|span| span.split_once('(').map(|(name, _)| name))
            .filter(|name| !name.contains(' ') && !name.contains('<'));
        let buffers = named
            .split_once("`<name>Len`:")
            .expect("the buffers of *Exports*")
            .1;
        let buffered = spans(buffers).into_iter().filter(|span| {
            span.chars().all(char::is_alphanumeric) && span.starts_with(char::is_lowercase)
        });
        let coded = spans(codes).into_iter().filter(|span| {
            ["Code", "Field", "Bit"]
                .iter()
                .any(|end| span.ends_with(end))
        });
        let mut missing: Vec<String> = called
            .filter(|name| !calls.iter().any(|call| call == name))
            .map(str::to_owned)
            .collect();
        missing.extend(buffered.filter_map(|stem| {
            let both = ["Ptr", "Len"].map(|end| format!("{stem}{end}"));
            (!both.iter().all(|end| calls.contains(end))).then(|| format!("{stem}Ptr/Len"))
        }));
        missing.extend(
            coded
                .filter(|name| !enums.iter().any(|e| e == name))
                .map(str::to_owned),
        );
        missing
    }

    #[test]
    fn the_adr_names_every_export_of_the_bridge_crate_and_no_other() {
        // Verifies: API-bridge-counts-index-builds
        // An export the ADR does not name departs from it unseen, as `kept` once did, and one the
        // ADR names that the crate does not export leaves the clause untrue.
        let adr = include_str!("../../../docs/adr/API-bridge-counts-index-builds.md");
        let named = clause(adr, "- **Exports:**", "- **Origin:**");
        let codes = clause(adr, "- **Codes:**", "- **Errors:**");
        let Exported { calls, enums } = exports();
        for expected in [
            "textLimit",
            "new Engine()",
            "loadGraph",
            "content",
            "slide",
            "meshPtr",
        ] {
            assert!(
                calls.iter().any(|name| name == expected),
                "{expected} in {calls:?}"
            );
        }
        assert!(
            enums.iter().any(|name| name == "MeshOf") && enums.len() == 15,
            "{enums:?}"
        );
        // Each export named: a call by its call, a buffer by its name, an enumeration in either
        // clause.
        let unnamed_calls: Vec<&String> = calls
            .iter()
            .filter(|name| {
                let buffer = name
                    .strip_suffix("Ptr")
                    .or_else(|| name.strip_suffix("Len"));
                match buffer {
                    Some(stem) => !named.contains(&format!("`{stem}`")),
                    None if name.as_str() == "new Engine()" => !named.contains("`new Engine()`"),
                    None => !named.contains(&format!("`{name}(")),
                }
            })
            .collect();
        assert_eq!(
            unnamed_calls,
            Vec::<&String>::new(),
            "calls *Exports* does not name"
        );
        let unnamed_enums: Vec<&String> = enums
            .iter()
            .filter(|name| {
                ![named, codes]
                    .iter()
                    .any(|c| c.contains(&format!("`{name}`")))
            })
            .collect();
        assert_eq!(
            unnamed_enums,
            Vec::<&String>::new(),
            "enumerations no clause names"
        );
        let missing = unexported(named, codes, &calls, &enums);
        assert_eq!(
            missing,
            Vec::<String>::new(),
            "names in the ADR the crate does not export"
        );
    }

    #[test]
    fn a_freed_slot_is_refused_by_every_export_that_takes_slots_as_a_slot_beyond_the_graph() {
        // Verifies: ARCH-engine-edits-nested-graph
        let data = batch(
            &[("a", 0.0, 0.0), ("b", 300.0, 0.0), ("c", 600.0, 0.0)],
            &[("a-b", "a", "b"), ("b-c", "b", "c")],
        );
        let mut engine = Engine::new();
        engine.graph = graph_of(&data).unwrap();
        // Node c goes, and edge b-c, slot 1, with it: one node, slot 2, and edge 1.
        assert_eq!(engine.nodes_removed(&[2]), Ok(Removal::of(&[2], &[1])));
        for slot in [2, 9] {
            assert_eq!(
                engine.removal_named(&[0, slot]),
                Err(SlotError::NoNode { slot })
            );
            assert_eq!(
                engine.nodes_removed(&[0, slot]),
                Err(SlotError::NoNode { slot })
            );
            assert_eq!(
                engine.translate(&[0, slot], 1.0, 1.0),
                Err(TranslateRefusal::Slot(SlotError::NoNode { slot }))
            );
            let no_node = || CallRefusal::Slot(SlotError::NoNode { slot });
            assert_eq!(engine.place(slot, 1.0, 1.0), Err(no_node()));
            assert_eq!(engine.container_at(1.0, 1.0, slot), Err(no_node()));
            assert_eq!(
                engine.move_into(slot, None),
                Err(MoveIntoRefusal::Slot(SlotError::NoNode { slot }))
            );
        }
        for slot in [1, 9] {
            assert_eq!(
                engine.remove_edges(&[0, slot]),
                Err(SlotError::NoEdge { slot })
            );
        }
        assert_eq!(engine.graph.positions()[..4], [0.0, 0.0, 300.0, 0.0]);
        assert_eq!(engine.remove_edges(&[0]), Ok(vec![0]));
    }

    /// The engine of nodes a, b, and c, edge a-b, and freed slots of each kind that held what an
    /// export reads, with the batch it was loaded from: node 2, c, which held content and was
    /// resizable, with its border node 3 and its edges 1 and 2, the second of a measured label,
    /// and node 4, divided into regions 5 and 6; each node and region given a height of 90.
    fn freed() -> (Engine, GraphBatch) {
        use comb_engine::geometry::{Side as BoxSide, Sides};
        use comb_engine::graph::{EdgeSpec, End, LabelPlacement};
        use comb_engine::stroke::{Arrowhead, EdgeStyle};
        let data = batch(
            &[("a", 0.0, 0.0), ("b", 300.0, 0.0), ("c", 600.0, 0.0)],
            &[("a-b", "a", "b"), ("b-c", "b", "c")],
        );
        let mut engine = Engine::new();
        engine.graph = graph_of(&data).unwrap();
        let graph = &mut engine.graph;
        let label = LabelPlacement {
            t: 0.5,
            offset: 0.0,
        };
        let style = EdgeStyle {
            color: 0,
            dash: None,
            arrow: Arrowhead::None,
            lightning: false,
        };
        let labelled = EdgeSpec {
            sides: Sides::default(),
            source: End::Node(1),
            target: End::Node(2),
            labels: vec![label],
            style,
        };
        assert_eq!(graph.add_edge(labelled), Ok(2));
        assert_eq!(graph.set_label_size(2, 0, 20.0, 10.0), Ok(()));
        assert_eq!(
            graph.add_node_in(CANVAS, false, [0.0, 0.0, 10.0, 10.0]),
            Ok(3)
        );
        assert_eq!(graph.attach(3, 2, BoxSide::Right, 10.0), Ok(10.0));
        graph.set_sizing(2, Some(90.0), true).unwrap();
        assert_eq!(
            graph.add_node_in(CANVAS, false, [0.0, 400.0, 300.0, 200.0]),
            Ok(4)
        );
        let part = comb_engine::graph::Part {
            size: 100.0,
            ..comb_engine::graph::Part::default()
        };
        let parts = [part, part];
        let divided = graph.divide(
            4,
            Some(Axis::Across),
            &parts,
            comb_engine::graph::RegionSlots::Added,
        );
        assert_eq!(divided.unwrap().regions, [5, 6]);
        for slot in [3, 4, 5, 6] {
            graph.set_sizing(slot, Some(90.0), false).unwrap();
        }
        assert_eq!(engine.given_height(4), Some(90.0));
        assert_eq!(
            engine.nodes_removed(&[2, 4]),
            Ok(Removal::of(&[2, 4, 5, 6, 3], &[1, 2]))
        );
        (engine, data)
    }

    /// The rectangle of a mesh the moving layer makes, at the near level.
    const MESHED: MeshAt = MeshAt {
        rect: Rect {
            min_x: -1000.0,
            min_y: -1000.0,
            max_x: 1000.0,
            max_y: 1000.0,
        },
        level: Level::Near,
        pixel: 1.0,
        origin: Point { x: 0.0, y: 0.0 },
    };

    #[test]
    fn the_parts_of_a_freed_node_slot_are_refused_as_those_of_one_beyond_the_graph() {
        // Verifies: ARCH-engine-edits-nested-graph, API-bridge-counts-index-builds
        let (engine, _) = freed();
        for slot in [2, 3, 4, 5, 99] {
            let refused = CallRefusal::Slot(SlotError::NoNode { slot });
            assert_eq!(engine.parts_of(slot), Err(refused));
        }
        assert_eq!(engine.parts_of(0).map(|parts| parts.0.len()), Ok(1));
    }

    #[test]
    fn a_freed_node_slot_is_refused_or_answered_for_by_every_other_export_as_one_beyond_the_graph()
    {
        // Verifies: ARCH-engine-edits-nested-graph
        // The exports the first test leaves out, each called past the reading of its generated
        // values where it takes one, on each freed node slot and on slot 99 beyond the graph.
        use graph_data::tests::titled;
        let (mut engine, data) = freed();
        let no_node = |slot| CallRefusal::Slot(SlotError::NoNode { slot });
        let patch = NodePatch(vec![("content".to_owned(), titled("t").into())]);
        for slot in [2, 3, 4, 5, 99] {
            assert_eq!(engine.content(slot).err(), Some(no_node(slot)));
            assert_eq!(engine.inner_rect(slot), Err(no_node(slot)));
            let from = [0.0, 0.0, 300.0, 200.0];
            let resized = engine.resize(slot, Handle::Right, &NodeBox::of(from), [10.0, 0.0]);
            assert_eq!(resized, Err(no_node(slot)));
            assert_eq!(engine.slid(slot, 600.0, 0.0, &[]), Err(no_node(slot)));
            let updated = engine.update_with(slot, "c", &patch, &[]);
            assert_eq!(updated, Err(no_node(slot)));
            let moved = engine.move_line(slot, 50.0);
            assert_eq!(moved, Err(LineRefusal::NoNode { slot }));
            assert_eq!(engine.regions_of(slot), Vec::<u32>::new());
            assert_eq!(engine.border_place(slot), None);
            assert_eq!(engine.edges_at(&[0, slot]), Err(SlotError::NoNode { slot }));
            let (edges, mesh) = (&mut engine.moving_edges, &mut engine.moving);
            let meshed = engine.graph.mesh_at(&[0, slot], &[], &MESHED, edges, mesh);
            assert_eq!(meshed, Err(GraphSlotError::NoNode { slot }));
            let added = add_edge_to(&mut engine.graph, &data.edges[0], 0, slot, false);
            let refused = EdgeRefusal::Slot(GraphSlotError::NoNode { slot });
            assert_eq!(added, Err(refused));
            // No resize handle of a freed node, and a press where it lay finds what lies there.
            for at in [Point::new(600.0, 0.0), Point::new(605.0, 30.0)] {
                let pressed = engine.hit_of(at, 1.0, DetailLevel::Near, false, Some(slot));
                assert_eq!(pressed, Hit::None, "{at:?}");
            }
        }
    }

    #[test]
    fn a_freed_node_slot_has_no_height_given_and_takes_none_as_one_beyond_the_graph() {
        // Verifies: ARCH-engine-edits-nested-graph, API-bridge-counts-index-builds
        // Each freed slot held a height given, which it answers for no more.
        let (mut engine, _) = freed();
        for slot in [2, 3, 4, 5, 6, 99] {
            assert_eq!(engine.given_height(slot), None);
            let no_node = Err(CallRefusal::Slot(SlotError::NoNode { slot }));
            assert_eq!(engine.give_height(slot, None), no_node);
            assert_eq!(engine.give_height(slot, Some(90.0)), no_node);
        }
    }

    #[test]
    fn a_node_into_or_onto_a_freed_node_is_refused_as_into_or_onto_one_beyond_the_graph() {
        // Verifies: ARCH-engine-edits-nested-graph
        type Nest = fn(u32) -> (Option<u32>, Option<u32>, Option<u32>);
        let (mut engine, data) = freed();
        // A border node of c, which went.
        let mut pin = batch(&[("p", 0.0, 0.0)], &[]).nodes.remove(0);
        pin.x = None.into();
        pin.y = None.into();
        pin.attached_to = Some("c".to_owned()).into();
        pin.side = Some(Side::Right).into();
        pin.offset = Some(10.0).into();
        let nests: [(&NodeInput, u32, Nest); 2] = [
            (&data.nodes[0], 4, |s| (Some(s), None, None)),
            (&pin, 2, |s| (None, Some(s), None)),
        ];
        for (node, freed, nest) in nests {
            let beyond = engine.add(node, nest(99)).unwrap_err();
            assert_eq!(engine.add(node, nest(freed)), Err(beyond));
        }
        // A move into a freed container, as into one beyond the graph.
        for slot in [4, 99] {
            let refused = MoveIntoRefusal::Container(ContainerError::NoContainer { slot });
            assert_eq!(engine.move_into(0, Some(slot)), Err(refused));
        }
        assert_eq!(engine.graph.nodes_in_use(), 2);
    }

    #[test]
    fn a_freed_edge_slot_is_refused_or_answered_for_by_every_other_export_as_one_beyond_the_graph()
    {
        // Verifies: ARCH-engine-edits-nested-graph
        let (mut engine, _) = freed();
        for slot in [1, 2, 99] {
            let no_edge = || SlotError::NoEdge { slot };
            assert_eq!(engine.edge_removal_of(&[0, slot]), Err(no_edge()));
            assert_eq!(engine.set_label_size(slot, 0, 20.0, 10.0), Err(no_edge()));
            assert_eq!(engine.label_at(slot, 0), None);
            let moved = engine.label_moved(slot, 0, 450.0, 30.0);
            assert_eq!(moved, Err(CallRefusal::Slot(no_edge())));
            let updated = update_edge_in(&mut engine.graph, slot, "b-c", EdgePatch::default());
            let refused = EdgeRefusal::Slot(GraphSlotError::NoEdge { slot });
            assert_eq!(updated, Err(refused));
            let (edges, mesh) = (&mut engine.moving_edges, &mut engine.moving);
            let meshed = engine.graph.mesh_at(&[0], &[slot], &MESHED, edges, mesh);
            assert_eq!(meshed, Err(GraphSlotError::NoEdge { slot }));
        }
        assert_eq!(engine.graph.positions()[..4], [0.0, 0.0, 300.0, 0.0]);
    }

    #[test]
    fn a_move_into_a_divided_container_is_refused_and_one_into_its_region_taken() {
        // Verifies: ARCH-regions-are-container-slots, ARCH-engine-edits-nested-graph
        // Nodes a and b on the canvas, and container c over a, in slot 2.
        let mut engine = Engine::new();
        engine.graph = graph_of(&batch(&[("a", 0.0, 0.0), ("b", 900.0, 0.0)], &[])).unwrap();
        let shape = [-100.0, -100.0, 600.0, 400.0];
        assert_eq!(engine.graph.add_node_in(CANVAS, true, shape), Ok(2));
        assert_eq!(engine.move_into(0, Some(2)), Ok(()));
        let refused = |error| Err(MoveIntoRefusal::Container(error));
        // Divided into a region, c holds its region alone, which takes the node.
        let part = comb_engine::graph::Part {
            size: 50.0,
            ..comb_engine::graph::Part::default()
        };
        let divided = engine.graph.divide(
            2,
            Some(comb_engine::graph::Axis::Across),
            &[part],
            comb_engine::graph::RegionSlots::Added,
        );
        let region = divided.unwrap().regions[0];
        assert_eq!(engine.graph.container(0), region);
        assert_eq!(
            engine.move_into(1, Some(2)),
            refused(ContainerError::NoContainer { slot: 2 })
        );
        assert_eq!(engine.move_into(1, Some(region)), Ok(()));
    }

    #[test]
    fn a_drop_finds_its_container_and_a_move_into_one_refuses_what_cannot_take_the_node() {
        // Verifies: ARCH-engine-edits-nested-graph, API-shell-mistake-refused-as-shells
        // Nodes a and b on the canvas, and container c over a, added last, in slot 2.
        let mut engine = Engine::new();
        engine.graph = graph_of(&batch(&[("a", 0.0, 0.0), ("b", 900.0, 0.0)], &[])).unwrap();
        let shape = [-100.0, -100.0, 600.0, 400.0];
        assert_eq!(engine.graph.add_node_in(CANVAS, true, shape), Ok(2));
        assert_eq!(engine.container_at(10.0, 10.0, 0), Ok(Some(2)));
        // The container is never its own target, and beside it lies the canvas.
        assert_eq!(engine.container_at(10.0, 10.0, 2), Ok(None));
        assert_eq!(engine.container_at(800.0, 10.0, 0), Ok(None));
        let refused = |error| Err(MoveIntoRefusal::Container(error));
        let no_container = ContainerError::NoContainer { slot: 1 };
        assert_eq!(engine.move_into(0, Some(1)), refused(no_container));
        let in_itself = ContainerError::InItself { slot: 2 };
        assert_eq!(engine.move_into(2, Some(2)), refused(in_itself));
        assert_eq!(engine.move_into(0, Some(2)), Ok(()));
        // A node in it now, so the container takes it along to where it is placed.
        assert_eq!(
            engine.move_into(2, Some(0)),
            refused(ContainerError::NoContainer { slot: 0 })
        );
        assert_eq!(engine.place(2, 0.0, 0.0), Ok(()));
        assert_eq!(engine.graph.positions()[..2], [100.0, 100.0]);
        let refusal = || CallRefusal::Number(NumberError::NonFinitePoint);
        for bad in [f64::NAN, f64::INFINITY] {
            assert_eq!(engine.place(2, bad, 0.0), Err(refusal()));
            assert_eq!(engine.container_at(0.0, bad, 0), Err(refusal()));
        }
        assert_eq!(engine.graph.positions()[4..6], [0.0, 0.0]);
    }

    #[test]
    fn a_move_by_a_delta_that_is_not_finite_is_refused_after_its_slots_and_nothing_moves() {
        // Verifies: API-shell-mistake-refused-as-shells
        // A delta is the shell's own mistake, which crosses as `TranslateError`, the
        // `NumberError` of a delta, never as a problem of graph data.
        let mut engine = Engine::new();
        engine.graph = graph_of(&batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[])).unwrap();
        for (dx, dy) in [(f32::NAN, 1.0), (1.0, f32::INFINITY)] {
            assert_eq!(
                engine.translate(&[0, 1], dx, dy),
                Err(TranslateRefusal::Delta(TranslateError::NonFiniteDelta))
            );
            assert_eq!(
                engine.translate(&[0, 7], dx, dy),
                Err(TranslateRefusal::Slot(SlotError::NoNode { slot: 7 }))
            );
        }
        assert_eq!(engine.graph.positions(), [0.0, 0.0, 300.0, 0.0]);
    }

    /// An engine whose titles advance by 7 a glyph and whose ellipsis by 10, the body by 6, in
    /// lines 18 and 16 high.
    pub(crate) fn fonted() -> Engine {
        let mut engine = Engine::new();
        let ellipsis = [u32::from(comb_engine::content::ELLIPSIS)];
        let title = RoleCode::Title as u8;
        assert_eq!(
            engine.set_font(title, &ellipsis, &[10.0], 7.0, 18.0),
            Ok(())
        );
        let body = RoleCode::Body as u8;
        assert_eq!(engine.set_font(body, &ellipsis, &[9.0], 6.0, 16.0), Ok(()));
        engine
    }

    /// The query of the near level over `rect` on `engine`, where a pixel is a world unit.
    pub(crate) fn near(engine: &mut Engine, rect: [f64; 4]) {
        let [min_x, min_y, max_x, max_y] = rect;
        let rect = RectInput {
            min_x,
            min_y,
            max_x,
            max_y,
        };
        engine
            .query_rect(&rect, DetailLevel::Near, 1.0, 0.0)
            .unwrap();
    }

    /// The query of `level` over `rect` on `engine`, where a pixel is a world unit.
    fn query_at(engine: &mut Engine, rect: [f64; 4], level: DetailLevel) {
        let [min_x, min_y, max_x, max_y] = rect;
        let rect = RectInput {
            min_x,
            min_y,
            max_x,
            max_y,
        };
        engine.query_rect(&rect, level, 1.0, 0.0).unwrap();
    }

    #[test]
    fn a_pentagon_a_notch_a_note_and_a_frame_lay_their_content_out_in_their_inner_rectangle() {
        // Verifies: REN-node-shapes-cover-uml, API-bridge-counts-index-builds
        use graph_data::tests::{a_and, content, load_into, text};
        // Node `b` at (300, 0), 220 wide, of one title "Send" of 4 glyphs of 7: 64 high, its
        // title at the padding of 12 and 10 inside its inner rectangle. A frame 300 wide and 200
        // high lays it out in its tab, 4 × 7 and the padding wide and one line and the padding
        // high.
        let edges = graph_data::OwnedEdgeColumns::of([]);
        let cases = [
            (NodeShape::Pentagon, [0.0, 0.0, 188.0, 64.0]),
            (NodeShape::NotchedRectangle, [32.0, 0.0, 188.0, 64.0]),
            (NodeShape::Note, [0.0, 0.0, 220.0, 64.0]),
            (NodeShape::Frame, [0.0, 0.0, 52.0, 38.0]),
        ];
        for (shape, inner) in cases {
            let mut engine = fonted();
            let frame = shape == NodeShape::Frame;
            let nodes = a_and(|n| {
                n.shape = shape.into();
                n.width = if frame { 300.0 } else { 220.0 }.into();
                n.height = Some(if frame { 200.0 } else { 20.0 }).into();
                n.content = content(&[&[text(RoleCode::Title, "Send")]]).into();
            });
            assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2), "{shape:?}");
            let height = if frame { 200.0 } else { 64.0 };
            assert_eq!(engine.graph.sizes()[3], height, "{shape:?}");
            assert_eq!(engine.inner_rect(1), Ok(InnerRect::of(inner)), "{shape:?}");
            // The parts the shell draws: a frame's tab as `innerOf` lays it out, its lower right
            // corner cut by 8; the others' outline at their size
            // (API-bridge-counts-index-builds).
            let parts = engine.parts_of(1).unwrap().0;
            let [_, _, w, h] = inner;
            let tab = vec![0.0, h, w - 8.0, h, w, h - 8.0, w, 0.0];
            let outline = |parts: &[ShapePart]| match &parts[0] {
                ShapePart::Outline {
                    primitive: ShapePrimitive::Polygon { points, .. },
                } => points.iter().fold(0.0_f64, |m, &v| m.max(v)),
                ShapePart::Outline {
                    primitive: ShapePrimitive::Rectangle { width, .. },
                } => *width,
                other => panic!("{shape:?}: {other:?}"),
            };
            assert_eq!(
                outline(&parts),
                if frame { 300.0 } else { 220.0 },
                "{shape:?}"
            );
            if frame {
                let inside = ShapePart::Inside {
                    primitive: ShapePrimitive::Polygon {
                        points: tab,
                        closed: false,
                    },
                };
                assert_eq!(parts[1..], [inside], "{shape:?}");
            }
            near(&mut engine, [-10.0, -10.0, 700.0, 300.0]);
            let [x, y, width, _] = inner.map(|v| v as f32);
            assert_eq!(
                engine.content_rects[4..],
                [x + 12.0, y + 10.0, width - 24.0, 18.0],
                "{shape:?}"
            );
        }
        let mut engine = fonted();
        assert_eq!(
            engine.inner_rect(0),
            Err(CallRefusal::Slot(SlotError::NoNode { slot: 0 }))
        );
        assert_eq!(
            engine.parts_of(0),
            Err(CallRefusal::Slot(SlotError::NoNode { slot: 0 }))
        );
    }

    /// Node `b`, slot 1, 300 wide, of one title and given no height, resizable, with `change`
    /// made to it, dragged by its bottom down by 40 and back, which leaves it a height given;
    /// with the height it was given at the press.
    fn resized_by_its_bottom(change: impl FnOnce(&mut NodeInput)) -> (Engine, Option<f32>) {
        use graph_data::tests::{a_and, content, load_into, text};
        let mut engine = fonted();
        let nodes = a_and(|n| {
            n.width = 300.0.into();
            n.resizable = Some(true).into();
            n.content = content(&[&[text(RoleCode::Title, "Load")]]).into();
            change(n);
        });
        let edges = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        let given = engine.given_height(1);
        let [x, y] = [0, 1].map(|i| f64::from(engine.graph.positions()[2 + i]));
        let [w, h] = [0, 1].map(|i| f64::from(engine.graph.sizes()[2 + i]));
        let from = NodeBox::of([x, y, w, h]);
        for by in [[0.0, 40.0], [0.0, 0.0]] {
            assert_eq!(engine.resize(1, Handle::Bottom, &from, by), Ok(()));
        }
        assert!(engine.given_height(1).is_some());
        (engine, given)
    }

    #[test]
    fn a_height_given_back_after_a_resize_leaves_the_box_and_whether_it_is_resizable() {
        // Verifies: API-bridge-counts-index-builds
        use comb_engine::geometry::WORLD_LIMIT;
        let (mut engine, given) = resized_by_its_bottom(|_| {});
        assert_eq!(given, None);
        let sizes = engine.graph.sizes().to_vec();
        // The least height above 0, and the one whose far side lies on the world's limit.
        let least = f32::from_bits(1);
        let limit = WORLD_LIMIT as f32;
        for given in [None, Some(least), Some(limit), Some(90.0)] {
            assert_eq!(engine.give_height(1, given), Ok(()), "{given:?}");
            assert_eq!(engine.given_height(1), given);
            assert_eq!(engine.graph.sizes(), sizes.as_slice());
        }
        assert!(engine.graph.is_resizable(1));
    }

    #[test]
    fn a_height_given_back_that_is_not_above_zero_or_reaches_past_the_world_is_refused() {
        // Verifies: API-bridge-counts-index-builds
        use comb_engine::geometry::WORLD_LIMIT;
        let (mut engine, _) = resized_by_its_bottom(|_| {});
        let kept = engine.given_height(1);
        let sizes = engine.graph.sizes().to_vec();
        let invalid = Err(CallRefusal::Number(NumberError::InvalidHeight));
        for given in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -0.0, -1.0] {
            assert_eq!(engine.give_height(1, Some(given)), invalid, "{given}");
        }
        // The node lies at y 0: a far side just past the world's limit, and far past it.
        let beyond = Err(CallRefusal::Number(NumberError::HeightBeyondWorld {
            slot: 1,
        }));
        for given in [(WORLD_LIMIT as f32).next_up(), f32::MAX] {
            assert_eq!(engine.give_height(1, Some(given)), beyond, "{given}");
        }
        assert_eq!(engine.given_height(1), kept);
        assert_eq!(engine.graph.sizes(), sizes.as_slice());
    }

    #[test]
    fn a_node_near_the_far_end_of_the_world_takes_back_a_height_past_its_limit() {
        // Verifies: API-bridge-counts-index-builds
        use comb_engine::geometry::WORLD_LIMIT;
        // Node `b` at y -WORLD_LIMIT, given twice the limit, which a load takes since its far
        // side lies on the limit; a resize there leaves it a height given past the limit too.
        let limit = WORLD_LIMIT as f32;
        let (mut engine, given) = resized_by_its_bottom(|n| {
            n.y = (-WORLD_LIMIT).into();
            n.height = Some(2.0 * WORLD_LIMIT).into();
        });
        assert_eq!(given, Some(2.0 * limit));
        assert_eq!(engine.give_height(1, given), Ok(()));
        assert_eq!(engine.given_height(1), given);
        let past = (2.0 * limit).next_up();
        let beyond = Err(CallRefusal::Number(NumberError::HeightBeyondWorld {
            slot: 1,
        }));
        assert_eq!(engine.give_height(1, Some(past)), beyond);
        assert_eq!(engine.given_height(1), given);
    }

    #[test]
    fn a_frame_resized_lower_than_its_tab_stays_as_high_as_its_content() {
        // Verifies: REN-node-shapes-cover-uml
        use graph_data::tests::{a_and, content, load_into, text};
        // Node `b`, a frame 300 wide and 200 high of one title, resizable, dragged by its bottom
        // up past its top: never lower than its content, which its tab of one line lies within.
        let mut engine = fonted();
        let nodes = a_and(|n| {
            n.shape = NodeShape::Frame.into();
            n.width = 300.0.into();
            n.height = Some(200.0).into();
            n.resizable = Some(true).into();
            n.content = content(&[&[text(RoleCode::Title, "Load")]]).into();
        });
        let edges = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        let from = [300.0, 0.0, 300.0, 200.0];
        assert_eq!(
            engine.resize(1, Handle::Bottom, &NodeBox::of(from), [0.0, -500.0]),
            Ok(())
        );
        assert_eq!(engine.graph.sizes()[2..], [300.0, 64.0]);
        let tab = engine.inner_rect(1).unwrap();
        assert!(tab.height <= 64.0, "{tab:?}");
        // A drag of its right side sets its width alone.
        let from = [300.0, 0.0, 300.0, 64.0];
        assert_eq!(
            engine.resize(1, Handle::Right, &NodeBox::of(from), [-100.0, 0.0]),
            Ok(())
        );
        assert_eq!(engine.graph.sizes()[2..], [200.0, 64.0]);
    }

    #[test]
    fn an_actor_and_an_hourglass_lay_their_content_out_below_their_drawing_and_resize_above_both() {
        // Verifies: REN-node-shapes-cover-uml, REN-node-content-and-outline-hits
        use graph_data::tests::{a_and, content, load_into, text};
        // Node `b` at (300, 0), 220 wide, of one title "Send": its drawing 48 high at its top,
        // its content below it to its width, the title and its padding, 38 high, the node 86, at
        // least the least height of 64 as a whole (REN-node-shapes-cover-uml, *Height*).
        let edges = graph_data::OwnedEdgeColumns::of([]);
        for shape in [NodeShape::Actor, NodeShape::Hourglass] {
            let mut engine = fonted();
            let nodes = a_and(|n| {
                n.shape = shape.into();
                n.width = 220.0.into();
                n.height = Some(20.0).into();
                n.resizable = Some(true).into();
                n.content = content(&[&[text(RoleCode::Title, "Send")]]).into();
            });
            assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2), "{shape:?}");
            assert_eq!(engine.graph.sizes()[2..], [220.0, 86.0], "{shape:?}");
            assert_eq!(
                engine.inner_rect(1),
                Ok(InnerRect::of([0.0, 48.0, 220.0, 38.0])),
                "{shape:?}"
            );
            near(&mut engine, [-10.0, -10.0, 700.0, 300.0]);
            assert_eq!(
                engine.content_rects[4..],
                [12.0, 58.0, 196.0, 18.0],
                "{shape:?}"
            );
            // Dragged by its bottom up past its top: as high as its drawing and its content.
            let from = [300.0, 0.0, 220.0, 86.0];
            assert_eq!(
                engine.resize(1, Handle::Bottom, &NodeBox::of(from), [0.0, -500.0]),
                Ok(()),
                "{shape:?}"
            );
            assert_eq!(engine.graph.sizes()[2..], [220.0, 86.0], "{shape:?}");
            // Dragged by its corner, its width and its height each follow.
            assert_eq!(
                engine.resize(1, Handle::BottomRight, &NodeBox::of(from), [-20.0, 30.0]),
                Ok(()),
                "{shape:?}"
            );
            assert_eq!(engine.graph.sizes()[2..], [200.0, 116.0], "{shape:?}");
        }
        // Without content, an actor narrowed to 16 is as high as its drawing of 32 at least.
        let mut engine = fonted();
        let nodes = a_and(|n| {
            n.shape = NodeShape::Actor.into();
            n.width = 100.0.into();
            n.resizable = Some(true).into();
            n.content = crate::graph_data::ContentInput::new().into();
        });
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        assert_eq!(engine.graph.sizes()[2..], [100.0, 48.0]);
        let from = [300.0, 0.0, 100.0, 48.0];
        assert_eq!(
            engine.resize(1, Handle::BottomRight, &NodeBox::of(from), [-84.0, -500.0]),
            Ok(())
        );
        assert_eq!(engine.graph.sizes()[2..], [16.0, 32.0]);
    }

    #[test]
    fn a_separator_row_lays_out_as_a_line_across_the_inner_rectangle_between_its_rows() {
        // Verifies: REN-node-content-and-outline-hits, API-bridge-counts-index-builds
        use graph_data::tests::{a_and, load_into};
        // Node `b` at (300, 0), 100 wide: a title "Idle", a separator, and a body "entry".
        let mut rows = graph_data::ContentInput::new();
        rows.push(
            KindCode::Text,
            1.0,
            RoleCode::Title as u8,
            f64::NAN,
            Some("Idle"),
            None,
        );
        rows.end_row(false);
        rows.end_row(true);
        rows.push(
            KindCode::Text,
            1.0,
            RoleCode::Body as u8,
            f64::NAN,
            Some("entry"),
            None,
        );
        rows.end_row(false);
        let mut engine = fonted();
        let nodes = a_and(|n| n.content = rows.into());
        let edges = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        // Its rows of 18, 21, and 16 and the padding of 10 above and below.
        assert_eq!(engine.graph.sizes()[3], 75.0);
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        assert_eq!(engine.content_bounds, [0, 1, 4]);
        let kinds = [KindCode::Text, KindCode::Separator, KindCode::Text].map(|k| k as u8);
        assert_eq!(engine.drawn.kinds[1..], kinds);
        // The line, 1 high, across the whole inner rectangle 10 below the title's line, as the
        // one piece of its element.
        assert_eq!(engine.content_rects[8..12], [0.0, 38.0, 100.0, 1.0]);
        assert_eq!(engine.drawn.bar_bounds[2..4], [0, 1]);
        assert_eq!(engine.drawn.bars, [0.0, 38.0, 100.0, 1.0]);
        // Its rows as the host application's type describes them, the separator marked.
        assert_eq!(engine.content.content_of(1).1, [false, true, false]);
        // Drawn at the middle level too, beside the title, and hit at neither level.
        query_at(
            &mut engine,
            [-10.0, -10.0, 500.0, 200.0],
            DetailLevel::Middle,
        );
        let middle = [KindCode::Text, KindCode::Separator].map(|k| k as u8);
        assert_eq!(engine.drawn.kinds[1..], middle);
        assert_eq!(element(&engine, 1, 350.0, 38.5, DetailLevel::Near), None);
        let body = hit(2, 0, ElementKind::Text, None);
        assert_eq!(element(&engine, 1, 350.0, 55.0, DetailLevel::Near), body);
    }

    #[test]
    fn a_dashed_outline_is_laid_as_dash_segments_on_its_node_which_update_node_sets() {
        // Verifies: REN-node-shapes-cover-uml, API-bridge-counts-index-builds
        use graph_data::tests::{a_and, load_into};
        let mut engine = fonted();
        let nodes = a_and(|n| {
            n.shape = NodeShape::RoundedRectangle.into();
            n.outline = Some(graph_data::Outline::Dashed(Pair([6.0, 4.0]))).into();
        });
        let edges = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        let rect = [-10.0, -10.0, 500.0, 200.0];
        near(&mut engine, rect);
        // None for the solid node `a`; for `b`, 100 × 64, a dash for every 10 of its outline.
        let perimeter = 2.0 * (100.0 + 64.0) - 80.0 + core::f64::consts::TAU * 10.0;
        assert_eq!(engine.dash_bounds[..2], [0, 0]);
        let dashes = engine.dash_bounds[2] as usize;
        assert!(dashes as f64 >= (perimeter / 10.0).floor(), "{dashes}");
        assert_eq!(engine.dashes.len(), 4 * dashes);
        for value in &engine.dashes {
            assert!((-0.01..=100.01).contains(value), "{value}");
        }
        // At the far level, which draws no outline, none.
        query_at(&mut engine, rect, DetailLevel::Far);
        assert!(engine.dash_bounds.is_empty() && engine.dashes.is_empty());
        // `updateNode` draws it without an outline, then dashed again; a dash an edge's rule
        // refuses is refused by its field and changes nothing.
        let outline = |outline| {
            NodePatch(vec![(
                "outline".to_owned(),
                graph_data::PatchValue::Outline(Field(Some(outline))),
            )])
        };
        assert_eq!(
            engine.update(1, "b", &outline(graph_data::Outline::None)),
            Ok(())
        );
        assert_eq!(engine.graph.outline(1), Outline::None);
        near(&mut engine, rect);
        assert_eq!(engine.dash_bounds, [0, 0, 0]);
        let dashed = graph_data::Outline::Dashed(Pair([6.0, 4.0]));
        assert_eq!(engine.update(1, "b", &outline(dashed)), Ok(()));
        assert_eq!(engine.graph.outline(1), Outline::Dashed([6.0, 4.0]));
        let refused = graph_data::Outline::Dashed(Pair([0.0, 4.0]));
        assert_eq!(
            engine.update(1, "b", &outline(refused)),
            Err(CallRefusal::Data(GraphDataProblem::InvalidField {
                list: GraphList::Nodes,
                index: 0,
                id: Some("b".to_owned()),
                field: "outline".to_owned(),
                expected: "\"solid\", \"none\", or a dash pattern, or none".to_owned(),
            }))
        );
        assert_eq!(engine.graph.outline(1), Outline::Dashed([6.0, 4.0]));
    }

    #[test]
    fn a_node_s_content_lies_in_its_node_shape_s_inner_rectangle_and_is_hit_there() {
        // Verifies: REN-node-shapes-cover-uml
        use graph_data::tests::{TITLE, a_and, content, load_into, titled};
        // Node `b`, at (300, 0), a diamond 100 wide of one title: 64 high as a rectangle, so 128,
        // its inner rectangle (25, 32) 50 × 64, its title at the padding inside it.
        let mut engine = fonted();
        let nodes = a_and(|n| n.shape = NodeShape::Diamond.into());
        let edges = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        assert_eq!(engine.graph.sizes()[2..], [100.0, 128.0]);
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        assert_eq!(engine.content_bounds, [0, 1, 2]);
        assert_eq!(engine.content_rects[4..], [37.0, 42.0, 26.0, 18.0]);
        // The title is hit where it lies, not where a rectangle lays it out.
        let title = hit(0, 0, ElementKind::Text, None);
        assert_eq!(element(&engine, 1, 340.0, 50.0, DetailLevel::Near), title);
        assert_eq!(element(&engine, 1, 313.0, 15.0, DetailLevel::Near), None);
        // A patch of content to a circle is refused, and the circle kept.
        let nodes = a_and(|n| {
            n.shape = NodeShape::Circle.into();
            n.content = graph_data::ContentInput::new().into();
        });
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        let patch = NodePatch(vec![("content".to_owned(), titled("t").into())]);
        assert_eq!(
            engine.update(1, "b", &patch),
            Err(CallRefusal::Data(GraphDataProblem::ContentInFilledShape {
                node: "b".into()
            }))
        );
        assert_eq!(engine.graph.sizes()[2..], [100.0, 100.0]);
        // Once removed, its slot is refused as a slot that holds no node, not by the node shape
        // the circle held.
        engine.graph.remove_nodes(&[1]).unwrap();
        assert_eq!(
            engine.update(1, "b", &patch),
            Err(CallRefusal::Slot(SlotError::NoNode { slot: 1 }))
        );
        // A patch of a diamond's content lays it out to the diamond's height.
        let nodes = a_and(|n| n.shape = NodeShape::Diamond.into());
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        let two = content(&[&[TITLE], &[TITLE]]);
        let patch = NodePatch(vec![("content".to_owned(), two.into())]);
        assert_eq!(engine.update(1, "b", &patch), Ok(()));
        assert_eq!(
            engine.graph.sizes()[3],
            2.0 * (10.0 + 18.0 + 18.0 + 10.0 + 8.0)
        );
    }

    #[test]
    fn nodes_of_different_content_are_as_high_as_their_rows_and_are_hit_and_joined_there() {
        // Verifies: REN-node-content-and-outline-hits
        // Node `a`, 100 wide at (0, 0), holds one title; `b`, at (300, 0), five rows: a title and
        // four bodies, 10 + 18 + 4 * 16 + 10 = 102 high, and the edge from `a` enters it there.
        use graph_data::tests::{TITLE, b_of, load_into, text};
        let body = text(RoleCode::Body, "b");
        let mut engine = fonted();
        let mut nodes = b_of(&[&[TITLE], &[body], &[body], &[body], &[body]]);
        let edges = graph_data::OwnedEdgeColumns::of([Some(&graph_data::EdgeCells::from(
            &batch(&[], &[("e", "a", "b")]).edges[0],
        ))]);
        nodes.content.weights.iter_mut().for_each(|w| *w = 1.0);
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        assert_eq!(engine.graph.sizes(), [100.0, 64.0, 100.0, 102.0]);
        let hit = |engine: &mut Engine, x, y| {
            engine
                .graph
                .hit_at(Point::new(x, y), 1.0, Level::Near, false, None)
        };
        // Below `a`'s bottom, nothing; at the same height in `b`, `b`.
        assert_eq!(hit(&mut engine, 50.0, 90.0), None);
        assert_eq!(hit(&mut engine, 350.0, 90.0), Some(Target::Node(1)));
        assert_eq!(hit(&mut engine, 350.0, 103.0), None);
        let mut ends = Vec::new();
        engine.graph.edge_ends(&[0], &mut ends);
        assert_eq!(ends, [100.0, 32.0, 300.0, 51.0]);
        // The near level places every text, each relative to its node.
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        assert_eq!(engine.content_bounds, [0, 1, 6]);
        assert_eq!(
            engine.content_rects[..8],
            [12.0, 10.0, 76.0, 18.0, 12.0, 10.0, 76.0, 18.0]
        );
        assert_eq!(engine.content_rects[8..12], [12.0, 28.0, 76.0, 16.0]);
        // Each text drawn whole, with its role: `a`'s title "x", `b`'s title "t" and four bodies.
        assert_eq!(engine.drawn.texts, "xtbbbb");
        assert_eq!(engine.drawn.bounds, [0, 1, 2, 3, 4, 5, 6]);
        let (title, body) = (RoleCode::Title as u8, RoleCode::Body as u8);
        assert_eq!(engine.drawn.roles, [title, title, body, body, body, body]);
    }

    /// An engine of `a`, 100 wide at (0, 0), of one action, and `b` at (300, 0), of a title row and
    /// a row of a body beside an action, each 34 wide with a gap of 8: the body from x = 12, the
    /// action from 54, both from y = 28 to 44.
    fn with_actions() -> Engine {
        use graph_data::tests::{TITLE, action, load_into, named_content, text};
        let mut engine = fonted();
        let mut data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[]);
        data.nodes[0].content = named_content(&[&[action("Open", "first")]]).into();
        let body = (text(RoleCode::Body, "b"), None);
        let b = [
            [(TITLE, None)].as_slice(),
            &[body, action("Details", "details")],
        ];
        data.nodes[1].content = named_content(&b).into();
        let nodes = graph_data::OwnedColumns::of(data.nodes.iter().map(Some));
        let none = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &none), Ok(2));
        engine
    }

    /// The element `engine` hits in the node in `slot` at `(x, y)` at `level`.
    fn element(
        engine: &Engine,
        slot: u32,
        x: f64,
        y: f64,
        level: DetailLevel,
    ) -> Option<ElementHit> {
        engine.element_at(slot, Point::new(x, y), level)
    }

    /// Asserts that `got` holds `expected`, each within 1e-4.
    fn assert_close(got: &[f32], expected: &[f64]) {
        assert_eq!(got.len(), expected.len(), "{got:?}");
        let close = got
            .iter()
            .zip(expected)
            .all(|(got, want)| (f64::from(*got) - want).abs() <= 1e-4);
        assert!(close, "{got:?} against {expected:?}");
    }

    /// The element hit at `row` and `column`, of `kind`, naming `action`.
    fn hit(row: u32, column: u32, kind: ElementKind, action: Option<&str>) -> Option<ElementHit> {
        Some(ElementHit {
            row,
            column,
            kind,
            action: action.map(str::to_owned),
        })
    }

    #[test]
    fn actions_are_drawn_in_the_bodys_font_kept_as_given_and_a_patchs_hit_as_it_lays_out() {
        // Verifies: REN-node-content-and-outline-hits
        use graph_data::tests::{action, named_content};
        let mut engine = with_actions();
        // The near level draws the actions as actions, in the body's font.
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        let (t, a) = (KindCode::Text as u8, KindCode::Action as u8);
        assert_eq!(engine.drawn.kinds, [a, t, t, a]);
        let (title, body) = (RoleCode::Title as u8, RoleCode::Body as u8);
        assert_eq!(engine.drawn.roles, [body, title, body, body]);
        // "Details" in a column of 34 keeps four of the body's glyphs of 6 beside its
        // ellipsis of 9.
        assert_eq!(engine.drawn.texts, "OpentbDeta\u{2026}");
        // Its content, built when asked, holds the action as the host application gave it.
        let details = ContentElement::Action {
            text: "Details".to_owned(),
            id: "details".to_owned(),
            weight: Some(1.0),
        };
        assert_eq!(engine.content.content_of(1).0[1][1], details);
        // A patch's content is hit as it lays out, its names its own.
        let patch = NodePatch(vec![(
            "content".to_owned(),
            named_content(&[&[action("Next", "next")]]).into(),
        )]);
        engine.update(1, "b", &patch).unwrap();
        assert_eq!(
            element(&engine, 1, 320.0, 15.0, DetailLevel::Near),
            hit(0, 0, ElementKind::Action, Some("next"))
        );
    }

    #[test]
    fn a_point_in_a_node_hits_the_element_drawn_there_and_an_action_its_identifier() {
        // Verifies: REN-node-content-and-outline-hits
        let engine = with_actions();
        let at = |slot, x, y, level| element(&engine, slot, x, y, level);
        let close = DetailLevel::Near;
        assert_eq!(
            at(1, 370.0, 30.0, close),
            hit(1, 1, ElementKind::Action, Some("details"))
        );
        assert_eq!(
            at(1, 320.0, 30.0, close),
            hit(1, 0, ElementKind::Text, None)
        );
        assert_eq!(
            at(1, 320.0, 15.0, close),
            hit(0, 0, ElementKind::Text, None)
        );
        // The gap between the body and the action, the padding, and below the rows: none.
        for (x, y) in [(350.0, 30.0), (305.0, 15.0), (320.0, 50.0)] {
            assert_eq!(at(1, x, y, close), None, "({x}, {y})");
        }
        // `a`'s action names its own identifier, before `b`'s in the column of names.
        assert_eq!(
            at(0, 50.0, 15.0, close),
            hit(0, 0, ElementKind::Action, Some("first"))
        );
        // The middle level draws the title alone, and the far level nothing.
        let middle = DetailLevel::Middle;
        assert_eq!(
            at(1, 320.0, 15.0, middle),
            hit(0, 0, ElementKind::Text, None)
        );
        assert_eq!(at(1, 370.0, 30.0, middle), None);
        assert_eq!(at(0, 50.0, 15.0, middle), None);
        assert_eq!(at(1, 320.0, 15.0, DetailLevel::Far), None);
    }

    #[test]
    fn a_badge_is_drawn_on_its_colour_kept_as_given_and_hit_on_its_pill_alone() {
        // Verifies: REN-node-content-and-outline-hits, API-bridge-counts-index-builds
        // `b`, 100 wide at (300, 0), holds a title row and a badge "Done" on 0x22C55E below it:
        // its pill from (12, 28), the four glyphs of the body's 6 and 8 either side, 40 × 22.
        use graph_data::tests::{badged, load_into};
        let mut engine = fonted();
        let mut data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[]);
        let green = 0x22_c55e;
        data.nodes[1].content = badged(Some("Done"), f64::from(green)).into();
        let nodes = graph_data::OwnedColumns::of(data.nodes.iter().map(Some));
        let none = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &none), Ok(2));
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        let (t, b) = (KindCode::Text as u8, KindCode::Badge as u8);
        assert_eq!(engine.drawn.kinds, [t, t, b]);
        let (title, body) = (RoleCode::Title as u8, RoleCode::Body as u8);
        assert_eq!(engine.drawn.roles, [title, title, body]);
        assert_eq!(engine.drawn.colors, [0, 0, green]);
        assert_eq!(engine.drawn.texts, "xBetDone");
        assert_eq!(engine.content_rects[8..], [12.0, 28.0, 40.0, 22.0]);
        // Its content, built when asked, holds the badge as the host application gave it.
        let badge = ContentElement::Badge {
            text: "Done".to_owned(),
            color: green,
            weight: Some(1.0),
        };
        assert_eq!(engine.content.content_of(1).0[1], [badge]);
        // A press on the pill hits the badge; beside it in its column, none; at the middle level,
        // where no badge is drawn, none.
        let at = |x, y, level| element(&engine, 1, x, y, level);
        assert_eq!(
            at(320.0, 35.0, DetailLevel::Near),
            hit(1, 0, ElementKind::Badge, None)
        );
        assert_eq!(at(360.0, 35.0, DetailLevel::Near), None);
        assert_eq!(at(320.0, 35.0, DetailLevel::Middle), None);
        assert_eq!(at(320.0, 35.0, DetailLevel::Far), None);
    }

    #[test]
    fn a_progress_bar_is_drawn_as_its_segments_and_track_kept_as_given_and_hit_across_its_line() {
        // Verifies: REN-node-content-and-outline-hits, API-bridge-counts-index-builds
        // `b`, 100 wide at (300, 0), holds a title row and a progress bar of 0.3 green and 0.2
        // grey below it: its cell from (12, 28), 76 × 16, its bar 8 high from 32, the segments
        // 22.8 and 15.2 long from 12, and the track the remaining 38.
        use graph_data::tests::{load_into, progressed};
        let mut engine = fonted();
        let mut data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[]);
        let (green, grey) = (0x22_c55e, 0x9c_a3af);
        let segments = [(0.3, f64::from(green)), (0.2, f64::from(grey))];
        data.nodes[1].content = progressed(&segments).into();
        let nodes = graph_data::OwnedColumns::of(data.nodes.iter().map(Some));
        let none = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &none), Ok(2));
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        let (t, p) = (KindCode::Text as u8, KindCode::Progress as u8);
        let (title, body) = (RoleCode::Title as u8, RoleCode::Body as u8);
        let drawn = &engine.drawn;
        assert_eq!(
            (&drawn.kinds[..], &drawn.roles[..], &drawn.colors[..]),
            (&[t, t, p][..], &[title, title, body][..], &[0, 0, 0][..])
        );
        // A progress bar shows no text.
        assert_eq!(
            (&drawn.texts[..], &drawn.bounds[..]),
            ("xBet", &[0, 1, 4, 4][..])
        );
        assert_eq!(engine.content_rects[8..], [12.0, 28.0, 76.0, 16.0]);
        // Its pieces: the segments of their colours, then the track, of none.
        assert_eq!(engine.drawn.bar_bounds, [0, 0, 0, 3]);
        assert_eq!(engine.drawn.bar_colors, [green, grey, 0]);
        let expected = [
            12.0, 32.0, 22.8, 8.0, 34.8, 32.0, 15.2, 8.0, 50.0, 32.0, 38.0, 8.0,
        ];
        assert_close(&engine.drawn.bars, &expected);
        // Its content, built when asked, holds the bar as the host application gave it.
        let progress = ContentElement::Progress {
            segments: vec![
                graph_data::Segment {
                    fraction: 0.3,
                    color: green,
                },
                graph_data::Segment {
                    fraction: 0.2,
                    color: grey,
                },
            ],
            weight: Some(1.0),
        };
        assert_eq!(engine.content.content_of(1).0[1], [progress]);
        // A press anywhere on its line in its column hits it, above the bar too; at the middle
        // and far level, where no bar is drawn, none.
        let at = |x, y, level| element(&engine, 1, x, y, level);
        let hit_bar = hit(1, 0, ElementKind::Progress, None);
        assert_eq!(at(380.0, 29.0, DetailLevel::Near), hit_bar);
        assert_eq!(at(320.0, 36.0, DetailLevel::Near), hit_bar);
        assert_eq!(at(320.0, 45.0, DetailLevel::Near), None);
        assert_eq!(at(320.0, 36.0, DetailLevel::Middle), None);
        assert_eq!(at(320.0, 36.0, DetailLevel::Far), None);
    }

    #[test]
    fn an_icon_hands_the_shell_its_name_and_its_square_kept_as_given_and_hit_on_its_square() {
        // Verifies: REN-node-content-and-outline-hits, API-bridge-counts-index-builds
        // `b`, 100 wide at (300, 0), holds a title row and an icon named "bet" below it: its
        // square from (12, 28), the body's line of 16 on a side, in a column 76 wide.
        use graph_data::tests::{icon, load_into, named_content};
        let mut engine = fonted();
        let mut data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[]);
        let title = (graph_data::tests::text(RoleCode::Title, "Bet"), None);
        data.nodes[1].content = named_content(&[&[title], &[icon(Some("bet"))]]).into();
        let nodes = graph_data::OwnedColumns::of(data.nodes.iter().map(Some));
        let none = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &none), Ok(2));
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        let (t, i) = (KindCode::Text as u8, KindCode::Icon as u8);
        let (title, body) = (RoleCode::Title as u8, RoleCode::Body as u8);
        let drawn = &engine.drawn;
        assert_eq!(
            (&drawn.kinds[..], &drawn.roles[..], &drawn.colors[..]),
            (&[t, t, i][..], &[title, title, body][..], &[0, 0, 0][..])
        );
        // An icon's text is its name, whole, which the shell draws as the image registered
        // under it.
        assert_eq!(
            (&drawn.texts[..], &drawn.bounds[..]),
            ("xBetbet", &[0, 1, 4, 7][..])
        );
        assert_eq!(engine.content_rects[8..], [12.0, 28.0, 16.0, 16.0]);
        assert_eq!(engine.drawn.bar_bounds, [0, 0, 0, 0]);
        // Its content, built when asked, holds the icon as the host application gave it.
        let kept = ContentElement::Icon {
            name: "bet".to_owned(),
            weight: Some(1.0),
        };
        assert_eq!(engine.content.content_of(1).0[1], [kept]);
        // A press on the square hits the icon; beside it in its column, none; at the middle and
        // far level, where no icon is drawn, none.
        let at = |x, y, level| element(&engine, 1, x, y, level);
        assert_eq!(
            at(320.0, 35.0, DetailLevel::Near),
            hit(1, 0, ElementKind::Icon, None)
        );
        assert_eq!(at(330.0, 35.0, DetailLevel::Near), None);
        assert_eq!(at(320.0, 35.0, DetailLevel::Middle), None);
        assert_eq!(at(320.0, 35.0, DetailLevel::Far), None);
    }

    /// An engine of fonts whose caption glyphs advance by 5 and its lines are 14 high, besides
    /// `fonted`'s, loaded with `a` and `b`, 100 wide at (300, 0), which holds a title row and a
    /// metric below it, "Revenue" over "42" and a trend "+3%" down in 0xEF4444, queried near.
    fn metric_engine() -> Engine {
        use graph_data::tests::{load_into, metricked};
        let mut engine = fonted();
        let ellipsis = [u32::from(comb_engine::content::ELLIPSIS)];
        let caption = RoleCode::Caption as u8;
        assert_eq!(
            engine.set_font(caption, &ellipsis, &[8.0], 5.0, 14.0),
            Ok(())
        );
        let mut data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[]);
        let texts = [Some("Revenue"), Some("42"), Some("+3%")];
        let down = DirectionCode::Down as u8;
        data.nodes[1].content = metricked(down, f64::from(RED), texts).into();
        let nodes = graph_data::OwnedColumns::of(data.nodes.iter().map(Some));
        let none = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &none), Ok(2));
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        engine
    }

    /// The colour of the trend of `metric_engine`'s metric.
    const RED: u32 = 0xef_4444;

    #[test]
    fn a_metric_is_drawn_as_its_three_texts_and_its_arrow() {
        // Verifies: REN-node-content-and-outline-hits, API-bridge-counts-index-builds
        // `metric_engine`'s metric: its cell from (12, 28), 76 × 30, the node 68 high; the caption
        // on its line of 14; the value from (12, 42), two body glyphs of 6; the arrow 8 after it,
        // a square of 10 from (32, 45); the trend's text 4 after the arrow, from 46 to 88.
        let engine = metric_engine();
        assert_eq!(engine.graph.sizes()[3], 68.0);
        let (t, m) = (KindCode::Text as u8, KindCode::Metric as u8);
        let (title, body) = (RoleCode::Title as u8, RoleCode::Body as u8);
        let drawn = &engine.drawn;
        assert_eq!(
            (&drawn.kinds[..], &drawn.roles[..], &drawn.colors[..]),
            (&[t, t, m][..], &[title, title, body][..], &[0, 0, RED][..])
        );
        assert_eq!(engine.content_rects[8..], [12.0, 28.0, 76.0, 30.0]);
        // Its texts one after another, which its three parts cut.
        assert_eq!(
            (&drawn.texts[..], &drawn.bounds[..]),
            ("xBetRevenue42+3%", &[0, 1, 4, 16][..])
        );
        assert_eq!(
            (&drawn.part_bounds[..], &drawn.part_ends[..]),
            (&[0, 0, 0, 3][..], &[11, 13, 16][..])
        );
        let parts = [
            12.0, 28.0, 76.0, 14.0, 12.0, 42.0, 12.0, 16.0, 46.0, 42.0, 42.0, 16.0,
        ];
        assert_close(&drawn.parts, &parts);
        // Its arrow, down: its base along the square's top, its apex the middle of its bottom.
        assert_eq!(drawn.arrow_bounds, [0, 0, 0, 1]);
        assert_close(&drawn.arrows, &[32.0, 45.0, 42.0, 45.0, 37.0, 55.0]);
    }

    #[test]
    fn a_metric_is_kept_as_given_and_hit_across_its_cell() {
        // Verifies: REN-node-content-and-outline-hits, API-bridge-counts-index-builds
        let engine = metric_engine();
        // Its content, built when asked, holds the metric as the host application gave it.
        let metric = ContentElement::Metric {
            caption: "Revenue".to_owned(),
            value: "42".to_owned(),
            trend: Trend {
                text: "+3%".to_owned(),
                direction: TrendDirection::Down,
                color: RED,
            },
            weight: Some(1.0),
        };
        assert_eq!(engine.content.content_of(1).0[1], [metric]);
        // A press anywhere in its cell hits it, on the caption, beside the value, and on the
        // trend; below it none; at the middle and far level, where no metric is drawn, none.
        let at = |x, y, level| element(&engine, 1, x, y, level);
        let hit_metric = hit(1, 0, ElementKind::Metric, None);
        assert_eq!(at(380.0, 30.0, DetailLevel::Near), hit_metric);
        assert_eq!(at(328.0, 50.0, DetailLevel::Near), hit_metric);
        assert_eq!(at(387.0, 57.0, DetailLevel::Near), hit_metric);
        assert_eq!(at(320.0, 59.0, DetailLevel::Near), None);
        assert_eq!(at(320.0, 50.0, DetailLevel::Middle), None);
        assert_eq!(at(320.0, 50.0, DetailLevel::Far), None);
    }

    /// An engine of `a`, 100 wide at (0, 0), of one title, and `b`, 200 wide at (300, 0), of an
    /// element of every kind: a title beside a badge, a body beside an action and an icon, a
    /// progress bar, a metric, and a second title.
    fn every_kind() -> Engine {
        use graph_data::tests::load_into;
        let mut engine = fonted();
        let ellipsis = [u32::from(comb_engine::content::ELLIPSIS)];
        let caption = RoleCode::Caption as u8;
        assert_eq!(
            engine.set_font(caption, &ellipsis, &[8.0], 5.0, 14.0),
            Ok(())
        );
        let mut data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[]);
        let (title, body) = (RoleCode::Title as u8, RoleCode::Body as u8);
        let mut content = graph_data::ContentInput::new();
        content.push(KindCode::Text, 1.0, title, f64::NAN, Some("Bet"), None);
        content.push(KindCode::Badge, 1.0, 0, 34_816.0, Some("Done"), None);
        content.end_row(false);
        content.push(KindCode::Text, 1.0, body, f64::NAN, Some("b"), None);
        content.push(KindCode::Action, 1.0, 0, f64::NAN, Some("Go"), Some("go"));
        content.push(KindCode::Icon, 1.0, 0, f64::NAN, None, Some("bet"));
        content.end_row(false);
        content.push(KindCode::Progress, 1.0, 0, f64::NAN, None, None);
        content.push_segment(0.5, 34_816.0);
        content.end_row(false);
        let down = DirectionCode::Down as u8;
        let texts = [Some("Revenue"), Some("42"), Some("+3%")];
        content.push_metric(1.0, down, f64::from(RED), texts);
        content.end_row(false);
        content.push(KindCode::Text, 1.0, title, f64::NAN, Some("Two"), None);
        content.end_row(false);
        data.nodes[1].content = content.into();
        data.nodes[1].width = 200.0.into();
        let nodes = graph_data::OwnedColumns::of(data.nodes.iter().map(Some));
        let none = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &none), Ok(2));
        engine
    }

    /// The query of `level` over the whole of `every_kind`, where a pixel is a world unit.
    fn every_kind_at(engine: &mut Engine, level: DetailLevel) {
        let rect = RectInput {
            min_x: -10.0,
            min_y: -10.0,
            max_x: 600.0,
            max_y: 300.0,
        };
        engine.query_rect(&rect, level, 1.0, 0.0).unwrap();
    }

    #[test]
    fn the_middle_level_places_the_texts_of_role_title_alone_where_the_near_level_does() {
        // Verifies: REN-node-content-and-outline-hits
        let mut engine = every_kind();
        every_kind_at(&mut engine, DetailLevel::Near);
        // `a`'s title, then `b`'s eight elements in the order of its rows.
        assert_eq!(engine.content_bounds, [0, 1, 9]);
        let near_rects = engine.content_rects.clone();
        let rect_of = |element: usize| near_rects[element * 4..element * 4 + 4].to_vec();
        every_kind_at(&mut engine, DetailLevel::Middle);
        // `a`'s title, then `b`'s two titles, its first and its last element, where near has
        // them; no other element, nor its bar, its parts, or its arrow.
        assert_eq!(engine.content_bounds, [0, 1, 3]);
        assert_eq!(
            engine.content_rects,
            [rect_of(0), rect_of(1), rect_of(8)].concat()
        );
        let (t, title) = (KindCode::Text as u8, RoleCode::Title as u8);
        let drawn = &engine.drawn;
        assert_eq!(
            (&drawn.kinds[..], &drawn.roles[..], &drawn.colors[..]),
            (&[t, t, t][..], &[title, title, title][..], &[0, 0, 0][..])
        );
        assert_eq!(
            (&drawn.texts[..], &drawn.bounds[..]),
            ("xBetTwo", &[0, 1, 4, 7][..])
        );
        assert_eq!(drawn.bar_bounds, [0, 0, 0, 0]);
        assert_eq!(drawn.part_bounds, [0, 0, 0, 0]);
        assert_eq!(drawn.arrow_bounds, [0, 0, 0, 0]);
        let empty: [&[f32]; 3] = [&drawn.bars, &drawn.parts, &drawn.arrows];
        assert!(empty.iter().all(|values| values.is_empty()), "{empty:?}");
        assert!(drawn.bar_colors.is_empty() && drawn.part_ends.is_empty());
    }

    #[test]
    fn the_hit_test_names_at_each_level_an_element_the_query_places_there_and_none_else() {
        // Verifies: REN-node-content-and-outline-hits
        let mut engine = every_kind();
        every_kind_at(&mut engine, DetailLevel::Near);
        let near_rects = engine.content_rects[4..].to_vec();
        let centre = |r: &[f32]| {
            let [x, y, w, h] = [r[0], r[1], r[2], r[3]].map(f64::from);
            (300.0 + x + w / 2.0, y + h / 2.0)
        };
        // A press on the badge, `b`'s second element, at the middle level hits none.
        let (x, y) = centre(&near_rects[4..8]);
        assert_eq!(
            element(&engine, 1, x, y, DetailLevel::Near),
            hit(0, 1, ElementKind::Badge, None)
        );
        assert_eq!(element(&engine, 1, x, y, DetailLevel::Middle), None);
        // At each level, a press in the middle of each of `b`'s elements as near places them
        // hits an element where, and only where, the query of that level places that rectangle.
        for level in [DetailLevel::Near, DetailLevel::Middle, DetailLevel::Far] {
            every_kind_at(&mut engine, level);
            let placed: Vec<&[f32]> = engine.content_rects.chunks(4).skip(1).collect();
            for rect in near_rects.chunks(4) {
                let (x, y) = centre(rect);
                let hit = element(&engine, 1, x, y, level);
                assert_eq!(hit.is_some(), placed.contains(&rect), "{level:?} {rect:?}");
            }
        }
    }

    #[test]
    fn the_texts_after_a_progress_bar_are_read_as_their_own() {
        // Verifies: REN-node-content-and-outline-hits, API-bridge-counts-index-builds
        // A progress bar fills no text, so that the texts of the elements after it, in its node
        // and in the nodes after it, are their own: a load of a node of a bar between two texts,
        // then a node of a title.
        use graph_data::tests::load_into;
        let mut engine = fonted();
        let mut content = graph_data::ContentInput::new();
        content.push(
            KindCode::Text,
            1.0,
            RoleCode::Title as u8,
            f64::NAN,
            Some("A"),
            None,
        );
        content.push(KindCode::Progress, 1.0, 0, f64::NAN, None, None);
        content.push_segment(0.5, 0.0);
        content.push(KindCode::Action, 1.0, 0, f64::NAN, Some("Go"), Some("go"));
        content.end_row(false);
        let mut data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[]);
        data.nodes[0].content = content.into();
        let nodes = graph_data::OwnedColumns::of(data.nodes.iter().map(Some));
        let none = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &nodes, &none), Ok(2));
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        assert_eq!(engine.drawn.texts, "AGox");
        let rows = engine.content.content_of(0).0;
        assert!(
            matches!(&rows[0][2], ContentElement::Action { text, id, .. } if text == "Go" && id == "go")
        );
        assert!(
            matches!(&engine.content.content_of(1).0[0][0], ContentElement::Text { text, .. } if text == "x")
        );
        assert_eq!(
            element(&engine, 0, 75.0, 15.0, DetailLevel::Near),
            hit(0, 2, ElementKind::Action, Some("go"))
        );
    }

    #[test]
    fn a_load_whose_texts_are_all_empty_and_a_node_of_no_rows_lay_out() {
        // Verifies: API-bridge-counts-index-builds
        // Every text empty: the column of texts crosses in no piece at all.
        use graph_data::tests::{content, load_into, text};
        let empty = || content(&[&[text(RoleCode::Title, "")]]);
        let mut nodes = batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[]).nodes;
        for node in &mut nodes {
            node.content = empty().into();
        }
        let columns = graph_data::OwnedColumns::of(nodes.iter().map(Some));
        let mut engine = Engine::new();
        let none = graph_data::OwnedEdgeColumns::of([]);
        assert_eq!(load_into(&mut engine, &columns, &none), Ok(2));
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        assert_eq!(engine.drawn.texts, "");
        assert_eq!(engine.drawn.bounds, [0, 0, 0]);
        // A node patched to no rows at all lays out to none, and is as high as wide.
        let patch = NodePatch(vec![("content".to_owned(), content(&[]).into())]);
        engine.update(1, "b", &patch).unwrap();
        near(&mut engine, [-10.0, -10.0, 500.0, 200.0]);
        assert_eq!(engine.content_bounds, [0, 1, 1]);
        assert_eq!(engine.graph.sizes()[3], 100.0);
    }

    #[test]
    fn a_font_handed_over_after_a_load_lays_every_node_out_anew_and_moves_its_edges() {
        // Verifies: REN-node-content-and-outline-hits
        // Two nodes of one title, joined by an edge: a title line of 60 makes each 10 + 60 + 10 =
        // 80 high, and the edge leaves and enters at their middles, 40 down.
        use graph_data::tests::load_into;
        let mut engine = Engine::new();
        let nodes = graph_data::OwnedColumns::of(
            batch(&[("a", 0.0, 0.0), ("b", 300.0, 0.0)], &[])
                .nodes
                .iter()
                .map(Some),
        );
        let edges = graph_data::OwnedEdgeColumns::of([Some(&graph_data::EdgeCells::from(
            &batch(&[], &[("e", "a", "b")]).edges[0],
        ))]);
        assert_eq!(load_into(&mut engine, &nodes, &edges), Ok(2));
        assert_eq!(engine.graph.sizes(), [100.0, 64.0, 100.0, 64.0]);
        let title = RoleCode::Title as u8;
        assert_eq!(engine.set_font(title, &[], &[], 7.0, 60.0), Ok(()));
        assert_eq!(engine.graph.sizes(), [100.0, 80.0, 100.0, 80.0]);
        let mut ends = Vec::new();
        engine.graph.edge_ends(&[0], &mut ends);
        assert_eq!(ends, [100.0, 40.0, 300.0, 40.0]);
        let hit = engine
            .graph
            .hit_at(Point::new(350.0, 75.0), 1.0, Level::Near, false, None);
        assert_eq!(hit, Some(Target::Node(1)));
    }

    #[test]
    fn a_font_handed_over_lays_a_node_its_regions_grew_out_at_its_own_width_as_a_load_does() {
        // Verifies: REN-node-content-and-outline-hits, ARCH-regions-are-container-slots
        use graph_data::tests::{added, content, load_into};
        use graph_data::{Divide, Line};
        let region = |id: &str| RegionInput {
            id: id.to_owned().into(),
            name: None.into(),
            size: 30.0.into(),
            line: Line::Solid.into(),
            divide: None.into(),
            of: None.into(),
        };
        // A rectangle 60 wide, of no content, whose height follows its width, divided across into
        // three regions of 30, which grow it to 90 wide.
        let node = added(0.0, 0.0, |n| {
            n.width = 60.0.into();
            n.content = content(&[]).into();
            n.divide = Some(Divide::Across).into();
            n.regions = Some(vec![region("a"), region("b"), region("c")]).into();
        });
        let mut engine = Engine::new();
        let none = graph_data::OwnedEdgeColumns::of([]);
        let nodes = graph_data::OwnedColumns::of([Some(&node)]);
        load_into(&mut engine, &nodes, &none).unwrap();
        let loaded = engine.graph.sizes().to_vec();
        assert_eq!(loaded[..2], [90.0, 60.0]);
        // A font laid out from the width its data gives, 60, not the 90 its regions grew it to.
        let title = RoleCode::Title as u8;
        assert_eq!(engine.set_font(title, &[], &[], 7.0, 18.0), Ok(()));
        assert_eq!(engine.graph.sizes(), loaded);
    }

    /// An engine with the fonts of every role at line height `line`, loaded with a rectangle of
    /// one title at the origin, 100 wide and as high as the world's limit, divided down into a
    /// region of three whose needs sum to 2^42 - 500, a region of 2^95 and 2^71, whose sum is a
    /// midpoint of `f32`, and a last region of 30. Below a top of 1,044, a line height of 1,024,
    /// the last region's start rounds up to 2^95 + 2^72 and its far side to the limit; below a
    /// top of 64, a line height of 0, it rounds to 2^95, and its height up to 2^120, past the
    /// limit by 2^95. The load's result is returned beside the engine.
    fn engine_with_a_font_at_the_limit(line: f64) -> (Engine, Result<u32, GraphDataProblem>) {
        use graph_data::tests::{added, load_into, titled};
        use graph_data::{Divide, Line};
        let region = |id: &str, size: f64, divide: Option<Divide>, of: Option<u32>| RegionInput {
            id: id.to_owned().into(),
            name: None.into(),
            size: size.into(),
            line: Line::Solid.into(),
            divide: divide.into(),
            of: of.into(),
        };
        let [two_17, two_41, two_71, two_95, two_120] =
            [17, 41, 71, 95, 120].map(|e| 2_f64.powi(e));
        let node = added(0.0, 0.0, |n| {
            n.width = 100.0.into();
            n.height = Some(two_120).into();
            n.content = titled("t");
            n.divide = Some(Divide::Down).into();
            n.regions = Some(vec![
                region("r0", 30.0, Some(Divide::Down), None),
                region("r0a", two_41, None, Some(0)),
                region("r0b", two_41 - two_17, None, Some(0)),
                region("r0c", two_17 - 500.0, None, Some(0)),
                region("r1", 30.0, Some(Divide::Down), None),
                region("r1a", two_95, None, Some(4)),
                region("r1b", two_71, None, Some(4)),
                region("r2", 30.0, None, None),
            ])
            .into();
        });
        let mut engine = Engine::new();
        for role in [RoleCode::Title, RoleCode::Body, RoleCode::Caption] {
            engine.set_font(role as u8, &[], &[], line, line).unwrap();
        }
        let nodes = graph_data::OwnedColumns::of([Some(&node)]);
        let none = graph_data::OwnedEdgeColumns::of([]);
        let loaded = load_into(&mut engine, &nodes, &none);
        (engine, loaded)
    }

    #[test]
    fn a_font_that_would_push_a_region_past_the_world_s_limit_is_refused_and_nothing_changes() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        // Verifies: REN-node-content-and-outline-hits
        use comb_engine::geometry::WORLD_LIMIT;
        // The same data loaded at a line height of 0 is refused as past the limit.
        assert!(matches!(
            engine_with_a_font_at_the_limit(0.0).1,
            Err(GraphDataProblem::BeyondWorld { .. })
        ));
        let (mut engine, loaded) = engine_with_a_font_at_the_limit(1024.0);
        assert_eq!(loaded, Ok(9));
        let r2 = engine.graph.regions_of(0)[7];
        let far = |engine: &Engine| {
            let at = f64::from(engine.graph.positions()[r2 as usize * 2 + 1]);
            at + f64::from(engine.graph.sizes()[r2 as usize * 2 + 1])
        };
        assert!(far(&engine) <= WORLD_LIMIT);
        let fonts = engine.fonts.clone();
        let boxes = (
            engine.graph.positions().to_vec(),
            engine.graph.sizes().to_vec(),
        );
        // A line height of 0 handed over for the title, which the node's content is of, is
        // refused, naming the last region and the axis it would pass the limit on.
        let refused = engine.set_font(RoleCode::Title as u8, &[], &[], 0.0, 0.0);
        assert_eq!(
            refused,
            Err(CallRefusal::Number(NumberError::FontBeyondWorld {
                slot: r2,
                field: "height".into(),
            })),
            "the last region's far side at {:e}, the limit {WORLD_LIMIT:e}",
            far(&engine)
        );
        assert_eq!(engine.fonts, fonts);
        let now = (
            engine.graph.positions().to_vec(),
            engine.graph.sizes().to_vec(),
        );
        assert_eq!(now, boxes);
        assert_eq!(engine.graph.regions_of(0).len(), 8);
    }

    /// An engine with the fonts of every role at line height `line`, loaded with `nodes` and a
    /// rectangle `act` of one title at the origin, 100 wide and 2^119 high, after them where
    /// `act_last` holds, else before them. `act` is divided down into a region of three parts whose
    /// needs sum to 2^57 - 512, a region of 2^110 and 2^86, whose sum is a midpoint of `f32`, a
    /// region `r2` of 30, and a last one of 30. Below a top of 64, a line height of 0, `r2` starts
    /// at 2^110; below a top of 1,044, a line height of 1,024, the sum passes half a step of `f64`
    /// at 2^110 and rounds up, then up again to `f32`, so that `r2` starts at 2^110 + 2^87 and
    /// what it holds moves down by 2^87. The load's result is returned beside the engine.
    fn engine_with_a_region_moved_by_a_font(
        line: f64,
        nodes: &[&NodeInput],
        act_last: bool,
    ) -> (Engine, Result<u32, GraphDataProblem>) {
        use graph_data::tests::{added, load_into, titled};
        use graph_data::{Divide, Line};
        let region = |id: &str, size: f64, divide: Option<Divide>, of: Option<u32>| RegionInput {
            id: id.to_owned().into(),
            name: None.into(),
            size: size.into(),
            line: Line::Solid.into(),
            divide: divide.into(),
            of: of.into(),
        };
        let [two_9, two_32, two_56, two_86, two_110, two_119] =
            [9, 32, 56, 86, 110, 119].map(|e| 2_f64.powi(e));
        let act = added(0.0, 0.0, |n| {
            n.id = "act".to_owned().into();
            n.width = 100.0.into();
            n.height = Some(two_119).into();
            n.content = titled("t");
            n.divide = Some(Divide::Down).into();
            n.regions = Some(vec![
                region("r0", 30.0, Some(Divide::Down), None),
                region("r0a", two_56, None, Some(0)),
                region("r0b", two_56 - two_32, None, Some(0)),
                region("r0c", two_32 - two_9, None, Some(0)),
                region("r1", 30.0, Some(Divide::Down), None),
                region("r1a", two_110, None, Some(4)),
                region("r1b", two_86, None, Some(4)),
                region("r2", 30.0, None, None),
                region("r3", 30.0, None, None),
            ])
            .into();
        });
        let mut engine = Engine::new();
        for role in [RoleCode::Title, RoleCode::Body, RoleCode::Caption] {
            engine.set_font(role as u8, &[], &[], line, line).unwrap();
        }
        let mut all: Vec<&NodeInput> = nodes.to_vec();
        if act_last {
            all.push(&act);
        } else {
            all.insert(0, &act);
        }
        let columns = graph_data::OwnedColumns::of(all.into_iter().map(Some));
        let none = graph_data::OwnedEdgeColumns::of([]);
        let loaded = load_into(&mut engine, &columns, &none);
        (engine, loaded)
    }

    /// Hands a line height of 1,024 over for the title to `engine` and asserts it refused as
    /// `fontBeyondWorld`, naming `slot` and `height`, with the fonts, every box, and the regions
    /// of the divided node in `act` as they were.
    fn refused_naming(mut engine: Engine, slot: u32, act: u32) {
        let fonts = engine.fonts.clone();
        let boxes = |engine: &Engine| {
            (
                engine.graph.positions().to_vec(),
                engine.graph.sizes().to_vec(),
            )
        };
        let before = boxes(&engine);
        let regions = engine.graph.regions_of(act);
        assert_eq!(regions.len(), 9);
        assert_eq!(
            engine.set_font(RoleCode::Title as u8, &[], &[], 1024.0, 1024.0),
            Err(CallRefusal::Number(NumberError::FontBeyondWorld {
                slot,
                field: "height".into(),
            }))
        );
        assert_eq!(engine.fonts, fonts);
        assert_eq!(boxes(&engine), before);
        assert_eq!(engine.graph.regions_of(act), regions);
    }

    #[test]
    fn a_font_whose_region_moves_a_node_it_holds_past_the_world_s_limit_is_refused() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-regions-are-container-slots
        // Verifies: REN-node-content-and-outline-hits
        use comb_engine::geometry::WORLD_LIMIT;
        use graph_data::tests::added;
        // `in`, 2^120 - 2^110 high, at the top of `r2`: its far side on the limit at a line height
        // of 0, past it by 2^87 once a line height of 1,024 moves `r2` down. Refused whether the
        // node that moves it lies before or after it in slot order.
        let held = added(0.0, 0.0, |n| {
            n.id = "in".to_owned().into();
            n.height = Some(WORLD_LIMIT - 2_f64.powi(110)).into();
            n.container = Some("r2".to_owned()).into();
        });
        for act_last in [false, true] {
            let (engine, loaded) = engine_with_a_region_moved_by_a_font(0.0, &[&held], act_last);
            assert_eq!(loaded, Ok(11));
            let (slot, act) = if act_last { (0, 1) } else { (1, 0) };
            let i = slot as usize * 2 + 1;
            let far = f64::from(engine.graph.positions()[i]) + f64::from(engine.graph.sizes()[i]);
            assert_eq!(far, WORLD_LIMIT);
            refused_naming(engine, slot, act);
        }
    }

    #[test]
    fn a_font_whose_region_moves_a_node_whose_border_node_then_passes_the_limit_is_refused() {
        // Verifies: ARCH-one-workspace-per-example, ARCH-border-nodes-and-companions
        // Verifies: REN-node-content-and-outline-hits
        use comb_engine::geometry::WORLD_LIMIT;
        use graph_data::tests::added;
        // `on`, at the top of `r2`, 2^119 - 2^110 + 2^95 high, its bottom side at 2^119 + 2^95,
        // which a move of 2^87 keeps within the limit; `p`, 2^120 - 2^96 high, rides the middle
        // of that side: its top at 2^96 and its far side on the limit, past it by 2^87 once `on`
        // moves. Refused, naming `p`, whether `act`, which moves `on`, lies before or after them
        // in slot order: after them, it is the boxes of what `act` moves that refuse it.
        let [two_95, two_96, two_110, two_119] = [95, 96, 110, 119].map(|e| 2_f64.powi(e));
        let on = added(0.0, 0.0, |n| {
            n.id = "on".to_owned().into();
            n.height = Some(two_119 - two_110 + two_95).into();
            n.container = Some("r2".to_owned()).into();
        });
        let pin = added(0.0, 0.0, |n| {
            n.id = "p".to_owned().into();
            n.x = graph_data::Field(Some(None));
            n.y = graph_data::Field(Some(None));
            n.width = 10.0.into();
            n.height = Some(WORLD_LIMIT - two_96).into();
            n.attached_to = Some("on".to_owned()).into();
            n.side = Some(Side::Bottom).into();
            n.offset = Some(0.5).into();
        });
        for act_last in [false, true] {
            let (engine, loaded) =
                engine_with_a_region_moved_by_a_font(0.0, &[&on, &pin], act_last);
            assert_eq!(loaded, Ok(12));
            let (p, act) = if act_last { (1, 2) } else { (2, 0) };
            assert!(engine.graph.is_border(p));
            let i = p as usize * 2 + 1;
            let far = f64::from(engine.graph.positions()[i]) + f64::from(engine.graph.sizes()[i]);
            assert_eq!(far, WORLD_LIMIT);
            refused_naming(engine, p, act);
        }
    }

    #[test]
    fn a_font_whose_role_or_metrics_the_engine_cannot_take_is_refused_and_nothing_changes() {
        // Verifies: API-shell-mistake-refused-as-shells
        let mut engine = Engine::new();
        let refused = Err(CallRefusal::Number(NumberError::InvalidFont));
        assert_eq!(
            engine.set_font(RoleCode::Unnamed as u8, &[], &[], 1.0, 1.0),
            refused
        );
        assert_eq!(engine.set_font(9, &[], &[], 1.0, 1.0), refused);
        assert_eq!(engine.set_font(0, &[65], &[], 1.0, 1.0), refused);
        assert_eq!(engine.set_font(0, &[], &[], f64::NAN, 1.0), refused);
        assert_eq!(engine.set_font(0, &[], &[], 1.0, -1.0), refused);
        assert_eq!(engine.fonts, Fonts::default());
        assert_eq!(engine.set_font(0, &[], &[], 1.0, 20.0), Ok(()));
        assert_ne!(engine.fonts, Fonts::default());
    }

    #[test]
    fn four_vertices_for_each_of_the_most_edges_a_load_holds_fit_the_budget() {
        // Verifies: REN-virtualized-nested-scene
        assert!(4 * u64::from(MAX_ITEMS) <= u64::from(MESH_BUDGET));
        assert_eq!(MESH_BUDGET, (4 * MAX_ITEMS).next_power_of_two());
    }

    /// Queries the graph of `data` for `rect` at `level`, where a pixel is `pixel` world units.
    fn detail_of(data: &GraphBatch, rect: [f64; 4], level: DetailLevel, pixel: f64) -> Engine {
        let mut engine = Engine::new();
        engine.graph = graph_of(data).unwrap();
        let [min_x, min_y, max_x, max_y] = rect;
        let rect = RectInput {
            min_x,
            min_y,
            max_x,
            max_y,
        };
        let detail = engine.query_rect(&rect, level, pixel, 0.0).unwrap();
        assert_eq!(MeshDetail::from(engine.visible.mesh.detail), detail);
        engine
    }

    #[test]
    fn a_small_graph_queries_complete_and_a_million_curved_edges_whole_far_coarsened() {
        // Verifies: API-bridge-counts-index-builds
        let small = batch(&[("a", 0.0, 0.0), ("b", 300.0, 100.0)], &[("e", "a", "b")]);
        let rect = [-100.0, -100.0, 500.0, 300.0];
        let engine = detail_of(&small, rect, DetailLevel::Near, 1.0);
        assert_eq!(engine.visible.mesh.detail, Detail::Complete);
        assert!(engine.mesh_len(MeshOf::Query, MeshBuffer::Distances) > 4);
        // 1,000 nodes, 40 a row, 400 apart and 300 down; each edge from a node to one in another
        // row, so that it bends.
        let ids: Vec<String> = (0..1_000).map(|n| format!("n{n}")).collect();
        let nodes: Vec<_> = (0..1_000)
            .map(|n| {
                (
                    ids[n].as_str(),
                    (n % 40) as f64 * 400.0,
                    (n / 40) as f64 * 300.0,
                )
            })
            .collect();
        let edge_ids: Vec<String> = (0..MAX_ITEMS).map(|e| format!("e{e}")).collect();
        let edges: Vec<_> = (0..MAX_ITEMS as usize)
            .map(|e| {
                let (source, target) = (e % 1_000, (e * 7 + 41) % 1_000);
                (
                    edge_ids[e].as_str(),
                    ids[source].as_str(),
                    ids[target].as_str(),
                )
            })
            .collect();
        let large = batch(&nodes, &edges);
        // The whole graph, 16,000 by 7,500, on a screen 1,440 pixels wide.
        let whole = [-1_000.0, -1_000.0, 17_000.0, 8_500.0];
        let engine = detail_of(&large, whole, DetailLevel::Far, 18_000.0 / 1_440.0);
        assert_eq!(engine.visible.edges.len(), MAX_ITEMS as usize);
        assert_eq!(engine.visible.mesh.detail, Detail::Coarsened);
        assert!(engine.mesh_len(MeshOf::Query, MeshBuffer::Distances) <= MESH_BUDGET as usize);
        assert!(engine.mesh_len(MeshOf::Query, MeshBuffer::Indices) <= 3 * MESH_BUDGET as usize);
    }

    #[test]
    fn a_hit_refuses_a_pixel_that_is_not_a_finite_number_above_zero() {
        // Verifies: REN-node-content-and-outline-hits
        let mut engine = Engine::new();
        engine.graph = graph_of(&batch(
            &[("a", 0.0, 0.0), ("b", 300.0, 100.0)],
            &[("e", "a", "b")],
        ))
        .unwrap();
        // Refused before anything is hit, so the native test needs no JavaScript value.
        for pixel in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(
                engine
                    .hit(200.0, 60.0, pixel, DetailLevel::Near, true, None)
                    .is_err(),
                "{pixel}"
            );
        }
    }

    #[test]
    fn a_hit_refuses_a_pixel_that_is_not_a_finite_number_above_zero_as_the_shells_mistake() {
        // Verifies: API-shell-mistake-refused-as-shells
        let mut engine = Engine::new();
        let data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 100.0)], &[("e", "a", "b")]);
        engine.graph = graph_of(&data).unwrap();
        let before = engine.graph.positions().to_vec();
        // Refused before anything is hit, so the native test needs no JavaScript value.
        for pixel in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let hit = engine.hit(200.0, 60.0, pixel, DetailLevel::Near, true, None);
            assert_eq!(
                hit.err(),
                Some(CallRefusal::Number(NumberError::InvalidPixel)),
                "{pixel}"
            );
        }
        assert_eq!(engine.graph.positions(), before);
    }

    #[test]
    fn a_hit_and_a_move_of_a_label_refuse_a_point_that_is_not_finite_and_change_nothing() {
        // Verifies: API-shell-mistake-refused-as-shells
        let mut engine = Engine::new();
        let mut data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 100.0)], &[("e", "a", "b")]);
        data.edges[0].labels = Some(vec![Field(Some(LabelInput {
            id: "m".to_owned().into(),
            text_length: Some(1),
            t: Some(0.5).into(),
            offset: Some(0.0).into(),
            background: None,
        }))])
        .into();
        engine.graph = graph_of(&data).unwrap();
        let before = engine.label_at(0, 0);
        let refusal = || CallRefusal::Number(NumberError::NonFinitePoint);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for (x, y) in [(bad, 60.0), (200.0, bad)] {
                let moved = engine.label_moved(0, 0, x, y);
                assert_eq!(moved, Err(refusal()), "({x}, {y})");
                assert_eq!(engine.label_at(0, 0), before, "the label at ({x}, {y})");
                // Refused before anything is hit, so the native test needs no JavaScript value.
                let hit = engine.hit(x, y, 1.0, DetailLevel::Near, true, None);
                assert_eq!(hit.err(), Some(refusal()), "hit at ({x}, {y})");
            }
        }
        assert!(engine.label_moved(0, 0, 150.0, 80.0).is_ok());
        assert_ne!(engine.label_at(0, 0), before);
    }

    #[test]
    fn a_pixel_that_is_not_a_finite_number_above_zero_is_refused_before_any_edge_is_flattened() {
        // Verifies: REN-virtualized-nested-scene, API-shell-mistake-refused-as-shells
        let mut engine = Engine::new();
        let data = batch(&[("a", 0.0, 0.0), ("b", 300.0, 100.0)], &[("e", "a", "b")]);
        engine.graph = graph_of(&data).unwrap();
        let rect = RectInput {
            min_x: -100.0,
            min_y: -100.0,
            max_x: 500.0,
            max_y: 300.0,
        };
        for pixel in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let refused = engine.query_rect(&rect, DetailLevel::Near, pixel, 0.0);
            assert_eq!(
                refused,
                Err(CallRefusal::Number(NumberError::InvalidPixel)),
                "{pixel}"
            );
            assert!(engine.visible.edges.is_empty(), "{pixel}");
        }
        let quarter = engine.query_rect(&rect, DetailLevel::Near, 0.25, 0.0);
        assert_eq!(quarter, Ok(MeshDetail::Complete));
        // The least pixel there is: accepted, and the budget bounds what it flattens.
        let least = engine.query_rect(&rect, DetailLevel::Near, f64::MIN_POSITIVE, 0.0);
        assert_eq!(least, Ok(MeshDetail::Coarsened));
        assert!(engine.mesh_len(MeshOf::Query, MeshBuffer::Distances) <= MESH_BUDGET as usize);
    }
}
