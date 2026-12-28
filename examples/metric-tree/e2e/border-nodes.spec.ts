// Border nodes (G-17, ARCH-border-nodes-and-companions): an action with a pin, a small node without
// content attached to its outline by a side and an offset, which the engine centres on the outline,
// moves with the action through drags, drops, and resizes, slides along the outline under the
// user's drag, removes with the action, and reports through `onChange` as the public interface
// says (API-edits-report-companion-moves). A companion rides a pin and goes with its drag
// (ARCH-border-nodes-and-companions, API-edits-report-companion-moves).
import { expect, test, type Page } from "@playwright/test";
import type { BorderNodeData, GraphData } from "comb";
import { clickWorld, dragWorld, loaded, node, open, pagePoint, told } from "./shared";

/** Q-4's half a pixel, at the scale of 1 these tests draw at, in world units. */
const Q4 = 0.5;

/** A pin of 24 × 24 without content on `side` of `on` at `offset`. */
const pin = (id: string, on: string, side: BorderNodeData["side"], offset: number) =>
  ({ id, width: 24, height: 24, content: [], attachedTo: on, side, offset }) as BorderNodeData;

/** The action `act` at (100, 100), 220 × 64, with `pin` on its right side 16 from its top. */
const ACTION: GraphData = {
  nodes: [node("act", 100, 100), pin("pin", "act", "right", 16)],
  edges: [],
};

/** What inspection draws of each node, by identifier, in the order drawn: its box. */
async function boxes(page: Page) {
  return page.evaluate(async () => {
    await window.comb.whenRendered();
    return window
      .inspect()
      .nodes.map(({ id, x, y, width, height }) => ({ id, x, y, width, height }));
  });
}

/** Where the centre of the node `id` is drawn, relative to the top left corner of `on`, and the
 *  box of `on`. */
async function centreOn(page: Page, id: string, on: string) {
  const drawn = await boxes(page);
  const [box, of] = [id, on].map((wanted) => drawn.find((each) => each.id === wanted)!);
  return {
    x: box!.x + box!.width / 2 - of!.x,
    y: box!.y + box!.height / 2 - of!.y,
    width: of!.width,
    height: of!.height,
    at: { x: box!.x + box!.width / 2, y: box!.y + box!.height / 2 },
  };
}

/** The side of a rectangle `width` × `height` that the point `(x, y)` of it lies on within Q-4,
 *  ties in the order top, right, bottom, left; none off the outline. */
function sideOf({ x, y, width, height }: { x: number; y: number; width: number; height: number }) {
  const within = x >= -Q4 && x <= width + Q4 && y >= -Q4 && y <= height + Q4;
  if (!within) return undefined;
  if (Math.abs(y) <= Q4) return "top";
  if (Math.abs(x - width) <= Q4) return "right";
  if (Math.abs(y - height) <= Q4) return "bottom";
  if (Math.abs(x) <= Q4) return "left";
  return undefined;
}

test("a pin loads centred on its action's right side and is drawn directly after the action", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, ARCH-engine-edits-nested-graph, G-17
  await open(page);
  // `late`, added after the action, covers the pin; `early`, before it, too.
  const graph: GraphData = {
    nodes: [node("early", 300, 60), node("act", 100, 100), node("late", 300, 60), ACTION.nodes[1]!],
    edges: [],
  };
  await loaded(page, graph);
  const placed = await centreOn(page, "pin", "act");
  expect(sideOf(placed)).toBe("right");
  expect(Math.abs(placed.y - 16)).toBeLessThanOrEqual(Q4);
  // Above the action and every node of a lower rank, directly after the action; the node added
  // after the action follows the action's border nodes, as the one order of nodes says.
  expect((await boxes(page)).map(({ id }) => id)).toEqual(["early", "act", "pin", "late"]);
});

