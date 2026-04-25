import Phaser from 'phaser'
import {
  WORLD_MAP, TILE_COLORS, TILE_W, TILE_H,
  tileToPixel, TileType,
} from '../../world/worldMap'
import { useAgentStore } from '../../store/agentStore'
import { PhaserBridge } from '../PhaserBridge'
import { AgentCircle } from '../sprites/AgentCircle'
import type { Agent } from '../../types'

const ORIGIN_X = 600
const ORIGIN_Y = 160

export class WorldScene extends Phaser.Scene {
  private sprites = new Map<string, AgentCircle>()
  private isDragging = false
  private dragStartX = 0
  private dragStartY = 0

  constructor() {
    super({ key: 'WorldScene' })
  }

  preload() {
    // Custom sprite support: loaded per agent in create() after store init
  }

  create() {
    this.drawMap()
    this.setupCamera()
    this.setupInputs()
    this.setupBridgeListeners()

    // Spawn sprites for agents already in the store
    for (const agent of useAgentStore.getState().agents) {
      this.spawnAgentSprite(agent)
    }

    // Reactively spawn sprites as agents load (App.tsx triggers initialize())
    useAgentStore.subscribe((state) => {
      for (const agent of state.agents) {
        if (!this.sprites.has(agent.id)) {
          this.spawnAgentSprite(agent)
        }
      }
    })

    // Fallback: re-check after 600ms in case subscription raced with initial load
    this.time.delayedCall(600, () => {
      for (const agent of useAgentStore.getState().agents) {
        if (!this.sprites.has(agent.id)) {
          this.spawnAgentSprite(agent)
        }
      }
    })
  }

  private drawMap() {
    const g = this.add.graphics()

    type TileEntry = { col: number; row: number; type: TileType }
    const tiles: TileEntry[] = []

    for (let row = 0; row < WORLD_MAP.length; row++) {
      for (let col = 0; col < WORLD_MAP[row].length; col++) {
        const type = WORLD_MAP[row][col] as TileType
        if (type !== 'V') tiles.push({ col, row, type })
      }
    }

    tiles.sort((a, b) => (a.col + a.row) - (b.col + b.row))

    for (const { col, row, type } of tiles) {
      const colorHex = TILE_COLORS[type]
      if (!colorHex) continue

      const { x, y } = tileToPixel(col, row, ORIGIN_X, ORIGIN_Y)
      const hw = TILE_W / 2
      const hh = TILE_H / 2

      g.fillStyle(parseInt(colorHex.replace('#', ''), 16), 1)
      g.fillPoints([
        new Phaser.Geom.Point(x, y - hh),
        new Phaser.Geom.Point(x + hw, y),
        new Phaser.Geom.Point(x, y + hh),
        new Phaser.Geom.Point(x - hw, y),
      ], true)

      g.lineStyle(1, 0x000000, 0.15)
      g.strokePoints([
        new Phaser.Geom.Point(x, y - hh),
        new Phaser.Geom.Point(x + hw, y),
        new Phaser.Geom.Point(x, y + hh),
        new Phaser.Geom.Point(x - hw, y),
      ], true)
    }
  }

  private setupCamera() {
    // Large bounds so panning is unconstrained in any direction
    this.cameras.main.setBounds(-2000, -1000, 6000, 4000)
    this.cameras.main.setZoom(1)
    // Start centered on the map
    this.cameras.main.centerOn(ORIGIN_X, ORIGIN_Y)
  }

  private setupInputs() {
    // Zoom toward cursor
    this.input.on('wheel', (ptr: Phaser.Input.Pointer, _objs: unknown, _dx: number, dy: number) => {
      const cam = this.cameras.main
      const oldZoom = cam.zoom
      const newZoom = Phaser.Math.Clamp(oldZoom * (1 - dy * 0.0008), 0.3, 2.5)
      const wx = cam.scrollX + ptr.x / oldZoom
      const wy = cam.scrollY + ptr.y / oldZoom
      cam.setZoom(newZoom)
      cam.scrollX = wx - ptr.x / newZoom
      cam.scrollY = wy - ptr.y / newZoom
    })

    // Pan: any button drag with 6px threshold to preserve sprite clicks
    this.input.on('pointerdown', (ptr: Phaser.Input.Pointer) => {
      this.isDragging = false
      this.dragStartX = ptr.x
      this.dragStartY = ptr.y
    })

    this.input.on('pointermove', (ptr: Phaser.Input.Pointer) => {
      if (!ptr.isDown) return
      const dx = ptr.x - this.dragStartX
      const dy = ptr.y - this.dragStartY
      if (!this.isDragging && Math.sqrt(dx * dx + dy * dy) < 6) return
      this.isDragging = true
      const cam = this.cameras.main
      cam.stopFollow()
      cam.scrollX -= dx / cam.zoom
      cam.scrollY -= dy / cam.zoom
      this.dragStartX = ptr.x
      this.dragStartY = ptr.y
    })

    this.input.on('pointerup', () => {
      this.isDragging = false
    })

    this.input.keyboard?.on('keydown-F', () => {
      this.cameras.main.stopFollow()
    })
  }

  private setupBridgeListeners() {
    PhaserBridge.on((event) => {
      if (event.type === 'agent_move') {
        const { id, tile_x, tile_y } = event.payload
        this.sprites.get(id)?.moveToTile(tile_x, tile_y, ORIGIN_X, ORIGIN_Y)
      } else if (event.type === 'agent_say') {
        const { id, message } = event.payload
        this.sprites.get(id)?.showBubble(message)
      } else if (event.type === 'agent_emote') {
        const { id, expression } = event.payload
        this.sprites.get(id)?.showEmote(expression)
      }
    })
  }

  private spawnAgentSprite(agent: Agent) {
    console.log('[WorldScene] spawnAgentSprite', agent.id, agent.tile_x, agent.tile_y, agent.color)
    const { x, y } = tileToPixel(agent.tile_x ?? 1, agent.tile_y ?? 1, ORIGIN_X, ORIGIN_Y)
    const sprite = new AgentCircle(
      this, x, y,
      agent.id, agent.name, agent.color ?? '#60a5fa',
    )

    sprite.getCircle().on('pointerdown', () => {
      this.cameras.main.startFollow(sprite, true, 0.1, 0.1)
    })

    this.sprites.set(agent.id, sprite)
  }
}
