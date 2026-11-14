<script setup lang="ts">
import { ref, computed } from "vue";
import {
  ThumbsUp,
  MessageSquare,
  Sparkles,
  Clock,
  RotateCw,
  MapPin,
  ChevronDown,
} from "lucide-vue-next";
import { playerState, playerActions } from "../store/player";
import { DEFAULT_AVATAR_URL } from "../services/api";

const isLoadingMore = ref(false);
const currentOffset = ref(30);
const activeFilter = ref<"all" | "hot" | "latest">("all");

const hotComments = computed(() => playerState.currentComments?.hotComments || []);
const latestComments = computed(() => playerState.currentComments?.comments || []);

const hasHotComments = computed(() => hotComments.value.length > 0);
const hasLatestComments = computed(() => latestComments.value.length > 0);

function formatCount(count: number): string {
  if (!count) return "0";
  if (count >= 100000) {
    return (count / 10000).toFixed(1) + "w";
  }
  if (count >= 10000) {
    return (count / 10000).toFixed(1) + "w";
  }
  return count.toString();
}

function handleAvatarError(e: Event) {
  const target = e.target as HTMLImageElement;
  if (target.src !== DEFAULT_AVATAR_URL) {
    target.src = DEFAULT_AVATAR_URL;
  }
}

async function handleRefresh() {
  if (playerState.currentSong) {
    currentOffset.value = 30;
    await playerActions.loadSongComments(playerState.currentSong.id);
  }
}

async function handleLoadMore() {
  if (!playerState.currentSong || isLoadingMore.value) return;
  isLoadingMore.value = true;
  try {
    await playerActions.loadSongComments(playerState.currentSong.id, true, currentOffset.value);
    currentOffset.value += 20;
  } finally {
    isLoadingMore.value = false;
  }
}
</script>

