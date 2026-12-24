// Lista del concierto (spec 081): canciones en orden, cada una con su escena.
// Vive en este dispositivo.

import { mixer } from "./mixer.svelte";
import { scenes } from "./scenes.svelte";

const KEY = "xair-control.setlist";

export interface Song {
  id: number;
  name: string;
  scene: number;
}

interface Saved {
  songs: Song[];
  /** La cancion por la que se va. */
  playing: number | null;
}

function isSong(value: unknown): value is Song {
  const song = value as Partial<Song> | null;
  return (
    !!song &&
    Number.isInteger(song.id) &&
    typeof song.name === "string" &&
    Number.isInteger(song.scene)
  );
}

function load(): Saved {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<Saved>;
    const songs = Array.isArray(saved.songs) ? saved.songs.filter(isSong) : [];
    return { songs, playing: songs.some((s) => s.id === saved.playing) ? saved.playing! : null };
  } catch {
    return { songs: [], playing: null };
  }
}

class SetlistStore {
  #saved = load();
  songs = $state.raw<Song[]>(this.#saved.songs);
  playing = $state<number | null>(this.#saved.playing);

  /** La que viene despues; la primera si aun no se ha empezado. */
  get next(): Song | undefined {
    return this.songs[this.songs.findIndex((s) => s.id === this.playing) + 1];
  }

  add(name: string, scene: number): void {
    const id = Math.max(0, ...this.songs.map((s) => s.id)) + 1;
    this.#keep([...this.songs, { id, name, scene }]);
  }

  update(id: number, change: Partial<Omit<Song, "id">>): void {
    this.#keep(this.songs.map((s) => (s.id === id ? { ...s, ...change } : s)));
  }

  remove(id: number): void {
    // Si era la actual, se vuelve a la de antes para no saltarse ninguna.
    if (this.playing === id) {
      this.playing = this.songs[this.songs.findIndex((s) => s.id === id) - 1]?.id ?? null;
    }
    this.#keep(this.songs.filter((s) => s.id !== id));
  }

  /** `step`: -1 sube, 1 baja. */
  move(id: number, step: -1 | 1): void {
    const from = this.songs.findIndex((s) => s.id === id);
    const songs = [...this.songs];
    const [song] = songs.splice(from, 1);
    songs.splice(from + step, 0, song);
    this.#keep(songs);
  }

  /** Carga su escena, si no es ya la puesta, y pasa a ella. */
  async play(song: Song): Promise<void> {
    if (scenes.current?.number !== song.scene && !(await scenes.load(song.scene, true))) return;
    this.playing = song.id;
    this.#write();
  }

  #keep(songs: Song[]): void {
    this.songs = songs;
    this.#write();
  }

  #write(): void {
    try {
      const saved: Saved = { songs: this.songs, playing: this.playing };
      localStorage.setItem(KEY, JSON.stringify(saved));
    } catch {
      mixer.error = "No se ha podido guardar en este dispositivo.";
    }
  }
}

export const setlist = new SetlistStore();
