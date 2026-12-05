export type CommandErrorCode =
  | 'INVALID_INPUT'
  | 'NOT_FOUND'
  | 'PERMISSION_DENIED'
  | 'CONFLICT'
  | 'UNSUPPORTED'
  | 'UNSUPPORTED_VERSION'
  | 'STALE_PLAN'
  | 'STORAGE'
  | 'INTERNAL'

export interface CommandErrorPayload {
  schemaVersion: number
  code: CommandErrorCode
  message: string
  retryable: boolean
}

export class AppBridgeError extends Error {
  readonly code: CommandErrorCode
  readonly retryable: boolean
  readonly schemaVersion: number

  constructor(payload: CommandErrorPayload) {
    super(payload.message)
    this.name = 'AppBridgeError'
    this.code = payload.code
    this.retryable = payload.retryable
    this.schemaVersion = payload.schemaVersion
  }
}

const knownErrorCodes = new Set<CommandErrorCode>([
  'INVALID_INPUT',
  'NOT_FOUND',
  'PERMISSION_DENIED',
  'CONFLICT',
  'UNSUPPORTED',
  'UNSUPPORTED_VERSION',
  'STALE_PLAN',
  'STORAGE',
  'INTERNAL',
])

export function normalizeCommandError(error: unknown): AppBridgeError {
  if (error instanceof AppBridgeError) return error

  if (typeof error === 'object' && error !== null) {
    const candidate = error as Partial<CommandErrorPayload>
    if (
      candidate.schemaVersion === 1 &&
      typeof candidate.code === 'string' &&
      knownErrorCodes.has(candidate.code as CommandErrorCode) &&
      typeof candidate.message === 'string' &&
      typeof candidate.retryable === 'boolean'
    ) {
      return new AppBridgeError(candidate as CommandErrorPayload)
    }
  }

  return new AppBridgeError({
    schemaVersion: 1,
    code: 'INTERNAL',
    message: '桌面端请求失败，请稍后重试。',
    retryable: true,
  })
}