<template>
  <div class="song-comments-container flex-1 min-h-0 h-full flex flex-col relative select-text">
    <!-- Header: Title, Counts, Category Filter & Refresh -->
    <div class="comments-header flex flex-col gap-2 pb-2.5 mb-2 border-b border-[var(--border-subtle)] shrink-0">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2">
          <MessageSquare class="w-4 h-4 text-[var(--accent)]" />
          <span class="text-xs font-bold text-[var(--text-primary)] tracking-wide">
            歌曲评论
          </span>
          <span
            v-if="playerState.commentCount > 0"
            class="px-2 py-0.5 rounded-full text-[10px] font-mono bg-[var(--accent-soft)] text-[var(--accent)] border border-[var(--accent-border)] font-semibold"
          >
            共 {{ formatCount(playerState.commentCount) }} 条
          </span>
        </div>

        <button
          @click="handleRefresh"
          :disabled="playerState.isLoadingComments"
          class="flex items-center gap-1 px-2.5 py-1 rounded-[7px] text-[11px] bg-[var(--card-bg)] hover:bg-[var(--card-hover)] text-[var(--text-muted)] hover:text-[var(--text-primary)] border border-[var(--border)] transition-all cursor-pointer disabled:opacity-50"
          title="刷新评论"
        >
          <RotateCw class="w-3 h-3" :class="{ 'animate-spin': playerState.isLoadingComments }" />
          <span>刷新</span>
        </button>
      </div>

      <!-- Quick Filter Tags -->
      <div class="flex items-center gap-1.5 pt-0.5">
        <button
          @click="activeFilter = 'all'"
          class="px-2.5 py-0.5 rounded-full text-[10px] font-medium transition-all cursor-pointer"
          :class="[
            activeFilter === 'all'
              ? 'bg-[var(--accent)] text-[var(--accent-text)] font-bold'
              : 'bg-[var(--card-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'
          ]"
        >
          全部 ({{ hotComments.length + latestComments.length }})
        </button>

        <button
          v-if="hasHotComments"
          @click="activeFilter = 'hot'"
          class="px-2.5 py-0.5 rounded-full text-[10px] font-medium transition-all cursor-pointer"
          :class="[
            activeFilter === 'hot'
              ? 'bg-[var(--accent)] text-[var(--accent-text)] font-bold'
              : 'bg-[var(--card-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'
          ]"
        >
          精彩热评 ({{ hotComments.length }})
        </button>

        <button
          v-if="hasLatestComments"
          @click="activeFilter = 'latest'"
          class="px-2.5 py-0.5 rounded-full text-[10px] font-medium transition-all cursor-pointer"
          :class="[
            activeFilter === 'latest'
              ? 'bg-[var(--accent)] text-[var(--accent-text)] font-bold'
              : 'bg-[var(--card-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'
          ]"
        >
          最新评论 ({{ latestComments.length }})
        </button>
      </div>
    </div>

    <!-- Scrollable Comments Body (Strict min-h-0 with custom smooth scrollbar) -->
    <div
      class="comments-scroll-body flex-1 min-h-0 overflow-y-auto space-y-5 pr-2 overscroll-contain"
    >
      <!-- Loading Skeleton -->
      <div v-if="playerState.isLoadingComments" class="space-y-3.5 py-3">
        <div
          v-for="i in 5"
          :key="i"
          class="flex items-start gap-3 p-3.5 rounded-[12px] bg-[var(--card-bg)]/60 border border-[var(--border-subtle)] animate-pulse"
        >
          <div class="w-8 h-8 rounded-full bg-[var(--card-hover)] shrink-0"></div>
          <div class="flex-1 space-y-2">
            <div class="h-3 w-1/4 rounded bg-[var(--card-hover)]"></div>
            <div class="h-3.5 w-4/5 rounded bg-[var(--card-hover)]"></div>
            <div class="h-3 w-1/2 rounded bg-[var(--card-hover)]"></div>
          </div>
        </div>
      </div>

      <template v-else>
        <!-- 1. 精彩热评 (Hot Comments) -->
        <section
          v-if="(activeFilter === 'all' || activeFilter === 'hot') && hasHotComments"
          class="space-y-3"
        >
          <div class="flex items-center gap-1.5 text-xs font-semibold text-[var(--accent)] tracking-wide px-1">
            <Sparkles class="w-3.5 h-3.5" />
            <span>精彩热评 · 云村精选</span>
          </div>

          <div class="space-y-3">
            <article
              v-for="comment in hotComments"
              :key="'hot-' + comment.id"
              class="comment-card p-3.5 rounded-[14px] bg-[var(--card-bg)]/90 hover:bg-[var(--card-hover)] border border-[var(--border)] transition-all duration-200 shadow-sm"
            >
              <!-- User Info Row -->
              <div class="flex items-center justify-between mb-2">
                <div class="flex items-center gap-2.5 min-w-0">
                  <img
                    :src="comment.user.avatarUrl"
                    :alt="comment.user.nickname"
                    @error="handleAvatarError"
                    class="w-8 h-8 rounded-full object-cover border border-[var(--border)] shrink-0"
                    loading="lazy"
                  />
                  <div class="min-w-0">
                    <div class="flex items-center gap-1.5">
                      <span class="text-xs font-semibold text-[var(--text-primary)] truncate">
                        {{ comment.user.nickname }}
                      </span>
                      <span
                        v-if="comment.user.vipType"
                        class="px-1 py-0.2 rounded text-[8px] font-mono font-bold bg-amber-500/20 text-amber-500 border border-amber-500/30"
                      >
                        VIP
                      </span>
                    </div>
                    <div class="flex items-center gap-2 text-[10px] text-[var(--text-muted)] font-mono">
                      <span>{{ comment.timeStr }}</span>
                      <span v-if="comment.ipLocation" class="flex items-center gap-0.5">
                        <MapPin class="w-2.5 h-2.5 opacity-60" />
                        {{ comment.ipLocation }}
                      </span>
                    </div>
                  </div>
                </div>

                <!-- Like Button -->
                <button
                  @click="playerActions.toggleLikeComment(comment.id)"
                  class="flex items-center gap-1 px-2.5 py-1 rounded-[8px] text-[11px] font-mono transition-all cursor-pointer active:scale-90"
                  :class="[
                    comment.liked
                      ? 'text-[#ec4141] bg-[#ec4141]/10 font-bold'
                      : 'text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--card-hover)]'
                  ]"
                  title="点赞"
                >
                  <ThumbsUp
                    class="w-3.5 h-3.5 transition-transform"
                    :class="{ 'fill-current scale-110': comment.liked }"
                  />
                  <span>{{ formatCount(comment.likedCount) }}</span>
                </button>
              </div>

              <!-- Comment Content Text -->
              <p class="text-xs text-[var(--text-primary)] leading-relaxed pl-10 select-text whitespace-pre-wrap break-words">
                {{ comment.content }}
              </p>

              <!-- Nested Reply Bubble (if any) -->
              <div
                v-if="comment.beReplied && comment.beReplied.length > 0"
                class="mt-2.5 ml-10 p-2.5 rounded-[10px] bg-[var(--app-bg)]/80 border border-[var(--border-subtle)] text-[11px] text-[var(--text-muted)] space-y-1 select-text"
              >
                <div v-for="(reply, rIdx) in comment.beReplied" :key="rIdx">
                  <span class="text-[var(--accent)] font-medium">@{{ reply.user.nickname }}：</span>
                  <span class="text-[var(--text-secondary)]">{{ reply.content }}</span>
                </div>
              </div>
            </article>
          </div>
        </section>

        <!-- 2. 最新评论 (Latest Comments) -->
        <section
          v-if="(activeFilter === 'all' || activeFilter === 'latest') && hasLatestComments"
          class="space-y-3 pt-1"
        >
          <div class="flex items-center gap-1.5 text-xs font-semibold text-[var(--text-secondary)] tracking-wide px-1">
            <Clock class="w-3.5 h-3.5" />
            <span>最新评论</span>
          </div>

          <div class="space-y-3">
            <article
              v-for="comment in latestComments"
              :key="'latest-' + comment.id"
              class="comment-card p-3.5 rounded-[14px] bg-[var(--card-bg)]/70 hover:bg-[var(--card-hover)] border border-[var(--border-subtle)] transition-all duration-200"
            >
              <div class="flex items-center justify-between mb-2">
                <div class="flex items-center gap-2.5 min-w-0">
                  <img
                    :src="comment.user.avatarUrl"
                    :alt="comment.user.nickname"
                    @error="handleAvatarError"
                    class="w-8 h-8 rounded-full object-cover border border-[var(--border)] shrink-0"
                    loading="lazy"
                  />
                  <div class="min-w-0">
                    <span class="text-xs font-semibold text-[var(--text-primary)] truncate block">
                      {{ comment.user.nickname }}
                    </span>
                    <div class="flex items-center gap-2 text-[10px] text-[var(--text-muted)] font-mono">
                      <span>{{ comment.timeStr }}</span>
                      <span v-if="comment.ipLocation">{{ comment.ipLocation }}</span>
                    </div>
                  </div>
                </div>

                <button
                  @click="playerActions.toggleLikeComment(comment.id)"
                  class="flex items-center gap-1 px-2.5 py-1 rounded-[8px] text-[11px] font-mono transition-all cursor-pointer active:scale-90"
                  :class="[
                    comment.liked
                      ? 'text-[#ec4141] bg-[#ec4141]/10 font-bold'
                      : 'text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--card-hover)]'
                  ]"
                >
                  <ThumbsUp class="w-3.5 h-3.5" :class="{ 'fill-current': comment.liked }" />
                  <span>{{ formatCount(comment.likedCount) }}</span>
                </button>
              </div>

              <p class="text-xs text-[var(--text-secondary)] leading-relaxed pl-10 select-text whitespace-pre-wrap break-words">
                {{ comment.content }}
              </p>

              <div
                v-if="comment.beReplied && comment.beReplied.length > 0"
                class="mt-2.5 ml-10 p-2.5 rounded-[10px] bg-[var(--app-bg)]/80 border border-[var(--border-subtle)] text-[11px] text-[var(--text-muted)] select-text"
              >
                <div v-for="(reply, rIdx) in comment.beReplied" :key="rIdx">
                  <span class="text-[var(--accent)] font-medium">@{{ reply.user.nickname }}：</span>
                  <span class="text-[var(--text-secondary)]">{{ reply.content }}</span>
                </div>
              </div>
            </article>
          </div>

          <!-- Load More Button -->
          <div class="pt-2 text-center pb-2">
            <button
              @click="handleLoadMore"
              :disabled="isLoadingMore"
              class="inline-flex items-center gap-1.5 px-4 py-2 rounded-[10px] text-xs bg-[var(--card-bg)] hover:bg-[var(--card-hover)] border border-[var(--border)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-all cursor-pointer disabled:opacity-50 shadow-sm"
            >
              <RotateCw v-if="isLoadingMore" class="w-3.5 h-3.5 animate-spin" />
              <ChevronDown v-else class="w-3.5 h-3.5" />
              <span>{{ isLoadingMore ? "正在加载更多..." : "加载更多最新评论" }}</span>
            </button>
          </div>
        </section>

        <!-- Empty State -->
        <div
          v-if="!hasHotComments && !hasLatestComments"
          class="h-64 flex flex-col items-center justify-center text-[var(--text-muted)] gap-3 text-center"
        >
          <MessageSquare class="w-10 h-10 opacity-30 text-[var(--accent)]" />
          <p class="text-xs">暂无评论，听完这首歌写下第一句吧</p>
        </div>
      </template>
    </div>
  </div>
</template>

<style scoped>
.comment-card {
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.05);
}

/* 优雅且明显可见的微光滚动条样式，保证 Windows / WebView2 鼠标滚轮完美滚动 */
.comments-scroll-body {
  scrollbar-width: thin;
  scrollbar-color: var(--scrollbar-thumb) transparent;
}

.comments-scroll-body::-webkit-scrollbar {
  width: 6px;
}

.comments-scroll-body::-webkit-scrollbar-track {
  background: transparent;
}

.comments-scroll-body::-webkit-scrollbar-thumb {
  background-color: var(--scrollbar-thumb);
  border-radius: 9999px;
  transition: background-color 0.2s;
}

.comments-scroll-body::-webkit-scrollbar-thumb:hover {
  background-color: var(--accent);
}
</style>
