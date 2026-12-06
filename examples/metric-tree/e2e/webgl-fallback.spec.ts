// WebGL2, or the Canvas 2D fallback a host application opts in to (REN-webgl2-or-canvas-fallback).
import { expect, test } from "@playwright/test";
import { open } from "./shared";

test("without WebGL, Comb refuses instead of drawing without edges", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(`${error.name}: ${error.message}`));
  // A browser without WebGL: every WebGL context is refused, as where no GPU process starts.
  await page.addInitScript(() => {
    const getContext = HTMLCanvasElement.prototype.getContext;
    Object.defineProperty(HTMLCanvasElement.prototype, "getContext", {
      value(this: HTMLCanvasElement, id: string, options?: unknown) {
        return id.startsWith("webgl") ? null : Reflect.apply(getContext, this, [id, options]);
      },
    });
  });
  await page.goto("/");
  await expect
    .poll(() => errors)
    .toContainEqual(expect.stringContaining("RendererUnavailableError"));
  await expect(page.locator("#canvas canvas")).toHaveCount(0);
});

test("without WebGL, a host application that opts in gets Canvas 2D with its edges", async ({
  page,
}) => {
  // Verifies: REN-webgl2-or-canvas-fallback
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(`${error.name}: ${error.message}`));
  await page.addInitScript(() => {
    const getContext = HTMLCanvasElement.prototype.getContext;
    Object.defineProperty(HTMLCanvasElement.prototype, "getContext", {
      value(this: HTMLCanvasElement, id: string, options?: unknown) {
        return id.startsWith("webgl") ? null : Reflect.apply(getContext, this, [id, options]);
      },
    });
  });
  await open(page, "?fallback=canvas");
  const drawn = await page.evaluate(() => {
    const snapshot = window.inspect();
    return {
      renderer: snapshot.renderer,
      nodes: snapshot.nodes.length,
      edgeTriangles: snapshot.edgeTriangles,
    };
  });
  // One tree: 15 nodes, all in view after fitView.
  expect(drawn.renderer).toBe("canvas");
  expect(drawn.nodes).toBe(15);
  expect(drawn.edgeTriangles).toBeGreaterThan(0);
  // Drawn, not only counted: with the nodes and the edge labels hidden, the canvas holds pixels
  // in the green of the tree's positively correlated edges, which only the edges layer paints;
  // within 16 per channel, since antialiasing blends the pixels at a triangle's border, and the
  // background, grey, and red lie far outside that.
  const green = await page.evaluate(async () => {
    window.showLayers({ nodes: false, edgeLabels: false });
    await window.comb.whenRendered();
    await new Promise(requestAnimationFrame);
    const source = document.querySelector<HTMLCanvasElement>("#canvas canvas")!;
    const copy = document.createElement("canvas");
    copy.width = source.width;
    copy.height = source.height;
    const context = copy.getContext("2d")!;
    context.drawImage(source, 0, 0);
    const { data } = context.getImageData(0, 0, copy.width, copy.height);
    let count = 0;
    for (let i = 0; i < data.length; i += 4) {
      const off = [0x22, 0xa5, 0x5b].map((value, channel) => Math.abs(data[i + channel]! - value));
      if (Math.max(...off) <= 16) count += 1;
    }
    return count;
  });
  expect(green).toBeGreaterThan(0);
  expect(errors).toEqual([]);
});

test("an engine's error comes before the renderer's, which fails while the engine loads", async ({
  page,
}) => {
  // Verifies: REN-webgl2-or-canvas-fallback, API-host-hands-comb-engine
  await open(page);
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(`${error.name}: ${error.message}`));
  const outcome = await page.evaluate(async () => {
    // From here on every WebGL context is refused, so that the renderer fails as well.
    const getContext = HTMLCanvasElement.prototype.getContext;
    Object.defineProperty(HTMLCanvasElement.prototype, "getContext", {
      value(this: HTMLCanvasElement, id: string, options?: unknown) {
        return id.startsWith("webgl") ? null : Reflect.apply(getContext, this, [id, options]);
      },
    });
    const host = document.createElement("div");
    host.style.cssText = "position: fixed; left: 0; top: 0; width: 300px; height: 200px";
    document.body.appendChild(host);
    // A string is no engine; it arrives late, so that the renderer fails while Comb waits for it.
    type Engine = Parameters<typeof window.createComb>[1]["engine"];
    const engine = new Promise((settle) =>
      setTimeout(() => settle("engine.wasm"), 300),
    ) as unknown as Engine;
    const error = await window.createComb(host, { engine }).then(
      () => "none",
      (thrown: Error) => thrown.name,
    );
    return { error, hostChildren: host.childElementCount };
  });
  expect(outcome).toEqual({ error: "EngineSourceError", hostChildren: 0 });
  // The renderer's failure, while the engine loaded, reaches the page as no unhandled error.
  await page.evaluate(() => new Promise(requestAnimationFrame));
  expect(errors).toEqual([]);
});

test("an engine's error destroys the renderer Comb made while the engine loaded", async ({
  page,
}) => {
  // Verifies: API-host-hands-comb-engine
  await open(page);
  const lost = await page.evaluate(async () => {
    // Every WebGL context made from here on, to see that the renderer's is let go.
    const made: WebGL2RenderingContext[] = [];
    const getContext = HTMLCanvasElement.prototype.getContext;
    Object.defineProperty(HTMLCanvasElement.prototype, "getContext", {
      value(this: HTMLCanvasElement, id: string, options?: unknown) {
        const context = Reflect.apply(getContext, this, [id, options]);
        if (id === "webgl2" && context) made.push(context as WebGL2RenderingContext);
        return context;
      },
    });
    const host = document.createElement("div");
    document.body.appendChild(host);
    // A string is no engine; it arrives once the renderer is made.
    type Engine = Parameters<typeof window.createComb>[1]["engine"];
    const engine = new Promise((settle) =>
      setTimeout(() => settle("engine.wasm"), 300),
    ) as unknown as Engine;
    await window.createComb(host, { engine }).catch(() => undefined);
    // The renderer is destroyed once it is made, which may be after the engine's error.
    const allLost = () => made.length > 0 && made.every((context) => context.isContextLost());
    for (let frame = 0; frame < 600 && !allLost(); frame++)
      await new Promise(requestAnimationFrame);
    return { made: made.length, lost: made.filter((context) => context.isContextLost()).length };
  });
  expect(lost.made).toBeGreaterThanOrEqual(1);
  expect(lost.lost).toBe(lost.made);
});

test("a host element laid out while the engine loads gets a canvas of its size", async ({
  page,
}) => {
  await open(page);
  const size = await page.evaluate(async () => {
    // In the page only once the engine arrives, late, after PixiJS has read the size it had.
    const host = document.createElement("div");
    host.style.cssText = "position: fixed; left: 0; top: 0; width: 300px; height: 200px";
    const engine = fetch(window.engineUrl).then(async (response) => {
      await new Promise((settle) => setTimeout(settle, 300));
      document.body.appendChild(host);
      return response;
    });
    const created = window.createComb(host, { engine });
    const comb = await created;
    await comb.whenRendered();
    const canvas = host.querySelector("canvas")!;
    return { width: canvas.clientWidth, height: canvas.clientHeight };
  });
  expect(size).toEqual({ width: 300, height: 200 });
});