test("a pin dragged around its action's corner stays on the outline and is told once", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, G-17
  await open(page);
  await loaded(page, ACTION);
  await page.evaluate(() => {
    const w = window as unknown as { asked: number };
    w.asked = 0;
    window.canMoveInto = () => {
      w.asked++;
      return true;
    };
  });
  const start = (await centreOn(page, "pin", "act")).at;
  // Past the bottom right corner, then along under the action.
  const [a, b, c] = [
    await pagePoint(page, start.x, start.y),
    await pagePoint(page, 360, 200),
    await pagePoint(page, 250, 190),
  ];
  const sides: (string | undefined)[] = [];
  await page.mouse.move(a.x, a.y);
  await page.mouse.down();
  for (const to of [b, c]) {
    for (let step = 1; step <= 6; step++) {
      const from = to === b ? a : b;
      await page.mouse.move(
        from.x + ((to.x - from.x) * step) / 6,
        from.y + ((to.y - from.y) * step) / 6,
      );
      sides.push(sideOf(await centreOn(page, "pin", "act")));
    }
  }
  await page.mouse.up();
  // On the outline in every frame, from the right side round the corner onto the bottom.
  expect(sides.every((side) => side !== undefined)).toBe(true);
  expect(sides.at(-1)).toBe("bottom");
  const placed = await centreOn(page, "pin", "act");
  expect(sideOf(placed)).toBe("bottom");
  expect(Math.abs(placed.x - 150)).toBeLessThanOrEqual(Q4);
  const changes = await told<{ kind: string; side?: string; offset?: number }>(page);
  expect(changes).toHaveLength(1);
  expect(changes[0]).toEqual({
    kind: "nodeMoved",
    by: "user",
    id: "pin",
    side: "bottom",
    offset: 150,
  });
  // A drag of a border node asks no veto of a move into a container.
  expect(await page.evaluate(() => (window as unknown as { asked: number }).asked)).toBe(0);
});

/** The offset along `side` of the point `(x, y)` of a node's box: from its left or its top end. */
const offsetOn = (side: string | undefined, { x, y }: { x: number; y: number }) =>
  side === "top" || side === "bottom" ? x : y;

/** Drags the pin `pin` of `act` along `legs`, world points, six moves each, and returns per move
 *  the side and the offset at which `pin` and `name` are drawn, and the leg it was on. */
async function companionFrames(page: Page, legs: readonly (readonly [number, number])[]) {
  const start = (await centreOn(page, "pin", "act")).at;
  const points = [await pagePoint(page, start.x, start.y)];
  for (const [x, y] of legs) points.push(await pagePoint(page, x, y));
  const frames: { side?: string; pin: number; name: number; nameSide?: string; leg: number }[] = [];
  await page.mouse.move(points[0]!.x, points[0]!.y);
  await page.mouse.down();
  for (let leg = 0; leg < legs.length; leg++) {
    const [from, to] = [points[leg]!, points[leg + 1]!];
    for (let step = 1; step <= 6; step++) {
      await page.mouse.move(
        from.x + ((to.x - from.x) * step) / 6,
        from.y + ((to.y - from.y) * step) / 6,
      );
      const [p, n] = [await centreOn(page, "pin", "act"), await centreOn(page, "name", "act")];
      const [side, nameSide] = [sideOf(p), sideOf(n)];
      frames.push({ side, nameSide, pin: offsetOn(side, p), name: offsetOn(nameSide, n), leg });
    }
  }
  await page.mouse.up();
  return frames;
}

