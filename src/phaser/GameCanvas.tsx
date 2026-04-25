import { useEffect, useRef } from 'react'
import Phaser from 'phaser'
import { WorldScene } from './scenes/WorldScene'
import { PhaserBridge } from './PhaserBridge'

let gameInstance: Phaser.Game | null = null

export function GameCanvas() {
  const containerRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!containerRef.current || gameInstance) return

    PhaserBridge.initialize()

    gameInstance = new Phaser.Game({
      type: Phaser.AUTO,
      parent: containerRef.current,
      width: window.innerWidth,
      height: window.innerHeight,
      backgroundColor: '#1a1a12',
      scene: [WorldScene],
      scale: {
        mode: Phaser.Scale.RESIZE,
        autoCenter: Phaser.Scale.CENTER_BOTH,
      },
    })

    return () => {
      gameInstance?.destroy(true)
      gameInstance = null
    }
  }, [])

  return (
    <div
      ref={containerRef}
      style={{ position: 'fixed', inset: 0, zIndex: 0 }}
    />
  )
}
