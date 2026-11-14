<script setup lang="ts">
import { computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X, ChevronLeft, ChevronRight } from "lucide-vue-next";
import type { NavView } from "../types";

const props = withDefaults(
  defineProps<{
    currentView?: NavView;
    canGoBack?: boolean;
    canGoForward?: boolean;
  }>(),
  {
    currentView: "discover",
    canGoBack: false,
    canGoForward: false,
  }
);

const emit = defineEmits<{
  (e: "go-back"): void;
  (e: "go-forward"): void;
}>();

const appWindow = getCurrentWindow();

const viewTitleMap: Record<NavView, string> = {
  discover: "发现音乐",
  toplist: "排行榜",
  search: "搜索音乐",
  "playlist-detail": "歌单详情",
  liked: "我喜欢的音乐",
  history: "最近播放",
  playlists: "全部歌单",
  xiaoma: "小马喜欢 · 张杰专辑典藏",
};

const currentTitle = computed(() => {
  return viewTitleMap[props.currentView] || "发现音乐";
});

function startDrag(event: MouseEvent) {
  if (event.button !== 0) return;
  // 双击过程中的第二次点击不触发拖拽，避免与双击最大化动作产生 Win32 消息冲突
  if (event.detail > 1) return;
  const target = event.target as HTMLElement;
  if (target.closest("button, input, textarea, a, select, [role='button'], .no-drag, .window-controls")) return;
  invoke("drag_window").catch(() => {
    appWindow.startDragging().catch(() => {});
  });
}

function handleDoubleClick(event: MouseEvent) {
  const target = event.target as HTMLElement;
  if (target.closest("button, input, textarea, a, select, [role='button'], .no-drag, .window-controls")) return;
  toggleMaximize();
}

function minimize() {
  invoke("minimize_window").catch(() => {
    appWindow.minimize().catch(() => {});
  });
}

function toggleMaximize() {
  invoke("toggle_maximize_window").catch(() => {
    appWindow.toggleMaximize().catch(() => {});
  });
}

function closeWindow() {
  invoke("close_window").catch(() => {
    appWindow.close().catch(() => {});
  });
}
</script>

<template>
  <header
    @mousedown="startDrag"
    @dblclick="handleDoubleClick"
    class="app-titlebar h-[44px] w-full flex items-center justify-between px-3 select-none border-b border-[var(--border)] bg-[var(--app-bg)] z-40 relative cursor-default"
  >
    <!-- Left: History Navigation & Breadcrumb -->
    <div class="flex items-center gap-1.5">
      <button
        @click="emit('go-back')"
        :disabled="!canGoBack"
        class="no-drag w-7 h-7 rounded-full flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--card-hover)] active:scale-95 transition-colors disabled:opacity-25 disabled:pointer-events-none cursor-pointer"
        title="后退 (Alt + Left)"
        aria-label="后退"
      >
        <ChevronLeft class="w-4 h-4 pointer-events-none" />
      </button>

      <button
        @click="emit('go-forward')"
        :disabled="!canGoForward"
        class="no-drag w-7 h-7 rounded-full flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--card-hover)] active:scale-95 transition-colors disabled:opacity-25 disabled:pointer-events-none cursor-pointer"
        title="前进 (Alt + Right)"
        aria-label="前进"
      >
        <ChevronRight class="w-4 h-4 pointer-events-none" />
      </button>

      <span class="text-xs font-semibold text-[var(--text-muted)] select-none ml-2 tracking-wide cursor-default pointer-events-none">
        {{ currentTitle }}
      </span>
    </div>

    <!-- Center: Window Dragging Surface -->
    <div class="flex-1 h-full min-w-[20px] cursor-default"></div>

    <!-- Right: Window Action Controls -->
    <div class="window-controls flex items-center no-drag">
      <button
        @click="minimize"
        class="no-drag w-10 h-8 rounded-[6px] flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--card-hover)] transition-colors cursor-pointer"
        title="最小化"
        aria-label="最小化"
      >
        <Minus class="w-3.5 h-3.5 pointer-events-none" :stroke-width="1.8" />
      </button>

      <button
        @click="toggleMaximize"
        class="no-drag w-10 h-8 rounded-[6px] flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--card-hover)] transition-colors cursor-pointer"
        title="最大化 / 还原"
        aria-label="最大化或还原"
      >
        <Square class="w-3 h-3 pointer-events-none" :stroke-width="1.8" />
      </button>

      <button
        @click="closeWindow"
        class="no-drag w-10 h-8 rounded-[6px] flex items-center justify-center text-[var(--text-muted)] hover:text-white hover:bg-[#ec4141] transition-colors cursor-pointer"
        title="关闭"
        aria-label="关闭"
      >
        <X class="w-4 h-4 pointer-events-none" :stroke-width="1.8" />
      </button>
    </div>
  </header>
</template>
