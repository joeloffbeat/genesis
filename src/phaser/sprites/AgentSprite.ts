import Phaser from 'phaser'
import type { Agent } from '../../types'

// Walk animation: cycle 3 frames from the spritesheet's first row
const WALK_FRAMES = [0, 1, 2]
const WALK_FRAME_MS = 160
const BOB_AMPLITUDE = 3
const BOB_DURATION = 650

export class AgentSprite extends Phaser.GameObjects.Container {
  private sprite: Phaser.GameObjects.Image
  private nameLabel: Phaser.GameObjects.Text
  private thinkingBubble: Phaser.GameObjects.Text
  private walkTimer!: Phaser.Time.TimerEvent
  private walkFrameIdx = 0
  agentId: string

  constructor(scene: Phaser.Scene, agent: Agent) {
    super(scene, agent.world_x, agent.world_y)
    this.agentId = agent.id

    this.sprite = scene.add.image(0, 0, agent.sprite_key, 0).setScale(3)

    this.nameLabel = scene.add.text(0, 28, agent.name, {
      fontSize: '8px',
      color: '#c4a882',
      fontFamily: 'monospace',
    }).setOrigin(0.5)

    this.thinkingBubble = scene.add.text(0, -30, '', {
      fontSize: '7px',
      color: '#e8d5a0',
      fontFamily: 'monospace',
      wordWrap: { width: 80 },
      backgroundColor: '#0a0803cc',
      padding: { x: 4, y: 2 },
    }).setOrigin(0.5).setVisible(false)

    this.add([this.sprite, this.nameLabel, this.thinkingBubble])
    scene.add.existing(this)

    // Idle bob — offset phase per agent so they don't all bob in sync
    scene.tweens.add({
      targets: this.sprite,
      y: -BOB_AMPLITUDE,
      duration: BOB_DURATION,
      ease: 'Sine.easeInOut',
      yoyo: true,
      repeat: -1,
      delay: Phaser.Math.Between(0, BOB_DURATION),
    })

    // Walk frame ticker — starts paused, activated during wander tween
    this.walkTimer = scene.time.addEvent({
      delay: WALK_FRAME_MS,
      callback: this.advanceWalkFrame,
      callbackScope: this,
      loop: true,
      paused: true,
    })

    this.startWander(scene)
  }

  private advanceWalkFrame() {
    this.walkFrameIdx = (this.walkFrameIdx + 1) % WALK_FRAMES.length
    this.sprite.setFrame(WALK_FRAMES[this.walkFrameIdx])
  }

  private startWalk(dx: number) {
    this.sprite.setFlipX(dx < 0)
    this.walkTimer.paused = false
  }

  private stopWalk() {
    this.walkTimer.paused = true
    this.walkFrameIdx = 0
    this.sprite.setFrame(1) // idle frame — center of walk cycle
  }

  showThought(text: string) {
    const preview = text.slice(0, 60) + (text.length > 60 ? '...' : '')
    this.thinkingBubble.setText(preview).setVisible(true)
    this.scene.time.delayedCall(4000, () => this.thinkingBubble.setVisible(false))
  }

  private startWander(scene: Phaser.Scene) {
    const wander = () => {
      const dx = Phaser.Math.Between(-60, 60)
      const dy = Phaser.Math.Between(-35, 35)
      const nx = Phaser.Math.Clamp(this.x + dx, 48, scene.scale.width - 48)
      const ny = Phaser.Math.Clamp(this.y + dy, 64, scene.scale.height - 64)
      const actualDx = nx - this.x

      this.startWalk(actualDx)

      scene.tweens.add({
        targets: this,
        x: nx,
        y: ny,
        duration: 1400 + Phaser.Math.Between(0, 1800),
        ease: 'Sine.easeInOut',
        onComplete: () => {
          this.stopWalk()
          scene.time.delayedCall(Phaser.Math.Between(600, 2200), wander)
        },
      })
    }

    scene.time.delayedCall(Phaser.Math.Between(300, 1500), wander)
  }

  enterVoid() {
    this.scene.tweens.add({ targets: this, alpha: 0.2, duration: 800 })
  }

  exitVoid() {
    this.scene.tweens.add({ targets: this, alpha: 1, duration: 1200 })
    this.showThought('...where am I?')
  }

  crash() {
    this.scene.tweens.add({ targets: this.sprite, angle: 90, duration: 600 })
    this.nameLabel.setColor('#c83c3c')
  }
}
