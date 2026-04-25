import Phaser from 'phaser'
import { tileToPixel } from '../../world/worldMap'

export class AgentCircle extends Phaser.GameObjects.Container {
  private circle: Phaser.GameObjects.Graphics
  private label: Phaser.GameObjects.Text
  private bubble: Phaser.GameObjects.Text | null = null
  private bubbleTimer: ReturnType<typeof setTimeout> | null = null

  constructor(
    scene: Phaser.Scene,
    x: number,
    y: number,
    private agentId: string,
    name: string,
    color: string,
  ) {
    super(scene, x, y)

    const colorNum = parseInt(color.replace('#', ''), 16)

    // Use raw constructors — scene.add.* also registers to the scene display list,
    // which causes double-rendering when children are later added to a Container.
    this.circle = new Phaser.GameObjects.Graphics(scene)
    this.circle.fillStyle(colorNum, 1)
    this.circle.fillCircle(0, 0, 12)
    this.circle.lineStyle(2, 0xffffff, 0.4)
    this.circle.strokeCircle(0, 0, 12)
    this.circle.setInteractive(
      new Phaser.Geom.Circle(0, 0, 12),
      Phaser.Geom.Circle.Contains,
    )

    this.label = new Phaser.GameObjects.Text(scene, 0, 18, name, {
      fontSize: '10px',
      color: '#ffffff',
      stroke: '#000000',
      strokeThickness: 2,
    }).setOrigin(0.5)

    this.add([this.circle, this.label])
    scene.add.existing(this)
  }

  getId(): string {
    return this.agentId
  }

  getCircle(): Phaser.GameObjects.Graphics {
    return this.circle
  }

  moveToTile(col: number, row: number, originX: number, originY: number) {
    const { x, y } = tileToPixel(col, row, originX, originY)
    this.scene.tweens.add({
      targets: this,
      x,
      y,
      duration: 300,
      ease: 'Power2',
    })
  }

  showBubble(message: string) {
    this.clearBubble()

    this.bubble = new Phaser.GameObjects.Text(this.scene, 0, -30, message, {
      fontSize: '9px',
      color: '#ffffff',
      backgroundColor: '#1a1a2e',
      padding: { x: 5, y: 3 },
      wordWrap: { width: 120 },
    }).setOrigin(0.5, 1)

    this.add(this.bubble)

    this.bubbleTimer = setTimeout(() => this.clearBubble(), 5000)
  }

  showEmote(expression: string) {
    const emoteMap: Record<string, string> = {
      think: '🤔',
      sleep: '💤',
      wave: '👋',
      happy: '😊',
      sad: '😔',
    }
    this.showBubble(emoteMap[expression] ?? expression)
  }

  private clearBubble() {
    if (this.bubbleTimer !== null) {
      clearTimeout(this.bubbleTimer)
      this.bubbleTimer = null
    }
    if (this.bubble) {
      this.bubble.destroy()
      this.bubble = null
    }
  }

  destroy(fromScene?: boolean) {
    this.clearBubble()
    super.destroy(fromScene)
  }
}
