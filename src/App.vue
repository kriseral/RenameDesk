<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { appBridge } from './services/appBridge'
import type { AppInfo } from './types/app-info'
import { AppBridgeError } from './types/app-error'
import type { AppSettings, SettingsLoadDisposition } from './types/app-settings'

const appInfo = ref<AppInfo | null>(null)
const settings = ref<AppSettings | null>(null)
const persistedSettings = ref<AppSettings | null>(null)
const settingsDisposition = ref<SettingsLoadDisposition | null>(null)
const errorMessage = ref<string | null>(null)
const loading = ref(false)
const savingSettings = ref(false)

function messageFor(error: unknown): string {
  if (error instanceof AppBridgeError) return error.message
  return '无法连接桌面后端。'
}

async function checkBackend(): Promise<void> {
  loading.value = true
  appInfo.value = null
  settings.value = null
  persistedSettings.value = null
  settingsDisposition.value = null
  errorMessage.value = null

  try {
    appInfo.value = await appBridge.getAppInfo()
    const loaded = await appBridge.getSettings()
    settings.value = { ...loaded.settings, extensionFilter: [...loaded.settings.extensionFilter] }
    persistedSettings.value = { ...loaded.settings, extensionFilter: [...loaded.settings.extensionFilter] }
    settingsDisposition.value = loaded.disposition
  } catch (error) {
    errorMessage.value = messageFor(error)
  } finally {
    loading.value = false
  }
}

async function saveSettings(): Promise<void> {
  if (!settings.value || savingSettings.value) return

  savingSettings.value = true
  errorMessage.value = null
  try {
    const saved = await appBridge.saveSettings({
      ...settings.value,
      extensionFilter: [...settings.value.extensionFilter],
    })
    settings.value = { ...saved, extensionFilter: [...saved.extensionFilter] }
    persistedSettings.value = { ...saved, extensionFilter: [...saved.extensionFilter] }
    settingsDisposition.value = 'loaded'
  } catch (error) {
    if (persistedSettings.value) {
      settings.value = {
        ...persistedSettings.value,
        extensionFilter: [...persistedSettings.value.extensionFilter],
      }
    }
    errorMessage.value = messageFor(error)
  } finally {
    savingSettings.value = false
  }
}

onMounted(checkBackend)
</script>

