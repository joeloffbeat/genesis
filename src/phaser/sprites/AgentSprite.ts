import Phaser from 'phaser'
import type { Agent } from '../../types'

export class AgentSprite extends Phaser.GameObjects.Container {
  private sprite: Phaser.GameObjects.Image
  private nameLabel: Phaser.GameObjects.Text
  private thinkingBubble: Phaser.GameObjects.Text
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

    this.thinkingBubble = scene.add.text(0, -24, '', {
      fontSize: '7px',
      color: '#e8d5a0',
      fontFamily: 'monospace',
      wordWrap: { width: 80 },
      backgroundColor: '#0a0803cc',
      padding: { x: 4, y: 2 },
    }).setOrigin(0.5).setVisible(false)

    this.add([this.sprite, this.nameLabel, this.thinkingBubble])
    scene.add.existing(this)

    this.startWander(scene)
  }

  showThought(text: string) {
    const preview = text.slice(0, 60) + (text.length > 60 ? '...' : '')
    this.thinkingBubble.setText(preview).setVisible(true)
    this.scene.time.delayedCall(4000, () => this.thinkingBubble.setVisible(false))
  }

  private startWander(scene: Phaser.Scene) {
    const wander = () => {
      const dx = Phaser.Math.Between(-30, 30)
      const dy = Phaser.Math.Between(-20, 20)
      const nx = Phaser.Math.Clamp(this.x + dx, 48, scene.scale.width - 48)
      const ny = Phaser.Math.Clamp(this.y + dy, 64, scene.scale.height - 64)
      scene.tweens.add({
        targets: this,
        x: nx, y: ny,
        duration: 2000 + Phaser.Math.Between(0, 2000),
        ease: 'Sine.easeInOut',
        onComplete: wander,
      })
    }
    scene.time.delayedCall(Phaser.Math.Between(500, 2000), wander)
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
