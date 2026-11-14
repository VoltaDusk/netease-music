<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  Sparkles,
  Play,
  Shuffle,
  Disc3,
  Search,
  Calendar,
  Music,
} from "lucide-vue-next";
import { api, DEFAULT_COVER_URL, ZHANGJIE_CORE_SONGS } from "../services/api";
import { playerActions } from "../store/player";
import type { Album, Playlist } from "../types";

const emit = defineEmits<{
  (e: "select-playlist", playlist: Playlist): void;
}>();

const albums = ref<Album[]>([]);
const isLoading = ref(true);
const searchQuery = ref("");
const selectedFilter = ref<"all" | "album" | "live" | "single">("all");
const isPlayingRandom = ref(false);

onMounted(async () => {
  try {
    // 获取张杰 (Artist ID: 6472) 的全量专辑与大碟
    albums.value = await api.getArtistAlbums(6472, 120);
  } catch (err) {
    console.error("Failed to load Zhang Jie albums:", err);
  } finally {
    isLoading.value = false;
  }
});

// 分类与过滤
const filteredAlbums = computed(() => {
  let list = albums.value;

  // 类型过滤
  if (selectedFilter.value === "album") {
    list = list.filter((a) => {
      const t = (a.type || "").toLowerCase();
      const name = a.name.toLowerCase();
      // 录音室正规大碟或歌曲数大于等于 4 的独立大碟
      return (
        (t.includes("专辑") || t.includes("album") || (a.size && a.size >= 4)) &&
        !name.includes("演唱会") &&
        !name.includes("live") &&
        !t.includes("现场")
      );
    });
  } else if (selectedFilter.value === "live") {
    list = list.filter((a) => {
      const name = a.name.toLowerCase();
      const t = (a.type || "").toLowerCase();
      return (
        name.includes("live") ||
        name.includes("演唱会") ||
        name.includes("巡演") ||
        t.includes("现场")
      );
    });
  } else if (selectedFilter.value === "single") {
    list = list.filter((a) => {
      const t = (a.type || "").toLowerCase();
      const s = a.size || 0;
      return t.includes("single") || t.includes("ep") || t.includes("单曲") || s <= 3;
    });
  }

  // 搜索关键字过滤
  const q = searchQuery.value.trim().toLowerCase();
  if (q) {
    list = list.filter((a) => {
      const name = a.name.toLowerCase();
      const year = a.publishTime ? new Date(a.publishTime).getFullYear().toString() : "";
      const company = (a.company || "").toLowerCase();
      return name.includes(q) || year.includes(q) || company.includes(q);
    });
  }

  return list;
});

// 计算统计数据
const stats = computed(() => {
  const total = albums.value.length;
  let totalTracks = 0;
  for (const a of albums.value) {
    totalTracks += a.size || 0;
  }
  return {
    totalAlbums: total,
    totalTracks,
    artistName: "张杰 (Jason Zhang)",
  };
});

function formatYear(timestamp?: number): string {
  if (!timestamp) return "经典";
  return new Date(timestamp).getFullYear().toString();
}

function handleImgError(e: Event) {
  const target = e.target as HTMLImageElement;
  if (target.src !== DEFAULT_COVER_URL) {
    target.src = DEFAULT_COVER_URL;
  }
}

// 点击专辑卡片：调用专用的 getAlbumDetail 转为 Playlist 并派发 select-playlist
async function handleOpenAlbum(album: Album) {
  try {
    const res = await api.getAlbumDetail(album.id);
    emit("select-playlist", res.playlist);
  } catch (err) {
    console.warn("Failed to open album detail:", err);
    // 兜底包装，严格使用张杰专属歌曲与专辑属性
    const fallbackPlaylist: Playlist = {
      id: album.id,
      name: album.name,
      coverImgUrl: album.picUrl || DEFAULT_COVER_URL,
      playCount: 100000,
      trackCount: ZHANGJIE_CORE_SONGS.length,
      description: `张杰专辑《${album.name}》· 典藏金曲`,
      creator: {
        nickname: "张杰",
        avatarUrl: DEFAULT_COVER_URL,
        userId: 6472,
      },
      tracks: ZHANGJIE_CORE_SONGS,
      isAlbum: true,
    };
    emit("select-playlist", fallbackPlaylist);
  }
}

