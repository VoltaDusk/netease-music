<script setup lang="ts">
import { ref, watch, nextTick } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ChevronDown, Heart, Music, Play, Pause, MessageSquare } from "lucide-vue-next";
import { playerState, playerActions } from "../store/player";
import { DEFAULT_COVER_URL } from "../services/api";
import AudioSpectrum from "./AudioSpectrum.vue";
import SongComments from "./SongComments.vue";

const lyricsContainer = ref<HTMLElement | null>(null);
const appWindow = getCurrentWindow();

function startDrag(event: MouseEvent) {
  if (event.button !== 0) return;
  if (event.detail > 1) return;
  const target = event.target as HTMLElement;
  if (target.closest("button, input, textarea, a, select, [role='button'], .no-drag")) return;
  invoke("drag_window").catch(() => {
    appWindow.startDragging().catch(() => {});
  });
}

function close() {
  playerState.isVinylOpen = false;
}

function handleImgError(e: Event) {
  const target = e.target as HTMLImageElement;
  if (target.src !== DEFAULT_COVER_URL) {
    target.src = DEFAULT_COVER_URL;
  }
}

function formatCommentBadge(count: number): string {
  if (!count) return "";
  if (count >= 10000) return (count / 10000).toFixed(1) + "w";
  if (count >= 1000) return "999+";
  return count.toString();
}

function handleSwitchToComments() {
  playerState.vinylActiveTab = "comments";
  if (playerState.currentSong && (!playerState.currentComments || playerState.currentComments.hotComments.length === 0)) {
    playerActions.loadSongComments(playerState.currentSong.id);
  }
}

// Auto-switch comments when current song changes while on comments tab
watch(
  () => playerState.currentSong?.id,
  (newId) => {
    if (newId && playerState.isVinylOpen && playerState.vinylActiveTab === "comments") {
      playerActions.loadSongComments(newId);
    }
  }
);

// Auto-scroll lyrics to keep active line centered
watch(
  () => playerState.currentLyricIndex,
  async (newIdx) => {
    if (!lyricsContainer.value) return;
    await nextTick();
    const activeEl = lyricsContainer.value.querySelector(`[data-index="${newIdx}"]`) as HTMLElement;
    if (activeEl) {
      const containerHeight = lyricsContainer.value.clientHeight;
      const elOffsetTop = activeEl.offsetTop;
      const elHeight = activeEl.clientHeight;
      lyricsContainer.value.scrollTo({
        top: elOffsetTop - containerHeight / 2 + elHeight / 2,
        behavior: "smooth",
      });
    }
  }
);
</script>

