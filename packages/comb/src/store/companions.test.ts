import { describe, expect, test } from "bun:test";
import type { BorderPlace, Bridge } from "../bridge";
import type { GraphStore } from ".";
import { tellCompanionMoves, type CompanionBefore } from "./companions";

/** A store whose slots hold the identifiers `ids`, recording each `nodeMoved` it is told. */
function storeOf(ids: (string | undefined)[]) {
  const told: [string, string | null, string | undefined][] = [];
  const nodes = ids.map((id) => (id === undefined ? undefined : { id }));
  const state = {
    nodes,
    nodeMoved: (id: string, container: string | null, by?: string) =>
      told.push([id, container, by]),
  };
  return { store: { getState: () => state } as unknown as GraphStore, told };
}

/** A bridge whose `borderOf` answers each slot's place from `places`. */
function bridgeOf(places: (Pick<BorderPlace, "side" | "offset"> | undefined)[]) {
  return { borderOf: (slot: number) => places[slot] } as unknown as Bridge;
}

const before = (slot: number, id: string, offset: number): CompanionBefore => ({
  slot,
  id,
  side: "top",
  offset,
});

describe("a companion's move", () => {
  test("is told for each companion whose place changed, in their order, by whom it names", () => {
    // Verifies: API-edits-report-companion-moves, ARCH-border-nodes-and-companions
    // Verifies: ARCH-store-helpers-serve-both-writers
    const { store, told } = storeOf(["a", "b", "c"]);
    const bridge = bridgeOf([
      { side: "top", offset: 70 },
      { side: "top", offset: 80 },
      { side: "right", offset: 90 },
    ]);
    const read = [before(0, "a", 60), before(1, "b", 80), before(2, "c", 90)];
    tellCompanionMoves(store, bridge, read, "host");
    expect(told).toEqual([
      ["a", null, "host"],
      ["c", null, "host"],
    ]);
  });

  test("is told for none whose slot no longer holds it, nor for one back where it was read", () => {
    // Verifies: API-edits-report-companion-moves, ARCH-border-nodes-and-companions
    // Slot 0 freed, slot 1 holding another node at a new place, slot 2 back at its offset.
    const { store, told } = storeOf([undefined, "x", "c"]);
    const bridge = bridgeOf([undefined, { side: "top", offset: 10 }, { side: "top", offset: 90 }]);
    const read = [before(0, "a", 60), before(1, "b", 80), before(2, "c", 90)];
    tellCompanionMoves(store, bridge, read);
    expect(told).toEqual([]);
  });
});
