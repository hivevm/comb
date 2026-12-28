// The nodes at the far level of detail (REN-virtualized-nested-scene): one particle per node in
// view, a plain box in one ParticleContainer, without text, so that a view of the whole graph binds
// no display object per node. Every property is static: a sync uploads them once, and the frames
// between syncs upload nothing.
import { Particle, ParticleContainer, Texture } from "pixi.js";
import type { GraphView } from "../store";

/** The colour of a node drawn as a particle, and of the selected one. */
export const FAR_NODE_COLOR = 0xc3c8d1;
export const FAR_SELECTED_COLOR = 0x3b82f6;

/** No node hidden. */
const NONE_HIDDEN: ReadonlySet<number> = new Set();

/** Shows `particle` opaque in `tint`, setting each only where it changes: PixiJS converts a tint
 *  anew on every set, and a query at the far level syncs every node. */
function shown(particle: Particle, tint: number): void {
  if (particle.tint !== tint) particle.tint = tint;
  if (particle.alpha !== 1) particle.alpha = 1;
}

/** The particles layer: a pooled particle for every node slot it is given. */
export class NodeParticles extends ParticleContainer {
  private readonly pool: Particle[] = [];
  private madeCount = 0;
  /** The slots the particles stand for, in their order, and the sizes they were drawn at, a width
   *  and a height each; grown as needed, never shrunk. */
  private slots = new Uint32Array(1024);
  private sizes = new Float32Array(2048);
  private nodes: GraphView["nodes"] = [];
  /** The nodes whose particles a drag left undrawn since the last sync
   *  (REN-moving-layer-follows-pinned-pixijs). */
  private hidden: ReadonlySet<number> = NONE_HIDDEN;
  /** The node the last sync tinted as selected, if it drew it. */
  highlighted: string | null = null;

  constructor() {
    super({
      texture: Texture.WHITE,
      dynamicProperties: {
        position: false,
        vertex: false,
        rotation: false,
        uvs: false,
        color: false,
      },
    });
  }

  /** Places a particle at each of `slots`, sized as its node in `sizes`, its height the one its
   *  content lays out to (REN-node-content-and-outline-hits), and tinted where it is selected, and
   *  none elsewhere. */
  sync(state: GraphView, slots: Uint32Array, positions: Float32Array, sizes: Float32Array): void {
    const particles = this.particleChildren;
    if (this.slots.length < slots.length) {
      this.slots = new Uint32Array(slots.length * 2);
      this.sizes = new Float32Array(slots.length * 4);
    }
    const selected = state.selection?.kind === "node" ? state.selection.id : null;
    this.highlighted = null;
    this.hidden = NONE_HIDDEN;
    particles.length = 0;
    for (const slot of slots) {
      const node = state.nodes[slot];
      if (!node) continue;
      const i = particles.length;
      this.slots[i] = slot;
      const particle = (this.pool[i] ??= this.made());
      const isSelected = node.id === selected;
      if (isSelected) this.highlighted = node.id;
      shown(particle, isSelected ? FAR_SELECTED_COLOR : FAR_NODE_COLOR);
      particle.x = positions[slot * 2]!;
      particle.y = positions[slot * 2 + 1]!;
      const [width, height] = [sizes[slot * 2]!, sizes[slot * 2 + 1]!];
      this.sizes.set([width, height], i * 2);
      particle.scaleX = width / Texture.WHITE.width;
      particle.scaleY = height / Texture.WHITE.height;
      particles.push(particle);
    }
    this.update();
    this.nodes = state.nodes;
  }

  /** Leaves the particles of the nodes in `hidden` undrawn, which a drag draws in its moving
   *  layer: every property is static, so this uploads them all, once a drag
   *  (REN-moving-layer-follows-pinned-pixijs). */
  hide(hidden: ReadonlySet<number>): void {
    this.hidden = hidden;
    const count = this.particleChildren.length;
    for (let i = 0; i < count; i++) if (hidden.has(this.slots[i]!)) this.pool[i]!.alpha = 0;
    this.update();
  }

  /** Whether the last sync drew a particle of the node in `slot`. */
  holds(slot: number): boolean {
    const count = this.particleChildren.length;
    for (let i = 0; i < count; i++) if (this.slots[i] === slot) return true;
    return false;
  }

  /** How many particles the pool has made; it makes one only for a slot beyond its size. */
  get created(): number {
    return this.madeCount;
  }

  private made(): Particle {
    this.madeCount += 1;
    return new Particle({ texture: Texture.WHITE });
  }

  /** Whether the last sync drew the node `id`, found without building `drawn`. */
  draws(id: string): boolean {
    const count = this.particleChildren.length;
    for (let i = 0; i < count; i++) {
      const slot = this.slots[i]!;
      if (!this.hidden.has(slot) && this.nodes[slot]?.id === id) return true;
    }
    return false;
  }

  /** The nodes the last sync drew, with their place and size. */
  drawn(): { id: string; x: number; y: number; width: number; height: number }[] {
    return this.particleChildren.flatMap((particle, i) => {
      const node = this.nodes[this.slots[i]!];
      if (!node || this.hidden.has(this.slots[i]!)) return [];
      const [width, height] = [this.sizes[i * 2]!, this.sizes[i * 2 + 1]!];
      return [{ id: node.id, x: particle.x, y: particle.y, width, height }];
    });
  }
}
