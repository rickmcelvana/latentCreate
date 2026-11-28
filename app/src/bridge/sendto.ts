import { invoke } from '@tauri-apps/api/core'

/** Mirrors Rust `sendto::SendTarget`. These are the wire words, not labels. */
export type SendTarget = 'mixing' | 'mastering'

/**
 * Open the sibling app in the browser with this track loading in it. `name` is
 * the filename-safe title (no extension) the track arrives under, the same stem
 * Export suggests.
 *
 * Rejects with the backend's own sentence -- the copy lives in Rust
 * (`src-tauri/src/sendto.rs`) so every surface says the same thing.
 */
export async function sendTo(id: string, target: SendTarget, name: string): Promise<void> {
  await invoke('send_to', { id, target, name })
}
