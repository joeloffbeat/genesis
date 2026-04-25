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
    this.load.image('luke', '/assets/sprites/luke.png')
    this.load.image('agent_default', '/assets/sprites/agent_default.png')
    this.load.image('task_scroll', '/assets/objects/task_scroll.png')
    this.load.image('room_tiles', '/assets/tilesets/room_tiles.png')
  }

  create() {
    const { width, height } = this.scale

    // Room floor (placeholder: filled rectangle)
    this.add.rectangle(width / 2, height / 2, width, height, 0x1e1a10)
    this.add.rectangle(width / 2, height / 2, width - 20, height - 20, 0x2a2415)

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
