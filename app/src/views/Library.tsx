import { useEffect, useState } from 'react'
import { useConfigStore } from '../state/config'
import { effectiveProjectSlug, projectRow, useProjectsStore } from '../state/projects'
import { QuickSwap } from '../components/QuickSwap'
import {
  EMPTY_LIBRARY,
  provenanceView,
  useLibraryStore,
  type TrackRow,
} from '../state/library'
import { Player } from '../components/Player'
import { nowPlayingLabel, usePlayerStore } from '../state/player'
import { useGenerateStore } from '../state/generatePanel'
import { AlbumPanel } from '../components/AlbumPanel'
import { useAlbumsStore } from '../state/albums'
import {
  failureFor,
  isSending,
  SEND_TARGET_NAMES,
  SEND_TARGETS,
  useSendToStore,
} from '../state/sendto'
import {
  errorFor,
  filenameSafe,
  isRow,
  useTrackActionsStore,
} from '../state/trackActions'
import { CoverPicker } from '../components/CoverPicker'
import { coverChoices, coverView } from '../state/covers'
import { useArtStore } from '../state/art'

export function Library() {
  const tracks = useLibraryStore((state) => state.tracks)
  const warnings = useLibraryStore((state) => state.warnings)
  const error = useLibraryStore((state) => state.error)
  const load = useLibraryStore((state) => state.load)
  const startListening = useLibraryStore((state) => state.startListening)

  const config = useConfigStore((state) => state.config)
  const projects = useProjectsStore((state) => state.projects)
  const projectError = useProjectsStore((state) => state.error)
  const projectWarnings = useProjectsStore((state) => state.warnings)
  const loadProjects = useProjectsStore((state) => state.load)
  const selectProject = useProjectsStore((state) => state.select)
  const albumsLoad = useAlbumsStore((state) => state.load)

  const loadArt = useArtStore((state) => state.load)

  useEffect(() => {
    void load()
  }, [load])

  useEffect(() => {
    void startListening()
  }, [startListening])

  useEffect(() => {
    void loadArt()
  }, [loadArt])

  useEffect(() => {
    void loadProjects()
  }, [loadProjects])

  const selected = effectiveProjectSlug(config, projects)
  const rows = projects.map(projectRow)

  useEffect(() => {
    void albumsLoad()
  }, [albumsLoad, selected])

  return (
    <>
      <h1 className="view-title">Library</h1>
      <p className="view-subtitle">
        Everything you have made, with the recipe that made it.
      </p>

      {/* Creating, naming and deleting projects lives on Setup. This is the
          swap between the ones that exist -- the same rule the studios' model
          menus follow. */}
      <section className="panel quick-swap-panel">
        <QuickSwap
          label="Project"
          value={selected}
          options={rows.map((row) => ({ id: row.slug, name: row.name }))}
          onChange={(slug) => void selectProject(slug)}
          note={projectError ?? projectWarnings}
          emptyLabel="No projects yet"
        />
      </section>

      {/* Albums sit with the project selector, not below the track list: both
          answer "what am I working on", and at the foot of a long library the
          panel was off the bottom of the screen. */}
      <AlbumPanel />

      {error !== null ? (
        <p className="library-error">
          {error}
          <button
            type="button"
            className="library-retry"
            onClick={() => void load()}
          >
            Retry
          </button>
        </p>
      ) : null}

      {warnings !== null ? <p className="library-warning">{warnings}</p> : null}

      {tracks.length === 0 ? (
        <p className="library-empty">{EMPTY_LIBRARY}</p>
      ) : (
        <ul className="track-list">
          {tracks.map((row) => (
            <TrackCard key={row.id} row={row} />
          ))}
        </ul>
      )}

      <Player />
    </>
  )
}

