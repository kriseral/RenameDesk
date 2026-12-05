import { describe, expect, it } from 'vitest'
import { AppBridgeError } from '../types/app-error'
import { defaultAppSettings, type AppSettings, type SettingsLoadResult } from '../types/app-settings'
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

  it('calls the Tauri app-info command in native mode', async () => {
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

  it('round-trips browser preferences through the mock bridge', async () => {
    const bridge = createAppBridge(false)
    const updated: AppSettings = {
      ...defaultAppSettings,
      theme: 'dark',
      confirmBeforeRename: true,
      extensionFilter: ['jpg', 'png'],
    }

    await expect(bridge.saveSettings(updated)).resolves.toEqual(updated)
    const loaded = await bridge.getSettings()
    expect(loaded.schemaVersion).toBe(1)
    expect(loaded.disposition).toBe('loaded')
    expect(loaded.settings).toEqual(updated)

    updated.extensionFilter.push('must-not-mutate-mock')
    expect((await bridge.getSettings()).settings.extensionFilter).toEqual(['jpg', 'png'])
  })

  it('round-trips native settings through versioned IPC commands', async () => {
    const loadedSettings: SettingsLoadResult = {
      schemaVersion: 1,
      settings: { ...defaultAppSettings, theme: 'dark' },
      disposition: 'loaded',
    }
    const calls: Array<{ command: string; args?: Record<string, unknown> }> = []
    const invokeNative: NativeInvoke = async <T>(command, args): Promise<T> => {
      calls.push({ command, args })
      if (command === 'get_settings') return loadedSettings as unknown as T
      return args?.settings as T
    }
    const bridge = createAppBridge(true, invokeNative)
    const result = await bridge.getSettings()
    const saved = await bridge.saveSettings(loadedSettings.settings)

    expect(result.schemaVersion).toBe(1)
    expect(result.disposition).toBe('loaded')
    expect(saved).toEqual(loadedSettings.settings)
    expect(calls.map((call) => call.command)).toEqual(['get_settings', 'save_settings'])
    expect(calls[1]?.args).toEqual({ settings: loadedSettings.settings })
  })

  it('normalizes serialized backend errors into stable bridge errors', async () => {
    const invokeNative: NativeInvoke = async () =>
      Promise.reject({
        schemaVersion: 1,
        code: 'UNSUPPORTED_VERSION',
        message: '设置版本过新。',
        retryable: false,
      })
    const bridge = createAppBridge(true, invokeNative)

    await expect(bridge.getSettings()).rejects.toMatchObject({
      name: 'AppBridgeError',
      code: 'UNSUPPORTED_VERSION',
      retryable: false,
      message: '设置版本过新。',
    })
  })

  it('does not surface unknown native errors or local path details', async () => {
    const invokeNative: NativeInvoke = async () => Promise.reject('D:\\private\\file')
    const bridge = createAppBridge(true, invokeNative)

    await expect(bridge.getSettings()).rejects.toBeInstanceOf(AppBridgeError)
    await expect(bridge.getSettings()).rejects.toMatchObject({ code: 'INTERNAL' })
  })
})
