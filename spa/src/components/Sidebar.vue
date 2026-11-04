<script setup lang="ts">
import { useWorkspace } from '../composables/workspace.ts'
import Icon from './Icon.vue'
const { busy, sample, reset, view, connection, checkConnection } = useWorkspace()
</script>
<template>
  <aside class="sidebar">
    <a class="brand" href="#" aria-label="kifu. ホーム" @click.prevent="reset">
      <span class="brand-mark">
        <i />
        <i />
        <i />
        <i />
      </span>
      <span>
        kifu
        <span class="brand-dot">.</span>
      </span>
    </a>
    <span class="brand-caption">OTHELLO WORKSPACE</span>
    <button class="new-board" :disabled="busy" @click="reset">
      <Icon name="plus" />
      新しい盤面
    </button>
    <div class="nav-label">ワークスペース</div>
    <button class="nav-item active" @click="view = 'target'">
      <Icon name="grid" />
      盤面リプレイ
      <span class="nav-dot" />
    </button>
    <div class="sidebar-divider" />
    <div class="nav-label">サンプルからはじめる</div>
    <button class="sample-link" :disabled="busy" @click="sample('eight')">
      <span class="sample-square">8</span>
      <span>
        基本の盤面
        <small>8 × 8 · 6手</small>
      </span>
      <Icon name="right" :size="14" />
    </button>
    <button class="sample-link" :disabled="busy" @click="sample('four')">
      <span class="sample-square">4</span>
      <span>
        パスのある盤面
        <small>4 × 4 · 11手</small>
      </span>
      <Icon name="right" :size="14" />
    </button>
    <button class="sample-link" :disabled="busy" @click="sample('hundred')">
      <span class="sample-square small-number">100</span>
      <span>
        大きな盤面
        <small>100 × 100 · 12手</small>
      </span>
      <Icon name="right" :size="14" />
    </button>
    <div class="sidebar-bottom">
      <div class="sidebar-note">
        <Icon name="sparkle" :size="20" />
        <p>
          ひとつの盤面に、
          <br />
          そこまでの物語がある。
        </p>
        <span>石を置いて、手順をたどろう。</span>
      </div>
      <button class="connection-button" @click="checkConnection">
        <span class="status-dot" :class="connection" />
        {{
          connection === 'online'
            ? 'API 接続済み'
            : connection === 'checking'
              ? 'API 接続確認中'
              : 'API 未接続'
        }}
        <Icon name="reset" :size="13" />
      </button>
      <span class="sidebar-version">
        kifu. studio
        <span>v0.1</span>
      </span>
    </div>
  </aside>
</template>
