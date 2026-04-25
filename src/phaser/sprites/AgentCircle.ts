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

    // scene.make with add:false creates without adding to scene display list,
    // so the container is the sole owner and renders them at the right position.
    this.circle = scene.make.graphics({ x: 0, y: 0, add: false })
    this.circle.fillStyle(colorNum, 1)
    this.circle.fillCircle(0, 0, 12)
    this.circle.lineStyle(2, 0xffffff, 0.4)
    this.circle.strokeCircle(0, 0, 12)
    this.circle.setInteractive(
      new Phaser.Geom.Circle(0, 0, 12),
      Phaser.Geom.Circle.Contains,
    )

    this.label = scene.make.text({
      x: 0,
      y: 18,
      text: name,
      style: { fontSize: '10px', color: '#ffffff', stroke: '#000000', strokeThickness: 2 },
      add: false,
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
    this.bubble = this.scene.make.text({
      x: 0,
      y: -30,
      text: message,
      style: {
        fontSize: '9px',
        color: '#ffffff',
        backgroundColor: '#1a1a2e',
        padding: { x: 5, y: 3 },
        wordWrap: { width: 120 },
      },
      add: false,
    }).setOrigin(0.5, 1)
    this.add(this.bubble)
    this.bubbleTimer = setTimeout(() => this.clearBubble(), 5000)
  }

  showEmote(expression: string) {
    const emoteMap: Record<string, string> = {
      think: '🤔', sleep: '💤', wave: '👋', happy: '😊', sad: '😔',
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
