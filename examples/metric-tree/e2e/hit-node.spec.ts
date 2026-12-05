// The node a press grabs, as the testing entry names it for the benchmark's drags
// (REN-node-content-and-outline-hits).
import { expect, test } from "@playwright/test";
import { open, screenCentre } from "./shared";

test("hitNode names the node a press at its centre grabs, and none where a press hits no node", async ({
  page,
}) => {
  // Verifies: REN-node-content-and-outline-hits
  await open(page);
  const northStar = "0:3.0";
  const at = await screenCentre(page, northStar);
  const named = await page.evaluate(({ x, y }) => {
    const rect = document.querySelector("#canvas canvas")!.getBoundingClientRect();
    return window.hitNode(x - rect.left, y - rect.top);
  }, at);
  expect(named).toBe(northStar);

  // A point a press finds nothing at, near the canvas's top left.
  const empty = await page.evaluate(() => {
    const rect = document.querySelector("#canvas canvas")!.getBoundingClientRect();
    for (let y = 4; y < rect.height / 2; y += 3) {
      for (let x = 4; x < rect.width / 2; x += 3) {
        if (window.hitKind(x, y) === "none") return { kind: "none", node: window.hitNode(x, y) };
      }
    }
    return null;
  });
  expect(empty).toEqual({ kind: "none", node: undefined });
});