function TrackCard({ row }: { row: TrackRow }) {
  const art = useArtStore((state) => state.art)
  const play = usePlayerStore((state) => state.play)
  // Subscribe to the label, not the player state: this re-renders a row only
  // when *its own* tag changes, not on every `timeupdate` the transport fires
  // several times a second across the whole list.
  const playingTag = usePlayerStore((state) => nowPlayingLabel(state, row.id))
  const send = useSendToStore((state) => state.send)
  const sending = useSendToStore((state) => state.sending)
  const sendFailure = useSendToStore((state) => state.failure)

  const reloadLibrary = useLibraryStore((state) => state.load)
  const actions = useTrackActionsStore()

  const sendError = failureFor(sendFailure, row.id)
  const actionError = errorFor(actions.error, row.id)
  const exportWarning = errorFor(actions.exportWarning, row.id)
  const busy = isSending(sending, row.id) || isRow(actions.busy, row.id)
  const confirming = isRow(actions.confirming, row.id)
  const renaming = isRow(actions.renaming, row.id)

  return (
    <li className={`panel track-row ${playingTag !== null ? 'track-row-playing' : ''}`}>
      <div className="track-head">
        {/* Play leads the row. The transport shows a title and nothing else, so
            the button that loaded it has to sit with the title rather than at
            the far end of a row of unrelated actions. */}
        <button
          type="button"
          className="track-play"
          onClick={() => void play(row.id, row.name)}
          aria-label={`Play ${row.name}`}
        >
          ▶
        </button>
        <span className="track-name">{row.name}</span>
        {/* Which of eight takes named "Midnight" the transport is holding. */}
        {playingTag !== null ? <span className="track-playing-tag">{playingTag}</span> : null}
        <div className="track-head-actions">
          <span className="track-send-label">Send to</span>
          {SEND_TARGETS.map((target) => (
            <button
              key={target}
              type="button"
              className="track-send"
              disabled={busy}
              onClick={() => void send(row.id, target, filenameSafe(row.name) || row.id)}
            >
              {SEND_TARGET_NAMES[target]}
            </button>
          ))}
          <span className="track-duration">{row.duration}</span>
        </div>
      </div>

      <dl className="track-recipe">
        <div className="track-fact">
          <dt>Model</dt>
          <dd>{row.model}</dd>
        </div>
        <div className="track-fact">
          <dt>Licence</dt>
          <dd>{row.license}</dd>
        </div>
        <div className="track-fact">
          <dt>Created</dt>
          <dd>{row.created}</dd>
        </div>
        <div className="track-fact">
          <dt>Seed</dt>
          <dd>{row.seed}</dd>
        </div>
        {row.loras !== '' ? (
          <div className="track-fact">
            <dt>LoRAs</dt>
            <dd>{row.loras}</dd>
          </div>
        ) : null}
        {row.promptId !== null ? (
          <div className="track-fact">
            <dt>Run</dt>
            <dd>{row.promptId}</dd>
          </div>
        ) : null}
      </dl>

      <div className="track-cover">
        <span className="track-cover-label">Cover</span>
        <CoverPicker
          view={coverView(row.cover, art)}
          choices={coverChoices(art)}
          disabled={busy}
          onChange={(cover) => void actions.setCover(row.id, cover)}
        />
      </div>

      <TrackDetails trackId={row.id} />

      <p className="track-file">{row.file}</p>

      {renaming ? (
        <RenameRow row={row} onDone={() => void reloadLibrary()} />
      ) : confirming ? (
        <ConfirmDeleteRow row={row} onDone={() => void reloadLibrary()} />
      ) : (
        <div className="track-actions">
          <button
            type="button"
            className="track-action"
            disabled={busy}
            onClick={() => actions.startRename(row.id)}
          >
            Rename
          </button>
          <button
            type="button"
            className="track-action"
            disabled={busy}
            onClick={() => {
              const ext = row.file.split('.').pop() ?? 'flac'
              // Sanitise the title before the dialog (T-409 trap 4); the id is
              // always filename-safe, so it is the fallback for an all-illegal
              // title.
              const stem = filenameSafe(row.name) || row.id
              void actions.runExport(row.id, `${stem}.${ext}`)
            }}
          >
            Export
          </button>
          <button
            type="button"
            className="track-action"
            disabled={busy}
            onClick={() => void actions.reveal(row.id)}
          >
            Reveal
          </button>
          <button
            type="button"
            className="track-action"
            disabled={busy}
            onClick={() => actions.askDelete(row.id)}
          >
            Delete
          </button>
        </div>
      )}

      {actionError !== null ? <p className="track-action-error">{actionError}</p> : null}
      {/* A warning, not an error: the file was written, just not with
          everything in it. */}
      {exportWarning !== null ? (
        <p className="track-action-warning">{exportWarning}</p>
      ) : null}
      {sendError !== null ? <p className="track-send-error">{sendError}</p> : null}
    </li>
  )
}

