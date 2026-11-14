export interface Artist {
  id: number;
  name: string;
  picUrl?: string;
}

export interface Album {
  id: number;
  name: string;
  picUrl: string;
  size?: number;
  publishTime?: number;
  company?: string;
  description?: string;
  subType?: string;
  type?: string;
}

export interface Song {
  id: number;
  name: string;
  ar: Artist[];
  al: Album;
  dt: number; // Duration in milliseconds
  url?: string;
  liked?: boolean;
}

export interface Creator {
  nickname: string;
  avatarUrl: string;
  userId: number;
}

export interface Playlist {
  id: number;
  name: string;
  coverImgUrl: string;
  description?: string;
  playCount: number;
  trackCount: number;
  creator?: Creator;
  tags?: string[];
  tracks?: Song[];
  isAlbum?: boolean;
}

export interface Banner {
  imageUrl: string;
  typeTitle: string;
  targetId: number;
  url?: string;
}

export interface LyricLine {
  time: number; // in seconds
  text: string;
  translation?: string;
}

export type PlayMode = "sequence" | "loop" | "shuffle";

export type NavView = "discover" | "playlists" | "toplist" | "search" | "playlist-detail" | "history" | "liked" | "xiaoma";

export type SongQuality = "standard" | "higher" | "exhigh" | "lossless" | "hires" | "jymaster";

export interface QualityOption {
  level: SongQuality;
  label: string;
  badge: string;
  sub: string;
  available?: boolean;
}

export interface CommentUser {
  userId: number;
  nickname: string;
  avatarUrl: string;
  vipType?: number;
}

export interface CommentReply {
  user: CommentUser;
  content: string;
}

export interface SongComment {
  id: number;
  content: string;
  time: number;
  timeStr?: string;
  likedCount: number;
  liked?: boolean;
  user: CommentUser;
  beReplied?: CommentReply[];
  ipLocation?: string;
}

export interface CommentsData {
  total: number;
  hotComments: SongComment[];
  comments: SongComment[];
}
