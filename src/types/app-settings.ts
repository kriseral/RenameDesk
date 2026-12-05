export type ThemePreference = 'system' | 'light' | 'dark'
export type LanguagePreference = 'system' | 'chinese-simplified' | 'english'
export type SortOrder = 'directory-then-name' | 'name' | 'modified-time'

export interface AppSettings {
  schemaVersion: number
  theme: ThemePreference
  language: LanguagePreference
  confirmBeforeRename: boolean
  recursiveImport: boolean
  includeHidden: boolean
  sortOrder: SortOrder
  extensionFilter: string[]
}

export type SettingsLoadDisposition =
  | 'first-run-defaults'
  | 'loaded'
  | 'migrated-from-v0'
  | 'recovered-defaults'

export interface SettingsLoadResult {
  schemaVersion: number
  settings: AppSettings
  disposition: SettingsLoadDisposition
}

export const defaultAppSettings: AppSettings = {
  schemaVersion: 1,
  theme: 'system',
  language: 'system',
  confirmBeforeRename: false,
  recursiveImport: true,
  includeHidden: false,
  sortOrder: 'directory-then-name',
  extensionFilter: [],
}
