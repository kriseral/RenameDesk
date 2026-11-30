import { invoke, isTauri } from '@tauri-apps/api/core'
import type { AppInfo } from '../types/app-info'

export type NativeInvoke = <T>(command: string) => Promise<T>

export interface AppBridge {
  getAppInfo(): Promise<AppInfo>
}

export const browserMockInfo: AppInfo = {
  schemaVersion: 1,
  appName: 'RenameDesk',
  version: '0.1.0',
  target: 'browser-mock',
}

export function createAppBridge(
  isNative: boolean,
  invokeNative: NativeInvoke = invoke,
): AppBridge {
  return {
    getAppInfo: () =>
      isNative
        ? invokeNative<AppInfo>('get_app_info')
        : Promise.resolve({ ...browserMockInfo }),
  }
}

export const appBridge = createAppBridge(isTauri())
