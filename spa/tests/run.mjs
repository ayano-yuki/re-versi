import { readdirSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const directory = fileURLToPath(new URL('.', import.meta.url))
for (const file of readdirSync(directory).filter((file) => file.endsWith('.test.ts'))) {
  const result = spawnSync(process.execPath, ['--experimental-strip-types', `${directory}/${file}`], {
    stdio: 'inherit',
  })
  if (result.status !== 0) process.exit(result.status ?? 1)
}
