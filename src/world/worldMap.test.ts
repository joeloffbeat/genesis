import { describe, it, expect } from 'vitest'
import {
  getTile,
  isWalkable,
  tileToPixel,
  TILE_W,
  TILE_H,
  MAP_ROWS,
  MAP_COLS,
} from './worldMap'

describe('worldMap', () => {
  it('MAP_ROWS and MAP_COLS are correct', () => {
    expect(MAP_ROWS).toBe(9)
    expect(MAP_COLS).toBe(13)
  })

  it('getTile returns B at corners', () => {
    expect(getTile(0, 0)).toBe('B')
    expect(getTile(12, 0)).toBe('B')
    expect(getTile(0, 8)).toBe('B')
  })

  it('getTile returns G inside border', () => {
    expect(getTile(1, 1)).toBe('G')
    expect(getTile(6, 5)).toBe('G')
  })

  it('getTile returns V for out-of-bounds', () => {
    expect(getTile(-1, 0)).toBe('V')
    expect(getTile(0, -1)).toBe('V')
    expect(getTile(100, 100)).toBe('V')
  })

  it('isWalkable returns false for Brick', () => {
    expect(isWalkable(0, 0)).toBe(false)
  })

  it('isWalkable returns true for Grass', () => {
    expect(isWalkable(1, 1)).toBe(true)
  })

  it('isWalkable returns false for out-of-bounds', () => {
    expect(isWalkable(100, 100)).toBe(false)
  })

  it('tileToPixel returns origin for (0,0)', () => {
    const { x, y } = tileToPixel(0, 0, 0, 0)
    expect(x).toBe(0)
    expect(y).toBe(0)
  })

  it('tileToPixel offsets correctly for (1,0)', () => {
    const { x, y } = tileToPixel(1, 0, 0, 0)
    expect(x).toBe(TILE_W / 2)
    expect(y).toBe(TILE_H / 2)
  })

  it('tileToPixel offsets correctly for (0,1)', () => {
    const { x, y } = tileToPixel(0, 1, 0, 0)
    expect(x).toBe(-TILE_W / 2)
    expect(y).toBe(TILE_H / 2)
  })
})