<template>
  <div
    v-if="playerState.isVinylOpen"
    class="vinyl-player-root fixed inset-0 z-50 flex flex-col select-none overflow-hidden bg-[var(--app-bg)] animate-in fade-in duration-300"
  >
    <!-- Dynamic Ambient Blurred Cover Art Background -->
    <div
      class="absolute inset-0 bg-cover bg-center scale-110 filter blur-[40px] opacity-25 pointer-events-none transition-all duration-1000 will-change-transform"
      style="transform: translateZ(0);"
      :style="{
        backgroundImage: `url(${playerState.currentSong?.al?.picUrl || DEFAULT_COVER_URL})`,
      }"
    ></div>
    <div class="vinyl-player-overlay absolute inset-0 bg-gradient-to-b from-[var(--app-bg)]/80 via-[var(--app-bg)]/50 to-[var(--app-bg)]/90 pointer-events-none"></div>

    <!-- Top Action Bar (Draggable window region in vinyl view) -->
    <header
      @mousedown="startDrag"
      class="relative h-16 px-6 sm:px-8 flex items-center justify-between z-20 shrink-0 cursor-default"
    >
      <button
        @click="close"
        class="no-drag flex items-center gap-1.5 px-3.5 py-1.5 rounded-[9px] bg-[var(--card-bg)]/80 hover:bg-[var(--card-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] border border-[var(--border)] backdrop-blur-md transition-all text-xs cursor-pointer shadow-sm active:scale-95"
      >
        <ChevronDown class="w-4 h-4 pointer-events-none" />
        <span>收起唱机</span>
      </button>

      <div class="absolute left-1/2 -translate-x-1/2 text-center pointer-events-none max-w-[48%] px-2">
        <h2 class="text-sm font-bold text-[var(--text-primary)] tracking-wide truncate">
          {{ playerState.currentSong?.name || "未知音乐" }}
        </h2>
        <p class="text-xs text-[var(--text-muted)] mt-0.5 truncate">
          {{ playerState.currentSong?.ar?.map((a) => a.name).join(" / ") || "雾岛 FM" }}
        </p>
      </div>

      <div class="flex items-center gap-2">
        <button
          v-if="playerState.currentSong"
          @click="playerActions.toggleLike(playerState.currentSong.id)"
          class="p-2 rounded-full bg-[var(--card-bg)]/80 hover:bg-[var(--card-hover)] text-[var(--text-muted)] hover:text-[#ec4141] border border-[var(--border)] transition-colors cursor-pointer shadow-sm active:scale-90"
          title="喜欢这首歌"
        >
          <Heart
            class="w-4 h-4"
            :class="playerActions.isLiked(playerState.currentSong.id) ? 'text-[#ec4141] fill-[#ec4141]' : ''"
          />
        </button>
      </div>
    </header>

    <!-- Main Content Area: Turntable on Left, Synced Lyrics on Right -->
    <main class="flex-1 min-h-0 flex flex-col md:flex-row items-center justify-center px-6 sm:px-12 pt-3 pb-2 gap-8 md:gap-14 z-10 overflow-hidden">
      <!-- Left: Turntable with Tonearm and Vinyl Record -->
      <div class="w-full md:w-1/2 flex flex-col items-center justify-center relative shrink-0">
        <div class="relative w-80 h-80 sm:w-84 sm:h-84 flex items-center justify-center">
          <!-- Tonearm Stylus -->
          <div
            class="absolute -top-12 right-10 w-28 h-36 z-20 pointer-events-none tonearm"
            :class="playerState.isPlaying ? 'tonearm-playing' : 'tonearm-paused'"
          >
            <!-- Stylus Arm Graphic -->
            <svg viewBox="0 0 100 140" class="w-full h-full drop-shadow-2xl">
              <!-- Arm Base / Bearing -->
              <circle cx="24" cy="24" r="16" fill="#2d3027" stroke="#484d3e" stroke-width="3" />
              <circle cx="24" cy="24" r="8" fill="#141612" />
              <!-- Arm Rod -->
              <path
                d="M 24 24 L 28 85 L 42 120"
                stroke="#c2c7b5"
                stroke-width="4"
                stroke-linecap="round"
                fill="none"
              />
              <!-- Cartridge Head with Accent -->
              <rect x="34" y="116" width="16" height="22" rx="3" fill="var(--accent)" transform="rotate(18 42 120)" />
            </svg>
          </div>

          <!-- Turntable Platter Outer Rim -->
          <div
            @click="playerActions.togglePlay()"
            class="turntable-platter group/turntable w-76 h-76 rounded-full bg-[#181a16] border-4 border-[#282b22] flex items-center justify-center shadow-2xl relative cursor-pointer select-none"
            :title="playerState.isPlaying ? '点击暂停' : '点击播放'"
          >
            <!-- Rotating Vinyl Disc -->
            <div
              class="w-72 h-72 rounded-full flex items-center justify-center relative animate-spin-slow will-change-transform"
              style="
                transform: translateZ(0);
                background: repeating-radial-gradient(circle, #242720 0 3px, #181a16 4px 7px);
                box-shadow: inset 0 0 15px rgba(0,0,0,0.8), 0 0 25px rgba(0,0,0,0.6);
              "
              :class="{ paused: !playerState.isPlaying }"
            >
              <!-- Center Album Cover -->
              <div class="w-48 h-48 rounded-full overflow-hidden border-4 border-black/80 shadow-inner flex items-center justify-center relative">
                <img
                  :src="playerState.currentSong?.al?.picUrl || DEFAULT_COVER_URL"
                  alt="cover"
                  @error="handleImgError"
                  class="w-full h-full object-cover"
                />
                <!-- Spindle Center Hole -->
                <div class="absolute w-5 h-5 rounded-full bg-[#10110f] border-2 border-[#333544]"></div>
              </div>
            </div>

            <!-- Center Play/Pause Control Button (Only visible on hover) -->
            <button
              @click.stop="playerActions.togglePlay()"
              class="vinyl-center-play-btn absolute z-30 w-14 h-14 rounded-full flex items-center justify-center bg-black/60 hover:bg-black/80 active:scale-90 backdrop-blur-md border border-white/25 text-white shadow-[0_8px_24px_rgba(0,0,0,0.65)] transition-all duration-300 cursor-pointer pointer-events-none group-hover/turntable:pointer-events-auto"
              :title="playerState.isPlaying ? '点击暂停' : '点击播放'"
            >
              <Pause
                v-if="playerState.isPlaying"
                class="w-6 h-6 text-[var(--accent)] fill-[var(--accent)] hover:scale-110 transition-transform"
              />
              <Play
                v-else
                class="w-6 h-6 text-[var(--accent)] fill-[var(--accent)] ml-0.5 hover:scale-110 transition-transform"
              />
            </button>
          </div>
        </div>

        <!-- Album & Info Under Record -->
        <div class="mt-6 text-center">
          <span class="album-badge text-xs px-3 py-1 rounded-[7px] bg-[var(--card-bg)]/80 border border-[var(--border)] text-[var(--text-muted)] font-medium shadow-sm">
            专辑：{{ playerState.currentSong?.al?.name || "未知专辑" }}
          </span>
        </div>
      </div>

      <!-- Right: Fluid Scrolling Lyrics or Song Comments -->
      <div class="w-full md:w-1/2 h-full max-h-[480px] sm:max-h-[520px] flex flex-col min-h-0 relative pt-1">
        <!-- Tab Switcher (Lyrics vs Comments) -->
        <div class="flex items-center gap-2.5 mb-3.5 shrink-0 justify-center md:justify-start z-10">
          <button
            @click="playerState.vinylActiveTab = 'lyrics'"
            class="px-4 py-1.5 rounded-full text-xs font-semibold transition-all cursor-pointer flex items-center gap-1.5 shadow-sm active:scale-95"
            :class="[
              playerState.vinylActiveTab === 'lyrics'
                ? 'bg-[var(--accent)] text-[var(--accent-text)] shadow-[0_2px_10px_var(--accent-glow)]'
                : 'bg-[var(--card-bg)]/90 text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--card-hover)] border border-[var(--border)]'
            ]"
          >
            <Music class="w-3.5 h-3.5" />
            <span>歌词</span>
          </button>

          <button
            @click="handleSwitchToComments"
            class="px-4 py-1.5 rounded-full text-xs font-semibold transition-all cursor-pointer flex items-center gap-1.5 shadow-sm active:scale-95"
            :class="[
              playerState.vinylActiveTab === 'comments'
                ? 'bg-[var(--accent)] text-[var(--accent-text)] shadow-[0_2px_10px_var(--accent-glow)]'
                : 'bg-[var(--card-bg)]/90 text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--card-hover)] border border-[var(--border)]'
            ]"
          >
            <MessageSquare class="w-3.5 h-3.5" />
            <span>精彩评论</span>
            <span
              v-if="playerState.commentCount > 0"
              class="text-[10px] px-1.5 py-0.2 rounded-full font-mono font-bold leading-tight"
              :class="playerState.vinylActiveTab === 'comments' ? 'bg-black/20 text-black' : 'bg-[var(--accent-soft)] text-[var(--accent)]'"
            >
              {{ formatCommentBadge(playerState.commentCount) }}
            </span>
          </button>
        </div>

        <!-- 1. Lyrics Container -->
        <div
          v-show="playerState.vinylActiveTab === 'lyrics'"
          ref="lyricsContainer"
          class="flex-1 overflow-y-auto px-4 py-24 space-y-6 scroll-smooth text-center md:text-left"
          style="scrollbar-width: none;"
        >
          <template v-if="playerState.lyrics && playerState.lyrics.length > 0">
            <div
              v-for="(line, idx) in playerState.lyrics"
              :key="idx"
              :data-index="idx"
              @click="playerActions.seek(line.time)"
              class="transition-all duration-300 cursor-pointer select-none group"
            >
              <p
                class="leading-relaxed transition-all duration-300 font-medium"
                :class="[
                  playerState.currentLyricIndex === idx
                    ? 'text-[var(--accent)] text-2xl font-bold scale-105 origin-left drop-shadow-[0_4px_12px_var(--accent-glow)]'
                    : 'text-[var(--text-muted)] text-base opacity-40 group-hover:opacity-90 group-hover:text-[var(--text-primary)]'
                ]"
              >
                {{ line.text }}
              </p>
              <p
                v-if="line.translation"
                class="text-xs mt-1.5 transition-opacity duration-300"
                :class="[
                  playerState.currentLyricIndex === idx
                    ? 'text-[#f59e0b] font-medium opacity-90'
                    : 'text-[var(--text-subtle)] opacity-40'
                ]"
              >
                {{ line.translation }}
              </p>
            </div>
          </template>

          <!-- No Lyrics Fallback -->
          <div v-else class="h-full flex flex-col items-center justify-center text-[var(--text-muted)] gap-3">
            <Music class="w-8 h-8 opacity-40 text-[var(--accent)]" />
            <p class="text-xs">纯音乐，慢下来，享受静谧时光</p>
          </div>
        </div>

        <!-- 2. Comments Container -->
        <div
          v-show="playerState.vinylActiveTab === 'comments'"
          class="flex-1 min-h-0 h-full flex flex-col overflow-hidden p-3 rounded-[16px] bg-[var(--card-bg)]/60 border border-[var(--border-subtle)] backdrop-blur-md shadow-inner"
        >
          <SongComments />
        </div>
      </div>
    </main>

    <!-- Bottom Dazzling Audio Spectrum Visualizer -->
    <footer class="w-full z-10 shrink-0 select-none pb-1 pointer-events-none">
      <AudioSpectrum />
    </footer>
  </div>
</template>