test("a companion goes with its pin along the side and round the corner, and both are told", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  // Verifies: API-export-apply-change, G-17
  await open(page);
  // `pin` on the top side at 40, `name` riding it 30 further on.
  const name = { ...pin("name", "act", "top", 70), rides: "pin" } as BorderNodeData;
  await loaded(page, {
    nodes: [node("act", 100, 100), pin("pin", "act", "top", 40), name],
    edges: [],
  });
  // Along the top side, then round the top right corner onto the right side, 10 from its top.
  const frames = await companionFrames(page, [
    [240, 95],
    [325, 110],
  ]);
  // In every frame the pin moved, the name lies on its side; along the top side 30 past it, and
  // past the corner 30 past it, held within the side's length.
  for (const frame of frames) {
    expect(frame.side).toBeDefined();
    expect(frame.nameSide).toBe(frame.side);
    const length = frame.side === "top" ? 220 : 64;
    const wanted = Math.min(frame.pin + 30, length);
    if (frame.leg === 0) expect(wanted).toBe(frame.pin + 30);
    expect(Math.abs(frame.name - wanted)).toBeLessThanOrEqual(Q4);
  }
  expect(frames.at(-1)!.side).toBe("right");
  // Released, the pin's move is told, then the name's, each with its side and its offset.
  expect(await told(page)).toEqual([
    { kind: "nodeMoved", by: "user", id: "pin", side: "right", offset: 10 },
    { kind: "nodeMoved", by: "user", id: "name", side: "right", offset: 40 },
  ]);
  // The host application's copy, kept through `applyChange`, holds the places drawn.
  const copy = await page.evaluate(() => window.exampleGraph());
  const placeOf = (id: string) => {
    const { side, offset, rides } = copy.nodes.find((each) => each.id === id) as BorderNodeData;
    return { side, offset, rides };
  };
  expect([placeOf("pin"), placeOf("name")]).toEqual([
    { side: "right", offset: 10, rides: undefined },
    { side: "right", offset: 40, rides: "pin" },
  ]);
  for (const [id, offset] of [
    ["pin", 10],
    ["name", 40],
  ] as const) {
    const placed = await centreOn(page, id, "act");
    expect(sideOf(placed)).toBe("right");
    expect(Math.abs(placed.y - offset)).toBeLessThanOrEqual(Q4);
  }
});

test("a companion the host removes or adds mid-drag leaves each companion at its own difference", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await open(page);
  // `pin` on the top side at 40; `a`, `b`, and `c` riding it 20, 50, and 90 further on.
  const rider = (id: string, offset: number) =>
    ({ ...pin(id, "act", "top", offset), rides: "pin" }) as BorderNodeData;
  await loaded(page, {
    nodes: [
      node("act", 100, 100),
      pin("pin", "act", "top", 40),
      rider("a", 60),
      rider("b", 90),
      rider("c", 130),
    ],
    edges: [],
  });
  const along = async (offset: number) => pagePoint(page, 100 + offset, 100);
  const start = await along(40);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  const middle = await along(60);
  await page.mouse.move(middle.x, middle.y, { steps: 4 });
  // Between two moves of the drag the host application removes the first companion, and adds a
  // fourth, `d`, 10 past the pin.
  await page.evaluate(
    (added) => {
      window.comb.removeNodes(["a"]);
      window.comb.addNode(added);
    },
    rider("d", 70),
  );
  const end = await along(80);
  await page.mouse.move(end.x, end.y, { steps: 4 });
  await page.mouse.up();
  // Each remaining companion keeps the difference it had at the press, `b` 50 and `c` 90, and
  // `d` the one it had when added, 10.
  for (const [id, gap] of [
    ["b", 50],
    ["c", 90],
    ["d", 10],
  ] as const) {
    const placed = await centreOn(page, id, "act");
    expect(sideOf(placed)).toBe("top");
    expect(Math.abs(placed.x - (80 + gap))).toBeLessThanOrEqual(Q4);
  }
  // Released, the pin's move is told, then each remaining companion's, `d` last, and none of
  // `a`.
  const moved = (await told<{ kind: string; id?: string }>(page)).filter(
    ({ kind }) => kind === "nodeMoved",
  );
  expect(moved.map(({ id }) => id)).toEqual(["pin", "b", "c", "d"]);
  expect(errors).toEqual([]);
});

