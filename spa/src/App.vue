<script setup lang="ts">
import { provideWorkspace } from './composables/workspace.ts'
import Sidebar from './components/Sidebar.vue'
import PageHeader from './components/PageHeader.vue'
import BoardToolbar from './components/BoardToolbar.vue'
import JsonEditor from './components/JsonEditor.vue'
import BoardStage from './components/BoardStage.vue'
import PlaybackControls from './components/PlaybackControls.vue'
import SearchBar from './components/SearchBar.vue'
import StatsCards from './components/StatsCards.vue'
import StepPanel from './components/StepPanel.vue'
import Icon from './components/Icon.vue'
const { inputMode, connection } = provideWorkspace()
</script>
<template>
  <div class="app-shell">
    <Sidebar />
    <main class="workspace">
      <PageHeader />
      <div v-if="connection === 'offline'" class="offline-notice" role="status">
        <Icon name="warning" :size="16" />
        APIに接続できません。別ターミナルで
        <code>npm run dev:api</code>
        を実行してください。
      </div>
      <div class="workbench">
        <div class="editor-column">
          <section class="card editor-card">
            <BoardToolbar />
            <JsonEditor v-if="inputMode === 'json'" />
            <BoardStage />
            <PlaybackControls />
            <SearchBar />
          </section>
          <StatsCards />
          <p class="workspace-footnote">
            <span class="tiny-dot" />
            4 × 4 から 100 × 100 まで。最短手順を、ひとつずつ。
            <span>MADE FOR CURIOUS MINDS.</span>
          </p>
        </div>
        <aside class="timeline-column"><StepPanel /></aside>
      </div>
    </main>
  </div>
</template>
