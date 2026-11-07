export const apiBase = (import.meta.env.VITE_API_BASE_URL ?? '/api').replace(/\/$/, '')

export class ApiError extends Error {
  constructor(
    message: string,
    readonly status?: number,
  ) {
    super(message)
  }
}

export async function request<T>(
  path: string,
  method = 'GET',
  body?: unknown,
  signal?: AbortSignal,
): Promise<T> {
  let response: Response
  try {
    response = await fetch(`${apiBase}${path}`, {
      method,
      headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
      body: body === undefined ? undefined : JSON.stringify(body),
      signal,
    })
  } catch (error) {
    if (signal?.aborted) throw error
    throw new ApiError('APIに接続できません。Rust APIが起動しているか確認してください。')
  }
  const data = await response.json().catch(() => null)
  if (!response.ok)
    throw new ApiError(
      data?.error?.message ?? `APIエラーが発生しました（${response.status}）。`,
      response.status,
    )
  if (!data) throw new ApiError('APIの応答形式を確認してください。')
  return data as T
}