test("a companion a drag takes to its side's end and back is not told", async ({ page }) => {
  // Verifies: API-edits-report-companion-moves, ARCH-border-nodes-and-companions
  await open(page);
  // `pin` on the top side at 40, `name` riding it 160 further on, at 200 of the side's 220.
  const name = { ...pin("name", "act", "top", 200), rides: "pin" } as BorderNodeData;
  await loaded(page, {
    nodes: [node("act", 100, 100), pin("pin", "act", "top", 40), name],
    edges: [],
  });
  const along = async (offset: number) => pagePoint(page, 100 + offset, 100);
  const [start, away] = [await along(40), await along(120)];
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(away.x, away.y, { steps: 4 });
  // Away, `name` is held at the side's end; back, at its place at the press.
  expect(Math.abs((await centreOn(page, "name", "act")).x - 220)).toBeLessThanOrEqual(Q4);
  await page.mouse.move(start.x, start.y, { steps: 4 });
  await page.mouse.up();
  expect(Math.abs((await centreOn(page, "name", "act")).x - 200)).toBeLessThanOrEqual(Q4);
  expect(await told(page)).toEqual([]);
});

/** The action `act` with `pin` on its top side at 40 and `name` riding it at 70, and the node
 *  `other` with the edge `e` from it to `name`. */
const COMPANIONED: GraphData = {
  nodes: [
    node("act", 100, 100),
    pin("pin", "act", "top", 40),
    { ...pin("name", "act", "top", 70), rides: "pin" } as BorderNodeData,
    node("other", 600, 300),
  ],
  edges: [{ id: "e", source: "other", target: "name" }],
};

test("a companion dragged towards another side stays on its leader's side and is told alone", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, G-17
  await open(page);
  await loaded(page, COMPANIONED);
  const pinAt = (await centreOn(page, "pin", "act")).at;
  // Towards a point nearer the right side than the top: a pin would go round the corner.
  await dragWorld(page, [170, 100], [310, 125]);
  const placed = await centreOn(page, "name", "act");
  expect(sideOf(placed)).toBe("top");
  expect(Math.abs(placed.x - 210)).toBeLessThanOrEqual(Q4);
  expect((await centreOn(page, "pin", "act")).at).toEqual(pinAt);
  expect(await told(page)).toEqual([
    { kind: "nodeMoved", by: "user", id: "name", side: "top", offset: 210 },
  ]);
});

test("removing a pin removes its companion and the edge at the companion", async ({ page }) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  await loaded(page, COMPANIONED);
  await page.evaluate(() => window.comb.removeNodes(["pin"]));
  expect(await told(page)).toEqual([
    { kind: "nodesRemoved", by: "host", nodes: ["pin", "name"], edges: ["e"] },
  ]);
  expect((await boxes(page)).map(({ id }) => id)).toEqual(["act", "other"]);
  expect(await page.evaluate(() => window.inspect().edges.length)).toBe(0);
});

test("addNode of a companion tells nodeAdded with the leader it rides", async ({ page }) => {
  // Verifies: API-edits-report-companion-moves
  await open(page);
  await loaded(page, COMPANIONED);
  const name = { ...pin("name", "act", "top", 70), rides: "pin" } as BorderNodeData;
  await page.evaluate((companion) => {
    window.comb.removeNodes(["name"]);
    window.comb.addNode(companion);
  }, name);
  const added = (await told<{ kind: string }>(page)).find(({ kind }) => kind === "nodeAdded");
  expect(added).toMatchObject({ node: { id: "name", side: "top", offset: 70, rides: "pin" } });
});

test("Delete on the selected pin names its companion and the edge at it to canDelete", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  await loaded(page, COMPANIONED);
  await page.evaluate(() => {
    const w = window as unknown as { deletions: unknown[] };
    w.deletions = [];
    window.canDelete = (deletion) => {
      w.deletions.push(deletion);
      return true;
    };
  });
  const start = (await centreOn(page, "pin", "act")).at;
  await clickWorld(page, start.x, start.y);
  await page.keyboard.press("Delete");
  expect(
    await page.evaluate(() => (window as unknown as { deletions: unknown[] }).deletions),
  ).toEqual([{ nodes: ["pin", "name"], edges: ["e"] }]);
  expect(await told(page)).toEqual([
    { kind: "nodesRemoved", by: "user", nodes: ["pin", "name"], edges: ["e"] },
  ]);
  expect((await boxes(page)).map(({ id }) => id)).toEqual(["act", "other"]);
});

