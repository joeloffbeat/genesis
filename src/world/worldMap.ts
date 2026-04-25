export type TileType = 'G' | 'B' | 'R' | 'W' | 'V'

export const WORLD_MAP: string[] = [
  'BBBBBBBBBBBBB',
  'BGGGGGGGGGGGB',
  'BGGRRRGGGGGGB',
  'BGGGGGWWWGGGB',
  'BGGGGGWWWGGGB',
  'BGGGGGGGGGGGB',
  'BGGGRGGGGGGGB',
  'BGGGGGGGGGGGB',
  'BBBBBBBBBBBBB',
]

export const MAP_ROWS = WORLD_MAP.length
export const MAP_COLS = WORLD_MAP[0].length

export const TILE_W = 48
export const TILE_H = 24

export const TILE_COLORS: Record<TileType, string | null> = {
  G: '#4a7c3f',
  B: '#7a6045',
  R: '#8b7355',
  W: '#2980b9',
  V: null,
}

export const WALKABLE: Record<TileType, boolean> = {
  G: true,
  B: false,
  R: true,
  W: false,
  V: false,
}

export function getTile(col: number, row: number): TileType {
  const rowStr = WORLD_MAP[row]
  if (!rowStr || col < 0 || col >= rowStr.length) return 'V'
  return rowStr[col] as TileType
}

export function isWalkable(col: number, row: number): boolean {
  return WALKABLE[getTile(col, row)] ?? false
}

export function tileToPixel(col: number, row: number, originX = 0, originY = 0) {
  return {
    x: (col - row) * (TILE_W / 2) + originX,
    y: (col + row) * (TILE_H / 2) + originY,
  }
}
