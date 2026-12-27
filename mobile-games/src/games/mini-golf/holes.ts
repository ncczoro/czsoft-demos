export interface Hole {
  par: number
  tee: readonly [x: number, y: number]
  cup: readonly [x: number, y: number]
  /** The closed outline, as x y x y … */
  edge: readonly number[]
  /** Closed shapes standing inside it. */
  blocks?: readonly (readonly number[])[]
  bumpers?: readonly (readonly [x: number, y: number, r: number])[]
  sand?: readonly (readonly [x: number, y: number, w: number, h: number])[]
  /** Ponds: ovals that fill this box. */
  water?: readonly (readonly [x: number, y: number, w: number, h: number])[]
  /** The ground falls away here: a steady pull. */
  slopes?: readonly (readonly [x: number, y: number, w: number, h: number, ax: number, ay: number])[]
  /** Turning bars: centre, half length, turns a second. */
  mills?: readonly (readonly [x: number, y: number, half: number, speed: number])[]
}

const box = (x: number, y: number, w: number, h: number) => [x, y, x + w, y, x + w, y + h, x, y + h]

export const HOLES: readonly Hole[] = [
  // A straight one to learn the pull.
  { par: 2, tee: [150, 490], cup: [212, 96], edge: box(110, 40, 140, 500) },
  // The slanted corner sends the ball round.
  { par: 2, tee: [105, 495], cup: [272, 120], edge: [40, 540, 40, 150, 130, 60, 320, 60, 320, 180, 170, 180, 170, 540] },
  { par: 2, tee: [180, 495], cup: [180, 100], edge: [50, 90, 90, 50, 270, 50, 310, 90, 310, 540, 50, 540], bumpers: [[180, 300, 28], [110, 215, 22], [250, 215, 22]] },
  { par: 3, tee: [90, 495], cup: [272, 112], edge: box(36, 50, 288, 490), blocks: [box(36, 350, 178, 16), box(146, 200, 178, 16)], sand: [[232, 240, 92, 86]] },
  { par: 3, tee: [180, 495], cup: [180, 112], edge: [60, 50, 300, 50, 324, 90, 324, 500, 300, 540, 60, 540, 36, 500, 36, 90], water: [[96, 215, 168, 150]] },
  { par: 3, tee: [180, 495], cup: [180, 112], edge: box(50, 50, 260, 490), blocks: [box(50, 290, 82, 20), box(228, 290, 82, 20)], mills: [[180, 300, 41, 0.22]] },
  // Uphill, with a wall in front of the cup.
  { par: 3, tee: [180, 495], cup: [180, 88], edge: box(40, 50, 280, 490), blocks: [box(146, 128, 68, 14)], slopes: [[40, 210, 280, 160, 0, 170]] },
  { par: 3, tee: [102, 495], cup: [258, 490], edge: [40, 540, 40, 110, 100, 50, 260, 50, 320, 110, 320, 540], blocks: [box(165, 190, 30, 350)], sand: [[195, 300, 125, 56]] },
  { par: 4, tee: [180, 500], cup: [180, 92], edge: box(36, 50, 288, 490), blocks: [box(36, 392, 104, 14), box(220, 392, 104, 14)], mills: [[180, 262, 48, -0.2]], bumpers: [[92, 316, 17], [268, 316, 17]], water: [[44, 128, 92, 74], [224, 128, 92, 74]] },
]