test("a pin dragged straight out of its side stays where it was and is not told", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  await loaded(page, ACTION);
  const start = (await centreOn(page, "pin", "act")).at;
  await dragWorld(page, [start.x, start.y], [start.x + 80, start.y]);
  const placed = await centreOn(page, "pin", "act");
  expect([sideOf(placed), Math.abs(placed.y - 16) <= Q4]).toEqual(["right", true]);
  expect(await told(page)).toEqual([]);
});

test("the pin and the edge docked on it follow the dragged action in each frame", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, REN-moving-layer-follows-pinned-pixijs, G-17
  await open(page);
  const graph: GraphData = {
    nodes: [...ACTION.nodes, node("other", 600, 300)],
    edges: [{ id: "e", source: "other", target: "pin", sourceSide: "left", targetSide: "right" }],
  };
  await loaded(page, graph);
  const [a, b] = [await pagePoint(page, 150, 150), await pagePoint(page, 250, 260)];
  await page.mouse.move(a.x, a.y);
  await page.mouse.down();
  for (let step = 1; step <= 6; step++) {
    await page.mouse.move(a.x + ((b.x - a.x) * step) / 6, a.y + ((b.y - a.y) * step) / 6);
    const placed = await centreOn(page, "pin", "act");
    expect([sideOf(placed), Math.abs(placed.y - 16) <= Q4]).toEqual(["right", true]);
    const edge = await page.evaluate(() => window.inspect().edges.find(({ id }) => id === "e")!);
    // Its target docks at the pin's right side, where the pin is drawn this frame.
    expect(Math.abs(edge.target.x - (placed.at.x + 12))).toBeLessThanOrEqual(Q4);
    expect(Math.abs(edge.target.y - placed.at.y)).toBeLessThanOrEqual(Q4);
  }
  await page.mouse.up();
  const changes = await told<{ kind: string; id: string }>(page);
  expect(changes.map(({ kind, id }) => `${kind} ${id}`)).toEqual(["nodeMoved act"]);
});

test("a pin rides its action into a container, keeps its place through a resize, and is told with neither", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  const graph: GraphData = {
    nodes: [
      { ...node("c", 100, 300), width: 600, height: 300, isContainer: true },
      { ...node("act", 100, 100), content: [], height: 64, resizable: true },
      ACTION.nodes[1]!,
    ],
    edges: [],
  };
  await loaded(page, graph, { x: 50, y: 0, scale: 1 });
  await dragWorld(page, [150, 150], [250, 450]);
  const changes = await told<{ kind: string; id: string; container?: string }>(page);
  expect(changes.map(({ kind, id, container }) => `${kind} ${id} ${container}`)).toEqual([
    "nodeMoved act c",
  ]);
  const placed = await centreOn(page, "pin", "act");
  expect([sideOf(placed), Math.abs(placed.y - 16) <= Q4]).toEqual(["right", true]);
  // A resize from the top that leaves the right side 10 high holds the pin at its end, and one
  // back gives it its offset again.
  const box = (await boxes(page)).find(({ id }) => id === "act")!;
  await clickWorld(page, box.x + 40, box.y + 40);
  const middle = box.x + box.width / 2;
  await dragWorld(page, [middle, box.y], [middle, box.y + 54]);
  const held = await centreOn(page, "pin", "act");
  expect([held.height, sideOf(held), Math.abs(held.y - held.height) <= Q4]).toEqual([
    10,
    "right",
    true,
  ]);
  await dragWorld(page, [middle, box.y + 54], [middle, box.y]);
  const back = await centreOn(page, "pin", "act");
  expect([sideOf(back), Math.abs(back.y - 16) <= Q4]).toEqual(["right", true]);
});

