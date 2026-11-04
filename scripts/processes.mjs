import { spawn } from 'node:child_process'

export function spawnService(command, args, options) {
  return spawn(command, args, { ...options, detached: process.platform !== 'win32' })
}

export function signalService(child, signal) {
  if (!child.pid) return
  try {
    if (process.platform === 'win32') child.kill(signal)
    else process.kill(-child.pid, signal)
  } catch (error) {
    if (error.code !== 'ESRCH') throw error
  }
}