// 悬停点击直接开播整张专辑中的张杰歌曲
async function handlePlayAlbumDirect(album: Album, event?: MouseEvent) {
  if (event) event.stopPropagation();
  try {
    const res = await api.getAlbumDetail(album.id);
    if (res.tracks && res.tracks.length > 0) {
      playerActions.playSong(res.tracks[0], res.tracks);
    } else {
      playerActions.playSong(ZHANGJIE_CORE_SONGS[0], ZHANGJIE_CORE_SONGS);
    }
  } catch (err) {
    console.warn("handlePlayAlbumDirect failed:", err);
    playerActions.playSong(ZHANGJIE_CORE_SONGS[0], ZHANGJIE_CORE_SONGS);
  }
}

// 随机漫游张杰的一张经典专辑
async function handleRandomPlay() {
  if (albums.value.length === 0) return;
  isPlayingRandom.value = true;
  try {
    const randomIdx = Math.floor(Math.random() * albums.value.length);
    const chosen = albums.value[randomIdx];
    await handlePlayAlbumDirect(chosen);
  } finally {
    isPlayingRandom.value = false;
  }
}

// 播放张杰最具代表性的大碟（优先《这，就是爱》或《明天过后》）
async function handlePlayClassic() {
  if (albums.value.length === 0) return;
  const target =
    albums.value.find((a) => a.name.includes("这，就是爱")) ||
    albums.value.find((a) => a.name.includes("明天过后")) ||
    albums.value.find((a) => a.name.includes("未·LIVE")) ||
    albums.value[0];
  await handlePlayAlbumDirect(target);
}
</script>