test("removing the action removes its pin and the edge at the pin", async ({ page }) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  const graph: GraphData = {
    nodes: [...ACTION.nodes, node("other", 600, 300)],
    edges: [{ id: "e", source: "other", target: "pin" }],
  };
  await loaded(page, graph);
  await page.evaluate(() => window.comb.removeNodes(["act"]));
  expect(await told(page)).toEqual([
    { kind: "nodesRemoved", by: "host", nodes: ["act", "pin"], edges: ["e"] },
  ]);
  expect((await boxes(page)).map(({ id }) => id)).toEqual(["other"]);
  expect(await page.evaluate(() => window.inspect().edges.length)).toBe(0);
});

test("Delete on the selected action names its pin and the edge at it to canDelete", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  const graph: GraphData = {
    nodes: [...ACTION.nodes, node("other", 600, 300)],
    edges: [{ id: "e", source: "other", target: "pin" }],
  };
  await loaded(page, graph);
  await page.evaluate(() => {
    const w = window as unknown as { deletions: unknown[] };
    w.deletions = [];
    window.canDelete = (deletion) => {
      w.deletions.push(deletion);
      return true;
    };
  });
  await clickWorld(page, 150, 130);
  await page.keyboard.press("Delete");
  expect(
    await page.evaluate(() => (window as unknown as { deletions: unknown[] }).deletions),
  ).toEqual([{ nodes: ["act", "pin"], edges: ["e"] }]);
  expect((await boxes(page)).map(({ id }) => id)).toEqual(["other"]);
});

test("a pin is selected and deleted alone with the edge at it", async ({ page }) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  const graph: GraphData = {
    nodes: [...ACTION.nodes, node("other", 600, 300)],
    edges: [{ id: "e", source: "other", target: "pin" }],
  };
  await loaded(page, graph);
  const start = (await centreOn(page, "pin", "act")).at;
  await clickWorld(page, start.x, start.y);
  await page.keyboard.press("Delete");
  expect(await told(page)).toEqual([
    { kind: "nodesRemoved", by: "user", nodes: ["pin"], edges: ["e"] },
  ]);
  expect((await boxes(page)).map(({ id }) => id)).toEqual(["act", "other"]);
});

test("updateNode that sets a pin's side alone tells the offset Comb held within that side", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  await loaded(page, { nodes: [node("act", 100, 100), pin("pin", "act", "top", 200)], edges: [] });
  await page.evaluate(() => window.comb.updateNode("pin", { side: "right" }));
  expect(await told(page)).toEqual([
    { kind: "nodeUpdated", by: "host", id: "pin", patch: { side: "right", offset: 64 } },
  ]);
  const placed = await centreOn(page, "pin", "act");
  expect([sideOf(placed), Math.abs(placed.y - 64) <= Q4]).toEqual(["right", true]);
});

test("updateNode puts a pin on another side, at that side's end past its length", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  await loaded(page, ACTION);
  await page.evaluate(() => window.comb.updateNode("pin", { side: "top", offset: 1e6 }));
  const placed = await centreOn(page, "pin", "act");
  expect([sideOf(placed), Math.abs(placed.x - placed.width) <= Q4]).toEqual(["top", true]);
  expect(await told(page)).toEqual([
    { kind: "nodeUpdated", by: "host", id: "pin", patch: { side: "top", offset: 220 } },
  ]);
  // `addNode` holds an offset the same way, and tells the node as it took it.
  await page.evaluate(() =>
    window.comb.addNode({
      id: "added",
      width: 24,
      height: 24,
      content: [],
      attachedTo: "act",
      side: "left",
      offset: -5,
    }),
  );
  const added = (await told<{ kind: string; node?: unknown }>(page)).at(-1);
  expect(added).toEqual({
    kind: "nodeAdded",
    by: "host",
    node: {
      id: "added",
      width: 24,
      height: 24,
      shape: "rectangle",
      outline: "solid",
      content: [],
      attachedTo: "act",
      side: "left",
      offset: 0,
    },
  });
});

