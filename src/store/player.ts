import { reactive } from "vue";
import type { Song, PlayMode, LyricLine, SongQuality, QualityOption, SongComment, CommentsData } from "../types";
import { api, DEMO_SONGS, DEFAULT_COVER_URL } from "../services/api";
import { userState } from "./user";

const audio = new Audio();
audio.preload = "auto";
audio.crossOrigin = "anonymous";

// Web Audio API Context & Analyser (True Real-Time Frequency Analysis)
let audioContext: AudioContext | null = null;
let analyserNode: AnalyserNode | null = null;
let sourceNode: MediaElementAudioSourceNode | null = null;
let isAudioConnected = false;

export function getAudioAnalyser(): AnalyserNode | null {
  if (isAudioConnected && analyserNode) {
    if (audioContext && audioContext.state === "suspended") {
      audioContext.resume().catch(() => {});
    }
    return analyserNode;
  }

  try {
    const AudioCtx = window.AudioContext || (window as any).webkitAudioContext;
    if (!AudioCtx) return null;

    if (!audioContext) {
      audioContext = new AudioCtx();
    }
    if (audioContext.state === "suspended") {
      audioContext.resume().catch(() => {});
    }

    if (!analyserNode) {
      analyserNode = audioContext.createAnalyser();
      analyserNode.fftSize = 256; // 128 frequency bins
      analyserNode.smoothingTimeConstant = 0.76;
    }

    if (!sourceNode && audio) {
      sourceNode = audioContext.createMediaElementSource(audio);
      sourceNode.connect(analyserNode);
      analyserNode.connect(audioContext.destination);
      isAudioConnected = true;
    }

    return analyserNode;
  } catch (err) {
    console.warn("[WebAudio] Failed to initialize AudioContext:", err);
    return null;
  }
}

const STORAGE_KEY_LIKED = "cloudmusic_liked_ids";
const STORAGE_KEY_LIKED_SONGS = "cloudmusic_liked_songs_cache";
const STORAGE_KEY_HISTORY = "cloudmusic_history";
const STORAGE_KEY_QUALITY = "cloudmusic_preferred_quality";

export const VERIFIED_COVERS: Record<number, string> = {
  1330348068: "https://p2.music.126.net/diGAyEmpymX8G7JcnElncQ==/109951163699673355.jpg?param=200y200", // 起风了
  186016: "https://p2.music.126.net/ZGffiDQZrGj5s_hnR1CNbg==/109951165566379710.jpg?param=200y200",     // 晴天
  1901371647: "https://p2.music.126.net/HXfXIIBCk5w96MiY1Wdsqw==/109951171836610847.jpg?param=200y200", // 孤勇者
  347230: "https://p1.music.126.net/iAwVf8ag_45csIUuh1wSZg==/109951168912558470.jpg?param=200y200",     // 海阔天空
};

export function sanitizeSongCover(song: Song): Song {
  if (!song) return song;
  const clone = { ...song };
  if (VERIFIED_COVERS[clone.id]) {
    clone.al = {
      ...(clone.al || { id: 0, name: clone.name }),
      picUrl: VERIFIED_COVERS[clone.id],
    };
  } else if (!clone.al?.picUrl || clone.al.picUrl.includes("109951165351505570") || clone.al.picUrl.includes("Hewitt")) {
    clone.al = {
      ...(clone.al || { id: 0, name: clone.name }),
      picUrl: DEFAULT_COVER_URL,
    };
  }
  return clone;
}

function loadLikedIds(): Set<number> {
  try {
    const raw = localStorage.getItem(STORAGE_KEY_LIKED);
    return new Set(raw ? JSON.parse(raw) : [1330348068]);
  } catch {
    return new Set();
  }
}

function loadLikedSongsCache(): Song[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY_LIKED_SONGS);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed)) {
        const sanitized = parsed.map(sanitizeSongCover);
        localStorage.setItem(STORAGE_KEY_LIKED_SONGS, JSON.stringify(sanitized));
        return sanitized;
      }
    }
  } catch {
    // ignore
  }
  return [];
}

