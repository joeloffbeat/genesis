import { useEffect, useRef } from 'react'
import Phaser from 'phaser'
import { RoomScene } from './scenes/RoomScene'
import { PhaserBridge } from './PhaserBridge'
import { useAgentStore } from '../store/agentStore'

let gameInstance: Phaser.Game | null = null

export function GameCanvas() {
  const containerRef = useRef<HTMLDivElement>(null)
  const sceneRef = useRef<RoomScene | null>(null)
  const agents = useAgentStore((s) => s.agents)

  useEffect(() => {
    if (!containerRef.current || gameInstance) return

    PhaserBridge.initialize()

    gameInstance = new Phaser.Game({
      type: Phaser.AUTO,
      parent: containerRef.current,
      width: window.innerWidth,
      height: window.innerHeight,
      backgroundColor: '#1a1a12',
      scene: [RoomScene],
      scale: {
        mode: Phaser.Scale.RESIZE,
        autoCenter: Phaser.Scale.CENTER_BOTH,
      },
    })

    gameInstance.events.on('ready', () => {
      sceneRef.current = gameInstance!.scene.getScene('RoomScene') as RoomScene
    })

    return () => {
      gameInstance?.destroy(true)
      gameInstance = null
    }
  }, [])

  useEffect(() => {
    const scene = sceneRef.current
    if (!scene) return
    agents.forEach((agent) => scene.spawnAgent(agent))
  }, [agents])

  return (
    <div
      ref={containerRef}
      style={{ position: 'fixed', inset: 0, zIndex: 0 }}
    />
  )
}
