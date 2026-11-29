// `Comb.boxOf` on a page (API-host-asks-world-box): the box of a node as the canvas draws it, and,
// after `destroy`, which frees no engine, the same answers as before it, as `heightOf` keeps
// answering. The rest of the method is tested in `packages/comb/src/api/boxes.test.ts`.
import { expect, test } from "@playwright/test";
import { open } from "./shared";

test("boxOf answers the drawn box of a node, and after destroy keeps answering as before it", async ({
  page,
}) => {
  // Verifies: API-host-asks-world-box
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await open(page);
  const answers = await page.evaluate(async () => {
    const { comb } = window;
    const ids = window
      .exampleGraph()
      .nodes.slice(0, 3)
      .map(({ id }) => id);
    await comb.whenRendered();
    const drawn = new Map(window.inspect().nodes.map((node) => [node.id, node]));
    const before = ids.map((id) => comb.boxOf(id));
    const asDrawn = ids.map((id) => {
      const { x, y, width, height } = drawn.get(id)!;
      return { x, y, width, height };
    });
    comb.destroy();
    const after = ids.map((id) => comb.boxOf(id));
    return { before, asDrawn, after, unknown: comb.boxOf("never") ?? null };
  });
  expect(answers.before).toEqual(answers.asDrawn);
  expect(answers.before.every((box) => box !== undefined)).toBe(true);
  expect(answers.after).toEqual(answers.before);
  expect(answers.unknown).toBeNull();
  expect(errors).toEqual([]);
});
