import { invoke, isTauri } from '@tauri-apps/api/core'
import { normalizeCommandError } from '../types/app-error'
import type { AppSettings, SettingsLoadResult } from '../types/app-settings'
import { defaultAppSettings } from '../types/app-settings'
import type { AppInfo } from '../types/app-info'

export type NativeInvoke = <T>(command: string, args?: Record<string, unknown>) => Promise<T>

export interface AppBridge {
  getAppInfo(): Promise<AppInfo>
  getSettings(): Promise<SettingsLoadResult>
  saveSettings(settings: AppSettings): Promise<AppSettings>
}

export const browserMockInfo: AppInfo = {
  schemaVersion: 1,
  appName: 'RenameDesk',
  version: '0.1.0',
  target: 'browser-mock',
}

function copySettings(settings: AppSettings): AppSettings {
  return { ...settings, extensionFilter: [...settings.extensionFilter] }
}

export function createAppBridge(
  isNative: boolean,
  invokeNative: NativeInvoke = invoke,
): AppBridge {
  let mockSettings = copySettings(defaultAppSettings)
  let mockHasSavedSettings = false

  async function run<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    try {
      return await invokeNative<T>(command, args)
    } catch (error) {
      throw normalizeCommandError(error)
    }
  }

  return {
    getAppInfo: () =>
      isNative ? run<AppInfo>('get_app_info') : Promise.resolve({ ...browserMockInfo }),
    getSettings: () =>
      isNative
        ? run<SettingsLoadResult>('get_settings')
        : Promise.resolve({
            schemaVersion: 1,
            settings: copySettings(mockSettings),
            disposition: mockHasSavedSettings ? 'loaded' : 'first-run-defaults',
          }),
    saveSettings: (settings) => {
      if (isNative) return run<AppSettings>('save_settings', { settings })
      mockSettings = copySettings(settings)
      mockHasSavedSettings = true
      return Promise.resolve(copySettings(mockSettings))
    },
  }
}

export const appBridge = createAppBridge(isTauri())
