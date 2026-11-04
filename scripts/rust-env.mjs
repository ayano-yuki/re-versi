import { existsSync, readdirSync } from 'node:fs'
import { spawnSync } from 'node:child_process'

export function rustEnvironment() {
  const env = { ...process.env }
  const key = 'CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER'
  if (env[key] || process.platform !== 'linux' || process.arch !== 'x64') return env
  if (!spawnSync('cc', ['--version'], { stdio: 'ignore' }).error) return env
  if (existsSync('/nix/store')) {
    const compiler = readdirSync('/nix/store')
      .filter((entry) => entry.includes('-gcc-wrapper-') && !entry.endsWith('.drv'))
      .map((entry) => `/nix/store/${entry}/bin/cc`)
      .find(existsSync)
    if (compiler) env[key] = compiler
  }
  return env
}