<template>
  <main class="shell">
    <header class="topbar">
      <a class="brand" href="#top" aria-label="RenameDesk 首页">
        <span class="brand-mark" aria-hidden="true">R</span>
        <span>RenameDesk</span>
      </a>
      <span class="platform-chip">WINDOWS DESKTOP</span>
    </header>

    <section id="top" class="hero" aria-labelledby="hero-title">
      <p class="eyebrow">安全、清晰、可预览的批量重命名</p>
      <h1 id="hero-title">让每一次改名，<span>先看清再执行。</span></h1>
      <p class="hero-copy">
        RenameDesk 正在搭建安全可靠的 Windows 文件重命名工作台。当前版本验证桌面前端与 Rust 后端的连接和本地偏好保存，尚不会扫描或修改文件。
      </p>
      <div class="hero-actions">
        <button class="primary-button" type="button" :disabled="loading" @click="checkBackend">
          {{ loading ? '正在检查…' : '检查桌面后端' }}
        </button>
        <span class="safety-note"><span class="safety-dot" />此原型不会触碰你的文件</span>
      </div>
    </section>

    <section class="status-card" aria-labelledby="status-title">
      <div class="card-heading">
        <div>
          <p class="eyebrow">ENGINE STATUS</p>
          <h2 id="status-title">桌面桥接状态</h2>
        </div>
        <span v-if="appInfo" class="status-pill" :class="appInfo.target === 'browser-mock' ? 'mock' : 'connected'">
          <span class="status-dot" />{{ appInfo.target === 'browser-mock' ? '浏览器 Mock' : '原生后端已连接' }}
        </span>
        <span v-else-if="errorMessage" class="status-pill error"><span class="status-dot" />连接失败</span>
        <span v-else class="status-pill pending"><span class="status-dot" />等待响应</span>
      </div>

      <p v-if="errorMessage" class="error-message" role="alert">{{ errorMessage }}</p>
      <dl v-else-if="appInfo" class="info-grid">
        <div><dt>应用</dt><dd>{{ appInfo.appName }}</dd></div>
        <div><dt>版本</dt><dd>{{ appInfo.version }}</dd></div>
        <div><dt>运行目标</dt><dd>{{ appInfo.target }}</dd></div>
      </dl>
      <p v-else class="loading-copy">正在读取应用信息…</p>
    </section>

    <section class="settings-card" aria-labelledby="settings-title">
      <div class="section-heading">
        <div>
          <p class="eyebrow">LOCAL PREFERENCES</p>
          <h2 id="settings-title">应用偏好</h2>
        </div>
        <span v-if="settingsDisposition === 'recovered-defaults'" class="phase-label" role="status">
          设置文件异常，当前使用默认值；原文件未覆盖
        </span>
        <span v-else-if="savingSettings" class="phase-label">正在保存…</span>
        <span v-else-if="settingsDisposition === 'first-run-defaults'" class="phase-label">首次启动默认值，修改后保存</span>
        <span v-else-if="settingsDisposition === 'migrated-from-v0'" class="phase-label">旧版本偏好已迁移</span>
        <span v-else-if="settingsDisposition === 'loaded'" class="phase-label">保存在本机</span>
      </div>
      <p class="settings-note">当前仅验证偏好读取、保存和版本迁移；主题/语言尚未接入完整界面行为，选项也不会触发文件操作。</p>

      <div v-if="settings" class="settings-grid">
        <label class="setting-field">
          <span>主题</span>
          <select v-model="settings.theme" :disabled="savingSettings" @change="saveSettings">
            <option value="system">跟随系统</option>
            <option value="light">浅色</option>
            <option value="dark">深色</option>
          </select>
        </label>
        <label class="setting-field">
          <span>界面语言</span>
          <select v-model="settings.language" :disabled="savingSettings" @change="saveSettings">
            <option value="system">跟随系统</option>
            <option value="chinese-simplified">简体中文</option>
            <option value="english">English</option>
          </select>
        </label>
        <label class="setting-toggle">
          <input
            v-model="settings.confirmBeforeRename"
            type="checkbox"
            :disabled="savingSettings"
            @change="saveSettings"
          />
          <span>执行改名前再次确认</span>
        </label>
        <label class="setting-toggle">
          <input
            v-model="settings.recursiveImport"
            type="checkbox"
            :disabled="savingSettings"
            @change="saveSettings"
          />
          <span>添加目录时递归子目录</span>
        </label>
        <label class="setting-toggle">
          <input
            v-model="settings.includeHidden"
            type="checkbox"
            :disabled="savingSettings"
            @change="saveSettings"
          />
          <span>默认包含隐藏项目</span>
        </label>
      </div>
      <p v-else class="loading-copy">{{ loading ? '正在读取偏好…' : '偏好暂不可用。' }}</p>
      <p v-if="errorMessage && appInfo" class="error-message" role="alert">{{ errorMessage }}</p>
    </section>

    <section class="roadmap" aria-labelledby="roadmap-title">
      <div class="section-heading">
        <div>
          <p class="eyebrow">DEVELOPMENT ROADMAP</p>
          <h2 id="roadmap-title">按安全边界逐步构建</h2>
        </div>
        <span class="phase-label">阶段 1 · 偏好存储与模块边界</span>
      </div>
      <div class="feature-grid">
        <article class="feature-card">
          <span class="feature-number">01</span>
          <h3>先看预览</h3>
          <p>逐项展示原名称与候选名称，参数变化不直接改动磁盘。</p>
          <span class="feature-state">计划中</span>
        </article>
        <article class="feature-card">
          <span class="feature-number">02</span>
          <h3>明确风险</h3>
          <p>把冲突、非法名称和文件状态变化分别标注并解释。</p>
          <span class="feature-state">计划中</span>
        </article>
        <article class="feature-card">
          <span class="feature-number">03</span>
          <h3>安全执行</h3>
          <p>执行前再次核验，并为异常中断保留可检查的操作记录。</p>
          <span class="feature-state">计划中</span>
        </article>
      </div>
    </section>

    <footer class="footer">
      <span>RenameDesk · 本地优先 · Windows</span>
      <span>工程骨架原型，不会扫描或更改文件</span>
    </footer>
  </main>
</template>