function loadHistory(): Song[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY_HISTORY);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed) && parsed.length > 0) {
        const sanitized = parsed.map(sanitizeSongCover);
        localStorage.setItem(STORAGE_KEY_HISTORY, JSON.stringify(sanitized));
        return sanitized;
      }
    }
  } catch {
    // ignore
  }
  const initial = DEMO_SONGS.map(sanitizeSongCover);
  localStorage.setItem(STORAGE_KEY_HISTORY, JSON.stringify(initial));
  return initial;
}

const savedQuality = (localStorage.getItem(STORAGE_KEY_QUALITY) || "lossless") as SongQuality;

export const playerState = reactive({
  currentSong: null as Song | null,
  playlist: [...DEMO_SONGS].map(sanitizeSongCover) as Song[],
  currentIndex: 0,
  isPlaying: false,
  currentTime: 0,
  duration: 0,
  volume: 0.25,
  isMuted: false,
  playMode: "sequence" as PlayMode,
  lyrics: [] as LyricLine[],
  currentLyricIndex: 0,
  isVinylOpen: false,
  vinylActiveTab: "lyrics" as "lyrics" | "comments",
  isQueueOpen: false,
  isSettingsOpen: false,
  // 歌曲评论管理
  commentCount: 0,
  currentComments: { total: 0, hotComments: [], comments: [] } as CommentsData,
  isLoadingComments: false,
  history: loadHistory(),
  likedIds: loadLikedIds(),
  likedSongs: loadLikedSongsCache(),
  isSyncingLiked: false,
  isLoading: false,
  hasError: false,
  errorMessage: "",
  // 歌曲音质管理
  quality: savedQuality,
  actualQuality: savedQuality,
  currentBitrate: 0,
  availableQualities: [
    { level: "jymaster", label: "超清母带", badge: "MASTER", sub: "Master 24bit/192kHz", available: false },
    { level: "hires", label: "Hi-Res 音质", badge: "HI-RES", sub: "FLAC 24bit/96kHz", available: true },
    { level: "lossless", label: "无损音质", badge: "LOSSLESS", sub: "FLAC 16bit/44.1kHz", available: true },
    { level: "exhigh", label: "极高音质", badge: "320K", sub: "MP3 320kbps", available: true },
    { level: "higher", label: "较高音质", badge: "192K", sub: "MP3 192kbps", available: true },
    { level: "standard", label: "标准音质", badge: "128K", sub: "MP3 128kbps", available: true },
  ] as QualityOption[],
});

audio.volume = playerState.volume;

// Audio Event Listeners
audio.addEventListener("timeupdate", () => {
  playerState.currentTime = audio.currentTime;
  updateLyricIndex(audio.currentTime);
});

audio.addEventListener("loadedmetadata", () => {
  playerState.duration = audio.duration || (playerState.currentSong ? playerState.currentSong.dt / 1000 : 0);
  playerState.isLoading = false;
});

audio.addEventListener("ended", () => {
  if (playerState.playMode === "loop") {
    audio.currentTime = 0;
    audio.play();
  } else {
    playerActions.next();
  }
});

audio.addEventListener("play", () => {
  playerState.isPlaying = true;
});

audio.addEventListener("pause", () => {
  playerState.isPlaying = false;
});

audio.addEventListener("error", (e) => {
  if (!audio.src || audio.src === window.location.href) return;
  console.warn("Audio playback error, falling back...", e);
  playerState.isLoading = false;
  playerState.isPlaying = false;
  playerState.hasError = true;
  playerState.errorMessage = "音频获取失败或受版权保护，尝试下一首";
});

function updateLyricIndex(time: number) {
  const lyrics = playerState.lyrics;
  if (!lyrics.length) return;
  let low = 0;
  let high = lyrics.length - 1;
  let idx = 0;
  while (low <= high) {
    const mid = (low + high) >> 1;
    if (lyrics[mid].time <= time) {
      idx = mid;
      low = mid + 1;
    } else {
      high = mid - 1;
    }
  }
  if (playerState.currentLyricIndex !== idx) {
    playerState.currentLyricIndex = idx;
  }
}

