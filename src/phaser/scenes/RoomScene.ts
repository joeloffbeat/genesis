import Phaser from 'phaser'
import { AgentSprite } from '../sprites/AgentSprite'
import { PhaserBridge } from '../PhaserBridge'
import type { Agent } from '../../types'

export class RoomScene extends Phaser.Scene {
  private agentSprites = new Map<string, AgentSprite>()
  private voidOverlay!: Phaser.GameObjects.Rectangle
  private taskObjects: Phaser.GameObjects.Text[] = []

  constructor() {
    super({ key: 'RoomScene' })
  }

  preload() {
    this.load.spritesheet('luke', '/assets/sprites/luke.png', { frameWidth: 21, frameHeight: 17 })
    this.load.spritesheet('agent_default', '/assets/sprites/agent_default.png', { frameWidth: 21, frameHeight: 17 })
    this.load.image('tile_stone', '/assets/tilesets/stone.png')
    this.load.image('tile_brick', '/assets/tilesets/brick.png')
    this.load.image('tile_rock', '/assets/tilesets/rock.png')
  }

  create() {
    const { width, height } = this.scale
    const T = 32

    // Dark void background
    this.add.rectangle(width / 2, height / 2, width, height, 0x08080f)

    // Isometric stone floor — staggered rows
    const rows = Math.ceil(height / (T / 2)) + 2
    const cols = Math.ceil(width / T) + 2
    for (let row = 0; row < rows; row++) {
      for (let col = -1; col < cols; col++) {
        const x = col * T + (row % 2 === 1 ? T / 2 : 0)
        const y = row * (T / 2)
        this.add.image(x, y, 'tile_stone').setAlpha(0.85)
      }
    }

    // Brick border top and bottom
    for (let col = -1; col < cols; col++) {
      this.add.image(col * T, 0, 'tile_brick').setDepth(1)
      this.add.image(col * T + T / 2, height, 'tile_brick').setDepth(1)
    }

    // Rock decorations at corners
    ;[
      [width * 0.12, height * 0.25],
      [width * 0.88, height * 0.25],
      [width * 0.15, height * 0.70],
      [width * 0.85, height * 0.65],
    ].forEach(([x, y]) => this.add.image(x, y, 'tile_rock').setScale(1.2).setDepth(2))

    // Void overlay (starts invisible)
    this.voidOverlay = this.add
      .rectangle(width / 2, height / 2, width, height, 0x000000)
      .setAlpha(0)
      .setDepth(10)

    // Subscribe to PhaserBridge events
    const unsubscribe = PhaserBridge.on((event) => {
      switch (event.type) {
        case 'agent_state_changed':
          this.onAgentStateChanged(event.payload)
          break
        case 'void_entered':
          this.onVoidEntered()
          break
        case 'void_exited':
          this.onVoidExited()
          break
        case 'task_assigned':
          this.onTaskAssigned(event.payload.title)
          break
        case 'deliberation_chunk': {
          const sprite = this.agentSprites.get(event.payload.agent_id)
          sprite?.showThought(event.payload.chunk)
          break
        }
      }
    })

    this.events.on('destroy', unsubscribe)
    this.scale.on('resize', this.onResize, this)
  }

  spawnAgent(agent: Agent) {
    if (this.agentSprites.has(agent.id)) return
    const sprite = new AgentSprite(this, agent)
    this.agentSprites.set(agent.id, sprite)
  }

  private onAgentStateChanged(agent: Agent) {
    const sprite = this.agentSprites.get(agent.id)
    if (!sprite) return
    if (agent.sleep_debt > 0.8) sprite.crash()
  }

  private onVoidEntered() {
    this.tweens.add({ targets: this.voidOverlay, alpha: 0.85, duration: 1500 })
    this.agentSprites.forEach((s) => s.enterVoid())
  }

  private onVoidExited() {
    this.tweens.add({ targets: this.voidOverlay, alpha: 0, duration: 2000 })
    this.agentSprites.forEach((s) => s.exitVoid())
  }

  private onTaskAssigned(title: string) {
    const { width, height } = this.scale
    const x = Phaser.Math.Between(60, width - 60)
    const y = Phaser.Math.Between(60, height - 80)
    const obj = this.add
      .text(x, y, `📜 ${title}`, {
        fontSize: '8px',
        color: '#c4a882',
        fontFamily: 'monospace',
        backgroundColor: '#1a1208aa',
        padding: { x: 4, y: 2 },
      })
      .setInteractive()
    this.taskObjects.push(obj)
  }

  private onResize(gameSize: Phaser.Structs.Size) {
    this.voidOverlay.setSize(gameSize.width, gameSize.height)
      .setPosition(gameSize.width / 2, gameSize.height / 2)
  }
}
