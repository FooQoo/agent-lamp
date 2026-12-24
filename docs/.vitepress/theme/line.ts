// The one line of the home page: from the firefly in the navigation bar, behind the iPad,
// through three pictures, into the tail of the large firefly.

interface Box { left: number; right: number; top: number; bottom: number }
interface Spot { x: number; y: number }

export interface Places {
  width: number;
  /** Where the line leaves the navigation bar. */
  startX: number;
  board: Box;
  /** The middle of each picture: eye, moon, plug. */
  pictures: Spot[];
  /** Where the install commands end; the line stays beside them. */
  installBottom: number;
  /** Where the text under each picture ends. */
  textBottoms: number[];
  tail: Spot;
}

export interface Line {
  path: string;
  /** The path up to the board and up to the end of each picture. */
  reaches: string[];
}

// Each picture is drawn from its left side to its right side without lifting the pen,
// around 0,0. Some strokes are drawn twice to come out on the right.
type Step = [command: 'L' | 'C' | 'A', ...numbers: number[]];
const pictures: { half: number; steps: Step[] }[] = [
  { // eye: upper lid, iris, upper lid, lower lid and back
    half: 38,
    steps: [
      ['C', -24, -18, -12, -23, 0, -23], ['C', -14, -23, -14, 9, 0, 9], ['C', 14, 9, 14, -23, 0, -23],
      ['C', 12, -23, 24, -18, 38, 0], ['C', 18, 27, -18, 27, -38, 0], ['C', -18, 27, 18, 27, 38, 0],
    ],
  },
  { // moon
    half: 26,
    steps: [['A', 26, 26, 0, 0, 1, 9, -24.4], ['A', 17, 17, 0, 1, 0, 26, 0], ['A', 26, 26, 0, 0, 1, -26, 0], ['A', 26, 26, 0, 0, 0, 26, 0]],
  },
  { // plug: shoulder and prongs, then the round end with its cable, and back
    half: 18,
    steps: [
      ['L', -18, -16], ['L', -8, -16], ['L', -8, -32], ['L', -8, -16], ['L', 8, -16], ['L', 8, -32], ['L', 8, -16], ['L', 18, -16], ['L', 18, 0],
      ['A', 18, 18, 0, 0, 1, 0, 18], ['L', 0, 32], ['L', 0, 18], ['A', 18, 18, 0, 0, 1, -18, 0], ['A', 18, 18, 0, 0, 0, 18, 0],
    ],
  },
];

/** A picture at its place. With `side` -1 it is mirrored and drawn from right to left. */
function draw({ steps }: { steps: Step[] }, { x, y }: Spot, side: 1 | -1): string {
  return steps.map(([command, ...n]) => {
    if (command === 'A') {
      const [rx, ry, turn, large, sweep, ex, ey] = n;
      return `A${rx} ${ry} ${turn} ${large} ${side === 1 ? sweep : 1 - sweep} ${x + ex * side} ${y + ey}`;
    }
    return command + n.map((v, i) => (i % 2 ? y + v : x + v * side)).join(' ');
  }).join('');
}

export function line({ width, startX, board, pictures: spots, installBottom, textBottoms, tail }: Places): Line {
  const roomy = board.left - startX > 40;
  const left = roomy ? startX : 12;
  const right = roomy ? Math.min(width - 16, Math.max(board.right + 60, spots[2].x + 180)) : width - 12;
  const height = board.bottom - board.top;
  const enter = board.top + height * 0.62;
  const leave = board.top + height * 0.86;
  const bend = Math.min(130, height * 0.3);
  const reaches: string[] = [];

  let path = `M${startX} 0`;
  if (!roomy) path += `C${startX} 28 ${left} 20 ${left} 52`;
  path += `L${left} ${enter - bend}C${left} ${enter - bend * 0.35} ${board.left - (board.left - left) * 0.4} ${enter} ${board.left + 4} ${enter}`;
  reaches.push(path);
  path += `L${board.left + 30} ${enter}L${board.left + 30} ${leave}L${board.left + 4} ${leave}`;

  const side = (x: number) => (x < width / 2 ? left : right);
  const inARow = Math.abs(spots[0].y - spots[1].y) < 2;
  const turn = (x: number, from: number, to: number, into: number) => {
    const r = Math.min(Math.abs(to - from) / 2, Math.max(18, Math.min(60, Math.abs(x - into) * 0.6)));
    const away = into > x ? r : -r;
    return `C${x} ${from} ${x} ${from} ${x} ${from}L${x} ${to - r}Q${x} ${to} ${x + away} ${to}`;
  };

  const outer = side(0);
  const drop = Math.min(60, (spots[0].y - leave) / 2);
  path += `C${outer + (board.left - outer) * 0.4} ${leave} ${outer} ${leave + drop * 0.3} ${outer} ${leave + drop}`;
  path += turn(outer, leave + drop, spots[0].y, spots[0].x);

  spots.forEach((spot, i) => {
    // In a column the line runs down the margins and draws every second picture backwards.
    const way = inARow || i % 2 === 0 ? 1 : -1;
    const { half } = pictures[i];
    path += `L${spot.x - half * way} ${spot.y}` + draw(pictures[i], spot, way);
    reaches.push(path);
    if (inARow || i === spots.length - 1) return;
    const margin = way === 1 ? right : left;
    const next = spots[i + 1];
    path += `L${margin - 24 * way} ${spot.y}Q${margin} ${spot.y} ${margin} ${spot.y + 24}`;
    path += turn(margin, Math.max(spot.y + 24, textBottoms[i] - 20), next.y, next.x);
  });

  const last = spots[spots.length - 1];
  path += `L${right - 60} ${last.y}Q${right} ${last.y} ${right} ${last.y + 60}`;
  const from = Math.min(installBottom, tail.y - 60);
  const rest = tail.y - from;
  path += `L${right} ${from}C${right} ${from + rest * 0.75} ${tail.x - 10} ${tail.y - rest * 0.75} ${tail.x} ${tail.y}`;
  return { path, reaches };
}