// 追踪并清理悬空的音质切换监听器，杜绝闭包堆积泄漏
let pendingQualityCleanup: (() => void) | null = null;

export const playerActions = {
  async playSong(song: Song, newPlaylist?: Song[]) {
    if (pendingQualityCleanup) {
      pendingQualityCleanup();
      pendingQualityCleanup = null;
    }

    // 立即暂停旧音频，释放网络与解码缓冲，杜绝切歌迟钝
    audio.pause();
    audio.currentTime = 0;

    song = sanitizeSongCover(song);
    const targetSongId = song.id;

    if (newPlaylist && newPlaylist.length > 0) {
      playerState.playlist = newPlaylist.map(sanitizeSongCover);
      const idx = playerState.playlist.findIndex((s) => s.id === song.id);
      playerState.currentIndex = idx !== -1 ? idx : 0;
    } else {
      const idx = playerState.playlist.findIndex((s) => s.id === song.id);
      if (idx === -1) {
        playerState.playlist.push(song);
        playerState.currentIndex = playerState.playlist.length - 1;
      } else {
        playerState.currentIndex = idx;
      }
    }

    playerState.currentSong = song;
    playerState.isLoading = true;
    playerState.hasError = false;
    playerState.currentTime = 0;
    playerState.duration = song.dt / 1000;
    playerState.isPlaying = true;

    // Record History
    const existsIdx = playerState.history.findIndex((s) => s.id === song.id);
    if (existsIdx !== -1) {
      playerState.history.splice(existsIdx, 1);
    }
    playerState.history.unshift(song);
    if (playerState.history.length > 50) playerState.history.pop();
    localStorage.setItem(STORAGE_KEY_HISTORY, JSON.stringify(playerState.history));

    // Fetch Lyrics in parallel with race condition guard
    api.getLyric(song.id).then((res) => {
      if (playerState.currentSong?.id === targetSongId) {
        playerState.lyrics = res.lrc;
        playerState.currentLyricIndex = 0;
      }
    });

    // 异步查询该歌曲从 API 支持的全部音质等级（竞态保护）
    api.getSongQualities(song.id).then((qualities) => {
      if (playerState.currentSong?.id === targetSongId) {
        playerState.availableQualities = qualities;
      }
    });

    // 若黑胶评论抽屉正处于开启状态，才按需加载评论，杜绝切歌时无谓请求堵塞队列
    if (playerState.isVinylOpen && playerState.vinylActiveTab === "comments") {
      this.loadSongComments(song.id);
    }

    try {
      const res = await api.getSongUrl(song.id, playerState.quality);
      if (playerState.currentSong?.id !== targetSongId) return;

      playerState.currentBitrate = res.br || 0;
      if (res.level) {
        playerState.actualQuality = res.level;
      } else {
        playerState.actualQuality = playerState.quality;
      }
      audio.src = res.url;
      audio.load();
      audio.play().catch((err) => {
        console.warn("Autoplay blocked or error:", err);
      });
    } catch (err) {
      if (playerState.currentSong?.id === targetSongId) {
        console.error("Failed to load audio:", err);
        playerState.isLoading = false;
      }
    }
  },

  async setQuality(level: SongQuality) {
    playerState.quality = level;
    playerState.actualQuality = level; // 立即同步更新当前实际音质状态
    localStorage.setItem(STORAGE_KEY_QUALITY, level);

    if (!playerState.currentSong) return;

    if (pendingQualityCleanup) {
      pendingQualityCleanup();
      pendingQualityCleanup = null;
    }

    const currentPos = audio.currentTime;
    const wasPlaying = playerState.isPlaying;
    const targetSongId = playerState.currentSong.id;

    playerState.isLoading = true;
    try {
      const res = await api.getSongUrl(targetSongId, level);
      if (playerState.currentSong?.id !== targetSongId) return;

      playerState.currentBitrate = res.br || 0;
      if (res.level) {
        playerState.actualQuality = res.level;
      }

      if (res.url) {
        let isDone = false;
        const cleanup = () => {
          if (isDone) return;
          isDone = true;
          audio.removeEventListener("canplay", handleCanPlay);
          audio.removeEventListener("error", cleanup);
          if (pendingQualityCleanup === cleanup) {
            pendingQualityCleanup = null;
          }
        };

        const handleCanPlay = () => {
          cleanup();
          if (Number.isFinite(currentPos) && currentPos > 0) {
            audio.currentTime = currentPos;
            playerState.currentTime = currentPos;
          }
          if (wasPlaying) {
            audio.play().catch(console.warn);
          }
        };

        pendingQualityCleanup = cleanup;
        audio.addEventListener("canplay", handleCanPlay, { once: true });
        audio.addEventListener("error", cleanup, { once: true });
        audio.src = res.url;
        audio.load();
      }
    } catch (err) {
      console.warn("Failed to switch quality:", err);
    } finally {
      playerState.isLoading = false;
    }
  },

  togglePlay() {
    if (!playerState.currentSong) {
      if (playerState.playlist.length > 0) {
        this.playSong(playerState.playlist[0]);
      }
      return;
    }

    if (playerState.isPlaying) {
      audio.pause();
    } else {
      audio.play().catch((err) => console.warn("Play error:", err));
    }
  },

  next() {
    if (!playerState.playlist.length) return;

    if (playerState.playMode === "shuffle") {
      let nextIdx = Math.floor(Math.random() * playerState.playlist.length);
      if (nextIdx === playerState.currentIndex && playerState.playlist.length > 1) {
        nextIdx = (nextIdx + 1) % playerState.playlist.length;
      }
      playerState.currentIndex = nextIdx;
    } else {
      playerState.currentIndex = (playerState.currentIndex + 1) % playerState.playlist.length;
    }

    const song = playerState.playlist[playerState.currentIndex];
    this.playSong(song);
  },

  prev() {
    if (!playerState.playlist.length) return;

    if (audio.currentTime > 3) {
      audio.currentTime = 0;
      return;
    }

    if (playerState.playMode === "shuffle") {
      playerState.currentIndex = Math.floor(Math.random() * playerState.playlist.length);
    } else {
      playerState.currentIndex =
        (playerState.currentIndex - 1 + playerState.playlist.length) % playerState.playlist.length;
    }

    const song = playerState.playlist[playerState.currentIndex];
    this.playSong(song);
  },

  seek(seconds: number) {
    if (Number.isFinite(seconds)) {
      audio.currentTime = seconds;
      playerState.currentTime = seconds;
      updateLyricIndex(seconds);
    }
  },

  setVolume(vol: number) {
    playerState.volume = Math.max(0, Math.min(1, vol));
    audio.volume = playerState.volume;
    playerState.isMuted = playerState.volume === 0;
  },

  toggleMute() {
    playerState.isMuted = !playerState.isMuted;
    audio.muted = playerState.isMuted;
  },

  async syncLikedFromCloud(userId: number) {
    if (!userId) return;
    playerState.isSyncingLiked = true;

    try {
      // 并行请求：获取所有红心歌曲ID，以及用户“我喜欢的音乐”完整歌曲列表
      const idsPromise = api.getUserLikelist(userId);
      const songsPromise = api.getUserLikedSongs(userId);

      const [ids, { songs }] = await Promise.all([idsPromise, songsPromise]);

      if (ids && ids.length > 0) {
        ids.forEach((id) => playerState.likedIds.add(id));
      }

      if (songs && songs.length > 0) {
        playerState.likedSongs = songs;
        songs.forEach((s) => playerState.likedIds.add(s.id));
      }

      localStorage.setItem(STORAGE_KEY_LIKED, JSON.stringify(Array.from(playerState.likedIds)));
      localStorage.setItem(STORAGE_KEY_LIKED_SONGS, JSON.stringify(playerState.likedSongs));
    } catch (err) {
      console.warn("Failed to sync liked songs from cloud:", err);
    } finally {
      playerState.isSyncingLiked = false;
    }
  },

  clearLiked() {
    playerState.likedIds.clear();
    playerState.likedSongs = [];
    localStorage.removeItem(STORAGE_KEY_LIKED);
    localStorage.removeItem(STORAGE_KEY_LIKED_SONGS);
  },

  toggleLike(songId: number, songObj?: Song) {
    const isCurrentlyLiked = playerState.likedIds.has(songId);
    const willLike = !isCurrentlyLiked;

    if (willLike) {
      playerState.likedIds.add(songId);
      if (songObj) {
        const exists = playerState.likedSongs.some((s) => s.id === songId);
        if (!exists) {
          playerState.likedSongs.unshift(songObj);
        }
      } else if (playerState.currentSong && playerState.currentSong.id === songId) {
        const exists = playerState.likedSongs.some((s) => s.id === songId);
        if (!exists) {
          playerState.likedSongs.unshift(playerState.currentSong);
        }
      }
    } else {
      playerState.likedIds.delete(songId);
      playerState.likedSongs = playerState.likedSongs.filter((s) => s.id !== songId);
    }

    localStorage.setItem(STORAGE_KEY_LIKED, JSON.stringify(Array.from(playerState.likedIds)));
    localStorage.setItem(STORAGE_KEY_LIKED_SONGS, JSON.stringify(playerState.likedSongs));

    // 如果用户已登录，向 API 提交云端红心状态
    if (userState.isLoggedIn) {
      api.likeSong(songId, willLike).catch(console.warn);
    }
  },

  isLiked(songId: number): boolean {
    return playerState.likedIds.has(songId);
  },

  togglePlayMode() {
    const modes: PlayMode[] = ["sequence", "loop", "shuffle"];
    const currentIdx = modes.indexOf(playerState.playMode);
    playerState.playMode = modes[(currentIdx + 1) % modes.length];
  },

  removeFromQueue(index: number) {
    playerState.playlist.splice(index, 1);
    if (index < playerState.currentIndex) {
      playerState.currentIndex--;
    } else if (index === playerState.currentIndex && playerState.playlist.length > 0) {
      this.playSong(playerState.playlist[playerState.currentIndex % playerState.playlist.length]);
    }
  },

  clearQueue() {
    playerState.playlist = [];
    audio.pause();
    playerState.currentSong = null;
    playerState.isPlaying = false;
  },

  async loadSongComments(songId: number, append = false, offset = 0) {
    if (!append) {
      playerState.isLoadingComments = true;
    }
    try {
      const res = await api.getSongComments(songId, 30, offset);
      // 避免快速切歌时异步请求返回晚于切歌操作，造成评论错位与无效对象引用
      if (playerState.currentSong?.id !== songId) return;

      if (append) {
        playerState.currentComments.comments.push(...res.comments);
      } else {
        playerState.currentComments = res;
      }
      playerState.commentCount = res.total;
    } catch (err) {
      if (playerState.currentSong?.id === songId) {
        console.warn("Failed to load song comments:", err);
      }
    } finally {
      if (playerState.currentSong?.id === songId) {
        playerState.isLoadingComments = false;
      }
    }
  },

  openVinylWithTab(tab: "lyrics" | "comments" = "lyrics") {
    playerState.vinylActiveTab = tab;
    playerState.isVinylOpen = true;
    if (tab === "comments" && playerState.currentSong) {
      if (!playerState.currentComments || playerState.currentComments.hotComments.length === 0) {
        this.loadSongComments(playerState.currentSong.id);
      }
    }
  },

  toggleLikeComment(commentId: number) {
    const findAndToggle = (list: SongComment[]) => {
      const c = list.find((item) => item.id === commentId);
      if (c) {
        c.liked = !c.liked;
        c.likedCount += c.liked ? 1 : -1;
        if (playerState.currentSong) {
          api.likeComment(playerState.currentSong.id, commentId, c.liked);
        }
        return true;
      }
      return false;
    };
    if (!findAndToggle(playerState.currentComments.hotComments)) {
      findAndToggle(playerState.currentComments.comments);
    }
  },
};
