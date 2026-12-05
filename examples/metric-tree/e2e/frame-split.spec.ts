// The split of a frame's main-thread time the benchmark reads (PERF-benchmark-splits-frame-time).
import { expect, test } from "@playwright/test";
import { open, screenCentre } from "./shared";

test("frameSplit sums nothing before timeFrames, and after it times a drag's renders and draws", async ({
  page,
}) => {
  // Verifies: PERF-benchmark-splits-frame-time
  await open(page);
  const northStar = "0:3.0";
  const drag = async () => {
    const from = await screenCentre(page, northStar);
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(from.x, from.y + 60, { steps: 10 });
    await page.mouse.up();
    await page.evaluate(() => window.comb.whenRendered());
    // PixiJS draws on its own ticker within the frame after the render.
    await page.evaluate(() => new Promise(requestAnimationFrame));
  };

  // The example has rendered and PixiJS has drawn, but nothing was timed.
  await drag();
  const untimed = await page.evaluate(() => window.frameSplit());
  expect(untimed.renders).toBe(0);
  expect(untimed.draws).toBe(0);
  expect(Object.values(untimed.ms).every((ms) => ms === 0)).toBe(true);

  await page.evaluate(() => window.timeFrames());
  await drag();
  const timed = await page.evaluate(() => window.frameSplit());
  expect(timed.renders).toBeGreaterThanOrEqual(1);
  expect(timed.draws).toBeGreaterThanOrEqual(1);
  expect(Object.keys(timed.ms).sort()).toEqual(
    ["edges", "engine", "labels", "moving", "nodes", "overlay", "particles", "pixi"].sort(),
  );
  for (const ms of Object.values(timed.ms)) {
    expect(Number.isFinite(ms)).toBe(true);
    expect(ms).toBeGreaterThanOrEqual(0);
  }
});