test("a side or an offset of a node that is no border node is refused by its field in load, addNode, and updateNode", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, Q-7
  await open(page);
  await loaded(page, ACTION);
  const problems = await page.evaluate(() => {
    const problemOf = (call: () => void) => {
      try {
        call();
        return null;
      } catch (error) {
        return (error as { problem?: unknown }).problem;
      }
    };
    const placed = (fields: object) => ({ ...window.node("n", 0, 300), ...fields }) as never;
    const loads = (fields: object) => () =>
      window.comb.load({ nodes: [window.node("a"), placed(fields)], edges: [] });
    return [
      problemOf(loads({ side: "top" })),
      problemOf(loads({ offset: 4 })),
      problemOf(() => window.comb.addNode(placed({ side: "top" }))),
      problemOf(() => window.comb.addNode(placed({ offset: 4 }))),
      problemOf(() => window.comb.updateNode("act", { side: "top" })),
      problemOf(() => window.comb.updateNode("act", { offset: 4 })),
    ];
  });
  const refused = (id: string, field: string) => ({ kind: "invalidAttachment", node: id, field });
  expect(problems).toEqual([
    refused("n", "side"),
    refused("n", "offset"),
    refused("n", "side"),
    refused("n", "offset"),
    refused("act", "side"),
    refused("act", "offset"),
  ]);
  // The graph stays as it was.
  expect((await boxes(page)).map(({ id }) => id)).toEqual(["act", "pin"]);
});

test("a pin on a pin, a resizable pin, and a pin beside x are refused by their field; one on no node as missingNode", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, Q-7
  await open(page);
  await loaded(page, ACTION);
  const cases: [string, object][] = [
    ["attachedTo", { attachedTo: "pin" }],
    ["resizable", { resizable: true }],
    ["x", { x: 4 }],
  ];
  for (const [field, change] of cases) {
    const problem = await page.evaluate(
      ({ graph, fields }) => {
        const nodes = [...graph.nodes, { ...graph.nodes[1]!, id: "p", ...fields }];
        try {
          window.comb.load({ nodes, edges: [] } as GraphData);
          return null;
        } catch (error) {
          return (error as { problem?: unknown }).problem;
        }
      },
      { graph: ACTION, fields: change },
    );
    expect(problem, field).toEqual({ kind: "invalidAttachment", node: "p", field });
  }
  const missing = await page.evaluate((graph) => {
    const nodes = [...graph.nodes, { ...graph.nodes[1]!, id: "p", attachedTo: "z" }];
    try {
      window.comb.load({ nodes, edges: [] } as GraphData);
      return null;
    } catch (error) {
      return (error as { problem?: unknown }).problem;
    }
  }, ACTION);
  expect(missing).toEqual({ kind: "missingNode", borderNode: "p", node: "z" });
  // The graph stays as it was.
  expect((await boxes(page)).map(({ id }) => id)).toEqual(["act", "pin"]);
});

test("a companion that rides wrongly is refused by load and addNode by rides, the graph as it was", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, Q-7
  await open(page);
  await loaded(page, COMPANIONED);
  // No node, no border node, a companion, another side; `b`'s pin, a border node of another node.
  const wrong: [string, object][] = [
    ["z", {}],
    ["act", {}],
    ["name", {}],
    ["pin", { side: "left" }],
    ["bpin", {}],
  ];
  for (const [rides, change] of wrong) {
    const problems = await page.evaluate(
      ({ graph, leader, fields }) => {
        const b = { id: "b", x: 600, y: 600, width: 120, content: [] };
        const bpin = { ...graph.nodes[1]!, id: "bpin", attachedTo: "b" };
        const companion = { ...graph.nodes[2]!, id: "n", rides: leader, ...fields };
        const refusal = (call: () => void) => {
          try {
            call();
            return null;
          } catch (error) {
            return (error as { problem?: unknown }).problem;
          }
        };
        const nodes = [...graph.nodes, b, bpin];
        const load = refusal(() =>
          window.comb.load({ nodes: [...nodes, companion], edges: [] } as GraphData),
        );
        window.comb.load({ nodes, edges: [] } as GraphData);
        const add = refusal(() => window.comb.addNode(companion as GraphData["nodes"][number]));
        return [load, add];
      },
      { graph: COMPANIONED, leader: rides, fields: change },
    );
    const refused = { kind: "invalidAttachment", node: "n", field: "rides" };
    expect(problems, rides).toEqual([refused, refused]);
    const ids = (await boxes(page)).map(({ id }) => id);
    expect(ids, rides).toEqual(["act", "pin", "name", "other", "b", "bpin"]);
  }
});

