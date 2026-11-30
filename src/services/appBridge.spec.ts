import { describe, expect, it } from 'vitest'
import { browserMockInfo, createAppBridge, type NativeInvoke } from './appBridge'
import type { AppInfo } from '../types/app-info'

describe('createAppBridge', () => {
  it('returns deterministic mock app information in browser mode', async () => {
    let invokeCalls = 0
    const invokeNative: NativeInvoke = async <T>() => {
      invokeCalls += 1
      return {} as T
    }
    const bridge = createAppBridge(false, invokeNative)

    await expect(bridge.getAppInfo()).resolves.toEqual(browserMockInfo)
    expect(invokeCalls).toBe(0)
  })

  it('calls the Tauri command in native mode', async () => {
    const nativeInfo: AppInfo = {
      schemaVersion: 1,
      appName: 'RenameDesk',
      version: '0.1.0',
      target: 'x86_64-pc-windows-msvc',
    }
    let invokedCommand: string | undefined
    const invokeNative: NativeInvoke = async <T>(command: string): Promise<T> => {
      invokedCommand = command
      return nativeInfo as unknown as T
    }
    const bridge = createAppBridge(true, invokeNative)

    await expect(bridge.getAppInfo()).resolves.toEqual(nativeInfo)
    expect(invokedCommand).toBe('get_app_info')
  })
})
