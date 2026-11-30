<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { appBridge } from './services/appBridge'
import type { AppInfo } from './types/app-info'

const appInfo = ref<AppInfo | null>(null)
const errorMessage = ref<string | null>(null)
const loading = ref(false)

async function checkBackend(): Promise<void> {
  loading.value = true
  appInfo.value = null
  errorMessage.value = null

  try {
    appInfo.value = await appBridge.getAppInfo()
  } catch (error) {
    errorMessage.value = error instanceof Error ? error.message : '无法连接桌面后端。'
  } finally {
    loading.value = false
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
        RenameDesk 正在搭建安全可靠的 Windows 文件重命名工作台。当前版本验证桌面前端与 Rust 后端的连接，尚不会扫描或修改文件。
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

    <section class="roadmap" aria-labelledby="roadmap-title">
      <div class="section-heading">
        <div>
          <p class="eyebrow">DEVELOPMENT ROADMAP</p>
          <h2 id="roadmap-title">按安全边界逐步构建</h2>
        </div>
        <span class="phase-label">阶段 1 · 工程骨架</span>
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