test("updateNode moving a pin to the left side takes its companion there, told after it by the host", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  // Verifies: API-export-apply-change
  await open(page);
  await loaded(page, COMPANIONED);
  await page.evaluate(() => window.comb.updateNode("pin", { side: "left", offset: 10 }));
  expect(await told(page)).toEqual([
    { kind: "nodeUpdated", by: "host", id: "pin", patch: { side: "left", offset: 10 } },
    { kind: "nodeMoved", by: "host", id: "name", side: "left", offset: 40 },
  ]);
  const placed = await centreOn(page, "name", "act");
  expect([sideOf(placed), Math.abs(placed.y - 40) <= Q4]).toEqual(["left", true]);
  // An offset alone: the companion keeps its difference, told after the update.
  await page.evaluate(() => window.comb.updateNode("pin", { offset: 20 }));
  expect((await told(page)).slice(-2)).toEqual([
    { kind: "nodeUpdated", by: "host", id: "pin", patch: { offset: 20 } },
    { kind: "nodeMoved", by: "host", id: "name", side: "left", offset: 50 },
  ]);
  const copy = await page.evaluate(() => window.exampleGraph());
  const name = copy.nodes.find(({ id }) => id === "name") as BorderNodeData;
  expect([name.side, name.offset, name.rides]).toEqual(["left", 50, "pin"]);
});

test("a patch that sets rides is refused as unknownPatchField and the companion keeps its leader", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves, Q-7
  await open(page);
  await loaded(page, COMPANIONED);
  const problem = await page.evaluate(() => {
    try {
      window.comb.updateNode("name", { rides: "act" } as never);
      return null;
    } catch (error) {
      return (error as { problem?: unknown }).problem;
    }
  });
  expect(problem).toEqual({ kind: "unknownPatchField", node: "name", field: "rides" });
  await page.evaluate(() => window.comb.updateNode("pin", { offset: 100 }));
  expect((await told(page)).at(-1)).toEqual({
    kind: "nodeMoved",
    by: "host",
    id: "name",
    side: "top",
    offset: 130,
  });
});

test("a resize below a companion's difference holds it at the side's end, tells it not, and gives it back", async ({
  page,
}) => {
  // Verifies: ARCH-border-nodes-and-companions, API-edits-report-companion-moves
  await open(page);
  const graph: GraphData = {
    nodes: [
      { ...node("act", 100, 100), content: [], height: 64, resizable: true },
      pin("pin", "act", "top", 40),
      { ...pin("name", "act", "top", 100), rides: "pin" } as BorderNodeData,
    ],
    edges: [],
  };
  await loaded(page, graph);
  await clickWorld(page, 140, 140);
  // The right side's handle in from 320 to 170: the top side 70 long, the name held at its end.
  await dragWorld(page, [320, 132], [170, 132]);
  const held = await centreOn(page, "name", "act");
  expect([held.width, sideOf(held), Math.abs(held.x - 70) <= Q4]).toEqual([70, "top", true]);
  const kinds = (await told<{ kind: string; id: string }>(page)).map((c) => `${c.kind} ${c.id}`);
  expect(kinds).toEqual(["nodeResized act"]);
  // Out again, it lies 60 past the pin once more.
  await dragWorld(page, [170, 132], [320, 132]);
  const back = await centreOn(page, "name", "act");
  expect([sideOf(back), Math.abs(back.x - 100) <= Q4]).toEqual(["top", true]);
  const copy = await page.evaluate(() => window.exampleGraph());
  const name = copy.nodes.find(({ id }) => id === "name") as BorderNodeData;
  expect(name.offset).toBe(100);
});
