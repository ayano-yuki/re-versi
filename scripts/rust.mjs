import { fileURLToPath } from 'node:url'
import { rustEnvironment } from './rust-env.mjs'
import { signalService, spawnService } from './processes.mjs'

const actions = {
  serve: ['run', '--release', '--bin', 'othello-api'],
  test: ['test', '--workspace'],
  check: ['clippy', '--workspace', '--all-targets', '--', '-D', 'warnings'],
}
const args = actions[process.argv[2] ?? 'serve']
if (!args) {
  console.error('Unknown command: use serve, test or check.')
  process.exit(1)
}
const child = spawnService('cargo', args, {
  cwd: fileURLToPath(new URL('..', import.meta.url)),
  env: rustEnvironment(),
  stdio: 'inherit',
})
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => signalService(child, signal))
child.on('error', (error) => {
  console.error(error.message)
  process.exit(1)
})
child.on('exit', (code) => process.exit(code ?? 0))