/**
 * The full recipe behind a track, revealed on demand (T-406): every input, the
 * resolved slots ComfyUI received, the lyric ref, and the server that ran it.
 * Open/closed is local state -- a read-only disclosure needs no cross-row
 * exclusivity, unlike the delete/rename confirms the store holds.
 */
function TrackDetails({ trackId }: { trackId: string }) {
  const track = useLibraryStore((state) => state.byId[trackId])
  const reuse = useGenerateStore((state) => state.reuse)
  const [open, setOpen] = useState(false)

  if (track === undefined) return null
  const sections = provenanceView(track.provenance)

  return (
    <div className="track-details">
      <button
        type="button"
        className="track-details-toggle"
        aria-expanded={open}
        onClick={() => setOpen((was) => !was)}
      >
        {open ? 'Hide details' : 'Details'}
      </button>

      {open ? (
        <div className="track-details-body">
          {sections.map((section) => (
            <dl className="track-details-section" key={section.title}>
              <dt className="track-details-title">{section.title}</dt>
              {section.facts.map((fact) => (
                <div className="track-details-fact" key={`${section.title}:${fact.label}`}>
                  <span className="track-details-label">{fact.label}</span>
                  <span className="track-details-value">{fact.value}</span>
                </div>
              ))}
            </dl>
          ))}

          <button
            type="button"
            className="track-reuse"
            onClick={() => void reuse(track.provenance.spec)}
          >
            Re-use these settings
          </button>
        </div>
      ) : null}
    </div>
  )
}

function RenameRow({
  row,
  onDone,
}: {
  row: TrackRow
  onDone: () => void
}) {
  const [value, setValue] = useState(row.name)
  const submitRename = useTrackActionsStore((state) => state.submitRename)
  const cancelRename = useTrackActionsStore((state) => state.cancelRename)

  return (
    <form
      className="track-action-rename"
      onSubmit={(event) => {
        event.preventDefault()
        void submitRename(row.id, value).then((ok) => {
          if (ok) onDone()
        })
      }}
    >
      <input
        type="text"
        value={value}
        onChange={(event) => setValue(event.target.value)}
      />
      <button type="submit" className="track-action">
        Save
      </button>
      <button
        type="button"
        className="track-action"
        onClick={() => cancelRename()}
      >
        Cancel
      </button>
    </form>
  )
}

function ConfirmDeleteRow({
  row,
  onDone,
}: {
  row: TrackRow
  onDone: () => void
}) {
  const confirmDelete = useTrackActionsStore((state) => state.confirmDelete)
  const cancelDelete = useTrackActionsStore((state) => state.cancelDelete)

  return (
    <div className="track-action-confirm">
      <span>Move to Trash?</span>
      <button
        type="button"
        className="track-action"
        onClick={() => {
          void confirmDelete(row.id).then((ok) => {
            if (ok) onDone()
          })
        }}
      >
        Trash it
      </button>
      <button
        type="button"
        className="track-action"
        onClick={() => cancelDelete()}
      >
        Cancel
      </button>
    </div>
  )
}
