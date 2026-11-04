import { fileURLToPath } from 'node:url'
import { rustEnvironment } from './rust-env.mjs'
import { signalService, spawnService } from './processes.mjs'

const root = fileURLToPath(new URL('..', import.meta.url))
const env = rustEnvironment()
const children = [
  spawnService('cargo', ['run', '--release', '--bin', 'othello-api'], { cwd: root, env, stdio: 'inherit' }),
  spawnService('npm', ['run', 'dev', '--workspace', 'spa'], { cwd: root, env, stdio: 'inherit' }),
]
let stopping = false
function stop(code = 0) {
  if (stopping) return
  stopping = true
  for (const child of children) signalService(child, 'SIGINT')
  setTimeout(() => {
    for (const child of children) signalService(child, 'SIGTERM')
    process.exit(code)
  }, 1000)
}
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => stop())
for (const child of children) {
  child.on('error', (error) => {
    console.error(error.message)
    stop(1)
  })
  child.on('exit', (code) => {
    if (!stopping) stop(code ?? 1)
  })
}
