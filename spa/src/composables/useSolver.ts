import { onMounted, ref, shallowRef } from 'vue'
import type { BoardInput, Connection, SolveResult } from '../domain/types.ts'
import * as api from '../services/api.ts'

type SearchHooks = {
  input: () => BoardInput
  started: () => void
  completed: (response: SolveResult) => void
}

export function useSolver(hooks: SearchHooks) {
  const busy = ref(false)
  const error = ref('')
  const connection = ref<Connection>('checking')
  const result = shallowRef<SolveResult | null>(null)
  const maxStates = ref(100_000)

  function invalidate() {
    result.value = null
    error.value = ''
  }

  async function checkConnection() {
    connection.value = 'checking'
    connection.value = (await api.health()) ? 'online' : 'offline'
  }

  async function search() {
    if (busy.value) return
    let input: BoardInput
    try {
      input = hooks.input()
    } catch (caught) {
      error.value = (caught as Error).message
      return
    }
    busy.value = true
    error.value = ''
    hooks.started()
    try {
      const response = await api.solve(input, maxStates.value)
      result.value = response
      connection.value = 'online'
      hooks.completed(response)
    } catch (caught) {
      error.value = (caught as Error).message
      await checkConnection()
    } finally {
      busy.value = false
    }
  }

  onMounted(checkConnection)
  return { busy, error, connection, result, maxStates, invalidate, checkConnection, search }
}