<template>
  <div class="xiaoma-page p-6 sm:p-8 space-y-7 select-none max-w-[1280px] mx-auto">
    <!-- 顶部专属 Hero Banner -->
    <div
      class="hero-banner relative overflow-hidden rounded-[20px] p-6 sm:p-8 border border-[var(--border)] bg-gradient-to-br from-[var(--card-bg)] via-[var(--sidebar-bg)] to-[var(--accent-soft)] shadow-sm"
    >
      <!-- 装饰背景光斑与唱片纹路 -->
      <div
        class="absolute -right-16 -top-16 w-64 h-64 rounded-full bg-[var(--accent-glow)] blur-3xl pointer-events-none opacity-40"
      ></div>
      <div
        class="absolute right-8 bottom-0 translate-y-1/4 opacity-10 pointer-events-none hidden md:block"
      >
        <Disc3 class="w-80 h-80 text-[var(--accent)] animate-spin-slow" />
      </div>

      <div class="relative z-10 flex flex-col md:flex-row items-start md:items-center justify-between gap-6">
        <!-- 专栏介绍 -->
        <div class="space-y-3.5 max-w-2xl">
          <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full text-xs font-semibold bg-[var(--accent-soft)] text-[var(--accent)] border border-[var(--accent-border)]">
            <Sparkles class="w-3.5 h-3.5" />
            <span>小马喜欢 · 特别企划专栏</span>
          </div>

          <div>
            <h1 class="text-2xl sm:text-3xl font-extrabold text-[var(--text-primary)] tracking-tight flex items-center gap-3">
              <span>张杰 · 全专辑典藏专区</span>
              <span class="text-xs px-2 py-0.5 rounded-[6px] bg-[var(--card-hover)] text-[var(--text-muted)] font-normal border border-[var(--border)]">
                Jason Zhang
              </span>
            </h1>
            <p class="text-sm text-[var(--text-secondary)] mt-2 leading-relaxed">
              华语天籁现场唱将，历年录音室大碟、震撼巡演 Live、概念 EP 与热血金曲全量汇聚。
              每一首歌均精准关联张杰专属曲目，陪伴每个心动时光。
            </p>
          </div>

          <!-- 数据指标 -->
          <div class="flex items-center gap-6 pt-1 text-xs text-[var(--text-muted)]">
            <div class="flex items-center gap-1.5">
              <Disc3 class="w-4 h-4 text-[var(--accent)]" />
              <span>收录专辑 <strong>{{ stats.totalAlbums }}</strong> 张</span>
            </div>
            <div class="flex items-center gap-1.5">
              <Music class="w-4 h-4 text-[var(--accent)]" />
              <span>涵盖曲目 <strong>{{ stats.totalTracks }}+</strong> 首</span>
            </div>
            <div class="flex items-center gap-1.5">
              <Calendar class="w-4 h-4 text-[var(--accent)]" />
              <span>时光跨度 <strong>2005 - 至今</strong></span>
            </div>
          </div>

          <!-- 快速播放控制按钮 -->
          <div class="flex flex-wrap items-center gap-3 pt-2">
            <button
              @click="handlePlayClassic"
              class="h-10 px-5 rounded-[12px] bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-[var(--accent-contrast)] font-medium text-xs flex items-center gap-2 shadow-sm transition-all hover:scale-[1.02] active:scale-[0.98]"
            >
              <Play class="w-4 h-4 fill-current" />
              <span>播放经典大碟《这，就是爱》</span>
            </button>

            <button
              @click="handleRandomPlay"
              :disabled="isPlayingRandom"
              class="h-10 px-4 rounded-[12px] bg-[var(--card-bg)] hover:bg-[var(--card-hover)] border border-[var(--border)] text-[var(--text-primary)] text-xs flex items-center gap-2 transition-all hover:border-[var(--accent-border)] active:scale-[0.98]"
            >
              <Shuffle class="w-3.5 h-3.5 text-[var(--text-muted)]" />
              <span>随机漫游一张专辑</span>
            </button>
          </div>
        </div>

        <!-- 右侧经典专辑展示 -->
        <div class="hidden sm:flex items-center relative pr-4">
          <div class="relative w-36 h-36 rounded-[14px] shadow-lg border border-[var(--border)] overflow-hidden bg-[var(--card-bg)] z-10 cover-ring">
            <img
              src="https://p1.music.126.net/Aqkw0xu6gS3Z9E_BhDy9Mg==/109951173981887486.jpg?param=300y300"
              alt="张杰《这，就是爱》"
              class="w-full h-full object-cover"
              @error="handleImgError"
            />
          </div>
          <div
            class="w-32 h-32 rounded-full bg-[#121411] border-2 border-[#2b3124] shadow-xl absolute -right-6 flex items-center justify-center animate-spin-slow"
          >
            <div class="w-12 h-12 rounded-full border border-[var(--accent-border)] bg-[var(--accent-soft)] flex items-center justify-center">
              <div class="w-3 h-3 rounded-full bg-[var(--accent)]"></div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 过滤器与搜索栏 -->
    <div class="flex flex-col sm:flex-row items-stretch sm:items-center justify-between gap-4 pt-1">
      <!-- 类别 Tab -->
      <div class="inline-flex p-1 rounded-[12px] bg-[var(--card-bg)] border border-[var(--border)] self-start">
        <button
          @click="selectedFilter = 'all'"
          :class="[
            'px-3.5 py-1.5 rounded-[9px] text-xs font-medium transition-all',
            selectedFilter === 'all'
              ? 'bg-[var(--accent)] text-[var(--accent-contrast)] shadow-sm'
              : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]',
          ]"
        >
          全部专辑 ({{ albums.length }})
        </button>
        <button
          @click="selectedFilter = 'album'"
          :class="[
            'px-3.5 py-1.5 rounded-[9px] text-xs font-medium transition-all',
            selectedFilter === 'album'
              ? 'bg-[var(--accent)] text-[var(--accent-contrast)] shadow-sm'
              : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]',
          ]"
        >
          经典录音室大碟
        </button>
        <button
          @click="selectedFilter = 'live'"
          :class="[
            'px-3.5 py-1.5 rounded-[9px] text-xs font-medium transition-all',
            selectedFilter === 'live'
              ? 'bg-[var(--accent)] text-[var(--accent-contrast)] shadow-sm'
              : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]',
          ]"
        >
          震撼现场 Live
        </button>
        <button
          @click="selectedFilter = 'single'"
          :class="[
            'px-3.5 py-1.5 rounded-[9px] text-xs font-medium transition-all',
            selectedFilter === 'single'
              ? 'bg-[var(--accent)] text-[var(--accent-contrast)] shadow-sm'
              : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]',
          ]"
        >
          精选单曲 & EP
        </button>
      </div>

      <!-- 搜索过滤输入框 -->
      <div class="relative w-full sm:w-64">
        <Search class="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-3 top-1/2 -translate-y-1/2" />
        <input
          v-model="searchQuery"
          type="text"
          placeholder="搜索张杰专辑或年份..."
          class="w-full h-9 pl-9 pr-3 rounded-[10px] text-xs bg-[var(--card-bg)] border border-[var(--border)] text-[var(--text-primary)] placeholder-[var(--text-muted)] focus:outline-none focus:border-[var(--accent)] transition-all"
        />
      </div>
    </div>

    <!-- 加载骨架屏 -->
    <div v-if="isLoading" class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 gap-5">
      <div v-for="i in 10" :key="i" class="space-y-2.5">
        <div class="w-full aspect-square rounded-[14px] bg-[var(--card-hover)] animate-shimmer"></div>
        <div class="h-3.5 w-3/4 rounded bg-[var(--card-hover)] animate-shimmer"></div>
        <div class="h-3 w-1/2 rounded bg-[var(--card-hover)] animate-shimmer"></div>
      </div>
    </div>

    <!-- 专辑列表网格 -->
    <div
      v-else-if="filteredAlbums.length > 0"
      class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 gap-5"
    >
      <article
        v-for="album in filteredAlbums"
        :key="album.id"
        @click="handleOpenAlbum(album)"
        class="album-card group relative flex flex-col cursor-pointer transition-all duration-300"
      >
        <!-- 封套容器（带悬浮阴影与播放圆钮） -->
        <div class="relative w-full aspect-square rounded-[14px] bg-[var(--card-bg)] border border-[var(--border)] overflow-hidden transition-all duration-300 group-hover:-translate-y-1.5 group-hover:shadow-xl cover-ring">
          <!-- 封面图 -->
          <img
            :src="album.picUrl"
            :alt="album.name"
            class="w-full h-full object-cover transition-transform duration-500 group-hover:scale-105"
            loading="lazy"
            @error="handleImgError"
          />

          <!-- 顶部标签徽章（曲目数量） -->
          <div class="absolute top-2 left-2 z-10 flex items-center gap-1.5">
            <span
              v-if="album.size"
              class="px-2 py-0.5 rounded-[6px] text-[10px] font-medium bg-black/60 backdrop-blur-md text-white/90 border border-white/10"
            >
              {{ album.size }} 首
            </span>
          </div>

          <!-- 发行年份徽章 -->
          <div class="absolute top-2 right-2 z-10">
            <span
              class="px-2 py-0.5 rounded-[6px] text-[10px] font-medium bg-black/60 backdrop-blur-md text-white/90 border border-white/10"
            >
              {{ formatYear(album.publishTime) }}
            </span>
          </div>

          <!-- 悬浮阴影遮罩 -->
          <div
            class="absolute inset-0 bg-gradient-to-t from-black/60 via-transparent to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300 pointer-events-none"
          ></div>

          <!-- 悬浮播放按钮 -->
          <button
            @click="handlePlayAlbumDirect(album, $event)"
            title="立即播放张杰该专辑"
            class="absolute right-3 bottom-3 w-10 h-10 rounded-full bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-[var(--accent-contrast)] shadow-lg flex items-center justify-center opacity-0 group-hover:opacity-100 translate-y-2 group-hover:translate-y-0 transition-all duration-300 hover:scale-110 active:scale-95 z-20"
          >
            <Play class="w-4 h-4 fill-current ml-0.5" />
          </button>
        </div>

        <!-- 专辑文字信息 -->
        <div class="mt-2.5 px-0.5 space-y-1">
          <h3
            class="text-xs font-semibold text-[var(--text-primary)] group-hover:text-[var(--accent)] transition-colors line-clamp-1 leading-snug"
            :title="album.name"
          >
            {{ album.name }}
          </h3>
          <div class="flex items-center justify-between text-[11px] text-[var(--text-muted)]">
            <span class="truncate max-w-[120px]">{{ album.company || (album.type ? album.type : '录音室专辑') }}</span>
            <span class="text-[10px] font-mono">{{ formatYear(album.publishTime) }}</span>
          </div>
        </div>
      </article>
    </div>

    <!-- 搜索/过滤为空提示 -->
    <div
      v-else
      class="py-16 text-center space-y-3 rounded-[16px] border border-dashed border-[var(--border)] bg-[var(--card-bg)]"
    >
      <Disc3 class="w-12 h-12 text-[var(--text-muted)] mx-auto opacity-50" />
      <p class="text-sm text-[var(--text-secondary)]">没有找到匹配的张杰专辑</p>
      <button
        @click="searchQuery = ''; selectedFilter = 'all'"
        class="px-4 py-1.5 rounded-[8px] text-xs bg-[var(--card-hover)] hover:bg-[var(--border)] text-[var(--text-primary)] transition-colors"
      >
        清除筛选条件
      </button>
    </div>
  </div>
</template>

<style scoped>
.cover-ring {
  box-shadow: 0 4px 12px -2px rgba(0, 0, 0, 0.08);
}
</style>
