# PROJECT.md — latentCreate (living document)

> Load this file at the start of every session (Claude Code, Opencode, any agent). Update it at the end of every session. **Session-start rule: verify this file and ARCHITECTURE.md agree with `git log` since the last session entry; fix drift before new work.**

## Snapshot
- **Project:** latentCreate — open-source, desktop-only (Tauri 2) AI music creation front-end. Orchestrates user-provided ComfyUI (over its own HTTP API since T-519, 2026-11-11; comfy-mcp is retired) for audio/image generation and a user-provided LLM for lyrics. **Ships no models.** Complements the closed-source siblings `../latent-mixing` and `../latent-mastering` (send-to targets) and the in-development latentPlayer.
- **Repo:** public, Apache-2.0, `github.com/rickmcelvana/latentCreate`. CI green on ubuntu/windows/macos.
- **Phase:** **0-3 complete**, tagged `phase0-done` (2026-08-23), `phase1-done` (2026-08-25), `phase2-done` (2026-08-26); Phase 3 closed 2026-08-30 (T-301 ... T-317, all five milestone lines discharged -- the pipeline generates audio live on both profiles, ingests a finished track with a provenance sidecar checked field-for-field against the executed graph, batches by seed, imports a user's own workflow, and fails cleanly on a mid-job crash). **Phase 4 (Library & Player) is COMPLETE -- closed 2026-09-02** -- [tasks/phase-4.md](tasks/phase-4.md). Every task landed and passed its own producer click-through: T-401 (projects first-class), T-402 (playback + AnalyserNode visualizer), T-403 (album lists), T-404 (Send-to link-out), T-405 (track actions: delete-to-trash / rename / export / reveal), T-407 (shared scrollbar CSS), T-408 (delete for every kind of created content), T-409 (the song title carried to the track and the exported file), T-406 (provenance inspector + "re-use these settings"). The milestone check (generate -> play with visualizer -> album list -> send-to) was met by 2026-09-01; the last three tasks were owner-decision additions. **Not git-tagged** (Phase 3 set the recent precedent of a docs-only close). **Phase 5 (model catalog, cover art, polish, packaging -- T-501...) is OPEN, 2026-09-02** -- [tasks/phase-5.md](tasks/phase-5.md). Its **phase-start check is done** (the image/catalog comfy surface re-verified live: [docs/MCP-SURFACE.md §32](docs/MCP-SURFACE.md)) and the task map is laid out. **Landed so far: T-501/T-502/T-503 polish; the catalog arc (T-504/T-505 built a gallery browser + adopt, then the 2026-09-05 pivot made the catalog a curated installable list and T-512 REMOVED the gallery browse/adopt -- see decisions log); T-506 cover art; T-507 first-run/empty-state polish; T-511 five curated image profiles; T-513 two more audio profiles (ACE Base/SFT).** The T-505d "Bring in"/adopt UI described in older log entries no longer exists. **Adopting a gallery model into a working profile now works end to end** -- verified 2026-09-03 by adopting Flux.2 Klein 9B from the catalog and reading the emitted profile field by field. **T-506 (cover art) is COMPLETE 2026-09-03, all five lanes landed and both click-throughs passed**, and was split into five lanes, scoped 2026-09-03 by running the adopted Klein profile end to end **outside the app** -- the same sequence `build_and_submit` performs, then `GET /history` to read what executed (docs/MCP-SURFACE.md 35). It found the Rust generation half already works unchanged for an image profile (the lossless swap no-ops, the LoRA splice is skipped, and the prompt/negative/seed/steps writes all reach the engine), that what is missing is everything **after** the output (ingest filters on `AUDIO_EXTS` and drops a PNG **silently**, so an image job today reports Done and saves nothing), and that every size-shaped slot on Klein is inert -- the effective address is a `PrimitiveInt`, proved by writing 1536 to the obvious ones and 768 to the primitives and measuring the PNG at 768x768. Lanes: **a** the artwork record + storage and **b** `generate_image` + art ingest (both **landed 2026-09-03**, so a cover art job now files an `art/<id>.png` with a provenance sidecar), **c** the art stores (**c-a, c-b and c-c all landed 2026-09-03** -- the config field and the two read commands, the panel factory and the art submit store, and the artwork listing store), **d** the CoverArt view (**landed 2026-09-03; click-through passed, all 11 steps**), **e** attach-to-track/album + `delete_art`, **split into e-a (the backend, landed 2026-09-03), e-b (the cover stores, landed 2026-09-03) and e-c (the views, landed 2026-09-03, click-through passed) -- all complete**. **Cover art works end to end as of 2026-09-03**: pick an image model, generate, and a finished PNG files itself into `art/` with a provenance sidecar and appears in the gallery with no reload. The phase's centrepiece is a **model catalog** on Setup -- an owner-flagged plan gap: it was in the original plan, survived only as a mis-stated half-line in ARCHITECTURE §10, and was never built. Verified 2026-09-02: comfy-mcp has **no model-hub search**, so the catalog surfaces the built-in **template gallery** (`search_templates`) as browse-and-install for **both audio and image** models, adopting each through the existing T-313 import-to-profile path; **local-only for v1** (the paid `list_partner_models` cloud tier is backlog). Three Phase-4 polish items the producer flagged are pulled in: the lyrics doc-picker floats without a card (T-501), the Library player sits off-screen at the page foot (T-502), and the visualizer blurs in full screen because a fixed 640x120 canvas is upscaled to `width:100%` (T-503). Counts (2026-09-06, live gate): **create-core 206, library 143, mcp-bridge 98, llm-bridge 35, src-tauri (`app`) 130, frontend 552**; `npm run gate` green, tree clean. **Nine curated profiles ship** in `profiles/` (audio: ace-step-1.5-turbo/-xl-base/-xl-sft, minimax-music-3; image: flux-1-schnell-fp8, chroma-1-hd, sdxl-base-1.0, sd3.5-large-fp8, qwen-image). **T-514 (the 2026-09-06 Setup/studio design pass) landed** -- Setup now owns choosing, installing and explaining models (one shared scrolling `.picker-list` for music models, image models and projects, with Install in the row), and Audio/Cover Art/Lyrics/Library carry a name-only `QuickSwap` dropdown over what is installed; Library's Play button leads the row and the loaded track is tagged. **T-516** followed: an exported track now carries title, artist, album, track number, year, a model/licence comment and its cover, written onto the copy only. **Every outstanding producer click-through PASSED 2026-09-06 -- T-512, T-514 and T-516 -- so nothing in this repo is now waiting on the owner.** Per-task delta history is in the session log below, not here.
- **Next up (updated 2026-11-28) -- read this first if you are the next session.** **All feature work in
  Phase 5 is done and every click-through has passed; the tree is clean and `npm run gate` is green.**
  What is left is the **release arc**, and it is the whole of the next phase of work. **The `v0.1.0`
  tag has already been pushed and every artifact it produced is DEFECTIVE** -- see T-517 below.
  - **T-517 -- the packaged app could not display an image. ✅ LANDED 2026-09-07, click-through
    passed.** The CSP declared `media-src` and never gained an `img-src`, so every cover was blocked
    in a packaged build and read "Image file not found"; a dev run applies no CSP at all, which is
    why nothing caught it. Fixed, mutation-checked, and the rule written into ARCHITECTURE section
    11. **The owner confirmed the art renders in a rebuilt `target/release/app.exe` on 2026-09-07**
    -- the first time anything in this project has been click-through-verified in a *packaged*
    build rather than a dev run, which is the only way this class of defect is visible at all.
    **`v0.1.0` was withdrawn and re-cut** (owner decision 2026-09-07): the tag was deleted from
    origin, the draft release and its nine undownloaded assets were deleted by the owner, and the
    tag was re-pushed at the fix.
  - **T-508 -- installer builds. ✅ LANDED 2026-09-06** ([brief](tasks/t-508-brief.md)). A
    `.github/workflows/release.yml` builds Windows NSIS `.exe`, macOS `.dmg` (Apple Silicon + Intel)
    and Linux AppImage via `tauri-action`, on a `v*` tag push or manual run, and attaches them to a
    **draft** GitHub release. **Unsigned** (owner decision): no code signing, no MSIX -- SmartScreen
    and Gatekeeper will warn. `tauri.conf.json` gained `bundle.macOS.signingIdentity: "-"` (ad-hoc
    signing, so an Apple Silicon build is not reported "damaged"). The milestone's in-app half was
    already discharged; the build half is now in place and awaits the owner's one `v*` tag push to
    produce the four installers.
  - **T-509 -- THIRD-PARTY-LICENSES. ✅ LANDED 2026-11-21.** `scripts/third-party-licenses.mjs`
    (no dependencies) walks the *normal* dependency graph of the `app` crate across every target
    platform (531 crates) and the app's production npm packages (8), prints each identical licence
    text once with the packages that carry it, and adds the nine curated model licences as
    "installable on request, not bundled". `npm run licenses` writes it; `npm run licenses:check`
    is the first step of `npm run gate` and a step in CI's frontend job, so a dependency change
    cannot land without it. The file and `NOTICE` are bundled into the installer. **Owner note:**
    four MPL-2.0 crates arrive transitively through Tauri itself (`cssparser`, `selectors`,
    `dtoa-short` via `tauri-utils`; `option-ext` via `dirs`) -- used unmodified, file-level
    copyleft, recorded in the file's header. 47 crates publish no licence file; they are covered
    by the standard text of the licence they name.
  - **T-510 -- public-repo readiness. ✅ LANDED 2026-11-21.** `CONTRIBUTING.md`, a bug-report form
    (version, install kind, ComfyUI version/kind/location, GPU, model, `session.log`), a feature
    form, a PR template carrying the three product rules, and a README "Try it" section for a
    tester who downloads an installer.
  - **T-515 -- reaching a ComfyUI that is not on this machine.** A **v1 blocker** the owner has raised
    repeatedly, named 2026-09-06. Its own session, because the live surface check reshapes screens
    rather than adding a field: `ComfyMode`/`ComfyConfig.url`/`comfy_cloud_api_key` all exist in the
    schema and **nothing reads them**, comfy-mcp's `comfy_target` is a different product from Comfy
    Cloud, and `download_model` **refuses with a remote target configured** -- so curated install is
    local-only and the Models step will have to say so. Full scope in tasks/phase-5.md.

  - **T-519 -- ComfyUI over its own HTTP API. ✅ LANDED 2026-11-11; owner click-through PASSED on
    all counts 2026-11-21** (fresh PC with only ComfyUI: found, model Install, generate, Export (API)
    import, installer carries `profiles/`). The app could not reach ComfyUI off the developer's PC (comfy-mcp needs an
    undeclared comfy-cli), and its model installs landed where ComfyUI never looks (comfy-cli's own
    workspace). Owner decision: drop comfy-mcp, talk to ComfyUI directly, import Export (API) files.
    All seven lanes landed and were driven live in the real app (session log 2026-11-11, second
    entry). **Click-through for the owner:** on a second PC with only ComfyUI installed, open Setup
    and check it is found; Install a model and see it turn Installed; generate; import a
    Workflow > Export (API) file. Also check an **installer** build bundles `profiles/` (the third
    bug: CI installers shipped none). Absorbs most of **T-515**.
  - **T-518 -- Lyrics fills the pane (landed 2026-09-09, awaiting click-through).** Back-filled
    2026-11-11: the commit landed without a session-log entry.

  **Order (2026-11-21):** **the `v0.1.0` draft must NOT be published** -- it was cut 2026-09-07,
  before T-519, so it still drives ComfyUI through comfy-mcp, the path that cannot reach ComfyUI off
  the developer's PC. The version is now **0.2.0** in every manifest. The owner reports (2026-11-21)
  that the current app installs clean on a fresh PC and finds ComfyUI, and friends began testing
  the day before; the full T-519 click-through then passed the same day. (1)-(4) are all done as of
  2026-11-21: the `v0.1.0` draft was deleted, `v0.2.0` was tagged and the release workflow built
  all nine assets into a **draft** release, and the Windows installer script, the macOS `.app` and
  the Linux `.deb` were each checked to carry all 18 `profiles/` files plus `NOTICE` and
  `THIRD-PARTY-LICENSES.md`. `v0.2.0` was **published 2026-11-21**. **v0.3.0 (2026-11-28)** carries Send to's loopback handoff to mixing/mastering and installs `latentCreate.exe` instead of `app.exe` (`mainBinaryName`, pinned by `test_installed_binary_is_named_after_the_product`). T-515 reduces to a click-through against a real second machine and does not block a
  testing release.
- **Landed in Phase 1:** T-101 (stdio transport, `ComfyError`, health), T-102 (mock transport rig), T-102b (session log + redaction), T-102c (stderr capture + free-text redaction), T-103a (templates + `local_check` tri-state), T-103b (slots + self-verifying writes), T-103c (validation verdicts + untrusted notes), T-104a (job lifecycle wrappers), T-104b (Tauri managed state + job event pump), T-104c (frontend jobs bridge + store + queue panel), T-105a (model discovery), T-105b (model download), T-106 (node registry), T-106b (`minimax-music-3` profile + `slot_overrides`), T-107a (profile loader), T-107b (profile slot addresses), T-108a/b/c (`llm-bridge` `openai_compat`: SSE framing, wire types, streaming client), T-109a/b (`ollama_native`: model listing + pull with progress), T-110a/b/c (Setup wizard ComfyUI step: typed `server_info`, `ComfyStatus` tagged union, health pill with a next step per state), T-111a-e (models step: profiles declare their model files, readiness by exact match against `search_models`, per-file install with byte-weighted progress, licence on every row), **T-112a-d (LLM step: capability-filtered picker, remote-model privacy disclosure, suggestions as data, test call)**. The comfy-mcp surface these were built against is **verified live** and recorded in [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) — that file is the authority, not the tool docs.
- **Landed in Phase 3 so far** (all 2026-08-27): the phase-start surface re-verification (docs/MCP-SURFACE.md §16), then **T-301** (no lyric model is recommended), **T-301b** (endpoint + API-key fields, so any OpenAI-compatible provider works -- verified live against QwenCloud), **T-302** (measured the cost of the conservative `reasoning_effort` rule: 11.8x billed tokens), **T-302b** (the app discovers acceptance per endpoint instead of inferring it -- 33 s became 1-2 s), **T-303** (`default_profile_id` persists; profile picker), **T-304** (`resolve_slots`: semantic inputs fanned out to slot addresses), **T-305a** (`ensure_lossless_output`), **T-305b** (`splice_loras`), **T-306a** (`to_slot_value` + `audit_slots`, and the ACE-Step seed fix), **T-306b** (the pipeline command, and the `test-support` mock feature that lets its call sequence be asserted offline). `create-core` is 126 tests, `app` 52.
- **T-306b landed 2026-08-27** ([brief](tasks/t-306b-brief.md)): `generate_audio(spec)` does `fetch_template` to a per-job working copy -> audit the resolved addresses -> `set_slots` -> the T-305 graph edits -> `validate_workflow` -> submit into the **existing** `jobs::run_workflow` pump. `app` is 52 tests. **T-307 landed 2026-08-28** ([brief](tasks/t-307-brief.md)): the raw 53-entry LoRA list becomes 12 pickable entries in 6 groups, and the list itself is finally captured as a fixture (`a5424eb`). `create-core` is 137 tests. **T-308a landed 2026-08-28** ([brief](tasks/t-308a-brief.md)): the profile's declared inputs become ordered controls with defaults, bounds and a basic/advanced split, and a typed `GenerationSpec.inputs`. Frontend is 141 tests. **T-308b's data path and panel store landed 2026-08-28** ([brief](tasks/t-308b-brief.md)) at 151 frontend tests and 54 app tests; **`<ParamPanel>` landed 2026-08-28** at 154 frontend tests and **passed its producer click-through the same day, all seven rows** -- the first Phase 3 work a person has actually looked at, including a human confirming that a seed of `18446744073709551615` is refused rather than silently rounded. **T-308c landed 2026-08-28** and **passed its click-through**, which corrected it: the three enums fill from the node registry, and a cached answer says so -- while a live one now stays quiet. mcp-bridge 92, app 58, frontend 162 tests (2026-08-28). **T-309a landed 2026-08-28** ([brief](tasks/t-309a-brief.md)): the `lora_panel` command, `state/loras.ts` and its store -- the 53-entry list reaches the picker as 12 offers in 6 groups, with the 20 training checkpoints behind a disclosure and the 21 non-adapters counted rather than vanished. Sixteen mutations, sixteen killed. create-core 138, app 65, frontend **195** tests. **T-309b landed 2026-08-28** ([brief](tasks/t-309b-brief.md)) and **passed its click-through**: the stack panel is on screen, hidden entirely for a model with no `loras` block and visible with a Retry when ComfyUI cannot be read. Frontend **206** tests. The click-through also answered the label question T-307 and MCP-SURFACE 12.2 both deferred: **the labels stay mechanical**. That removes most of T-309c's premise -- see the decisions log. **T-309d landed 2026-08-28** ([brief](tasks/t-309d-brief.md)) and **its click-through generated the project's first track**, finding one blocker on the way (below): the Audio view can now start a generation. Written because nothing could -- `generate_audio` (T-306b), `specInputs` (T-308a) and `specLoras` (T-309a) were three tested seams meeting nowhere, and the phase file had no task joining them, so T-310's queue panel would have shipped able to display jobs nothing could create. Briefing it found the defect that would have shipped with it: the pump's events had nowhere to land (decisions log). Frontend **239** tests. Briefing it live corrected a claim written into MCP-SURFACE 19.1 the day before: a `lora_name` the server does not know is rejected by `validate_workflow` as `unknown_enum_value`, so a **deleted** LoRA under a stale picker is a loud failure, and 17.6's silent no-op belongs only to the *non-adapter* case, which validates clean because it is a real member of the enum (19.3). Live enum choices are **T-308c**: the profile names a node *instance*, not a *class*, so key/scale, time signature and language have no options until `InputSpec::Enum` gains a `node` field. **The pipeline has now generated audio on both profiles** (2026-08-28, MCP-SURFACE 20): MiniMax and then ACE-Step **with two LoRAs stacked**, each queued from the app's own Generate button, tracked to `completed`, and written as playable FLAC. Reading `GET /history` on the ACE-Step run settles three standing findings at once -- **the LoRA splice is reachable live** (the first real evidence against 17.1), **the save-node retype works** (its template ships `SaveAudioMP3`, the other half of the 16.3 rule), and **the seed redirect reaches the sampler** (18.1). That run also **proved the lossless swap live** -- the template ships node 35 set to `mp3`/`V0` and the executed prompt carries `flac` -- and **settled MCP-SURFACE 18.5**: MiniMax's seed does reach the sampler, through `37/38.seed` alone. **T-309e landed 2026-08-28** ([brief](tasks/t-309e-brief.md)): `audit_slots` now resolves one level of subgraph, and the MiniMax profile drops the three addresses a live run showed were inert. The "8 settings could not be checked" warning that fired on **every MiniMax generation this project has ever run** -- listing every address the profile declares -- is gone. Both halves had to land together: an inert address is a *refusal*, not a warning, so a subgraph-aware audit alone would have stopped MiniMax generating (MCP-SURFACE 22). create-core 148, src-tauri 70; nine mutations, nine killed. **Click-through passed 2026-08-28**: MiniMax generates with no warning line, ACE-Step unaffected, both wrote files. **T-310a landed 2026-08-28** ([brief](tasks/t-310-brief.md)): `state/queue.ts` -- the queue panel's ordering, labels, elapsed time, Cancel condition and error rule, all pure -- plus a job that knows which profile produced it. Frontend 245 -> 268, src-tauri 70 -> 73, thirteen mutations all killed. Briefing it live (MCP-SURFACE 23, 24) overturned the phase file's instruction to read `job(action="error")` and then found a shipped bug: `failure_reason` read the error payload as a string, which no real failure is, so every node failure would have rendered as the bare word "error". **T-310b landed 2026-08-29** ([brief](tasks/t-310b-brief.md), the session's only Aider run): `<JobQueue>` renders `queueRows` and derives nothing -- the test count pinned at 268 is what proves it -- plus a `.job-item-failed` rule that had never once applied, because a real failure's status is `error`. **Its click-through found two defects, both in `state/` and so outside that brief's fence, and both fixed the same day.** **T-310c**: `pending` is the status word the poll actually sends for a waiting job -- `queued` is the *submit response's* word and the app's own local one -- so every job waiting behind another read "Running", four rows claiming a GPU that sat at 4 GB. Measured live rather than guessed (MCP-SURFACE 25). Same commit stopped the elapsed clock, which had a start and no end and ran past twenty minutes on a cancelled row. **T-310d**: the producer asked whether a queued job belongs above or below the running one, and the question found a defect -- live jobs were newest-first, which lists a pending queue *backwards*. The live half now reads in execution order, the finished half stays a newest-first history. Frontend 268 -> 277; eleven mutations across the two fixes, all killed, and one of them exposed a gap in the *existing* suite (the live/finished split was carried by luck). **All four parts passed producer click-through.** **T-311a and T-311b landed 2026-08-29** and **T-311b is verified live**: a two-LoRA ACE-Step run generated from the app wrote a real FLAC and a provenance sidecar that **matches the executed graph field for field**, checked against `GET /history` rather than against our own tests -- the LoRA chain reads `104 -> 111 -> 112`, which closes the oldest open question in MCP-SURFACE (17.1's unreachable splice) and meets the milestone bar, "a two-LoRA run reproduces from its sidecar alone" (MCP-SURFACE 27). `server_died` is also no longer unobserved (27.3). **T-311 is complete across all five parts** (T-311a offline half, T-311b ingestion, T-311d `prompt_id`, T-311c the data path, T-311e the view -- `d` landed before `c` because its number was already published). **The Library shows a generated track with the recipe that made it, and its click-through passed all five steps on 2026-08-29**, including a new track appearing without a reload -- the first thing ever to exercise the `track://saved` event end to end. **Counts, 2026-08-30 (session close, verified against a real run): create-core 174, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 104, frontend 313.** **The crash path is now observed too** (2026-08-29, MCP-SURFACE 28): closing ComfyUI mid-job retires the pump within seconds and leaves the library clean -- no partial track, counter unmoved -- but the row shows ~400 characters of tool diagnostics with the code doubled, which is **T-315**. The app never sees `server_died`; that code exists only in the state file after recovery, and a live crash reaches the app as `server_not_running`. **T-312 landed 2026-08-29** ([brief](tasks/t-312-brief.md)) and **passed its click-through**: a batch queued, the queue read as expected, and the recipe cards showed a **different seed per batched track** -- the only check that could work, since ACE-Step's audio differs run-to-run anyway. Frontend **299**. It was a **frontend-only** task: briefing it found the Rust half (per-job working copy, per-job `PendingTrack`, one track per output, oldest-first live queue) already there, and the phase file's stated acceptance check, the two-seed trap, closed since T-306a. Review caught four defects before the click-through, **one of them caused by the brief** -- `notesFor` inheriting the last successful submission's notes on a click that queued nothing. **T-315 landed 2026-08-29** ([brief](tasks/t-315-brief.md), architect-direct): the crash path finally says what to do about it. `transport_reason` gives the *poll-failure* path the vocabulary `failure_reason` already had for *node* failures -- the ~400 characters of tool diagnostics a producer saw after killing ComfyUI became one sentence ending in a next step, and the diagnostic moved to `session.log` rather than being deleted. Only two codes are mapped and both are verified live: `server_not_running` (the observed crash) and `prompt_not_found`. **`server_died` is deliberately absent** -- it names exactly this event and the app never sees it, so an arm for it would be dead code for the one situation it describes. The unknown-code fallback reads the payload's `message` and never `to_string()`, which is what stopped the code and the word "failed" appearing twice. src-tauri 83 -> **87**; four mutations, four killed. Review changed two things, both toward claiming less: the `prompt_not_found` copy dropped a cause this project has never observed, and the crash fixture stopped claiming to be byte-for-byte. **Click-through passed 2026-08-29, all five steps** -- a killed ComfyUI gave a row reading exactly the mapped sentence, the ~400-character diagnostic was in `session.log` under `job_status`/`ok:false`, the next run generated and wrote its FLAC, and the library stayed clean. **That also discharges T-314's "kill ComfyUI mid-job -> clean failed state + retry"**, now observed twice: once as the defect and once as the fix. **T-313 landed across seven parts 2026-08-30 and passed its click-through** ([a](tasks/t-313a-brief.md) the pipeline seam, [b](tasks/t-313b-brief.md) import, [c](tasks/t-313c-brief.md) role suggestion, [d](tasks/t-313d-brief.md) profile emission, [e](tasks/t-313e-brief.md) the store, [f](tasks/t-313f-brief.md) the view, [g](tasks/t-313g-brief.md) two fix-ups): custom workflow import, ARCHITECTURE 5b's pressure-release valve. Scoping it live **corrected 5b** -- import takes the **frontend** format, not the API format 5b named, because `list_workflow_slots` refuses an API export and slots are the whole parameter mechanism (MCP-SURFACE 29). An imported workflow is **copied**, not referenced (owner decision), so sidecars cannot go stale. Role suggestion reads the graph rather than matching names, because ACE-Step's two slots named `seed` are both **inert** and a name-matching suggester would have produced a profile that cannot run. T-313g fixed two defects found by **reading the emitted profile rather than by any click-through step**. **All five ROADMAP milestone lines are discharged**, and **T-314 closed them out live on 2026-08-30** (MCP-SURFACE 30) -- full-length runs at 185 s and 200 s, exact durations, VRAM peak 15.49 GiB of 15.93 GiB, and `vram_gb_min` left at 8 with the reason recorded. Phase 3 now runs T-301 ... T-317, with **T-316 and T-317 the only open tasks**.
- ⚠ **Three findings from Phase 3 constrain everything downstream**, all verified live and recorded in [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) §§17-18. Read them before touching the pipeline: **(1)** a LoRA splice that feeds nothing validates clean, runs and writes audio -- `validate_workflow` is a schema check, not a reachability check (§17.1). **(2)** `set_workflow_slot` reporting an address `applied` does not mean the value reaches the engine (§18.1). **(3)** ACE-Step is **not reproducible run-to-run** even with a fixed seed -- two identical runs differ in 98.1% of bytes -- so no test or check may rest on two runs matching, and provenance reproduces the *inputs*, not the waveform (§17.3). `GET /history/<prompt_id>` is the only surface that shows what actually ran (§17.2).
- **Stack (as built):** Rust 1.97 workspace (`create-core`, `comfy-bridge`, `llm-bridge`, `library`, `src-tauri`; `mcp-bridge` was removed by T-519) + Tauri 2.11; React 19.2 + TS 6 strict + Vite 8 + Zustand + vitest 5 + oxlint (vitest 3 -> 5 on 2026-11-11 to clear four dev-toolchain advisories). Node: CI runs `lts/*`; `engines` floor is vitest 5's own (`^22.12 || ^24 || >=26`). Plain CSS, one `theme.css`. `app` is an **npm workspace** — one `npm install` at the root.

## Working commands
```bash
npm install     # root + app workspace, one step
npm run dev     # desktop app (Tauri); run from the repo ROOT, not app/
npm run gate    # everything CI runs, in CI's order -- the pre-commit check
cargo test -p library -- --ignored   # the live-keychain test, excluded from CI
```

**13 `#[ignore]` tests** across the workspace are live harnesses -- they need a running Ollama,
a hosted endpoint with a stored key, the OS keychain, or gigabytes of download, so CI never runs
them. Each carries its reason in the attribute. `cargo test -p <crate> -- --ignored` runs a
crate's set; two of them (`src-tauri/src/lyrics.rs`) **spend API credits**, so read the reason
before running one.

**Where the app writes** (Tauri `app_config_dir()`, identifier `com.latentbeats.create`):

| | Windows | macOS | Linux |
|---|---|---|---|
| App data root | `%APPDATA%\com.latentbeats.create\` | `~/Library/Application Support/com.latentbeats.create/` | `~/.config/com.latentbeats.create/` |

Inside it: **`config.json`** (non-secret config -- endpoint, model, `default_profile_id`),
`session.log`, and `projects/<slug>/` holding each project's `project.json`, `lyrics/` and
later its `tracks/`. **`config.json` sits beside `projects/`, not inside it** -- the one
place people look first and it is not there. API keys are **not** in `config.json`; they are
in the OS keychain (T-004), and no Tauri command returns a secret value.

## How work happens
- WORKFLOW.md defines the Claude(architect)/Aider(executor)/human(producer) loop, adapted from latent-mastering. This repo is almost entirely plumbing/UI → default executor `ollama_chat/kimi-k2.7-code:cloud`. No DSP lane exists here (the visualizer is AnalyserNode + canvas, not custom math).
- Tasks live in `tasks/phase-N.md`; anything non-trivial gets its own `tasks/t-NNN-brief.md` with a ready-to-paste Aider launch command. One brief per run, ≤ ~400-line diffs.
- **The loop, as it actually settled in Phase 0:** architect writes the brief with full reference code → producer runs Aider with `--no-auto-commits` → producer runs `npm run gate` → architect reviews the working tree against the brief → **architect commits** `T-NNN: title` → push. Executors never commit; the architect does, on a green gate, without waiting to be asked. Architect-only work (briefs, docs, verification) follows the same rule minus the Aider step.

## Key decisions log

- **2026-11-11 -- ComfyUI is reached over its own HTTP API; comfy-mcp and comfy-cli are retired
  (owner decision, T-519).** The app could not reach ComfyUI on any machine but the developer's
  (diagnosed the same day, session log): comfy-mcp runs every tool through comfy-cli, which it does
  not declare and the app never asked for, and comfy-cli resolves its own "workspace" regardless of
  which ComfyUI is running -- so on a Comfy Desktop install `download_model` wrote model files to
  `~/Documents/comfy/ComfyUI/models` while ComfyUI read another drive. The owner had seen exactly
  that: a download that finished and a row stuck on "Not installed" through Retry, reload and
  relaunch. ComfyUI's own routes cover everything the app used (verified live:
  docs/COMFY-HTTP-SURFACE.md), so the stack becomes one HTTP client and the user installs nothing
  but ComfyUI. Three consequences, all owner-confirmed: **(1)** each curated profile ships its
  workflow **pre-converted to API format** in `profiles/workflows/`, and adding or updating a model
  is converting a template and committing a profile/workflow pair; **(2)** custom import takes
  **Workflow > Export (API)** files, because that export lands in Downloads where people can find it,
  where a saved workflow sits several folders deep in ComfyUI's user directory; **(3)** model
  install is the app's own download into the directory ComfyUI reports for that folder, so
  "installed" means "ComfyUI can see it". This reverses OQ-3 (raw HTTP was a fallback "not built
  unless MCP proves insufficient" -- it proved insufficient) and supersedes ARCHITECTURE section 1's
  reasons for MCP. **T-515** (remote ComfyUI) collapses to an address field on the same client, plus
  "Install needs a ComfyUI on this machine" on the Models step.

- **2026-09-05 -- the audio catalog gets the ACE variants people actually use; Stable Audio is
  deferred, not skipped.** T-511 curated five image models but left audio at the two that shipped --
  ACE **Turbo** (chosen for being small/fast to test) and MiniMax -- which the owner flagged as too
  thin. **T-513** adds **ACE-Step 1.5 XL Base and SFT** (Apache-2.0, the non-distilled variants most
  users run), each a clone of the Turbo profile with a swapped unet (`acestep_v1.5_xl_base_bf16` /
  `_sft_bf16`, both 9,974,719,930 bytes, ungated) and a 50-step default; they share Turbo's encoders,
  VAE, lyrics contract, prompt guide and LoRA ecosystem. **Stable Audio was tried and deferred** after
  two verified dead-ends: **(1)** the **SA 3.0** gallery template is an LLM-prompt-expansion subgraph
  comfy-cli flags with a `suspect_slots` pairing warning -- `set_workflow_slot` cannot drive it
  reliably; **(2)** **SA Open 1.0**'s checkpoint is clean and ungated (`stable-audio-open-1.0.safetensors`,
  4,853,889,016 bytes, Stability Community licence) but its `t5-base.safetensors` encoder has **no
  ungated ComfyUI-ready source** (only `google-t5/t5-base/model.safetensors` -- wrong format/filename,
  unverified against ComfyUI's `stable_audio` CLIP loader). Rather than ship a guess, both are backlog:
  revisit when a slot-friendly SA template or a clean `t5-base` lands. Also considered and excluded:
  **YuE** (docs/RESEARCH.md's closest-to-Suno model) is not a gallery template (needs a hand-authored
  workflow) and is 24 GB+; **MusicGen** is CC-BY-NC (non-commercial, docs/MODELS.md).
- **2026-09-05 -- the model catalog becomes a curated *installable* list; the full-gallery browse is
  removed.** Opening this as T-507 wound down, the owner flagged that the catalog's whole reason for
  existing is to **install models into ComfyUI from the app**, and the image side cannot: the app
  ships **two audio profiles and zero image profiles** (`profiles/` -- ACE-Step, MiniMax), so every
  image row is browse-and-adopt-only, usable only if the user already installed the model in ComfyUI
  by other means. Re-verified live 2026-09-05 (MCP-SURFACE §36, contradicting nothing in §32-33 and
  confirming it as of a new date): `download_model` is **URL-only** ("Fetches a known URL, no hub
  search"); a gallery template exposes **no model URL** (`get_template` on `flux_dev_checkpoint_example`
  returned `models: ["Flux.1","Flux"]` -- family labels -- and a `local_check` naming the missing
  *filenames* but no source); and **ComfyUI-Manager's model DB is not exposed by comfy-mcp**
  (`install_node` installs custom-node *packs*, not weights; `discover` is comfy-cli's own command
  contract). So auto-installing an arbitrary gallery model is genuinely unreachable -- a comfy-mcp
  limit, not a design choice. **Owner decision:** the catalog shows **only what the app can install**
  -- a curated set of shipped profiles (audio + a few popular image), each with a hand-verified
  `source_url`, installed one-click through the **existing Setup Models-step machinery** (which
  already renders every shipped profile with readiness + Install, `curatedFirst(view.profiles)`, no
  kind filter -- so shipped image profiles appear there for free). The full `search_templates`
  gallery browse is **removed, not hidden** -- **T-504** backend, **T-505a/b** browse UI +
  IntersectionObserver readiness, **T-505d** "Bring in" adopt -- because loading readiness for ~163
  rows nobody can install is slow and, as the owner put it, pointless. **Import-your-own-workflow
  (T-313) stays**: it is the separate bring-your-own valve for anything off the curated list, and
  **T-507b's `comfy.models` enrichment still serves it**, so that lane is not wasted. Image models to
  ship (**commercial-safe only** -- second owner decision the same day, below). New tasks **T-511**
  (curate the image profiles) and **T-512** (strip the catalog to the installable list). This
  *re-simplifies* the 2026-09-02 "catalog rides the gallery" decision below, which built the
  machinery but -- for images -- had nothing installable to point it at.
- **2026-09-05 -- the curated image set is commercial-safe only, because cover art is for music
  people may release.** The first pick (Klein 9B, Flux.1 Dev, Schnell, SDXL, SD 3.5) was made before
  checking licences; verifying Klein live showed **`flux-non-commercial-license`** on the HF card,
  and **Flux.1 Dev is non-commercial** too -- two of five unusable for commercial cover art, the
  exact use case. Rather than ship non-commercial models behind an honest label (the other option the
  owner weighed), the owner chose an **all-commercial-safe** set so nothing installable can trip a
  user releasing a track. Final five, every licence verified: **Flux.1 Schnell fp8** (Apache-2.0,
  ~12B fp8, 16 GB-friendly, 4-step), **Chroma** (Apache-2.0, 8.9B, Flux-Schnell-derived, 16 GB),
  **SDXL** (CreativeML OpenRAIL-M, light/ubiquitous), **SD 3.5** (Stability Community Licence, free
  under $1M revenue), **Qwen-Image** (Apache-2.0, 20B MMDiT -- best text rendering, a **higher-VRAM**
  option labelled honestly since it will not fit the dev machine's 16 GB). The licence is shown per
  row regardless (CONVENTIONS), and T-509's THIRD-PARTY-LICENSES must carry all five.
- **2026-09-05 -- a degraded-state cue reuses a probe already taken; it does not take its own.**
  T-507a's click-through showed the Lyrics view needed to flag a *configured-but-unreachable* model,
  not just a missing one. The tempting fix -- probe the endpoint when Lyrics mounts -- is exactly the
  section 10 rule the owner set in Setup: a view that probes on mount spawns work behind the user's
  back and, on macOS, can raise a keychain prompt. So the Lyrics view reads the **llm store's
  existing `status`** (Setup's LlmStep populates it, and the app opens on Setup, so it is there from
  launch) and decides `none`/`unreachable`/`not-offered`/`ready`/`unknown` from that. The `unknown`
  branch is the honesty: when no probe has been read, the view does **not** assert a failure and
  preserves prior behaviour, rather than pretending certainty it does not have. Same principle as
  T-302b -- do not manufacture a verified fact you have not verified -- applied to a UI cue.
- **2026-09-03 -- an image model becomes a profile through the *existing* import mechanism, not a
  bespoke one.** Scoping the adopt UI found `emit::build_profile` was audio-only: it refused any
  graph without an *audio* save node and hardcoded `kind: Music`, so adopting Flux.2 Klein 9B (a
  `SaveImage` graph) would have worked up to Save and then failed. The fork was **generalize emit**
  or **hand-author a curated image profile**. Owner chose to generalize (T-505d-b): emission now
  detects the output kind from the graph's save node. The reason is ARCHITECTURE 5b's -- there is
  **one** bring-your-own mechanism, and a second, parallel path for images would have to be kept in
  step with it forever.
- **2026-09-03 -- conditioning polarity outranks the name table for the two prompt roles.** An image
  graph's positive and negative encoders are both `CLIPTextEncode` exposing an input named `text`
  (MCP-SURFACE 34.2). Name-and-type matching rates **both** `Strong`, the import screen pre-ticks
  every `Strong` candidate, and the emitted profile would write the user's prompt into the negative
  conditioning too -- silently, since it still generates. So `roles.rs` reads the graph one hop
  forward (`audit::output_targets`) and lets the link into `positive`/`negative` decide. **One hop,
  exact names, no opinion when ambiguous**: a deeper walk would follow ACE-Step's encoder through
  `ConditioningZeroOut` and call it negative too. Provably inert for audio -- both shipped models
  zero their negative side, and `ConditioningZeroOut` exposes no `STRING` slot -- which is a
  regression test, not an assumption. This is the §18.1 lesson again: **the slot list is not enough
  to decide what a slot is.**
- **2026-09-03 -- bare rows adopt, curated rows install.** A catalog row the app ships a profile for
  already has one-click install and a hand-verified file list; adopting it would emit a *second*,
  worse profile for a model the app already describes. So "Bring in" appears only on a **ready bare**
  row. The backstop is real rather than cosmetic: `import_into`'s validation refuses an un-installed
  template by name, so the readiness gate on the button is an affordance, not the safety.
- **2026-09-02 -- the model catalog was a dropped plan item; it rides the template gallery, and
  v1 is local-only.** Opening Phase 5, the owner flagged that a searchable **model catalog** -- the
  point of the Setup page beyond LLM selection, letting a user bring in audio *and* image models
  without hand-importing a workflow -- was in the original plan but had survived only as a half-line
  in ARCHITECTURE §10 ("full `search_models` search behind an advanced expander") and **was never
  built**. That half-line was also **wrong**: the live re-verification (MCP-SURFACE §32) found
  `search_models` is a **local-readiness** call (filenames on disk), not a discovery search, and
  comfy-mcp exposes **no model-hub search at all**. The only browsable-before-install surface is the
  built-in **workflow-template gallery** (`search_templates`, ~558 rows), where each row is a
  *workflow + model* bundle -- and it is the same gallery Phases 1-3 already used for audio, so one
  surface serves both audio and image. Three decisions followed. **(1)** The catalog *is* that
  gallery, filtered `api:false` and split by `output_type`; readiness is `fetch_template`/
  `local_check`, install is `download_model`. **(2)** Adoption reuses the **T-313 import-to-profile**
  path -- a gallery template is a workflow the user did not have to find -- so no second import
  mechanism is built and provenance stays honest (copy-not-reference). **(3) Local-only for v1:** the
  paid hosted/cloud tier (`list_partner_models`/`partner_generate` -- Flux Pro, Ideogram, Seedance;
  spends account credits, downloads nothing) is deferred to the backlog, keeping the "ship no models,
  runs on the user's own ComfyUI" shape clean and introducing no raw HTTP (**OQ-3 stays NO**).
  Design in ARCHITECTURE §10a; task map in tasks/phase-5.md. Also pulled into Phase 5: three Phase-4
  polish items the producer flagged (doc-picker card, on-screen player, sharp visualizer).

- **2026-09-01 -- delete is injected, not called, so a test never fills the developer's trash.**
  T-405a needed `trash::delete`, which (verified from `trash-5.2.6/src`) moves to the real Recycle
  Bin and canonicalizes its argument first, erroring on a path that is not there. Two consequences
  shaped the design. **(1)** The trash operation is a **parameter** of `delete_track`
  (`Fn(&Path) -> Result<..>`): production passes `trash_to_os`, tests pass a fake that records the
  path and moves the file to a graveyard tempdir. Calling the real trasher in a test would fill the
  Recycle Bin on every `cargo test`, and -- more to the point -- the CONVENTIONS rule for the one
  destructive action, "assert the trash call was made, not that the file is gone", is only
  expressible with the call injected. Same shape as `now_rfc3339`: the side effect the test must not
  perform is passed in. **(2)** Because `trash::delete` errors on a missing path, `delete_track`
  guards each file with `exists()`, which also makes the delete **order** work: files first, record
  last. A crash after trashing leaves a project listing a track whose files are gone -- the "Missing
  track" state T-403 already renders -- and a retry self-heals because the guard skips the files
  already gone. The reverse order would leave orphan files and no id to retry with. This is the
  opposite of `save_track`'s "record last so a failure is an orphan sidecar", and deliberately: a
  create that lists a fileless track is a lie, a delete that does is a recoverable, designed state.

- **2026-09-01 -- three planning decisions from a progress review: Send-to now, delete for
  everything, and a title that travels.** The review read tasks/phase-4.md against the repo and
  against the producer's own app data, and found the phase file understating two gaps.
  **(1) Send-to (T-404) ships as the v1 link-out now.** Re-checked today: neither sibling repo has
  an import surface, and latent-mixing's own docs plan a *mixing -> mastering* handoff rather than
  a *create ->* one. The real pass-off is mostly work in those repos; when it lands it opens as a
  new task here, not as a change to T-404, so nothing about the milestone line waits on them.
  **(2) Delete covers every kind of created content (T-408), not only tracks.** `library` has no
  delete function of any kind -- not for projects, lyric documents, lyric versions, or albums
  (`delete_album` was never built, and T-403 did not notice). The producer's `my-first-song` holds
  **31 lyric versions in one document** and 20 tracks, which is what surfaced it. The rule the
  owner chose for a referenced version is **refuse and say why**, not delete-and-render-missing:
  19 of those 20 sidecars point at version 31, so allowing the delete would strand the provenance
  of nearly the whole library, and "Missing track" is a safety net for a mistake rather than a
  design to repeat. A second finding underneath it: **a project can hold exactly one lyric
  document**, because `lyrics_open` returns `project.lyrics.first()` and no `lyrics_create` exists
  -- a Phase 2 shortcut its own header admits to, which Phase 4 had not picked up. T-408b retires
  it. **(3) A song title is carried on `GenerationSpec` (T-409).** `Track.title` and
  `LyricDoc.title` both exist and are both always `null`: `ingest.rs` hardcodes `title: None` and
  nothing writes the lyric one, so every one of the 20 tracks is titleless. Resolving the title at
  ingest from `spec.lyrics.doc_id` was the cheaper option and is rejected on evidence -- one of the
  20 tracks has **no lyric ref at all**, so ingest has nothing to read for it, and provenance
  should record what the user chose rather than what another file said afterwards. The title is a
  **display-and-export** name: the file on disk keeps its id (`tr-0007.flac`), because ARCHITECTURE
  8's one-source-of-truth rule is exactly what a title in a filename breaks.

- **2026-09-01 — a cold start spawned `comfy-mcp` twice, and the loser's console window was the
  only trace of it.** Launching the built app opened two windows: one closed immediately, one
  persisted for the session. Root cause was a check-then-act race in `ensure_connected`
  (`src-tauri/src/comfy.rs`): the Setup view's ComfyUI and Models steps both probe on mount, so
  `comfy_status` and `models_status` hit the connect path concurrently, both saw `comfy == None`,
  both spawned a child, and the second `store` dropped the first `Arc` — whose rmcp
  `TokioChildProcess` then killed the loser (the closing window). The fix serialises
  check-connect-store under a `tokio::sync::Mutex<()>` on `ComfyState` (`connect`), re-checking
  `connected()` after acquiring so the second caller reuses the winner; `connect_comfy` shares the
  lock and now routes through `store()` instead of writing the slot directly. Related fix, the
  reason any window was visible at all: the child is spawned with `CREATE_NO_WINDOW` on Windows,
  since a stdio server the user never talks to has no business flashing a console per spawn. Same
  seam as the T-306b/T-308c lesson — *a guard in one layer does not bind the layer above it* —
  but here the two racing callers were the same function, and a read-then-write gap across one
  `.await` was enough to break it.
- **2026-08-31 — albums are name-addressed, and names are unique within a project.** T-403's
  brief does not add an album id to the schema, and that is deliberate. An album id would exist
  only to address an in-record list; the thing ids exist for here — a filesystem-safe handle — is
  exactly what albums do not need, because albums never map to a path. (Track and lyric ids are
  minted because they become *filenames*; albums stay inside `project.json`.) Uniqueness is
  enforced at create and rename instead: a duplicate name is refused with a "choose another name"
  error, so "open this album" is never ambiguous. Related T-403 decisions, also in the brief:
  reorder is a full-order replace validated as a permutation (a stale frontend can never silently
  wipe an album), and `add_track` refuses an id the project does not own (adding is the one moment
  a dangling id can be prevented; deletion is the only legitimate source of one, and the frontend
  renders those as "Missing track" rather than dropping them).
- **2026-08-30 — the project selection is a config field, not a command; and T-401 ships in two
  briefs.** `phase-4.md` named a `projects_select(slug)` command; the brief does not build it. The
  selection persists through the existing `save_config` path exactly like `default_profile_id`
  (T-303) — the config store is the single writer of config, and a second writer is the repo's
  most-repeated defect. `projectctx` gains `selected_project(root)`, which reads the config itself
  so every caller shares one seam: `default_project_slug` when that project still exists, else the
  first project, else `My First Song`. A configured slug that is deleted (or a garbage slug in a
  hand-edited config) degrades to the same first-project fallback rather than erroring. All four
  call sites (`generate` at submit, `lyricdoc` open/save, `tracks` list) resolve through it;
  ingest already follows via `PendingTrack.project_slug` captured at submit, so a track lands in
  the project that was selected when Generate was clicked. The task is split into **T-401a**
  (backend seam: [brief](tasks/t-401a-brief.md)) and **T-401b** (frontend picker:
  [brief](tasks/t-401b-brief.md)) to stay under the ~400-line rule.
- **2026-08-30 -- `vram_gb_min` stays at 8, and the measurement that would change it must *starve* the card.** T-314 measured a 200 s ACE-Step run at 1 Hz: peak **15.49 GiB used of 15.93 GiB**, the card at 97% full. That number is **not** the floor and was deliberately not written into the profile. The brief carried two honesty limits, both making the figure a conservative *lower bound*; a third, read off ComfyUI's own startup banner (`DynamicVRAM`, `NORMAL_VRAM`, async weight offloading, `9510MB Staged`), **breaks their direction**: ComfyUI expands to fill whatever VRAM is free and offloads when it is not, so an unconstrained run measures **the card, not the model**. On a 12 GiB card the same run would likely peak near 12. Setting the field from this evidence would be precisely the "changing on argument rather than measurement" the brief forbids. Two supporting facts found while looking: `vram_gb_min` **gates nothing** (it renders as the string `Profile states N GB VRAM` and no code compares it to `vram_bytes`), and the declared numbers already fail as floors -- `minimax-music-3.json` declares **16** on a 15.93 GiB card it has generated on repeatedly. The constrained bisect that settles it is **T-317**. Evidence: [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) 30.2-30.3.
- **2026-08-30 -- an unchanged resubmission is cached by ComfyUI and filed by the app as a new track** (raised by the producer during T-314, recorded as **T-316**). Clicking Generate twice with nothing changed returned `execution_cached` in **0 s** and re-served the previous output; the app ingested it as a second Library track with **byte-identical audio** and a sidecar differing only in `created_at` and `prompt_id`. **Provenance is not lying** -- it records the inputs, the inputs were identical, and either sidecar reproduces this waveform -- and **17.3 is untouched**, since nothing re-executed (under 17.3, identical bytes are the *proof* the cache path was taken, not a counterexample). The finding is a product one: **a fresh submission does not re-roll the seed**. T-312 gave each track *within a batch* its own seed; two separate clicks were never covered. The owner picks the behaviour; the recommendation is to re-roll unless the user pinned a seed, because the seed control already exists for anyone wanting determinism.
- **2026-08-30 -- OQ-3 (raw ComfyUI API fallback): CLOSED -- NO for v1 (owner confirmed).** The ROADMAP asked Phase 3 to decide this on evidence, and the phase is now closing. The evidence: `reqwest` appears in this repo **only** in `llm-bridge`, for LLM providers -- the app has never made an HTTP call to ComfyUI. Both entries in OQ-3's evidence column (`/object_info` for a dynamic combo's choices, `/history/<prompt_id>` for what the engine actually ran) were **architect verification tools**, not things the running app needed; the MCP surface carried every feature Phase 3 shipped, including graph surgery, LoRA splicing, the lossless swap and workflow import. A second `ComfyBackend` impl would therefore be built against no observed requirement. Reversing it later costs nothing: the two raw endpoints stay documented in MCP-SURFACE for whoever needs them. **Reversed 2026-11-11 (T-519, top of this log): comfy-mcp could not work off the developer's machine, and the app now talks to ComfyUI's HTTP API directly.**
- **2026-08-30 -- T-316 landed: a fresh Generate re-rolls the seed unless the user pinned it.** The owner chose option 1 of the three the brief offered. The pin is a new `seedPinned` flag on the param-panel store: typing a seed or hitting Reroll sets it, loading a profile clears it, and `specsFor` re-rolls the first spec's seed when it is false. `setSeed` (Generate's own re-roll) deliberately does **not** pin, or the duplicate would return one click later. The screen is kept truthful: after a re-roll, the panel's seed is updated to the value that actually ran. Frontend 313 -> 322 tests; the flagship guard (dropping the re-roll) fails two tests.
- **2026-08-30 -- T-317 complete: `vram_gb_min` is a comfort floor, not a "will it run" gate.** The constrained bisect (relaunch with `--reserve-vram 8/10/12/14/15`, run a 200 s ACE-Step generation at each) found **ACE-Step never fails -- it offloads and slows down**: every budget down to an effective ~1 GiB completed, with wall clock climbing 259 -> 702 s. The peak *used* figure falls as the budget tightens (9.03 -> 2.94 GiB), which is the allocator obeying the reserve, not the model needing less. `vram_gb_min` stays at 8, now measured rather than assumed. `minimax-music-3.json`'s `16` is still wrong in the other direction and untouched. Evidence: [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) 31, CSVs in `docs/measurements/`.
- **2026-08-30 — An imported workflow is *copied* into app storage, not referenced in place** (owner decision, raised while closing T-313a). Import takes a snapshot; the profile owns it thereafter. Rationale: a profile that silently changes behaviour when the user edits the source graph in ComfyUI would make **provenance sidecars lie** — the sidecar records the inputs, and reproducing a track means the graph those inputs were resolved against must still be the same graph. The cost is deliberate: editing the workflow in ComfyUI does **not** flow through to the profile, and re-importing is the way to pick up changes. This also removes the stale-path failure T-313a had to write an error for. Consequence for T-313b: the file is stored under the app dir, and the copy is the artifact of record — so validation must describe the bytes that were **stored**, not the bytes that were picked.
- **2026-08-30 — Workflow import takes the *frontend* format, not API format** (ARCHITECTURE §5b corrected, evidence [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) §29). Verified live while scoping T-313: `list_workflow_slots` **refuses** an API export (`workflow_not_frontend_format`), and slots are the whole parameter mechanism — so 5b's stated flow would have reached the mapping screen with zero mappable parameters. Frontend format is the only shape that both validates and lists slots, so this is not a trade-off. Two consequences for briefs: **gate imports on `valid`/`errors` only** — a real, working graph (this project's own executed MiniMax run) validates with three false `edge_type_mismatch` warnings, so blocking on warnings rejects graphs that work (29.3); and **a semantic role maps to a list of slots**, confirmed as the normal case rather than an ACE-Step quirk (29.5). The mapping screen needs no new bridge work: `list_workflow_slots` already reports each slot's node class and widget type, already modelled as `mcp_bridge::Slot`.
- **2026-08-23 — MCP-first Comfy integration.** App embeds an MCP *client* (rmcp, stdio to local `comfy-mcp`; HTTP to Comfy Cloud) rather than ComfyUI's raw HTTP API. Rationale: model search/download, templates, validation, and job tools come free; local/cloud is one trait, two transports (ARCHITECTURE §1, §3). Raw API fallback deliberately deferred (OQ-3). ⚠ *The local/cloud half of this was disproved the same day — see the verification entry below; MCP-first itself stands and was strengthened (slots).* **Superseded 2026-11-11 (T-519, top of this log).**
- **2026-08-23 — Model capability profiles as JSON data** (ARCHITECTURE §5). Supporting a new music model = a profile file, not code. Default model: ACE-Step 1.5 (Apache-2.0, lyrics+vocals, consumer-GPU fast). Also profiled: Stable Audio Open, MusicGen, YuE (advanced), DiffRhythm.
- **2026-08-23 — Prompt optimization is consent-gated.** Optimizer output always shown as a diff; user accepts/edits/reverts; provenance records the flag. Never silently rewrite user text (owner requirement).
- **2026-08-23 — Provenance sidecars** for every generated asset (full inputs+seed+model). JSON store, no DB.
- **2026-08-23 — Clean-room visualizer.** Sibling repos are closed-source; default is reimplementing the small viz layer against AnalyserNode rather than porting, to keep this repo unencumbered (owner may explicitly relicense pieces they own — record it here if so).
- **2026-08-23 — Delete = OS trash**, never hard delete (safety rule, also matches suite behavior).
- **2026-08-23 — License: Apache-2.0** (owner decision, closes OQ-1). Verbatim `LICENSE` + `NOTICE` in place. Rationale: patent grant, matches the ACE-Step/permissive model ecosystem, compatible with the closed-source siblings consuming outputs. Consequence for briefs: **permissive-only dependencies**; any copyleft dep needs its own decisions-log entry, and no code may be copied in from `../latent-mixing` / `../latent-mastering` without a recorded relicensing note. NOTICE holder is currently "latentCreate contributors" — swap in a legal name/entity if the owner prefers.
- **2026-08-23 (later) — Live MCP verification changed several decisions.** Full evidence: [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md). Headlines:
  - **Local and cloud comfy-mcp are different tool surfaces**, not one surface behind two transports (the earlier claim was wrong). v1 targets **local stdio only**; a cloud backend must be verified against a live cloud endpoint before it is written.
  - **Slots (`list_workflow_slots`/`set_workflow_slot`) are the parameter mechanism** — stable `node.input` addresses with current values. The app never parses graph JSON to change a parameter, and profiles shrink to *semantic input → slot address(es)*.
  - **One UI control may drive several slots.** ACE-Step 1.5 turbo has duration in two places and two independent seeds (planner + sampler). Profiles map to a list of addresses.
  - **ACE-Step 1.5 has no negative prompt.** Profile sets `negative.supported: false`.
  - **The LoRA loader is core `LoraLoaderModelOnly`**, not a custom ACE node, and the real LoRA list is ~90% training-checkpoint noise → the picker needs filtering/grouping design, not a dropdown (ARCHITECTURE §5a).
  - **The shipped template saves lossy MP3 via a deprecated node.** For an app feeding a mastering chain that is unacceptable — the pipeline swaps in `SaveAudioAdvanced` lossless (open sub-question: its `format` is a V3 dynamic combo). **Owner confirmed he already swaps this node out of every workflow by habit**, which makes automating it a correctness requirement rather than a nicety: the app should never hand a lossy file to the mastering stage.
  - **Profile authoring rule:** only against a template verified `runnable: true` on a real install, with slots read live. Never from docs or model cards.
- **2026-08-23 — LoRA support is a v1 requirement, not a later feature.** The owner's own production workflow is ACE-Step 1.5 turbo + custom-trained LoRAs, so profiles gained a `loras` block (loader node class, dirs, strength range, max stack), AudioStudio gains a LoRA stack panel, and the provenance sidecar records file+strength+order (ARCHITECTURE §5a). Consequences: LoRA-bearing runs need graph editing rather than parameter-setting alone; LoRA *training* stays out of scope (ComfyUI node packs already do it well). *(Tool names in this entry were pre-verification; the later entry below and docs/MCP-SURFACE.md carry the corrected mechanism — loader is core `LoraLoaderModelOnly`, enumeration via `nodes(action="get")`, run via `run_workflow`.)*
- **2026-08-23 — Custom workflow import** (ARCHITECTURE §5b), added alongside LoRA support. Users import an API-format workflow, map its inputs once, and it becomes a user profile. Prevents the profile abstraction from locking out people who already have working graphs — which is most serious ComfyUI users.
- **2026-08-23 — MiniMax Music 3 added to the seed profiles.** Released 2026-08-13/14, currently the strongest open-weights option (5-minute songs, vocals that read as performed). ⚠ Its license is open-weights-*with-conditions* (attribution required; separate agreement above ~$20M revenue), unlike ACE-Step's Apache-2.0 — the UI must surface per-model license terms, since users ship these tracks commercially. Does not affect this repo's own Apache-2.0 licensing (we ship no weights). ComfyUI support level **since verified**: a native, free (non-API) template `audio_minimax_music_3` exists, but its weights are not on the dev box — profile blocked, see OQ-6.
- **2026-08-23 — Branding source of truth is `latentbeats.com`**, not the sibling apps. `../website/latentbeats.com/css/style.css` carries the suite's current tokens; the owner rebranded the umbrella site **violet → blue a few days before 2026-08-23**, so any doc or repo still saying "violet" is behind the brand, not wrong-at-the-time. latentCreate's `theme.css` mirrors the site (`--bg: #0a0e1a`, `--accent: #58a6ff`, `--radius: 12px`, card shadow, 180ms transitions). This means latentCreate is **intentionally bluer/deeper than Latent Mixing and Mastering**, which still run the older GitHub-dark ground (`#0d1117`, `#30363d`); the accent is identical in all three. If the siblings are later brought onto the site palette, latentCreate needs no change. Rule for agents: change the site first, then follow it — never fork token values in an app.
- **2026-08-23 — Lyric-LLM recommendations** (closes OQ-2). From the owner's hands-on use across many local models: **Gemma 4 12B is the standout at its size** for lyric writing, and **Gemma 4 26B–31B perform well for users with the VRAM to run them**. These become the app's *suggested* models in the setup wizard's LLM step and in docs — suggestions only, never a gate: any OpenAI-compatible endpoint remains first-class (ARCHITECTURE §4). Not benchmarked in-repo; recorded as owner experience so agents don't re-litigate it. Full list with sizing: docs/MODELS.md.
- **2026-08-23 — `rmcp` verified; three findings reshape every future tool wrapper.** Full evidence: [docs/MCP-SURFACE.md §8](docs/MCP-SURFACE.md). Pinned **rmcp 3.1.4 with `default-features = false`** (client + child-process transport only; the default set pulls rmcp's entire *server* half). Consequences that outlive T-101:
  - **comfy-mcp returns JSON inside a text block.** `structured_content` is always `None` and not one of its 39 tools publishes an `output_schema`. Every wrapper in T-103–T-106 is a **two-stage decode** — extract text, then `serde_json::from_str` into our own type. There is nothing to derive types from, so each one is hand-written against a payload observed live.
  - ⚠ **A failing tool call returns `Ok`, not `Err`** — bad arguments, missing files, *and unknown tool names* all arrive as `Ok(is_error: true)`. A wrapper matching only `Result::Err` reports every ComfyUI failure as success. This is the shape of bug that ships.
  - **`TokioChildProcess` already kills the child on drop**, so ARCHITECTURE §3's "child killed on drop" needs no code of ours — and hand-rolling it would fight the transport.
  - Smaller: `CallToolRequestParams` is `#[non_exhaustive]` (struct literals do not compile); `call_tool` has **no default timeout**; a missing binary is `io::ErrorKind::NotFound` (T-110's detection signal); rmcp raises the workspace MSRV to **1.88**; everything it pulls in is permissively licensed.
  - **The `ComfyBackend` trait is deferred from T-101 to T-104.** Async fns in traits are not object-safe, so dyn-vs-enum dispatch should be decided when a backend first enters Tauri managed state — not guessed now around a single impl.
- **2026-08-23 — Send-to sequencing** (closes OQ-4 for this repo): the real handoff mechanism is being built on the mixing/mastering side **before** latentCreate reaches Phase 4. latentCreate therefore builds only the v1 link-out + reveal-file behavior and adopts whatever protocol those repos define when it exists — this repo does not design the handshake. Re-check the mixing/mastering repos' state at the start of Phase 4.
- **2026-08-24 — `ComfyBackend` trait re-deferred (from T-104 to "until cloud is verified").** The T-104 planning session confirmed holding `LocalComfy` concretely in Tauri managed state rather than introducing the trait now. Three reasons, concrete rather than speculative: (1) still a single impl; (2) the ARCHITECTURE §3 sketch has drifted from the landed methods (`search_templates(query, limit) -> TemplateSearch`, batch `set_slots`, `list_slots -> SlotList`, missing `get_template`/`notes`); (3) MCP-SURFACE §1 proves local/cloud are different surfaces, so the eventual seam is more likely `enum Backend { Local, Cloud }` than a 17-method trait — shaped when cloud is actually verified, not guessed. ARCHITECTURE §3 now marks the trait a sketch and records this.
- **2026-08-24 — The profile/template check is split across the crates that already own each half.** `ModelProfile::slot_addresses()` (create-core, pure) collects every address a profile names; `SlotList::missing` (mcp-bridge, landed T-103b) does the comparison against a fetched template; they meet in `src-tauri`. Rejected: putting the comparison in `library` (it would need a `mcp-bridge` dependency, against ARCHITECTURE §2's role for the on-disk store) and adding a second comparison function to `create-core` (two answers to one question). Consequence: nothing in the check needs a live ComfyUI to test, and the wiring is one call at the T-110 seam.
- **2026-08-24 — Streamed LLM text is typed, not concatenated.** `ChatDelta` is an enum (`Content` / `Reasoning` / `Refusal` / `Finished` / `Usage`) and **only `Content` may reach the user's document**. Forced by a live capture: `gemma4:12b-it-qat`, the model recommended for lyrics, answered a one-word prompt with 163 characters of `delta.reasoning` and 5 of `delta.content`. Two spellings exist (`reasoning`, Ollama/OpenRouter/current vLLM; `reasoning_content`, DeepSeek/older vLLM) and both are read, because clients that know one have shipped the bug of dropping the other. Full evidence: [docs/LLM-SURFACE.md](docs/LLM-SURFACE.md).
- **2026-08-24 — `LlmProvider` deferred to T-109**, the same rule already applied twice to `ComfyBackend`: a trait with one implementation is a guess about where the seam goes. T-108 ships `OpenAiCompat` concretely; T-109's `ollama_native` is what will show which methods actually differ.
- **2026-08-24 — TLS is `rustls` with the OS trust store**, via reqwest 0.13's `rustls` feature (which pulls `rustls-native-certs`). No OpenSSL enters the tree, so Linux CI needs no `libssl-dev`. Every added crate is permissive (MIT/Apache-2.0/ISC/BSD-3-Clause), verified with `cargo metadata` rather than assumed — LLM-SURFACE 7. Note reqwest 0.13 **renamed these features**: the 0.12 names `rustls-tls` and `rustls-tls-native-roots` do not exist and fail to resolve.

- **2026-08-24 — TLS provider: rustls with aws-lc-rs, accepting a C build step.** reqwest 0.13's `rustls` feature pulls `aws-lc-rs` (built via cmake) and `rustls-platform-verifier`, adding ~400 lines to Cargo.lock and a native compile to every clean build. The alternative, `rustls-no-provider` + `ring`, avoids the C toolchain but requires the process to call `CryptoProvider::install_default()` before any TLS — forget it and **every** request fails at runtime. A slower build beats a runtime footgun in a desktop app whose TLS path is exercised only when the user configures a cloud endpoint. CI already installs `build-essential` and the runners ship cmake. Revisit if CI build times become painful.

- **2026-08-24 — `LlmProvider` is not written, and T-109 is why.** The trait was deferred at T-108 for lack of a second implementation; T-109 supplied one and it turned out not to be an implementation of the same thing. **`ollama_native` does not chat** — Ollama's `/v1/chat/completions` already goes through `openai_compat`, so the native API is an *enrichment layer* (which models can chat, which think, which are remote), not a peer provider. Forcing it into the trait would mean a `stream_chat` returning an error, the shape of a wrong abstraction. `anthropic` will settle the question, because it genuinely chats with a different wire format. ARCHITECTURE 4 records it.
- **2026-08-24 — Remote models are a privacy disclosure, not a performance note.** Ollama lists cloud models beside local ones with a `remote_host` field; generating with one sends the user's unreleased lyrics to another party. This app's premise is local-first generation, so the UI must show that distinction wherever a model is chosen — the same rule already applied to per-model licence terms (CONVENTIONS).
- **2026-08-24 — The backend classifies service states; the frontend renders them.** `ComfyStatus` is a serde-tagged union (`not_installed` / `unreachable` / `server_down` / `ready`) and `comfy_status` **never returns `Err` for a service problem** — only for this app failing to open its own session log. Rationale: CONVENTIONS requires degraded services to become a status pill with a next step, which is only possible if the states are enumerable. A frontend deciding what to show by parsing error strings is the alternative, and it breaks the first time a message is reworded.
- **2026-08-24 — `[port_in_use]` is not a launch failure.** Verified live: launching while something already holds 8188 fails with that code, which means something is already serving. `comfy_launch` ignores it and reports whatever the following health check finds, rather than alarming a user whose ComfyUI is simply already up.

- **2026-08-25 — model readiness is decided from the profile, not from ComfyUI.** No comfy-mcp
  tool answers "which model files does this workflow need": `workflow_deps` maps node classes to
  node *packs*, `node_dependencies` checks a pack's Python requirements, and `local_check`'s
  errors are English prose. Each profile therefore declares `comfy.models` (file, folder,
  source_url, size), and readiness is exact string matching against `search_models(folder=)`.
  **`local_check.runnable` is explicitly not used** — it answers a different question, and
  MiniMax Music 3 proves the gap: fully installed, `runnable: false`, over a filename its own
  `slot_overrides` already corrects (MCP-SURFACE 14).
- **2026-08-25 — "update available" is dropped for models.** `search_models` returns filenames
  only, with no hash, version or timestamp. Nothing local can distinguish a stale checkpoint
  from a current one, so the badge would be invented. It stays on ComfyUI core, where
  `freshness` supplies real data. The advanced `search_models` browser is backlogged for the
  same kind of reason — it is a different feature from "can I use this profile".
- **2026-08-25 — licence text comes from the profile, never from the download host.**
  `Comfy-Org/MiniMax-Music-3` is tagged Apache-2.0 on Hugging Face; the upstream
  `MiniMaxAI/MiniMax-Music3` carries a bare LICENSE file with a custom community licence,
  an attribution obligation and a revenue threshold. The repackager's tag describes the
  repackaging, not the weights, and showing it would misstate the user's obligations.
- **2026-08-25 — model capabilities are `Option<bool>`, and unknown is never rendered as
  false.** The OpenAI-compatible `/v1/models` returns ids and nothing else, so against any
  endpoint that is not Ollama the app cannot tell an embedding model from a chat model, or a
  local model from one running on someone else's servers. Reporting `is_remote: false` there
  would tell a user their unreleased lyrics stay on their machine when nobody checked. The UI
  says "capabilities unknown" instead, and still lets the model be chosen -- hiding unchecked
  models would strand a user on LM Studio with an empty picker (LLM-SURFACE 11.1, 11.2).
- **2026-08-25 — the LLM test call succeeds on a well-formed response, not on non-empty
  content.** A reasoning model spends its token budget on chain-of-thought before writing a
  word: 20 tokens returned empty content and `finish_reason: length` from a healthy endpoint.
  Asserting text would report a broken setup to a user whose setup is fine (LLM-SURFACE 11.4).
- **2026-08-25 — lyric-model suggestions ship as `data/lyric-llms.json`, matched by id
  prefix.** docs/MODELS.md required the list be read as data rather than hardcoded; the table
  there is now the human-readable twin of that file. Prefix matching is not a convenience: the
  verification machine has `gemma4:12b-32k` and `gemma4:12b-it-qat` and **no endpoint reports a
  tag named plainly `gemma4:12b`**, so equality would recommend nothing while the recommended
  model sat installed. Because two variants can match, the preselect takes the lowest id, and a
  model the user already configured always wins over any suggestion.
- **2026-08-25 — lyric generation sends `reasoning_effort: "none"`, and only where the model
  is known to think.** Captured live: an assembled lyric prompt to `gemma4:12b-32k` with a
  2000-token budget returned **85 characters of lyrics and 7458 of reasoning**,
  `finish_reason: length`, first content delta **44.08 s into a 44.65 s stream**. With
  `reasoning_effort: "none"` the same brief is a complete song in 8.2 s and ~400 completion
  tokens. Ollama's own `think: false` is **accepted and silently ignored** over the
  OpenAI-compatible endpoint, and `"low"` is not honoured, so neither is a substitute. The
  field is verified against Ollama only; it is therefore sent **only when `thinks` is true**,
  a fact that exists only where the native enrichment layer answered (T-112). Any endpoint the
  app cannot enrich never sees the field, which keeps the unverified path untaken rather than
  defended. Full evidence: [docs/LLM-SURFACE.md §12](docs/LLM-SURFACE.md).
- **2026-08-25 — the streamed reasoning is rendered, not just filtered.** T-108 typed
  `ChatDelta::Reasoning` so it could be kept out of the user's document. The capture above
  shows it is also the **only proof of life for 44 of 45 seconds**, so the Lyrics Studio shows
  it as status text. A generation with nothing on screen is indistinguishable from a hang, and
  the fix is not a spinner — it is the content the model is already sending.
- **2026-08-25 — structure-tag validation is advisory, and matching ignores numbering.**
  `TextEncodeAceStepAudio1.5.lyrics` is a bare STRING: empty `choices`, empty description.
  **Nothing in the install publishes which tags ACE-Step accepts**, so a blocking rule would
  enforce a guess against the user's own words — which the never-modify-user-text rule already
  forbids. Matching normalises a trailing number because the shipped template writes
  `[Verse 1]` while the profile declares `[Verse]`; a literal test would reject the model's own
  example. The check is load-bearing all the same: with the contract stated plainly in the
  system prompt, the recommended model put production cues (`[Vocal style: ethereal, airy]`)
  inside the lyrics in **every** capture. Evidence: [docs/MCP-SURFACE.md §15](docs/MCP-SURFACE.md).
- **2026-08-25 — one JSON file per lyric document.** `lyrics/<doc-id>.json` holds a whole
  `LyricDoc`, versions inline; `project.json` holds the ordered ids only. ARCHITECTURE 8's
  `lyrics/<v>.md` sketch predates the type and would split a version's text from its `source`,
  `created_at` and approval — the two-files-disagreeing hazard the one-source-of-truth rule
  exists to prevent, for a few KB. ARCHITECTURE 8 updated.
- **2026-08-25 — the lyric brief's `language` is a writing instruction, not a slot value.**
  The profile's `inputs.language` is `from_node_choices` and is read live from the node schema
  by Phase 3's param panel. Keeping the brief's language a plain string is what lets the Lyrics
  Studio render its form with **no running ComfyUI** — conflating the two would make writing
  lyrics depend on the audio service being up.
- **2026-08-25 — a prompt rule against a behaviour does not stop the behaviour, and the
  lyric prompt carries none.** The obvious fix for the model writing production cues into
  the lyrics (LLM-SURFACE 12.4) is a hard rule forbidding it. It was written, then measured
  over **14 live generations**: the runs carrying the rule averaged **more** stray direction
  blocks than the runs without it. Per-run counts ranged 0 to 10 on identical prompts, so
  the exact ordering is inside the noise -- but the rule never helped in any grouping, and
  naming the forbidden thing appears to prime it. The assembled prompt therefore stays the
  shape that was captured working, the profile's own `lyrics_contract` note stays (those are
  the profile author's words, not an instruction this app invented), and
  `test_no_rule_against_production_directions` exists purely to stop the rule being re-added
  on intuition. **The general rule for this repo: a prompt change is a change to a
  third-party surface, and gets measured like one.** Evidence:
  [docs/LLM-SURFACE.md 12.5](docs/LLM-SURFACE.md).
- **2026-08-25 — the model follows the requested section order, and usually adds an
  `[Outro]`.** Counted over all 13 saved generations: the requested `V-C-V-C-B-C` was a
  subsequence of the returned tags in **13 of 13**, an extra song section appeared in **9 of
  13** and was **always `[Outro]`**, and **none of the 99 declared tags** came back in a form
  other than the one the profile lists. Consequence for T-203: "the requested sections
  appear, in order" is a check a lyric can pass, "and nothing else" is one most lyrics fail
  over an outro the user probably wants, and **numbering tolerance is for the user's own
  text rather than the model's** -- the shipped template writes `[Verse 1]`, the model does
  not. *(Corrects an earlier phrasing of this entry that said every run added 2 to 4
  sections; that counted `[inst]` markers and tag occurrences rather than song sections.)*
- **2026-08-25 — a lyric line counts as structure when it *opens* with a bracket, not when
  it is only brackets.** The stricter rule was written first and looked obviously right.
  Run over the 13 saved generations, it reported one of them -- a correctly structured song,
  one of only three with no stray bracketed directions -- as having **no structure at all**,
  because that generation wrote every direction as `[Verse] (dreamy female vocals)`. The
  scanner now reads leading tags and reports the trailing text as its own finding. The
  general point, and the reason the fixtures in `testdata/lyrics/` are unedited model
  output: **a rule about model output has to be run against model output.** Hand-written
  fixtures are written to agree with the code.
- **2026-08-26 -- the optimizer rewrites the assembled brief, and the diff is the only
  enforcement.** What the user accepts is the *user message* -- the labelled lines
  `assemble_user_message` produces -- not the lyrics and not the form fields. The optimizer
  prompt splits those lines in two: Theme, Genre and style tags, Mood and Era and references
  may be rewritten; Structure, Language, Point of view, Explicit content allowed and Target
  duration must come back word for word, because they are settings the form owns and two of
  them feed the lint and the token budget. **No backend check enforces that**, deliberately: a
  model that rewrites a settings line produces a highlighted change the user has to accept
  before it goes anywhere, and a second gate would be a second answer to a question the
  consent step already answers. A test does assert the two lists cover every line the brief
  can emit, so a new field cannot reach the model with no rule at all.
- **2026-08-26 -- an accepted prompt is dropped the moment the brief changes.** The override
  was written against the brief as it read then; keeping it would leave the form describing
  one song while Generate sent another, and the form is what the user believes they are
  sending. Same reasoning as the never-modify-user-text rule, one level up: the request must
  match the thing on screen. Consequence: `setBrief` clears the optimizer state, and the way
  to a second rewrite is through Revert -- one rewrite in play at a time, so the text being
  replaced is always visible.
- **2026-08-26 -- `prompt_optimized` records the accepted prompt, not the optimizer run.** A
  rewrite the user reverted never reached the model, and a sidecar saying otherwise is a false
  record of how the lyric was made. The flag is therefore `promptOverride !== null` at commit
  time, not "the optimizer was opened".
- **2026-08-26 -- the optimizer prompt is unmeasured, and is marked as such in the code.** The
  lyric prompt in the same module was captured working before it was written down, and this
  repo's rule is that a prompt change is a change to a third-party surface and gets measured
  like one (LLM-SURFACE 12.5). This one is a first draft that has never met a model. T-211
  carries the measurement, and `create-core::lyrics::optimize`'s module docs say plainly that
  it is not a verified surface -- so nobody reads the confident wording as evidence.

- **2026-08-26 -- the remote-model disclosure stays in the wizard only** (owner, closing the
  question raised at T-211). Generating from the Lyrics Studio on a cloud model shows nothing
  about where the lyrics go; the wizard's "remote" chip and "Your lyrics leave this machine"
  at the point of choosing are judged sufficient. Recorded so a later session does not
  re-raise it as an oversight.
- **2026-08-26 -- the Gemma lyric recommendation is under review, and the reason is a
  confound.** The 2026-08-23 suggestion list came from the owner's hands-on use, but that use
  is on his music machine **with a system prompt he has tuned over hundreds of iterations** --
  which this app does not reproduce. Against latentCreate's own assembled prompt, unaided:
  `gemma4:12b-32k` wrote 8 lint findings on a generation where `qwen3.5:397b-cloud` wrote 0,
  and the owner's local `qwen3.5:9b` also wrote 0. That is the metric that matters here, since
  the app's premise is that the user does not have to tune a prompt. **The list is not changed
  yet** -- the dev box had most models removed days ago, so the owner is pulling a set and the
  comparison happens on real coverage. What is settled is that "Gemma is best for lyrics" was
  measured in a setting this app does not offer, and `data/lyric-llms.json` should not be
  treated as verified until it is re-measured. Tracked as OQ-7.
- **2026-08-27 -- `SaveAudioAdvanced.format` is set by graph edit, and the lossless test is
  the format value.** Closes the Phase 1 open item that blocked the pipeline. The dynamic
  combo is **not a slot**: `list_workflow_slots` does not surface it and `set_workflow_slot`
  rejects it with `[workflow_slot_invalid]` (loudly -- not one of 9.1's silent traps). It is a
  positional `widgets_values` entry, and **the array length varies by format**, so the write
  truncates rather than overwrites. `flac` is the **only** lossless option (no WAV), and it
  writes **16-bit/48 kHz with no bit-depth control** -- the UI must not offer 24-bit.
  Proven end to end: the ACE-Step turbo template's `SaveAudioMP3` retyped to
  `SaveAudioAdvanced`/`flac`, validated clean, run, and the output parsed as real FLAC
  (48 kHz, 16-bit, 10.000 s, compression ratio 0.471). **The MiniMax template ships
  `SaveAudioAdvanced` already set to `mp3`/`V0`**, so ARCHITECTURE 7's node-class test would
  have passed it and shipped MP3 into the mastering chain; the condition is now the format
  value. Evidence: [docs/MCP-SURFACE.md 16.1-16.3](docs/MCP-SURFACE.md).
- **2026-08-27 -- the app recommends no lyric model** (owner, closes OQ-7 by removing its
  premise). The suggestion list is dropped rather than re-measured. Owner's reasoning, in his
  terms: he is not here to promote models; the people using this app are already making music
  and **already have a go-to for lyrics**; and **assuming everyone runs Ollama is not
  logical** -- a lot of users are on APIs and larger models. What the app owes them is that
  **they can connect to whatever they already use**, not an opinion about which model to use.
  This reverses the 2026-08-23 recommendation decision (OQ-2) on better evidence about what
  the feature was actually for. Consequence: `data/lyric-llms.json`, the `suggestions.rs` in
  both `create-core` and `library`, the picker's preselect in `app/src/state/llm.ts` and
  `Setup.tsx`, and the docs/MODELS.md table all come out or change meaning -- Phase 2 code
  changed by a Phase 3-era decision, so it gets its own T-number rather than riding along.
  The `pull_command: "ollama pull ..."` field in that JSON is the clearest artifact of the
  assumption being removed.
- **2026-08-27 -- breadth of endpoint support beats depth on any one of them.** The direct
  consequence of the decision above: the measure of the LLM step is how many things a user
  can point it at, not how well it steers them. **Testing another API is not a blocker or
  something to wait on** (owner) -- so where a question about a provider comes up, it gets
  answered by connecting to one rather than by reasoning about it. Same standing offer for
  ComfyUI's own HTTP API and a cloud endpoint, **neither of which this repo has ever tested**;
  only local stdio comfy-mcp has been exercised.
- **2026-08-27 -- first real evidence for OQ-3 (raw ComfyUI API), and it is a point in
  favour.** Resolving the format question needed the option tree for a
  `COMFY_DYNAMICCOMBO_V3`. comfy-mcp's `nodes(action="get")` returns `choices: []` for it --
  the node registry cannot see inside a dynamic combo. A plain GET to the local
  `/object_info/SaveAudioAdvanced` returned the full nested structure (three formats, each
  with its own sub-inputs). That is precisely the "arbitrary node-input introspection"
  limitation OQ-3 was deferred against, now observed rather than hypothesised. It does not
  by itself justify a second backend -- one read-only lookup during verification is not a
  runtime dependency -- but it is the first entry in the evidence column, and the pipeline
  should be written knowing `/object_info` is available when the MCP surface cannot answer.

- **2026-08-27 -- `reasoning_effort: "none"` is honoured by a second, hosted provider, and
  the current rule is now measurably expensive.** T-302's measurement against **QwenCloud**
  (DashScope international, `qwen3.8-flash`), an endpoint the app cannot enrich and therefore
  never sends the field to: **first content 33.12 s -> 1.13 s, total 35.03 s -> 4.37 s,
  completion tokens 2771 -> 235**, both runs a complete song stopping cleanly. **On a hosted
  endpoint the rule costs credits, not only patience** -- 11.8x the billed completion tokens
  per generation, for a song no better. That is a different argument from the one the rule was
  written against on Ollama. **The rule is not changed yet**: two providers both honouring the
  field is not evidence that a third will not reject it, and sending an unsupported parameter
  everywhere would break lyric generation outright for that user. What the evidence supports
  is *discovering* acceptance per endpoint rather than inferring it from enrichment --
  proposed as T-302b. Evidence: [docs/LLM-SURFACE.md 13.1](docs/LLM-SURFACE.md).
- **2026-08-27 -- the both-spellings rule earned its keep on the first hosted endpoint.**
  QwenCloud streams **`reasoning_content`**, never `reasoning`. Every capture before today
  used Ollama's `reasoning`, so the 2026-08-24 decision to read both was written from
  documentation with no provider in hand that needed it. A client reading only `reasoning`
  would have decoded **none** of that run's 9419 reasoning characters -- not as an error, but
  as 33 seconds of an apparently empty stream, which is exactly the hang-versus-thinking
  confusion the proof-of-life decision exists to prevent. Recorded because this repo's habit
  is to delete defensive code that never fires; this one fired the first time it could.

- **2026-08-27 -- a graph edit that silently does nothing is the failure mode this app has to design against, and validation will not catch it.** Building T-305b's brief produced a LoRA splice with one plausible mistake -- loader nodes inserted, consumer link left sourced at the anchor -- and ran it live. `validate_workflow` returned `valid: true` with zero errors, the converted node count was identical to the correct splice, the job reported `completed` with `error: null`, and audio was written. **The user would have got a track with none of their LoRAs applied and nothing anywhere saying so.** ComfyUI prunes unreachable nodes without complaint. The standing consequence: **`validate_workflow` is a schema and enum check, not a reachability check**, and no part of the pipeline may treat a clean validation as evidence that an edit took effect. Reachability is asserted in `create-core`'s own tests, by traversing the edges, before a graph is ever submitted. Evidence: [docs/MCP-SURFACE.md 17.1](docs/MCP-SURFACE.md).
- **2026-08-27 -- a seed does not reproduce a track, and the app must not imply it does.** Two runs of the unmodified ACE-Step template with the same seed and sampling forced greedy differ in **98.1% of their bytes**. GPU reduction order is not deterministic and 58 sampling steps amplify it. This was found while trying to prove the LoRA splice worked by comparing audio -- a method that had to be abandoned. It constrains two things: **no test or manual check may rest on two runs matching**, and **`provenance` reproduces the inputs, not the waveform**. Wherever the UI shows a seed, it is a recipe, not a guarantee. Evidence: [docs/MCP-SURFACE.md 17.3](docs/MCP-SURFACE.md).
- **2026-08-27 -- `GET /history/<prompt_id>` is the project's answer to "what did the engine actually run".** It returns the API-format prompt as executed and was the only surface found that could tell a correct splice from a dangling one. comfy-mcp exposes no equivalent. Second entry in OQ-3's evidence column after `/object_info`, and the same shape: a read-only HTTP lookup that answers a question the MCP surface cannot. Still not a runtime dependency -- both are verification tools -- but the pipeline should be written knowing they exist.

- **2026-08-27 -- `applied` is not `effective`, and the shipped ACE-Step profile was proof.**
  Its `seed` wrote `94.seed` and `3.seed`; both are link-fed from `PrimitiveInt` 109, so
  `set_workflow_slot` reported them applied and the sampler read node 109 anyway. **Every track
  would have rendered with the template's seed while provenance recorded the user's choice** --
  a lie the app would have told about its own output, with no error anywhere. Fixed by pointing
  the input at `109.value`. The standing rule: **a slot write is only real if the target input
  is not driven by a node that survives conversion**, and the app checks rather than assumes
  (`create-core::audit_slots`). Note the nuance that makes a naive guard wrong -- a link from a
  frontend-only `PrimitiveNode` **is** dropped at conversion, so those writes do land, and
  flagging them would be a false alarm that gets the guard turned off.
  Evidence: [docs/MCP-SURFACE.md 18.1](docs/MCP-SURFACE.md).
- **2026-08-27 -- what `validate_workflow` is worth, stated precisely.** Measured, not assumed:
  it catches `unknown_enum_value`, `above_max` and `required_input_missing` before any GPU time.
  It is blind to reachability -- a LoRA chain feeding nothing passes (17.1) -- and documented
  blind to `COMFY_DYNAMICCOMBO_V3` sub-inputs, which is the save format. **Keep the step, and
  say in the code what it does and does not prove.** The phase file's earlier claim that it
  "catches a bad splice" was wrong in exactly the direction that matters and has been corrected.

- **2026-08-27 -- `local_check` is not a gate on the generation path, and the phase file said it
  was.** Found while briefing T-306b. `fetch_template` evaluates `local_check` against the
  template **as fetched**, before the profile's `slot_overrides` are applied -- and MiniMax
  Music 3 reports `runnable: false` over the one filename its own override corrects, with all
  three model files installed (MCP-SURFACE 14.4). A pipeline gating on it would refuse to
  generate with a fully working model, which is the same mistake the models step already
  refuses at length. The pipeline reads it nowhere; `validate_workflow` on the **edited** copy
  is what replaces it, because that is the first artefact that resembles what will be
  submitted. Same shape as the phase's other findings: the convenient signal was available,
  early, and about a different question than the one being asked.
- **2026-08-27 -- the mock MCP transport moves behind a `test-support` feature, because
  sequencing is what T-306b can get wrong.** Every `src-tauri` command until now made exactly
  one MCP call; the pipeline makes four in order against one file, and the failure modes -- an
  edit before the write it invalidates, a validate on a different path, an audit after the
  write it exists to prevent, a graph never written back -- are all invisible to tests over
  pure functions. `mcp-bridge::mock` already records every call sent, so it is exposed with
  `#[cfg(any(test, feature = "test-support"))]` and taken as a **dev**-dependency: Cargo does
  not build dev-dependencies for `cargo build`, verified by watching `cargo build -p app --lib`
  recompile `mcp-bridge` without the feature. The rule this sets: **a command that makes more
  than one call gets its call sequence asserted offline**, not left to the live milestone.
- **2026-08-27 -- the pipeline submits the lyric text it is given and never opens the lyric
  document.** `GenerationSpec` carries both the text (in `inputs`) and a `LyricRef`; resolving
  the ref would need a project slug the spec does not carry, and the Library view that owns
  that question is Phase 4. The gap -- one version's ref beside another version's text -- is
  closed at T-311 by ARCHITECTURE 8's existing requirement that the sidecar record the resolved
  slot values **actually submitted**, rather than the UI's account of them.

- **2026-08-27 -- a positive test is not optional where the negative one is cheap.** T-306b's
  briefed suite proved *"a bypassed LoRA is not spliced"* and had nothing asserting that an
  enabled one **is**. Two mutations pass that suite: dropping the splice entirely, and splicing
  into a throwaway clone -- the second leaves `lora_nodes` correctly populated in the result,
  raises no compiler warning, keeps the gate green, and submits a graph with none of the user's
  LoRAs in it. That is MCP-SURFACE 17.1 reproduced one layer up, in the code written to respect
  17.1. **Sixth consecutive task where an assertion of the form "nothing bad was found" passed
  because nothing was looked at**, and the first where the vacuous test was one I wrote into the
  brief myself. The standing addition: **where a test asserts an absence, the brief must also
  name the presence** -- and for anything that edits a graph, the assertion is read back out of
  the file that was submitted, never off the return value.

- **2026-08-28 -- A fixture the docs claimed for five tasks did not exist.** `tasks/phase-3.md` specified T-307 against "today's 53-entry list, captured into `testdata/mcp/`" from the day the phase opened. Nothing was ever captured; MCP-SURFACE 4, 12.2 and 16.5 describe the list in prose and `testdata/` held none of it. Captured now, verbatim, including the `stale: true` and `object_info_stale` warning that record it came from comfy-cli's cache with ComfyUI down -- provenance is part of a fixture, not noise to tidy off it. **Standing rule:** before briefing a task "against the captured X", open X. A phase file saying a fixture exists is a plan, not a file. Same failure mode as the T-306b `local_check` gate: the phase file was confidently wrong and nothing checked it.
- **2026-08-28 -- Real data can hide the bug most likely to be written.** The captured LoRA list contains `loragoth/final/`, and a run's `final/` supersedes every epoch checkpoint -- so on the real fixture the epoch number is never compared to anything, and comparing `checkpoint-epoch-N` as text (where 90 is the largest of {15 ... 300}) passes every test while offering a two-thirds-trained adapter as somebody's finished LoRA. The fix is not a synthetic fixture: it is the same real paths with one condition removed -- `final/` filtered out, which is what that directory looked like while it was still training. **Rule:** when a fixture's own completeness makes a comparison unreachable, derive the incomplete case from it rather than trusting the capture to exercise everything.
- **2026-08-28 -- Favourites and user LoRA names belong to T-309, not T-307.** The phase file put them in the pure function. They are persisted user state keyed on the entry path, they belong with the library store and the panel, and either one would put a second argument on a function whose whole value is taking one list and returning one catalog. Cosmetic label rules (stripping `ACE-Step-v1.5-` prefixes) go with them -- MCP-SURFACE 12.2 says those need the owner looking at the panel, so they wait for the panel.

- **2026-08-28 (owner) -- Aider is a token-saving device and nothing else.** Its only job is to keep the architect's context free so a session runs longer; it is not a review gate and adds no correctness. So work that is already written and verified does not go through it. T-306b and T-307 both came back **byte for byte identical** to their brief's reference -- two round trips that could not change the outcome, where all the value came from the architect's review afterwards. **The lane is decided before the brief is written:** architect-direct when the architect would pre-write and verify the whole thing anyway (small pure functions, where writing the reference is writing the task), Aider when the architect deliberately does not pre-write it (broad mechanical work, UI wiring, anything whose transcription would burn review context). The brief, the named invariants and the review pass stay identical in both lanes. WORKFLOW 1.
- **2026-08-28 (owner) -- Doc freshness is a written rule, and the existing one had a hole.** The standing rule checks docs against `git log` since the last session entry, which catches *drift* and can never catch a doc that was **wrong when written**. Two tasks in a row were specified against one: T-306b's `local_check` gate (would have made an installed MiniMax ungenerable) and T-307's captured fixture (never captured). New rule: **when a doc's claim is load-bearing for what you are about to write, check the claim against the repo** -- it names a file, open it; a test or behaviour, grep for it; a count, read the most recently dated section. Two corollaries: a doc line saying "trust the other doc if we disagree" is a defect that pre-authorises its own staleness, and every count gets the date it was true. WORKFLOW 6.

- **2026-08-28 -- A `u64` seed cannot survive JavaScript, so the panel refuses rather than rounds.** ACE-Step's seed runs to `u64::MAX` and `InputValue::Seed` exists so a seed cannot be demoted to another number type -- `generation.rs` pins `Seed(u64::MAX)`. JS has no such integer: above 2^53-1 the value changes as soon as it is a `number`, and `invoke` serialises via JSON so a `BigInt` cannot cross either. `18446744073709551615` would reach Rust as `...616`, be generated with, and be written into the provenance sidecar. The panel caps seeds at `Number.MAX_SAFE_INTEGER` and **refuses** anything larger with a message naming the limit. A refused seed is on screen; a clamped one is a sidecar that lies. Consequence: the app is capped below the model's range and the UI has to say so. Third instance of the same shape this phase -- **a guard in one layer does not bind the layer above it** (MCP-SURFACE 17.1 in the pipeline, the LoRA splice in T-306b, this in the panel).
- **2026-08-28 -- Control ordering is the panel's property, not the profile's.** `inputs` is a `BTreeMap` and arrives alphabetically, which puts bpm above the style tags and buries lyrics. A `PRESENTATION_ORDER` constant in `state/params.ts` orders the known names and appends unknown ones alphabetically. Rejected: a `display_order` field on the profile schema -- ordering is not a fact about the model, and it would be one more thing a custom-imported workflow (ARCHITECTURE 5b) has to get right to look correct.
- **2026-08-28 -- "ComfyUI is off" and "this model has no such input" must not look alike.** ACE-Step's `keyscale`, `timesignature` and `language` are `from_node_choices` with an **empty** local list, so they have no options until something asks the node registry; `negative` is `unsupported` with a reason recorded from a live node schema. The panel model reports both, distinctly -- `fromNode: true` with empty choices, and an `omitted` entry carrying its reason. Collapsing them is how a user concludes the app cannot see their install, and it throws away the only evidence that anyone checked.

- **2026-08-28 -- The profile names a node instance, not a node class, so live enum choices need a schema field.** `keyscale` declares `slots: ["94.keyscale"]` and `from_node_choices: true`. `94` is an instance id inside that profile's template; reading the live options means resolving 94 to `TextEncodeAceStepAudio1.5` first, and **the only place that hop exists is the workflow file**. Fetching a template to open a settings panel is an MCP round trip and a file write behind a UI affordance. Decision: **`InputSpec::Enum` gains an optional `node` field** carrying the class -- consistent with a schema that already names `save_node` and `loras.loader_node` -- and the input name keeps coming from the slot address's field part, so only the class was ever missing. Deferred to T-308c; T-308b ships the panel with those three controls in an honest "not loaded" state, which is what T-308a's `fromNode` flag was built for.
- **2026-08-28 -- A seed field must not be `<input type="number">`.** A number input coerces through a JS number, which is exactly the rounding T-308a refuses; the refusal is only real if the DOM never sees the value as a number. Text input, `inputMode="numeric"`, validated by `seedError`. Corroborated live the same day: `TextEncodeAceStepAudio1.5`'s `seed` reports `max: 18446744073709551615` from ComfyUI itself.

- **2026-08-28 -- A view type with nullable fields pushes dead branches into the view.** `Control` was one interface with `range: Range | null`, so `kind === 'int'` narrowed nothing and the panel could not write `min={control.range.min}` without a null check for a state that cannot occur. A discriminated union instead: "a numeric control always has bounds" becomes a fact the compiler knows rather than one every caller takes on trust, and the view gets exactly the fields its kind has. **Rule for the remaining panels (T-309, T-313):** if a view has to guard a field that is always present for the case it is rendering, the type is wrong, not the view.

- **2026-08-28 -- `nodes(action="get")` succeeds with ComfyUI down, and the wrapper was hiding it.** comfy-cli serves the class from its own `object_info` cache and flags it with `stale: true` plus an `object_info_stale` warning; `mcp-bridge` decoded neither, so every caller treated a cache as the installed truth. **A live read carries neither signal -- there is no `stale: false`** (observed by running the panel both ways). So `is_cached()` is `stale == Some(true) || the warning is present`, and absence is evidence rather than an assumption. The first cut read absence as "did not say, therefore not fresh" and **warned on every healthy install**, which is worse than not warning: a caution that is always on is one nobody reads by the time it matters. **Why any of it matters:** the same call enumerates LoRAs, where a cached list is a picker missing the LoRA the user finished training an hour ago. MCP-SURFACE 19.1. *(This entry originally also claimed a cached list offers deleted files and that picking one fails silently. Measured 2026-08-28 and wrong -- see the next entry.)*

- **2026-08-28 -- `validate_workflow` does catch a LoRA path the server does not know, and conflating that with 17.6 was my error.** Two spliced copies of the turbo template, one `LoraLoaderModelOnly` each, differing only in `lora_name`: a path no longer installed comes back **`valid: false`** with `code: unknown_enum_value` on the `lora_name` field, while `loragoth/final/training_state.pt` -- a genuine member of the 53-value enum -- comes back **`valid: true`** and applies nothing at run time. So the two failure modes are not one. **A deleted LoRA is loud and early**, caught by the pipeline's existing validation step before any GPU time; **a non-adapter is silent**, and validation cannot help because the value is legal. `create-core::loras` excluding non-adapters is therefore load-bearing in a way the stale-cache warning is not. Consequences: a stale list is a **short** list rather than a wrong one, so the LoRA panel's cache note says what is *missing* instead of cautioning about what is shown; and this is the first measured limit on 17.1's blindness -- validation ignores reachability but does check enum membership on the nodes a splice inserts, which is exactly where the LoRA path sits. Evidence: [docs/MCP-SURFACE.md 19.3](docs/MCP-SURFACE.md).

- **2026-08-28 -- LoRA labels stay mechanical** (owner, closes what T-307 deferred and MCP-SURFACE 12.2 asked for). Both documents declined to invent a cosmetic renaming rule on the grounds that it needed the owner looking at a real panel rather than at a list of strings. The panel now exists, and he looked: the labels are long but read fine in the menu and do not overflow. So no `ACE-Step-v1.5-` stripping and no trailing `-LoRA` trim, even though both are one line -- a rule that improves these twelve could mangle a naming scheme nobody has seen. **Consequence for T-309c:** user-defined display names were the escape hatch for labels the owner would find unusable, and he does not, so half that task's premise is gone; favourites over twelve entries is thin on its own. Recommend it goes to the backlog rather than the phase. The general point, third time this phase: *the question a doc defers to a person has to be asked against the thing, not against a description of it.*

- **2026-08-28 -- a submitter must register its job with the frontend store, and two correct layers were deaf together.** `generate_audio` starts the job pump itself rather than going through `run_workflow`; the frontend jobs store learns of a job only in `useJobsStore.run()`, which that path does not call; and `applyJobEvent` ignores events for ids it does not know -- which it must, or a foreign job would invent an entry. Each half is right on its own. Together they meant Generate would run a full generation on the GPU while **every progress, done and failed event was discarded**: an empty queue panel, no error, nothing in the log. Fixed with `useJobsStore.register(id)`, and the test drives a real event through the reducer afterwards rather than only asserting the id is in the map -- those are different claims. Fifth instance this phase of *a guard in one layer does not bind the layer above it*, and the first where neither layer is individually wrong; the general lesson is that **the dangerous seam is where two correct components meet**, which is exactly where unit tests do not look. Accepted gap: the pump can emit before `register` runs, so an early status can be missed -- terminal events always follow, so nothing hangs, and closing it means a new `job://queued` from the backend for a cosmetic gain.
- **2026-08-28 -- the `LyricRef` is attached only when the submitted text *is* the approved version's, byte for byte.** `GenerationSpec` carries the lyric text in `inputs` and a ref beside it and nothing downstream reconciles the two; PROJECT.md deferred that gap to T-311's sidecar on 2026-08-27. It closes cheaply at assembly instead, because a ref naming v2 next to v3's words is wrong in the one way provenance must never be wrong, and T-311's acceptance bar is that a run **reproduces from the sidecar alone**. Someone who pastes the approved lyric and changes a word has a different lyric and gets no ref. The lyrics and seed controls are found by **kind**, not by the names `lyrics` and `seed`, so a custom-imported workflow (ARCHITECTURE 5b) does not silently stop recording lyric provenance. Related: **ComfyUI being disconnected is deliberately not a blocker** -- `generate_audio` calls `ensure_connected`, which starts comfy-mcp itself, so gating on connection state would leave Generate dead on every cold start; a test pins that by arity so nobody adds the argument back.

- **2026-08-28 -- the webview and `create-core` disagreed about what a grouped input is called, and every ACE-Step generation failed.** `ModelProfile::flat_inputs` has dotted group members since T-304 -- `planner.cfg_scale` -- and its doc comment says why: two groups could each declare a `seed`, so bare names would silently collide. `panelModel` flattened the same tree to the bare name, so the first ACE-Step Generate answered `ace-step-1.5-turbo has no input named cfg_scale`. **Both sides' tests passed the whole time**, each asserting its own convention, and neither language can call the other; MiniMax declares no groups, which is why it worked and hid this. Fixed by qualifying on the frontend -- with the group's **key**, not its label, and with the member's own key still the label fallback so the caption stays `cfg_scale` -- and, more importantly, by making the flattened list a committed contract (`testdata/profiles/ace-step-flat-inputs.json`) that a Rust test and a frontend test both assert against. **This was the second time in one task that two individually correct components were wrong where they met** (the first: the job pump's events landing nowhere). The standing lesson, and it is a sharper one than the guard-in-one-layer rule that preceded it: **the dangerous seam is the one where each side has tests and neither test crosses** -- for those, a shared committed fixture is the only thing that can fail.

- **2026-08-28 -- an empty text field silently inherits the template's demo content, and nobody decided that** (MCP-SURFACE 20.2). The first ACE-Step run came back with `94.tags` byte-identical to the template's own `"Late Night Trap, 95 BPM, Heavy 808 Bass, ..."`, because the tags box was left empty. `specInputs` skips a control whose value is `''`; `resolve_slots` writes only what the spec sets; `fetch_template` carries the template's defaults. Each rule is sound alone, and `params.ts` even states the goal -- *sending a value nobody chose is how a form quietly overrides the workflow*. The effect is the inverse: **the workflow quietly overrode the form**, and the user got a track prompted by somebody else's song description with nothing saying so. The distinction the rules miss is that inheriting a template's `steps` is sensible and inheriting its `tags` is not -- one is a setting, the other is demo content. **Third time in two tasks that two independently reasonable rules were wrong where they met.** **Fixed the same day** (closes OQ-8): text inputs gained an optional `default`, ACE-Step prefills its style tags with the guide's own worked example, and an emptied text box is now sent as empty. Enums and numbers still skip when unset. The owner's own measurement is what settled the shape -- ACE-Step with emptied tags is not neutral, it leans reggae, so there is no neutral fallback and the requirement is only that **whatever runs is on screen**. Prefill also does a second job the empty box could not: it teaches a format most people have not met.

- **2026-08-28 -- Cancel worked; the app's report of it did not** (MCP-SURFACE 21). A producer pressed Cancel, saw the track apparently keep generating, saw a later job apparently run beside it, and closed the app. ComfyUI had in fact stopped the job **six seconds after the button**, with zero outputs and `status: "cancelled"`. Three defects, each sufficient alone: `cancel_job` aborted the job's monitor task -- the only thing that could report the outcome, so the row froze and the next job ran beside a stale one; `JobStatus::is_terminal` did not know the word `cancelled`, a gap its own doc comment had flagged as guesswork about ComfyUI's vocabulary; and the three `JobCancel` booleans were discarded, so a cancel that found nothing looked like one that stopped a run. Fixed: `cancelled` is terminal and is its **own** outcome rather than a failure (a row reading "failed" reports the user's own decision back as a fault), a `job://cancelled` event settles the row, and **the pump is left running** so that a cancel which does not take keeps reporting the job that is still going. **The standing lesson:** all three were *reporting* failures sitting on top of a backend that behaved correctly, which is precisely what a test suite cannot see -- every test asserted what the app computed, and the defect was in what it stopped computing. And the central rule, that cancelling must not retire the pump, is an **absence of code**: `cancel_job` had to be split from its own body before any test could reach it at all.

- **2026-08-28 -- a warning that fires on every run is not a warning, and the guard's blindness was holding the app up** (MCP-SURFACE 22). Every MiniMax generation ended with "8 settings could not be checked against this workflow", listing **every address the profile declares** -- including `37/6.unet_name`, without which no model loads, and `37/38.seed`, which 18.5 had already proved reaches the sampler. `audit_slots` refused any address containing a slash, and every MiniMax address is a subgraph interior, so the warning had a **100% false-positive rate** and had fired on every generation this project has ever run. The phase file proposed trimming the three addresses a live run showed were inert; that would have taken the warning from eight to five and left it firing every time. **The two halves cannot ship apart:** `generate.rs` does not warn about an inert address, it *refuses the run*, so teaching the audit to read a subgraph without also dropping the three would have stopped MiniMax generating at all -- it was passing that guard **only because the audit was blind**. Sixth instance this phase of *a guard in one layer does not bind the layer above it*, and the first where the blindness was the load-bearing part. No new measurement was needed: 18.5's `GET /history` table was already the ground truth, it is now a committed test constant, and the `is_inert` rule needed one new answer (a subgraph's `inputNode` is a promoted widget, not a driving edge) rather than a new rule. **Two method notes.** The profile edit is an **absence** -- three addresses no longer written -- so it needed a test that reads the profile, the same shape as the cancel task's M49. And `test_subgraph_address_is_unchecked` had to be **inverted**, not updated; inverting a test to agree with new code is how a rule gets deleted by accident, so it was replaced by one asserting the live table rather than the implementation.

- **2026-08-28 -- the failure path had never been run, so the app would have shown the word "error" and nothing else** (MCP-SURFACE 24). Briefing T-310 needed to know what a real node failure looks like, and nothing in this project had ever produced one -- every "error" in the queue was a cancel. One was made deliberately, with the owner's go-ahead: an unknown model filename does *not* work (comfy-cli checks enum membership before submitting, so there is no `prompt_id` and no job at all), but a **legitimate enum member that is the wrong file** does -- an ACE-Step graph pointed at MiniMax's VAE validates, runs, and throws at `VAEDecodeAudio` in about twenty seconds. That immediately found a shipped defect: `failure_reason` read `status.error.as_str()`, and a real failure's payload is an **object**, so it returned `None` and the fallback rendered the whole message as the bare word `"error"`. **Every test passed the entire time**, because the only fixture was a hand-written `error: json!("node blew up")` -- a string the server has never sent. Same trap as the LoRA catalog and the flat-inputs list, and the same fix: the four real outcomes are now committed verbatim in `testdata/mcp/job_outcomes.json` and asserted against. **The general lesson, which is getting sharper each time it recurs:** a fixture written from the code's assumptions tests the assumption, not the surface -- and the only reliable way to break the loop is to make the third-party surface actually produce the case, even when producing it takes a deliberate act. It also settled two smaller things: `error_code` means different things on `action="queue"` and `action="error"`, and the two `error` shapes **share no key**, so classifying an outcome by reading `error.code` silently returns nothing for every real failure (third occurrence of an absent key read as a value, after `stale` and `local_check`).

- **2026-09-06 -- Setup is where you choose; the studios are where you swap.** An owner design pass
  after a stretch of real use. Two complaints, one cause: the Setup Models step looked nothing like
  the studios' model pickers (different row layout, no scrolling window), and each studio carried a
  **full** model list -- licence, VRAM claim, readiness pill, origin -- on a screen whose job is to
  generate. The split is now by *purpose*, not by screen: **Setup chooses, installs and explains**
  (one scrolling `.picker-list` for music models, image models and projects, radio-selected, with
  Install and the licence on every row); **the studios swap** (a name-only dropdown over what is
  **installed**, on Audio, Cover Art, Lyrics and Library). One consequence recorded because it will
  be asked again: the studio dropdown writes the **same config field** the Setup radio does (owner
  decision) -- one value, so the two screens can never disagree about which model is selected, and a
  swap survives a restart. The project list, its create form and delete moved from Library to Setup,
  and `ImportWorkflow` moved from Audio to Setup, on the same rule. **T-514**; the ComfyUI-over-the-
  network gap the same pass surfaced is **T-515**, below.
- **2026-09-06 -- reaching a ComfyUI that is not on this machine is a v1 blocker (T-515).** The
  owner has raised this repeatedly and it has never been scheduled. The finding that makes it small
  enough to schedule: **the config schema already has it and nothing uses it** -- `ComfyMode::{Local,
  Cloud}`, `ComfyConfig.url`, and a whitelisted `comfy_cloud_api_key` keychain secret exist in
  `crates/library/src/config.rs`, and the only code that reads `ComfyMode` is that file's own tests.
  `src-tauri/src/comfy.rs` builds a `LocalComfy` unconditionally. The task is wiring plus a live
  surface check, **not** a redesign -- but the check comes first, because two of its answers reshape
  screens: comfy-mcp's `comfy_target` (a self-hosted remote) is **not** the same product as Comfy
  Cloud and `ComfyMode::Cloud` currently names only the second; and MCP-SURFACE 36 already records
  that `download_model` **refuses outright with a remote target configured**, which would make the
  whole curated one-click install local-only and something the Models step has to say rather than
  offer. Deliberately its own session (tasks/phase-5.md T-515).

- **2026-09-06 -- an exported track carries its tags and its cover; the library's copy never does.**
  A cover was app-only: `Track.cover` pointed at an `ArtId` the Library rendered, and `export_track`
  was `std::fs::copy`, so the file a user handed to anyone else had no artwork and no title. Two
  owner decisions shaped **T-516**. **(1) A full tag set, not just the artist**: title, artist, album,
  track number, year and artwork. Only **artist** needed anything new -- the rest already exists
  (`Track.title`, the album list the track sits in and its position there, `Provenance.created_at`,
  `Track.cover`) -- so `config.json` gained one `export.artist` field and a **Release details** card
  on Setup, and nothing else was invented. **(2) Export only.** Send-to hands a path to Latent Mixing
  / Mastering, which are mid-flight; tagging that path is deliberately left to **the version after
  this one**, once that work settles. Two rules are worth keeping: the tags go on **the copy only**,
  because the file under `tracks/` is the artifact its provenance sidecar claims to describe and
  tagging it would silently change what the recipe reproduces; and **tagging never fails an export**
  -- a deleted cover or an unwritable format is a warning beside a file the user still gets, never an
  error instead of one. The album is the **first list containing the track**, in the project's order,
  because an export names a track and nothing in the request says which release is meant -- stable
  rather than arbitrary, which is the property that matters.
- **2026-11-28 -- Send to hands over the file itself, over loopback.** The siblings, now on one
  origin, published their hand-off (latent-mixing's `handoff.ts`); for a desktop sender it is: open
  `<app>?import=<url-encoded http://127.0.0.1:<port>/<token>>`, and answer `GET /<token>` with the
  audio, `X-Latent-Name` and CORS for `https://app.latentbeats.com`. `src-tauri/src/localshare.rs`
  is that server: `std::net` on 127.0.0.1 only, started on the first send, a random 128-bit token
  per send that dies after one complete download or 10 minutes, `Origin` and `Host` checked (the
  siblings' local test origin `http://localhost:8790` only in debug builds). The reveal-for-drag-in
  is gone. **Why loopback:** a desktop app cannot write a browser origin's storage, and nothing may
  be uploaded. **Cost:** Chrome's Local Network Access asks the user once per site to let
  app.latentbeats.com reach apps on this device; if declined, the page says to drag the file in.
  No code was copied from the closed-source siblings: the protocol is a wire contract, and both
  sides were written separately.

## Open questions (owner to decide)

- **OQ-8 (2026-08-28, CLOSED same day): what should an empty text field send?** Found by the first ACE-Step run
  (MCP-SURFACE 20.2): leaving the tags box empty ran the template's demo tags. Three ways out,
  and they produce materially different tracks:
  1. **Empty means empty.** `specInputs` sends `''` for `text` and `lyrics` kinds while still
     skipping unset enums and numerics -- an unloaded `keyscale` sending `''` would be an
     `unknown_enum_value`. The screen becomes the truth. Needs a check that ACE-Step tolerates
     empty tags rather than producing something unusable.
  2. **Prefill the form from the template**, so what is on screen is what will run. Honest in the
     other direction, and larger -- the panel would have to read the template at load.
  3. **Say so**: leave the behaviour and warn that the template's own text will be used. Cheapest,
     and it keeps a surprise the user has to read a sentence to avoid.
  **Owner chose a fourth option, and a better one: prefill from the profile.** It closes the
  hole 1 closes -- the box is the truth -- while doing something neither 1 nor 3 does, which is
  teach the format to someone who has not met it. Landed with 1's rule as its other half, since
  prefill alone would still let a *cleared* box fall back to the template. Option 2 stays the
  eventual shape if the panel ever reads a template for other reasons.
- ~~**OQ-7 -- which model should `data/lyric-llms.json` suggest for lyrics?**~~ **RESOLVED
  2026-08-27 -- the question is withdrawn, not answered.** The owner's decision is that the
  app should suggest **no** lyric model: users bring their own, many are on APIs rather than
  Ollama, and the app's job is connecting to whatever they already use. The comparison that
  was pending (gemma vs qwen against this app's unaided prompt) is therefore moot for
  shipping purposes -- though it stands as the reason the old recommendation was not
  trustworthy. For the record, the owner's finding: **local qwen is the best he has tested
  out of the box**, with no prompt adjustment. See the decisions-log entry above for the
  files this touches.

- ~~**OQ-6 MiniMax Music 3 profile**~~ — **RESOLVED 2026-08-23.** Owner installed the int8 weights (all three files). The template still fails `local_check` on one line because it hardcodes the **fp16** DiT filename; overriding `37/6.unet_name` makes `validate_workflow` return clean — verified end to end. The profile can be written in Phase 1 without further setup; the fp16 DiT is optional and only for a quality comparison. Superseded detail below kept for context: *(original)* The native template `audio_minimax_music_3` exists and is free/local, but the three model files are not on the main dev box (which has MiniMax **H3**, the video model, instead). **Owner confirmed 2026-08-23:** the Music 3 testing was done on the other PC, and this box is his model-testing machine where new models are installed to try and then removed — so absent weights here mean nothing about the model. Options: install the weights here when the profile is written (multi-GB, owner's call), author it on the other PC, or defer to Phase 3. Update ComfyUI first regardless — core is one release behind and the template threw V3 type warnings consistent with template-newer-than-install.
  - **Standing implication for agents:** never infer "model unsupported/unavailable" from this machine's installed-model list. It is a testing box whose model set churns. Ask, or check the template rather than the weights.
- ~~**OQ-3 Raw ComfyUI API fallback.**~~ **RESOLVED 2026-08-30 -- NO for v1** (owner confirmed). Build a second `ComfyBackend` impl against `/prompt`+websocket if comfy-mcp proves limiting (e.g. arbitrary node-input introspection)? The Phase 3 evidence answered it: `reqwest` appears only in `llm-bridge`, the app has never made an HTTP call to ComfyUI, and both raw endpoints in the evidence column were architect verification tools rather than runtime needs. Reversing later costs nothing.
- **OQ-5 App identity — parked, do not force a decision.** `latentbeats.com` is the umbrella for the whole suite; "latentCreate" is the working name and is fine to ship in docs/UI for now. Final product name comes out of a dedicated brainstorming session the owner will schedule. **Agents: do not propose or apply branding changes unprompted**; keep the name in a small number of places (README title, `package.json`/`tauri.conf.json` product name, window title) so a later rename is cheap.

*Resolved: OQ-1 (Apache-2.0), OQ-2 (lyric-LLM guidance), OQ-3 (raw ComfyUI API fallback — no for v1), OQ-4 (send-to owned by mixing/mastering) — all in the decisions log above.*

- ~~**OQ: is ACE-Step 1.5 XL Turbo's `vram_gb_min: 8` right?**~~ **RESOLVED 2026-08-30 by T-317's
  constrained bisect.** The profile says 8 GiB; the XL turbo DiT alone is 9.3 GiB and the full set
  is 18.5 GiB, so the figure looked wrong. T-113 did not settle it: the milestone never required a
  *generation*, only that the wizard reach "ready". It could not be settled by argument — it needed
  a real run on the 15.9 GiB card. T-314's unconstrained run measured the card (15.49 GiB peak),
  not the model. T-317 starved the card with `--reserve-vram` and found **ACE-Step never fails —
  it offloads and slows down**: every budget down to ~1 GiB completed a 200 s run, with wall clock
  climbing 259 → 702 s. **`vram_gb_min` stays at 8**, now measured as a *comfort* floor rather
  than a "will it run" gate (MCP-SURFACE 31).
- ~~**OQ: `download` status `"completed"` is still inferred.**~~ **Settled 2026-08-25** by a real
  18.5 GiB ACE-Step install: `starting` -> `downloading` -> `completed`, and nothing else across
  four concurrent downloads. `isTerminal` is correct as written. Also settled: freshly downloaded
  files appear to `search_models` with **no ComfyUI restart**, so the post-install re-check is
  enough.
## Backlog (accepted, not yet scheduled)

- **Three identical retry buttons.** `.param-options-retry`, `.lora-stack-retry` and
  `.library-retry` (T-311e) are the same rule written three times -- same margin, padding,
  font, colours and border. Each new panel that can fail copies the last one, so the count
  grows with the app. Worth one selector list, the way T-310b merged
  `.job-item-failed`/`.job-item-error` so they could not drift. Not done inside T-311e
  because consolidating three components' styling is a refactor its brief forbade
  (`no existing theme.css rule may change`), and a scope-widening tidy is how a two-file
  task becomes a review problem. **Note the `2px` in the padding has no token** -- either
  a `--gap-2xs` gets added or the merged rule keeps one literal honestly.

- **Verify MiniMax's seed mapping the way ACE-Step's was verified.** All three addresses its
  profile names are link-fed (MCP-SURFACE 18.5); `audit_slots` reports them `unchecked` because
  they are subgraph interiors. Needs one MiniMax generation and a read of
  `GET /history/<prompt_id>`. Until then MiniMax's seed is unverified, not working.
- **Give `InputSpec::Seed` a declared range.** The ACE-Step template's seed goes through a
  `PrimitiveInt` capped at `i64::MAX`, while `KSampler.seed` accepts the full `u64`
  (MCP-SURFACE 18.4). Nothing in the profile schema can express that today; validation catches
  an over-range seed, so this is a UI-quality issue rather than a correctness one.

- **Click the Install button once, on a machine missing a model.** `models_install` and
  `models_progress` are the only Tauri commands in the wizard never exercised through the UI:
  the 18.5 GiB install ran the same `download_model` calls they wrap, but the click-through
  happened afterwards, with the models already present, so the button was never offered. The
  wrappers are covered by unit tests and by construction, not by a click.
- **No test feeds a `config.json` without `schema_version`.** Found by a control mutation while
  reviewing T-506c-a: deleting `#[serde(default = "default_schema_version")]` breaks nothing,
  because every fixture in `config.rs`'s tests carries the key. The default is real behaviour a
  user hits on a hand-edited file; it is simply unpinned. One line in an existing test, not worth
  its own task, but worth not rediscovering. (The same run confirmed the `#[serde(default)]` on
  the file's `Option` fields is **stylistic** -- serde already defaults a missing `Option` to
  `None` -- so those attributes carry no guarantee, and a test is the only thing that does.)
- **Enforce the ASCII rule in `npm run gate` and CI**, rather than in prose. It has cost a
  review round on five consecutive tasks; executors have been right about it every single time,
  and a sweep at T-111 found five pre-existing violations that earlier reviews had missed. The
  rule is "ASCII in code and comments; UI strings may use Unicode", so the check must exempt
  rendered strings — `app/src/views/CoverArt.tsx` holds a legitimate one.
- **Styling debt lives in [docs/CSS-TODO.md](docs/CSS-TODO.md)**, not here -- presentation
  gaps found while clicking through a feature, written down at the moment they are noticed
  so the Phase 5 polish pass is not a rediscovery exercise. The scrollbar entry was paid
  early by T-407 (2026-09-01); currently: the streamed-reasoning panel.
- Album lists → bulk send-to-mastering once mastering's bulk import lands (owner-stated future feature).
- latentPlayer integration (library hand-off) once player matures.
- Audio-to-audio flows (cover/remix/extend) for models that support it — profiles already leave room via `inputs`.
- Community profile sharing (import a model profile JSON from URL).
- In-app "what's new in models" surface — periodic `search_models` diff against catalog. Graceful upgrade UX sketched in ARCHITECTURE §10 step 2.

## Session log

### 2026-08-23 — planning through Phase 0 (one long session, Claude)
Repo went from empty to `phase0-done` in a single session. Condensed, because the durable
decisions live in the log above and the per-task detail in `tasks/phase-0.md`:

1. **Planned** the app from the owner's brief: researched Comfy MCP and the 2026 open
   music-model landscape, wrote README/ARCHITECTURE/CONVENTIONS/WORKFLOW/AGENTS,
   docs/RESEARCH.md, docs/MODELS.md, the roadmap and Phase 0 briefs.
2. **Verified against the live install** rather than the docs, which rewrote parts of the
   plan: local and cloud comfy-mcp are different tool surfaces, slots are the parameter
   mechanism, ACE-Step has no negative prompt, the LoRA loader is core
   `LoraLoaderModelOnly`, and the shipped template writes lossy MP3. See
   docs/MCP-SURFACE.md — **the authority for anything MCP**.
3. **Built Phase 0**: scaffold, nav shell, `create-core` (profile schema + domain types),
   `library` (config + keychain), five Tauri commands, the frontend bridge and store, CI,
   and a cross-language wire fixture.
4. **Closed it** with the T-006 milestone, which caught a broken fresh clone that five
   green CI runs had missed.

**What the next session should carry forward** (each one cost something to learn):
- Briefs for the executor lane need **full reference code** plus, per test, the **invariant
  it protects**. The one prose-spec brief (T-002) came back not compiling; every brief with
  reference code needed only `cargo fmt`.
- A brief that names a *mechanism* produces a test blind to its purpose. Happened twice —
  T-003's seed test and T-004b's fixture import. Say what must fail, not what to write.
- **Verify third-party surfaces by compiling and running them**, in a throwaway crate
  outside the repo. That method caught keyring's non-default macOS backend and serde's
  `"open_ai_compat"` string — both invisible to review, both would have shipped.
- Aider runs with `--no-auto-commits` and never commits; it once pushed two commits past a
  failing build.
- CI must exercise the **documented** setup path (WORKFLOW §4b).

### 2026-08-23 (later) — Phase 1 opened: `rmcp` verification (Claude, architect)

Session ritual first: PROJECT.md and ARCHITECTURE.md checked against `git log` — no drift,
tree clean. Then the one blocking item at the top of `tasks/phase-1.md`.

1. **Verified `rmcp` the Phase 0 way** — two throwaway crates outside the repo, compiled and
   run against the owner's live `comfy-mcp`. All five questions answered; findings in
   docs/MCP-SURFACE.md §8 and summarised in the decisions log above.
2. **Prototyped `mcp-bridge` itself** rather than stopping at API notes: `ComfyError`,
   `LocalComfy::connect/call/health/stats/shutdown`, slot-address splitting, error-slug
   parsing. It passes `clippy -D warnings` under the workspace's edition 2021 and runs
   clean against the live server, so **T-101's brief carries code that is known to compile**
   — the Phase 0 lesson that prose-spec briefs come back broken.
3. **Wrote [tasks/t-101-brief.md](tasks/t-101-brief.md)**, ready to run.

**Carry forward:**
- The two throwaway crates are gone with the scratchpad; §8 is the durable record. Anything
  it does not say about rmcp is unverified, including the streamable-HTTP transport a cloud
  backend would need.
- `list_workflow_slots` on the frozen MiniMax fixture returns **24 of 25 addresses in
  subgraph form**. T-103's warning is now a measurement, and the rule is concrete: split a
  slot address on the **last** `.`, because node ids contain `/` but never `.`.
- The verification paid for itself twice over. "A failed tool call returns `Ok`" and "results
  are JSON-in-text" are both invisible in review and both would have produced a bridge that
  silently reports success — the same class of finding as Phase 0's keyring backend.

### 2026-08-23 (later still) — T-101 landed

Aider transcribed the brief faithfully: the diff touched only the listed files, and the one
gate failure was `cargo fmt` on my hand-formatted reference code — the same outcome Phase 0
recorded for every reference-code brief. Review then found **three things the brief got
wrong or left unowned**, none of them the executor's doing:

1. **`parse_error_code` scanned for the first `[`, but comfy-mcp puts the workflow path
   ahead of the slug.** A file under `my [demo] songs/` parsed as the code `demo`;
   `My [Demo] Songs/` swallowed the slug entirely. Fixed post-Aider by anchoring on the
   literal ` failed [`, with a test carrying that path. Nothing branches on `code` yet, but
   T-110 will map it to a remedy, so a wrong slug would have sent users to the wrong fix.
2. **T-101's flagship invariant shipped untested.** `call()`'s `Ok(is_error: true)` branch
   needs a transport to exercise, so it could not be covered in T-101 — it is now the first
   thing T-102's mock rig owes, written into that task.
3. **Nothing in any phase file owned the session log.** ARCHITECTURE §3 requires redacted
   tool-call logging and CONVENTIONS requires the child's stderr in it, but no T-number
   claimed either, and `TokioChildProcess::new` silently discards stderr. Now **T-102b**.

**Carry forward:** reference code in a brief must be run through `cargo fmt` before it ships,
not just clippy. And the review question that earned its keep here was not "does this match
the brief" — it did — but *"what did the brief fail to ask for?"* All three findings were
mine, upstream of the executor.

### 2026-08-24 — T-102 landed; the rig can now see requests

Aider transcribed the brief exactly; `cargo fmt` was again the only gate failure, now the
third run in a row, so WORKFLOW §1 gained a hard rule rather than another note: **reference
code goes through `cargo fmt` before it ships in a brief.** Compiling it is not enough — the
executor copies hand-formatting faithfully.

Review found one gap, again in the brief rather than the run. **The rig could verify
responses but not requests.** Every test served canned data and checked the decode; nothing
observed what the bridge *sent*. comfy-mcp rejects a misnamed argument outright — `path`
where it wants `workflow_path` (docs/MCP-SURFACE.md §8.7, proven live) — so a T-103 wrapper
misspelling one would pass the entire offline suite and fail only against a real server,
which is the failure this rig exists to prevent. `spawn_mock` now returns a `RecordedCalls`
log, with a test asserting the tool name and argument names go out verbatim; mutating `call`
to rename `workflow_path` → `path` fails that test and no other.

**Carry forward:** mutation-testing the two or three tests a task actually turns on has now
paid three times — it caught a test that passed for the wrong reason in T-102's own brief,
and confirmed both `is_error` guards and this one. It costs one edit and one `cargo test`.

### 2026-08-24 — T-103 split and T-103a landed

T-103's six tools were captured live in one pass (**MCP-SURFACE §9**) and the task split in
two, since six wrappers exceeds the ~400-line rule. T-103a (templates) is in; T-103b (slots,
writes, validation, notes) is fully researched and briefable without further live work.

**The fmt rule from T-102 held.** The reference code I shipped was `cargo fmt`-clean and the
run's only formatting failure was in a test body Aider composed itself — a much smaller
surface than the three prior runs.

Review found two gaps, both mine:

1. **`LocalCheck` did not survive its own round trip.** It reads comfy-mcp's
   `checked`/`runnable` but serialises a `state` tag for the frontend, so
   `Some(true)` → serialise → deserialise gave **`None`, silently** — the tri-state
   misreporting its own output, which is the exact failure it exists to prevent. Latent
   today, but CONVENTIONS requires boundary types to round-trip their fixtures (the T-004b
   pattern) and T-110 will mirror this one in TypeScript. `RawLocalCheck` now accepts both
   shapes, with a test across all three arms.
2. **`get_template` and `TemplateDetail` shipped untested** — my brief listed eight tests and
   none touched them. Covered now, including that a `get_template` row has no `api` field and
   must default rather than fail the decode.

**Carry forward:** when a type deserialises from one shape and serialises to another — which
`#[serde(from = ...)]` plus `#[serde(tag = ...)]` guarantees — assume it does not round-trip
until a test says otherwise. And check the brief's own test list against the public surface
it added: both times now, the untested thing was the one the test list simply forgot.

### 2026-08-24 — T-103b landed; two process failures of mine, both fixed

T-103 split again — T-103b is slots and writes, T-103c is validation and notes, still
unbriefed but fully researched (§9.2, §9.3, §9.6 need no more live capture).

`set_slots` sends `stdout: false` and structured overrides, and **verifies its own write**,
because both ways it can fail look like success in the payload. All three guards were
mutation-tested: flipping `stdout` to `true`, dropping the verification, and swapping in the
coercing string override form each fail exactly their own test and nothing else. Coverage
was complete first time — the test-list-versus-public-surface check from T-103a worked.

One design decision got checked against reality rather than assumed: `set_slots` errors when
an address is missing from `applied`, which would be wrong if comfy-mcp reported only
*changed* values. It does not — re-sending two addresses at the values they already held
returned both in `applied` (§9.1). That matters because the app sends the whole parameter set
whenever the user edits one field, so most addresses in a real write are no-ops.

**Two mistakes of mine this round, both worth not repeating:**

1. **The T-103b launch command omitted `--read` for `error.rs` and `local.rs`**, though the
   reference code constructs `ComfyError` variants and `impl`s on `LocalComfy`. Aider stopped
   and asked for one — the footer rule working. Accepting that prompt would have added the
   file as **editable**, widening the diff past the brief; the fix belonged in the launch
   command. Now a rule in WORKFLOW §3.
2. **I committed the aborted run's partial `slots.rs`**, non-compiling, under a docs message —
   `git add -A` swept it in. Worse, the commit was chained as
   `npm run gate | head -4 && git add -A && git commit`, and `head` exits 0 whatever the gate
   did, so the `&&` was gating on `head` rather than on the build. Undone with a soft reset
   (it was unpushed). **Gate runs now capture the exit code explicitly**
   (`npm run gate > log 2>&1; echo $?`) instead of being piped into anything.

**Carry forward:** never pipe the gate into `head`/`grep` in the same chain as a commit — the
pipeline's exit status stops being the build's. And `git add -A` is wrong whenever an
executor run was interrupted; stage the intended paths.

### 2026-08-24 — T-103c briefed; handoff point

[T-103c's brief](tasks/t-103c-brief.md) is written and ready to run. Its reference code
compiles, is `cargo fmt`- and clippy-clean, and its verdict logic was exercised across all
four cases first. It closes the T-103 split.

**Where `mcp-bridge` stands.** It can connect to `comfy-mcp` over stdio, call any tool, and
decode templates and slots into typed results — 33 tests, none needing a live server. Nothing
is wired to Tauri or the UI yet; that starts at T-104.

**What a new session most needs to know**, beyond the read order in AGENTS.md:

- **docs/MCP-SURFACE.md is the authority for anything comfy-mcp.** §8 is the Rust client
  (rmcp), §9 the template/slot surface. Both were captured by running the real server. The
  cloud documentation names different tools and is not a guide. Do not brief against memory
  or model cards — the standing rule that has now paid off in every single task.
- **Three traps on this surface are silent**, and each is guarded in code with a test that was
  mutation-checked: a failing tool call returns `Ok` with `is_error: true` (§8.3);
  `set_workflow_slot` does not write unless told to (§9.1); `validate_workflow` can report
  `valid: true` having examined nothing (§9.3). Assume the next tool has one too.
- **The review question that keeps finding things is not "does this match the brief"** — it
  has matched every time — but *"what did the brief fail to ask for?"* Four of the five
  review findings so far were defects in the brief, upstream of the executor. Check the
  brief's test list against the public surface it added.
- **Mutation-test the two or three tests a task turns on.** One edit, one `cargo test`. It has
  caught a vacuous test inside a brief, and confirmed six guards since.
- **Unbriefed and unowned:** T-102b (session log + child stderr — ARCHITECTURE §3 requires it,
  no task claimed it until the T-101 review) and everything from T-104 on.

### 2026-08-24 — T-103c landed; the template/slot surface is complete

Aider transcribed the brief faithfully and the diff touched only the two listed files
(`preflight.rs` new, `lib.rs` +2). The run's single gate failure was **two unused imports**
(`Value`, `NoteList`) in the test module — the executor imported types the tests never
reference, since `json!(...)` and `serde_json::from_value` infer them. Fixed directly; this is
the executor-imports-it-doesn't-use variant of the recurring formatting defect, smaller than
the prior three runs' single-issue failures.

Review did its own work this round rather than the brief's: **mutation-tested three guards**,
each failing exactly its own test and nothing else —
1. `Verdict::Vacuous` requires **both** `converted_from_ui.is_none()` and a `non_node_key`
   warning. Dropping the second condition fails `test_verdict_is_valid_for_an_api_format_graph`
   (the false-positive guard), confirming the brief's explicit warning that requiring only the
   missing field would condemn every API-format workflow — which is the format the app's own
   pipeline produces.
2. `node_id_to_instance` translating `:`→`/`. A no-op translation fails
   `test_node_id_translates_to_a_slot_instance` only.
3. `Validation::spends_credits` field presence. Removing the field is a **compile error** at
   the test's assertion site — stronger than a runtime failure: the product rule (T-104 gates
   running on this) cannot be silently dropped.

The untrusted-note boundary needs no mutation: both wrappers are pure `self.call(...)`, so
there is no text processing to break; the byte-identical `text == text` assertion guards the
verbatim-relay contract by construction. 43 tests in `mcp-bridge` now, none needing a live
server.

**Where `mcp-bridge` stands.** The template/slot surface is complete: connect, call any tool,
and decode templates, slots, validation verdicts, and notes into typed results. Nothing is
wired to Tauri or the UI yet; that starts at T-104.

**Carry forward:**
- The T-103 split paid off — three sub-tasks each landed with a single small, fixable defect
  rather than one ~1200-line diff. Keep splitting any task over the ~400-line rule.
- **T-102b and T-104 are the next two briefs to write.** T-104 is where the deferred
  `ComfyBackend` trait decision comes due (async fns in traits aren't object-safe; decide
  dyn-vs-enum when a backend first enters Tauri managed state, not around a single impl).
  T-102b is smaller and unblocks packaged-build diagnostics: `LocalComfy::connect` still
  inherits stderr, so comfy-mcp's output vanishes in a shipped app.

### 2026-08-24 — T-102b briefed (session log + redaction), split from stderr capture

Wrote [tasks/t-102b-brief.md](tasks/t-102b-brief.md). The original T-102b ("session log +
child stderr") came to ~565 lines of diff once the full reference code was written, so it is
split the T-103 way: **T-102b** delivers the `SessionLog` (rotating NDJSON) and structural
`redact`, wired into `LocalComfy::call`; **T-102c** delivers stderr capture and free-text
redaction (`redact_line`). `tasks/phase-1.md` records both.

**Verified the way the brief's rule requires, not from memory.** The whole thing was built in a
throwaway crate outside the repo and compiled against the *actual* rmcp 3.1.4 source: 20 tests
pass, `cargo fmt`-clean, `clippy -D warnings`-clean. Two facts worth carrying forward:

1. **`TokioChildProcess::builder(cmd).stderr(Stdio::piped()).spawn()` returns
   `(TokioChildProcess, Option<ChildStderr>)`** — confirmed against `child_process.rs`, not the
   MCP-SURFACE note alone. The stderr half (T-102c) is now safe to brief without re-verifying.
2. **Redaction is two layers, and only one ships here.** `redact` is *structural*: it walks JSON
   and replaces values under secret-*named* keys (`api_key`, `token`, …), matched on whole words
   so a real control name like `keyscale` is never hit. That is the layer with a crisp,
   testable invariant ("a secret argument never reaches the file"). Free-text redaction for
   stderr is T-102c. **Documented residual:** a secret embedded in free text or split across an
   array (ComfyUI's `system_stats` `argv`) is not caught by structural redaction — surfaced in
   the brief as a known limitation, mitigation upstream (T-110 launches ComfyUI without secrets
   on argv).

**Rotation pitfall caught by compiling on Windows, not by reading:** `fs::rename` does not
overwrite an existing destination on Windows, so a second rollover would silently keep
appending to the current file while resetting the byte counter. The log removes the previous
`.1` before renaming — the one previous generation is the whole rotation scheme, documented in
the brief.

### 2026-08-24 — T-102b landed

Aider transcribed the brief faithfully; the diff touched exactly the four listed files and the
executor's one hand-written test was *stronger* than my reference (it asserts both the `call`
and `result` entries plus the `ok` flag, not just the secret's absence). `mcp-bridge` is now 49
tests, all offline.

**The single gate failure was mine, not the executor's.** `cargo fmt --check` rejected
`from_transport_with_log`'s `().serve(transport).await.map_err(...)` chain, which I had written
multi-line in the brief's reference code. The scratch crate was fmt-clean; I re-typed the brief
from an earlier draft instead of copying the formatted file, so the rule "reference code goes
through `cargo fmt` before it ships in a brief" was followed for the crate and violated for the
brief itself. Fixed with a one-line collapse. The rule's real lesson: **copy the reference code
out of the fmt-clean scratch file verbatim — do not re-type it.**

**Mutation-tested the guard that matters:** deleting `redact(...)` from `log_call` fails
`test_call_logs_call_and_result_to_the_session_log` on `!raw.contains("sk-secret")` and nothing
else — the "a secret never reaches the file" invariant is genuinely enforced, not asserted.

**One branch remains untested, noted for later:** `call`'s transport-error path
(`call_tool` returning `Err`) logs `log_result(tool, false, …)` but no test triggers a transport
error — the mock always answers. It is a best-effort log line (the error still propagates
correctly via `Err(e.into())`), so it is low-risk, but it is the only part of the new surface
without a test. Fold a transport-abort mock case into T-102c if convenient, or leave it — it
would only lose a diagnostic line, never change behavior.

### 2026-08-24 — T-102c briefed (stderr capture + free-text redaction)

Wrote [tasks/t-102c-brief.md](tasks/t-102c-brief.md), closing the T-102b split. It captures
`comfy-mcp`'s stderr via `TokioChildProcess::builder(cmd).stderr(Stdio::piped()).spawn()`, drains
it on a cancellable task, and adds `redact_line` for free text. It also **folds in the
transport-abort mock case** flagged at the T-102b review.

**The new mock case was built and run, not assumed — and it was the one thing I had not verified
before this session.** `Reply::Hangup` closes the duplex without answering; I confirmed in the
throwaway crate that this makes rmcp's `call_tool` return `Err` (a `ServiceError` →
`ComfyError::Transport`) rather than hang, and that `call` logs it as `ok: false`. So the one
untested branch from T-102b is now covered by a test that fails if the `log_result(false, …)`
line in `call` is deleted. 26 tests in the scratch crate, `cargo fmt`- and clippy-clean.

**Carry forward:** the T-102b fmt lesson held — this brief's reference code was copied verbatim
from the fmt-clean scratch file (the `spawn_stderr_drain` signature is wrapped the way `cargo fmt`
leaves it), so the recurring "reference code wasn't fmt-clean" defect should not recur here.

### 2026-08-24 — T-102c landed; and I broke my own fmt rule, again

Aider transcribed the brief faithfully — the diff touched exactly the four listed files and its
hand-written `redact_line`/drain tests were again stronger than my reference (they assert the full
redacted output, not just the secret's absence). `mcp-bridge` is now 55 tests, all offline.

**The same fmt defect I recorded one task ago came back, and this time it was three places in my
own reference code, not one.** `cargo fmt --check` rejected the `connect` builder chain, the
`().serve(...)` chain in `from_transport_with_log`, and the mock's `let reply = …` line — all of
which I had re-typed multi-line in the brief after running `cargo fmt` on the scratch. The scratch
was fmt-clean; the *brief* was not. The prior session's lesson ("copy from the fmt-clean scratch
file verbatim") was written down and I still didn't follow it: I reconstruct reference code from
my `write`-tool drafts, which are pre-`cargo fmt`. The fix is procedural, not a reminder: after
`cargo fmt` in the scratch, **re-read the files and paste from that**, never from memory or the
draft. A fourth fmt defect in the executor's *own* test body (`test_log_stderr…`'s long
`assert_eq!`) is the smaller, already-seen variant — the executor composing test code.

**Mutation-tested the flagship guard, now in the landed tree:** deleting the
`log_result(false, …)` line in `call`'s transport-error branch fails
`test_transport_error_is_logged_as_a_failed_result` on `entries.len() == 2` and nothing else — the
T-102b gap is genuinely closed, not just covered by a test that happens to pass.

**Two things the brief correctly left untested, both by design:** `connect`'s real child spawn
(the no-live-process rule; `drain_stderr` itself is exercised via a `duplex`), and `shutdown`'s
abort of the drain task (needs a real child). Both are live-only; the drain also self-terminates
via EOF on drop, so the abort is belt-and-suspenders, not the only safety net.

### 2026-08-24 — T-104 planned: trait re-deferred, job surface half-captured

Planned T-104 (job lifecycle + event pump) and surfaced the two decisions it hinges on. Owner
confirmed both: **defer the `ComfyBackend` trait again**, and **capture the run/job/fetch shapes
via fast-fail** — which turned out to be only half-possible, so the rest is deferred to a
"Before T-104a" step.

**Trait re-deferred.** Recorded in the decisions log and ARCHITECTURE §3 (now marked a sketch).
The concrete reasons, in order of weight: still one impl; the ARCHITECTURE sketch has drifted from
landed methods; MCP-SURFACE §1 proves local/cloud are different surfaces, so the eventual seam is
more likely `enum Backend { Local, Cloud }` than a 17-method trait. Tauri managed state will hold
`Arc<LocalComfy>` concretely.

**Live capture, the error half.** Zero-cost against the running server (comfy-cli 1.16.0, ComfyUI
v0.33.3): argument names (`workflow_path`/`wait`, `prompt_id`, `out_dir`) and error slugs
(`workflow_not_found`, `workflow_unknown_nodes`, `prompt_not_found`, `download_job_not_found`) plus
`job(action="queue")`'s `{host,port,where,scope,count,jobs[]}`. Recorded in **MCP-SURFACE §10**.

**The one finding that reshapes T-104a: `run_workflow` pre-validates.** A workflow with a missing
checkpoint and no output node was rejected with `[workflow_unknown_nodes]` *before* queueing — so
a fast-fail never yields a `prompt_id`, and the run wrapper's error granularity comes from
comfy-cli, not `/prompt`. (This also makes ARCHITECTURE §7 step 4's pre-submit `validate_workflow`
partly redundant for the run path.)

**The success half is genuinely blocked here:** this box has no image checkpoint (`checkpoints`
empty — only ACE-Step/MiniMax music/video models), so capturing `run_workflow`'s `prompt_id`
envelope, `job(status)` running/success, and `fetch_outputs` with files needs a real music
generation or a small image checkpoint install. Deferred to "Before T-104a" in phase-1.md, with
the two ways to satisfy it named.

**Carry forward:** "fast-fail capture" presumed the failure happened at execution, where a
`prompt_id` would still exist. It happened at validation instead — a reminder that the shape of a
tool's failure is itself part of the surface to verify, not assume.

### 2026-08-24 — success shapes captured; T-104a briefed

Owner green-lit the capture; I ran a real short ACE-Step 1.5 turbo generation (duration set to
10 s via `set_workflow_slot`) and captured the full run→poll→cancel→fetch path with an actual MP3.
Recorded in **MCP-SURFACE §10.3–10.6**, and [tasks/t-104a-brief.md](tasks/t-104a-brief.md) written
with the shapes folded in. Verified the reference code in the throwaway crate (35 tests, 9 new,
`cargo fmt`/clippy-clean) — and this time copied it verbatim from the post-`cargo fmt` file, so the
recurring fmt defect should not recur.

Three shapes worth carrying forward, each the kind of thing a model card would get wrong:

1. **Terminal status is `"completed"`, not `"success"`.** Also, the status shape carries **no
   `progress`/`total` number** on comfy-cli 1.16.0 — T-104b's pump polls `status` + `outputs`, not
   a percentage.
2. **`run_workflow`'s result is an envelope**, not a bare id: `{workflow, status:"queued",
   prompt_id, client_id, outputs, elapsed_seconds, host, port, state_file, watcher_spawned}`.
   `prompt_id` is the handle; `state_file` is what `fetch_outputs` reads back.
3. **`job(action="cancel")` is racy** — with the model cached, a second run completed before the
   cancel landed, so there is no `"cancelled"` status to rely on; the app reads `found`/
   `queue_delete_ok`/`interrupt_ok`. And the *failure* shape (`error` non-null) was not reproduced
   — `JobStatus.error` is `Option<Value>` and `is_terminal` marks `"error"`/`"failed"` as inferred.

`mcp-bridge` now spans the whole comfy-mcp surface from health through run/job/fetch; T-104b (the
Tauri pump) is the last wiring step before generation reaches the UI.

### 2026-08-24 — T-104a landed

Aider transcribed the brief exactly; the diff touched only the two listed files and the fmt rule
finally held — the reference code was copied from the post-`cargo fmt` scratch file, so this was
the first run in four with **no** fmt defect. `mcp-bridge` is now 64 tests, all offline.

The one transcription difference is an improvement, not a defect: the executor dropped the
non-ASCII `§` from my doc comments (`"ARCHITECTURE §3"` → `"ARCHITECTURE 3"`, `"MCP-SURFACE §10.4"`
→ `"MCP-SURFACE 10.4"`), which matches the crate's existing comment style and the ASCII-in-comments
rule better than my reference did.

**Mutation-tested the headline guard:** rewriting `is_success` to key on `"success"` instead of
`"completed"` fails `test_completed_is_terminal_and_success` on `assertion failed:
status.is_success()` and nothing else — the `"completed"`-not-`"success"` finding is enforced in
the landed tree, not just asserted. This matters precisely because the live capture is the only
place that fact is recorded; a pump written later from memory would key on `"success"`.

**No new "what did the brief fail to ask for" findings.** The two honest gaps are the ones the
brief already carried and encoded: the failure shape (`error` non-null) is `Option<Value>` with
`"error"`/`"failed"` inferred, and `job(action="wait"|"watch")` is deliberately unwrapped (T-104b
decides how the pump blocks). `mcp-bridge` is feature-complete for the whole comfy-mcp surface;
T-104b wires it to Tauri.

### 2026-08-24 — T-104b briefed (Tauri managed state + event pump)

Wrote [tasks/t-104b-brief.md](tasks/t-104b-brief.md). `src-tauri` gains a `ComfyState` managed
state (`Arc<LocalComfy>` + a map of active pump abort-handles), `connect_comfy` / `run_workflow` /
`cancel_job` commands, and a `poll_until_terminal` pump that re-emits `job://progress|done|failed`.
Frontend bridge + jobs store + queue panel is a follow-up, not this brief.

**Verified the tauri 2.11 surface from source, not memory** (the CONVENTIONS rule, first time it
applies to tauri rather than rmcp/comfy-mcp): `Emitter::emit<S: Serialize + Clone>`,
`async_runtime::spawn -> JoinHandle` (with `.inner().abort_handle()` for the stored
`tokio::task::AbortHandle` and `.abort()`), and `#[tauri::command]`'s injected `AppHandle`/`State`
params. The reference code compiles against the real `tauri` + `mcp-bridge` in a throwaway crate,
6 tests pass, `cargo fmt`/clippy-clean.

**Two design points worth carrying forward:**

1. **The pump is a pure function, the Tauri glue is thin.** `poll_until_terminal` takes the
   status source and the emit sink as closures, so the meaningful logic (loop, terminal-vs-progress
   split, error propagation) is unit-tested with a canned status sequence — no live ComfyUI, no
   window. `terminal_outcome` maps the terminal result to done/failed and is pure too. The
   `monitor_job`/command layer is just `app.emit` + `spawn` + a registry, verified by compilation.
2. **`poll` takes `String`, not `&str`.** An owned id lets the `async move` closure be `'static`,
   which `async_runtime::spawn` requires — the borrow version would not compile. This is the kind
   of thing that reads as a nitpick in a brief and is a hard compile error in the run.

### 2026-08-24 — T-104b landed

Aider transcribed the brief exactly; the diff touched only the three listed files (plus the
`Cargo.lock` tokio entry). `src-tauri` now has 7 tests (6 new), fmt clean — the fourth consecutive
run with no fmt defect.

**Mutation-tested the pump guard that matters:** swapping `on_update` ahead of the terminal check
makes `test_poll_emits_non_terminal_and_returns_terminal` fail — the terminal status is genuinely
*not* emitted as progress, so a job can't be double-reported (once as `job://progress`, once as
`job://done`). The `terminal_outcome` mapping (completed→done, error→failed, poll-error→failed) is
pure and its three tests cover every arm.

**No new "what did the brief fail to ask for" findings.** The one thing the brief scoped out — the
frontend bridge + jobs store + queue panel that consumes these `job://*` events — is now flagged in
the snapshot as **unassigned and in need of a T-number** (the T-102b pattern: a requirement no task
owns). The `outputs` method (T-104a) is also not yet called by anything; the §7 pipeline downloads
outputs at completion, which is T-107+ territory.

**A process note on my own review:** I used a PowerShell `-replace` with `\n` inside single quotes
to revert a mutation, which does not interpret `\n`, and briefly dropped the terminal check before
the `edit` tool fixed it. The tree was re-verified green before commit — but the lesson is to use
the `edit` tool for reverts, never ad-hoc regex on multi-line Rust.

### 2026-08-24 — T-104c briefed (frontend jobs bridge + store + queue panel)

Closed the gap T-104b left, as [tasks/t-104c-brief.md](tasks/t-104c-brief.md): the typed
`bridge/jobs.ts` wrappers (invoke + `listen`), a `useJobsStore` queue with a pure `applyJobEvent`
fold, and a `JobQueue` component in AudioStudio.

**Verified the frontend the same way the Rust has been — by running it, not recalling it.** The
`@tauri-apps/api` v2 `listen<T>`/`UnlistenFn` signatures were read from `node_modules` (not memory),
and the reference code was written into the repo, gated (`tsc -b` clean, `oxlint` 0 warnings, 21
vitest tests / 9 new, `vite build`), then reverted so the brief is the only artifact. Two facts
worth recording:

1. **The `job://` event name is legal on both sides.** Tauri validates event names to
   `alphanumeric + - / : _` — the same charset in the Rust `is_event_name_valid` and the frontend
   `listen` docs. This was worth checking explicitly: had `://` been rejected, T-104b's `emit`
   calls would have silently no-op'd and every later job would have streamed into the void.
2. **The frontend test seam is `vi.mock` at the module boundary** — the store test mocks
   `../bridge/jobs` (its own module), the bridge test mocks `@tauri-apps/api/event` to pin the
   three event-name strings. The `mock`-prefixed hoisted-variable convention is the one
   `state/config.test.ts` already uses, so the mock factory can see its variables.

**The one risk the brief can't remove:** the event-name spelling is the only place the frontend and
Rust must agree by string, and it is only pinned by a mock, not a shared fixture (events are
one-way; there is no round-trip). A producer live smoke check at T-113 will confirm end to end.

### 2026-08-24 — T-104c landed

Aider transcribed the brief exactly — all seven files match the reference, `tsc`/`oxlint` clean,
21 vitest tests (9 new), `vite build` green. The generation path is now wired end to end at the
plumbing level: connect → run → poll → events → store → queue panel. What is still unwired is the
*pipeline* that produces a workflow to run.

**One finding, from asking "what did the brief fail to ask for":** a submission/event race. `run`
adds the job to the store as `"queued"` only after `run_workflow` resolves, but the backend spawns
its monitor before returning and the monitor's first poll is immediate — so a `job://done`/`failed`
could in principle arrive before the store has the id, be dropped by `applyJobEvent`'s ignore-unknown
rule, and leave the job stuck at `"queued"` forever. **Practically benign:** the window is the ~ms
IPC round-trip, and a real music job cannot go terminal in it (model load alone is seconds;
`run_workflow` pre-validation already rejects the common instant failures before any monitor is
spawned). The `"ignores unknown id"` rule itself is the right call — a stray event must not fabricate
a phantom job. Recorded rather than fixed because the robust fix (upsert on terminal events + a
non-regressing `run` set) changes a deliberate semantic, and the app never submits sub-10 ms jobs.
Revisit only if a fast terminal path ever appears.

**Carry forward:** this closes the "unassigned frontend jobs" gap T-104b flagged. The
bridge/store/queue seam (T-104c) is now the template for every later frontend surface: invoke/listen
wrapped in `bridge/`, state in a Zustand store with a pure fold, `vi.mock` at the module boundary in
tests. Next is **T-105** (models) back on the phase order.

### 2026-08-24 — T-105 planned and split; models surface captured

Captured the whole models surface live for T-105 and wrote [t-105a-brief.md](tasks/t-105a-brief.md)
+ [t-105b-brief.md](tasks/t-105b-brief.md) (split for the ~400-line rule, the T-103 pattern).
Recorded in **MCP-SURFACE §11**.

**The headline finding: `search_models` has THREE shapes, not two.** The same tool returns
`folders: [{name, subfolders}]` with no args, `files: [{name, pathIndex}]` with `folder=`, and
`rows: [{name, type, tags, …}]` with `query=`. The folder/query distinction was already flagged in
the phase file; the third (list-folders) mode and the **camelCase `pathIndex`** are new, and the
query rows' registry fields (`base_model`, `trained_words`, `source_url`, `preview_url`, `size`,
`id`) are **always null on the local surface** — so `ModelHit` models only `name`/`type`/`tags`.

**Two download facts worth carrying forward:** `download_model`'s `filename` is *effectively*
required when the URL does not end in the file name (`[missing_argument]`), and `download` returns
one shape for `status`/`wait`/`cancel` with terminal `"failed"` verified, `"completed"` inferred
(the bogus URL failed and comfy-cli cleaned up its own partial — no junk left, but also no
completed-shape capture). The download progress UI that will stream this is T-111, not here.

**Carry forward:** the "verify the exact shape, not just the tool" discipline caught the
`pathIndex` camelCase and the third search shape — both invisible to a review that trusts the
`search_models` name alone. This is the MCP-SURFACE §8.5 "24 of 25 subgraph addresses" lesson again:
the payload's real shape is the contract, and it is only learned by running the server.

### 2026-08-24 — T-105a landed; and the fmt defect came back, a fifth time

Aider transcribed the brief exactly; the diff touched only the two listed files and the executor
again dropped the non-ASCII `…`/`⚠` from doc comments (the ASCII-in-comments improvement, consistent
with T-104a). `mcp-bridge` is now 70 tests, all offline.

**The one gate failure was mine, and it is the recurring defect's clearest instance yet.** My
brief's `lib.rs` reference wrote the `pub use models::{…}` re-export multi-line, but `cargo fmt`
collapses it to one line (it fits under 100 chars). I had copied the new `models.rs` verbatim from
the post-`cargo fmt` scratch — and re-typed the `lib.rs` re-export from the pre-`cargo fmt` draft.
So the rule narrows from "copy from the fmt-clean scratch file" to **"run `cargo fmt` in the
scratch, then copy EVERY touched file — including the `lib.rs` re-export — from the post-fmt
state; `use`/`pub use` lines are code too." Five times now; the fix is to treat the scratch's
post-fmt state as the single source, not my write-tool drafts.

**The decode guards are genuinely armed** (reasoned, not re-run): `test_folder_decodes_files_with_path_index`
feeds the real `"pathIndex": 2` JSON, so a wrong `#[serde(rename)]` makes `path_index` default to
`0` and fails the `== 2` assertion; `test_search_decodes_rows_with_type` does the same for the
`type` → `ty` rename. Neither could pass for the wrong reason.

### 2026-08-24 — T-105b landed; the fmt rule finally held for a full run

Aider transcribed the brief exactly; `download.rs` is byte-identical to the reference and
`mcp-bridge` is now 74 tests. **The first run in six with no fmt defect** — my T-105b `lib.rs`
reference had the re-export on one line, so the tightened rule (copy every touched file from the
post-`cargo fmt` scratch) worked when actually followed.

The one fix-up was cosmetic, and mine in origin: I wrote "alphabetical, between `error` and `jobs`"
in the brief, but `download` sorts *before* `error`, so the executor's `mod download;` landed
correctly at the top while `pub use download` landed after `pub use error`. Moved it for
alphabetical consistency. Zero functional impact — a reminder that `mod`/`pub use` ordering is a
convention the brief should pin precisely, not hand-wave at.

**The terminal-semantics guard is genuine:** `test_download_state_is_terminal_and_success`
constructs `DownloadState` literals directly (no transport), so `"failed"` → terminal-but-not-
success and `"completed"` → terminal-and-success are asserted exactly; a regression in either arm
fails the test. `mcp-bridge` now covers the full comfy-mcp surface except `nodes` (T-106).

### 2026-08-24 — session closed; handoff to the next one

**State:** Phase 1 is a little over half done. Landed: T-101, T-102, T-102b, T-102c, T-103a/b/c,
T-104a/b/c, T-105a/b. `mcp-bridge` wraps the entire comfy-mcp surface **except `nodes`** (74
offline tests); the backend + job pump + frontend queue are wired end to end, but nothing connects
to a *model pipeline* yet (that is T-107's profile loader feeding T-110's wizard). Tree is clean,
pushed, `npm run gate` green.

**Next session, first action:** pick up **T-106** (node registry) per [tasks/phase-1.md](tasks/phase-1.md).
It has a **"Before T-106" step**: capture the `nodes(action="get")` full response shape live —
MCP-SURFACE §4 verifies the LoRA-enumeration fact (`LoraLoaderModelOnly` → `lora_name` COMBO whose
`choices` are the installed LoRA paths) but not the full node schema. Then T-106b (MiniMax profile),
T-107 (profile loader), T-108/T-109 (`llm-bridge`), T-110–T-112 (wizard), T-113 (milestone).

**The one process rule that has cost the most:** reference code goes into a brief only after
`cargo fmt` in the scratch crate, and **every touched file — including `lib.rs` re-exports — is
copied from the post-fmt state, never re-typed.** Six occurrences and counting; it is the single
most common gate failure in this project.
### 2026-08-24 (later) — T-106 landed; the node registry closes the comfy-mcp surface

`nodes.rs` (318 lines, +5 tests -> `mcp-bridge` at 79) wraps `nodes(action="get")`: `NodeSchema`
with metadata + `inputs[]` + `outputs[]`, `input(name)`, and the `choices_for(name)` primitive that
both `from_node_choices` enums and the Phase 3 LoRA picker read. The diff touched only the two
listed files. **`mcp-bridge` now covers every comfy-mcp tool the app needs** — the surface is closed.

**The two live-captured traps both landed in the type, not in prose.** `NodeOptions` keeps
`min`/`max`/`step`/`default` as `Option<Value>` rather than numbers, because `default` is variously
a string, a bool, a number or null, and the `INT` seed's `max` is `u64::MAX` — which does not fit
`i64`. That is the same precision argument that made `Seed` its own `InputSpec` variant back in
T-003; it has now bitten twice, in unrelated modules, from opposite directions.

**Guards reviewed (reasoned, not re-run):** `test_options_default_is_polymorphic` feeds the real
`u64::MAX` max and a string default, so narrowing `NodeOptions` to numeric types fails it;
`test_unknown_node_is_a_tool_error` pins the `Ok(is_error: true)` decode that MCP-SURFACE §8 calls
the shape of bug that ships. Neither can pass for the wrong reason.

### 2026-08-24 (later) — T-106b landed; the second profile, and the schema grew one field

`profiles/minimax-music-3.json` plus `ComfySpec.slot_overrides`
(`BTreeMap<SlotAddress, InputValue>`) and 4 tests (`create-core` at 24). ARCHITECTURE §5 documents
the field in the same commit as the schema change, per the docs rule.

**Writing a second profile is what proved the schema, and the schema moved.** ACE-Step alone had
never exercised subgraph addressing (`37/13.caption`), a three-way seed fan-out, a `caption` input
where ACE-Step has `tags`, or a template whose save node is *already* `SaveAudioAdvanced`. The last
one matters most: it proves the save-node swap is **conditional per profile**, not a universal
pipeline step — a pipeline that always substituted would have corrupted this template.

**`slot_overrides` is the generalisation of a one-off fix.** MiniMax's template hardcodes the fp16
DiT filename while the installed weights are int8, so the profile pins `37/6.unet_name` rather than
the app special-casing one model. Any profile can now target a checkpoint variant its template gets
wrong, applied to the fetched template before the user's inputs.

**The license test is doing real work.** `test_minimax_fixture_surfaces_the_conditional_license`
asserts the notes carry both "attribution" and the revenue threshold, because this is the first
shipped profile whose weights are open-*with-conditions*: users ship these tracks commercially, and
T-111 must show those terms wherever the model is chosen.
### 2026-08-24 — session opened on drift; T-107 briefed as a split

**Session ritual caught real drift.** T-106 and T-106b had landed with no PROJECT.md entry:
the Snapshot still read "next up: T-106", the landed list stopped at T-105b, the mcp-bridge
test count said 74 (79), and tasks/phase-1.md carried no LANDED markers for either. Written
up and committed before touching T-107. Gate was green on arrival.

**T-107 is two briefs, and the reason is worth recording.** I wrote the whole reference
implementation first — loader plus address collector — compiled it, ran `cargo fmt`,
clippy and the full gate against the real crates, and only then measured: **529 lines**
against the ~400 rule. Splitting after verification rather than guessing beforehand cost
nothing and made the split obvious, because the two halves turned out to live in different
crates anyway: [t-107a-brief.md](tasks/t-107a-brief.md) is `library::profiles` (339 lines,
7 tests), [t-107b-brief.md](tasks/t-107b-brief.md) is `ModelProfile::slot_addresses()` (180
lines, 4 tests).

**The design question this task actually posed was "where does the check live".** The phase
file's sentence — "validates that a profile's slot addresses exist in its template" —
reads like one function, but the fetch is `mcp-bridge`, the profile is `create-core`, and
`library` is the on-disk store. Making `library` do it would have dragged an MCP dependency
into the crate that ARCHITECTURE §2 defines as files-on-disk. The answer that needed no new
code at all: `mcp-bridge`'s `SlotList::missing` has done the comparison since T-103b, so
T-107b adds only the collector and the two compose at the `src-tauri` seam. Recorded in the
decisions log and ARCHITECTURE §5.

**A profile with a wrong slot address fails silently, which is why this exists.** ComfyUI
does not reject an address it does not have — the app simply never writes that input, and
the template generates from its own default prompt. The user gets a plausible track that
ignores what they typed. `test_shipped_ace_step_addresses_all_exist_in_the_verified_template`
turns that into a build failure by checking the shipped profile against the 24 addresses
MCP-SURFACE §3 captured live.

**The fmt rule held again.** Reference code was written into the real tree, compiled,
`cargo fmt`-ed, gate-run, then copied out post-fmt and reverted — so both briefs carry
text `cargo fmt` is a no-op on. Second run in a row without the recurring defect.
### 2026-08-24 (later) — T-107a and T-107b landed; both transcribed byte-identically

Producer ran both briefs (T-104a through T-106b having been run in opencode during a
weekly-refresh gap here, which is where the doc drift this session opened on came from).
Gate green: `library` 11 -> 18 tests, `create-core` 24 -> 28, `mcp-bridge` unchanged at 79.

**Both files came back byte-identical to the brief's reference code.** Diffing the landed
`profiles.rs` against the verified scratch copy showed zero lines of difference, and the
`impl`/test blocks in `profile.rs` matched exactly. That is the strongest evidence yet for
WORKFLOW —1's claim: a brief carrying compiled, `cargo fmt`-clean reference code gets
transcribed rather than reinterpreted. No fmt defect for the third run running.

**Two placement defects, both fixed directly rather than by a fix-up brief** (WORKFLOW —2):

1. The executor put T-107b's two `impl` blocks immediately after `InputSpec` instead of
   before `mod tests` as the brief said. Rust does not care, but it left `impl ModelProfile`
   about 120 lines *above* `struct ModelProfile` and rewrote every untouched type in
   between — a 3x larger diff for no reason. Moved to the specified position.
2. The executor ASCII-ified `ARCHITECTURE.md —8` to `ARCHITECTURE.md 8` in `library/src/lib.rs`'s
   module doc — a line the brief did not touch. CONVENTIONS does say ASCII in comments, and
   past runs' `...`/`!` strippings were accepted, but eight other section signs remain across
   the workspace, so this one made the codebase *less* consistent. Restored.

   Worth carrying: the executor edits ASCII-adjacent lines it happens to be transcribing past.
   When a brief pastes a "complete file after the change", it is also handing over every
   unrelated line in that file.

**The guards were armed by mutation, not by reasoning.** Injecting `94.tag` for `94.tags`
into the shipped ACE-Step profile failed
`test_shipped_ace_step_addresses_all_exist_in_the_verified_template` with the offending
address named, and flipping the merge to `entry().or_insert()` failed
`test_user_profile_replaces_shipped_and_reports_it`. Both restored. This is the T-003 lesson
applied ahead of time rather than after: a test that has never been seen to fail is a claim,
not a guard.

**What this unblocks:** the wizard now has a model list to show (T-111) and a way to tell a
user *why* a model is missing. The slot check still needs its one call at the `src-tauri`
seam, which belongs to T-110's wiring, not to either of these tasks.
### 2026-08-24 (later) — T-108 verified live and briefed in three

Ollama was running on this box, so the OpenAI-compatible surface was captured live rather
than recalled: model list, streaming frames, three error shapes, the usage frame. Recorded
in **[docs/LLM-SURFACE.md](docs/LLM-SURFACE.md)** with the raw capture committed to
`testdata/llm/`, and referenced from AGENTS.md beside MCP-SURFACE. Then the whole
implementation was written, compiled, `cargo fmt`-ed, gate-run **and run against the live
endpoint** before any of it entered a brief. 1093 lines — three briefs.

**The finding that shaped the design.** Prompted "Reply with exactly: tulip",
`gemma4:12b-it-qat` — the model docs/MODELS.md recommends for lyric writing — produced
**163 characters of `delta.reasoning` and 5 of `delta.content`**. Not a reasoning-branded
model; an ordinary instruct model, on the app's own recommended path. Three ways to get
this wrong, all of which look reasonable while writing the code:

1. concatenate every text field — 163 characters of the model's deliberation land in the
   user's song;
2. read only `content` — the UI sits frozen through 40 frames of a healthy stream;
3. treat presence as text — `"content":""` ships on nearly every frame, so
   `is_some()` is true throughout a stream carrying no content at all.

`ChatDelta` is therefore an enum, and only `Content` may reach the document. The ecosystem
also spells the field two ways (`reasoning` vs `reasoning_content`) and real clients have
shipped the bug of handling one; both are read.

**Second trap, same class as MCP-SURFACE's:** the usage frame carries `"choices":[]`, so
`chunk.choices[0]` — the obvious line to write — fails on the last frame of every metered
stream. And an error body is not necessarily JSON: a base URL missing `/v1` answers
`404 page not found` in plain text, so the error path decodes the envelope and falls back
to the raw body.

**Verifying by compiling paid for itself immediately.** reqwest 0.13 renamed its TLS
features; `rustls-tls-native-roots` does not exist and the build failed outright. Written
from memory into a brief, that would have cost an executor round trip. The working feature
is plain `rustls`, which pulls `rustls-native-certs` and uses the OS trust store — no
OpenSSL, so Linux CI needs nothing extra. All added crates permissive, checked with
`cargo metadata`.

**A live test is kept, not thrown away.** `test_live_stream_returns_content_separated_from_reasoning`
is `#[ignore]`d like `library`'s keychain test and passed against Ollama in 5.75 s. It is
what proves reqwest streams incrementally instead of buffering the response, which no
offline test can show, and it is now on the T-113 checklist.

**One brief is knowingly over the limit.** T-108c is ~435 lines against the ~400 guide;
splitting one stream state machine across two runs would cost more than it saves. Said in
the brief rather than quietly ignored.
### 2026-08-24 (later) — T-108a/b/c landed; four files byte-identical, one predicted defect

Producer ran all three briefs. Gate green, `llm-bridge` 1 -> **22 tests plus 1 ignored**,
and the ignored live test passed against Ollama in 5.18 s. Landed as one commit because
`Cargo.toml` and `lib.rs` each carry changes from all three briefs; splitting the history
would have meant reconstructing and gating two intermediate states for cosmetic reasons.

**All four new files came back byte-identical to the briefs' reference code** — error.rs,
sse.rs, wire.rs and openai.rs, 1000+ lines, zero differences. Fourth consecutive run
without a formatting defect.

**The one fix was the defect I predicted last session and did nothing about.** The executor
ASCII-ified `ARCHITECTURE.md §4` to `ARCHITECTURE.md 4` in `lib.rs`'s module doc — a
pre-existing line, outside the brief's change — exactly as it did in T-107a. The T-107
session log even names the mechanism: *when a brief pastes a "complete file after the
change", it hands over every unrelated line in that file.* I then pasted a complete
`lib.rs` in T-108a anyway. **Rule going forward: a brief modifying an existing file gives
the changed lines and their anchors, never the whole file, unless the whole file is new.**
T-108b and T-108c did it that way and neither drifted.

**Guards armed by mutation, not by reasoning.** Two mattered enough to break on purpose:
a derived `Debug` on `OpenAiCompat` fails `test_debug_never_prints_the_api_key` with
`api_key: Some("sk-secret-123")` printed in the failure output, and routing `reasoning`
into `Content` fails three tests including the real-stream replay. Both restored.

**One thing to watch.** The `rustls` feature grew Cargo.lock by 396 lines and pulls
`aws-lc-rs`, which compiles C via cmake. Recorded as a decision above with its rationale
rather than absorbed silently — the first CI run on this commit is what confirms all three
runners build it.
### 2026-08-24 (later) — T-109 verified live and briefed in two; the trait question answered

Captured Ollama's own API live — `/api/tags`, `/api/show`, `/api/version`, `/api/ps`, and a
real 46 MB `/api/pull` — recorded as **LLM-SURFACE 8-9** with both captures committed to
`testdata/llm/`. Implementation written, compiled, gate-run and run against the live server
before briefing. 745 lines, so two briefs.

**T-109 was supposed to settle the `LlmProvider` trait, and it did — by disproving it.**
The expected second implementation is not an implementation of the same thing:
**`ollama_native` does not chat.** Ollama's `/v1/chat/completions` already goes through
`openai_compat`, and a second path to the same tokens would be two things to keep correct.
What the native API adds is facts *about* models. Forcing it into the trait would have
meant a `stream_chat` that returns an error — the recognisable shape of a wrong
abstraction. So the trait stays unwritten, now for a stronger reason than "only one impl":
the obvious candidate turned out to be a different kind of thing. `anthropic` will settle
it properly.

**The single most useful field is `capabilities`.** `nomic-embed-text` reports
`["embedding"]` and nothing else — yet `/v1/models` lists it identically to a chat model.
Without the native call, an embedding model sits in the lyric picker and fails only after
the user has chosen it and written a brief. The same field carries `thinking`, which is the
only advance warning that a model will spend budget on `delta.reasoning` (T-108's finding),
and it is set on every completion model on this box.

**`remote_host` turned out to be a privacy disclosure.** Cloud models are listed beside
local ones; generating with one sends unreleased lyrics to another party. Recorded as a
decision, because it is a UI requirement rather than a detail. Their `size` is a stub
manifest — 308 bytes for a 2.81T model — so it must never be shown as disk usage.

**Second sighting of the "success that isn't" bug, in a second protocol.** `/api/pull`
answers **HTTP 200** when the pull fails, putting the error in a frame in the body. That is
exactly comfy-mcp's `Ok(is_error: true)` (MCP-SURFACE 8), found independently in an
unrelated service. It now has its own error variant, `LlmError::Reported`. Worth treating as
a general expectation rather than a quirk: **a streaming API's HTTP status describes the
connection, not the operation.**

**Two decode traps that would have shipped.** `families` arrives as JSON null on cloud
entries, and `#[serde(default)]` on a `Vec<String>` rejects an explicit null — the whole
model list would fail to decode the moment a user signs in to Ollama's cloud. And
`completed` is absent on 12 of 23 pull frames, so a `u64` default would report "0 bytes
fetched" for a layer that has merely started, which looks exactly like a stall.

**Applied the T-108 lesson this time.** Both briefs give **changed lines and anchors** for
existing files instead of pasting complete files, and T-109a makes "the module doc comment
is unchanged, section sign included" an explicit acceptance criterion. The ASCII-ification
defect has appeared in two consecutive runs, both times on a line handed over needlessly.

**One note for the producer:** capturing the pull frames required a real download, so
`all-minilm` (46 MB) is now installed on the box. Remove it with `ollama rm all-minilm` if
unwanted — though `test_live_pull_of_an_installed_model_reaches_success` re-verifies
against it without downloading, so keeping it makes that live check free.
### 2026-08-24 (later) — T-109a/b landed; the executor was right and I was wrong, three times

Both briefs run. Gate green, `llm-bridge` 22 -> **34 tests plus 3 ignored**, and all three
live checks pass against Ollama 0.32.15. Landed as one commit because `error.rs`,
`ollama.rs` and `lib.rs` each carry changes from both briefs.

**The changed-lines-and-anchors fix worked.** `error.rs` and `lib.rs` came back
**byte-identical** — pure additions, no deletions, none of the drift the last two runs had.
Giving an executor a complete file hands it every unrelated line; giving it the changed
lines and their anchors does not. That is now settled by experiment rather than argument.

**But the same defect reappeared in the new file, and this time it was mine.** The executor
stripped the two warning-sign characters from `pull.rs` doc comments — my own reference
code. CONVENTIONS says *"ASCII in code/comments"*, and the warning sign is not ASCII. So the
executor was right. Checking properly showed it has been right every time: the section sign
I "restored" twice (T-107a, T-108) is **also** non-ASCII and **also** a violation; I argued
consistency with eight other violations rather than reading the rule.

Fixed by making the rule true instead of arguing with it: **all 9 section signs purged from
Rust comments repo-wide**, replaced with `section N`, and CONVENTIONS now spells out that
the rule covers every non-ASCII character with examples. Three consecutive runs spent
churning one character each is three too many, and two of my earlier "small review defect"
fixes were the defect.

**Guards armed by mutation, all three precise:** `failure()` returning `None` fails the
HTTP-200 test; treating a started-but-empty layer as "no progress" fails the
`completed`-absent test; a `can_chat()` that always returns true fails both embedding-filter
tests.

**Phase 1's bridges are done.** `mcp-bridge` (79 tests) and `llm-bridge` (34 + 3 live) both
cover their verified surfaces. What remains is the wizard (T-110-T-112), which is UI and
Tauri wiring over surfaces already proven, and T-113's live milestone.
### 2026-08-24 (later) — T-110 verified live and briefed in three; the first UI task

Captured `server_info` and `launch_comfyui` live from comfy-cli 1.16.0 (**MCP-SURFACE 13**,
payload committed to `testdata/mcp/`). Wrote the whole step — crate, Tauri commands, store,
view, CSS — compiled it, ran the gate, and drove all five rendered states through the real
store in a browser before briefing. 922 lines plus CSS, so three briefs.

**The `ServerInfo` written at T-101 was guesswork, and this is what that costs.** It modelled
three blocks as opaque `Value`s. The live payload carries **seven**, four of which the wizard
needs: `server.running`, `hardware.gpu.vram_bytes` (the number a profile's `vram_gb_min` is
checked against), `workspace.path`, and `freshness.core.outdated`. It was written before
anyone had seen the payload, which is exactly the practice the project banned after
2026-08-23 — and it survived nine tasks because nothing had needed it yet.

**A third polymorphic-shape trap, in a third service.** `freshness` is either
`{"core": {...}, "packs": [...]}` or `{"unsupported": true}` — "could not check", not "up to
date". Rendering it as an update badge gives the user a notice they can never clear. That is
now three services (comfy-mcp `search_models`, Ollama `families`, this) where the shape
depends on the answer, and the pattern is worth expecting rather than discovering.

**Absent is not zero, twice over.** No `server` block means ComfyUI is **down**, not unknown
— comfy-mcp answers happily while ComfyUI is dead, which is precisely the state the wizard
exists to show. No `hardware` block means VRAM is **unknown**, and rendering that as `0 GB`
puts a hardware warning on a working machine. Both are carried as `Option` all the way to the
UI, where `formatVram` returns null rather than a zero reading.

**The browser check found no bug, and that itself took work.** All five states rendered
correctly, but computed pill colours read as muted on every one of them. The cause was the
180 ms colour transition: **the review pane does not composite frames, so transitions never
advance**, and a mid-transition read returns the start value. WORKFLOW section 5 records this
exact limitation from the sibling repos, and I still spent four probes rediscovering it —
including one `requestAnimationFrame` call that hung the tool for 30 seconds. Reading a
`transition: none` clone gives the true value; the animation itself is listed in the brief as
unverified, for the producer's click-through.

**Process note:** all three briefs give changed lines and anchors for existing files, and
each carries "no non-ASCII characters anywhere in the diff" as an explicit acceptance
criterion. A separate task is queued to enforce that in the gate rather than in prose — it
has now cost a review round on four consecutive tasks, most recently my own `health.rs`.

### 2026-08-25 — T-110a/b/c landed; mutation testing found two guards I had written and never armed

All three runs came back **byte-identical to the verified reference** on every new file
(`health.rs`, `comfy.rs`, `bridge/comfy.ts`, `state/comfy.ts`, `comfy.test.ts`, `Setup.tsx`) and on the
`theme.css` and `types.rs` edits. One defect, and a trivial one: `mod jobs;` landed after
`mod local;` in `mcp-bridge/src/lib.rs`. Fixed directly. Test counts hit the briefed targets
exactly — mcp-bridge 79 to 86, app 7 to 12, vitest 21 to 28 across 6 files.

**The ASCII rule held for the first time in four tasks.** Not one non-ASCII character in the
diff. Making it an explicit acceptance criterion in each brief appears to have been enough;
the gate check is still worth having, because prose that works is still prose.

**Then mutation testing earned its place.** Four guards checked; two survived, and both were
guards I wrote myself in the reference implementation, with tests I also wrote that did not
arm them.

- Deleting the `unsupported` early return from `Freshness::update_available` changed nothing:
  all 86 tests passed. The unsupported payload carries no `core` block, so the function
  falls through to `false` anyway. The test asserted the *outcome* on the captured shape, not
  the *rule*. Only a payload carrying both `unsupported: true` and a stale `core` can tell a
  present guard from an absent one, and that is the test now added.
- Replacing `is_running`'s body with `self.server.is_some()` also passed all 86 — mcp-bridge
  never exercised `running: false`. It was caught, but one crate downstream, by
  `test_stopped_server_classifies_as_server_down` in `src-tauri`. A rule should be armed in
  the crate that owns it, not by a caller that happens to cover it.

**The lesson, stated plainly: a test written from a captured payload guards the payload, not
the rule.** Both of these read as thorough — they name the right rule in the doc comment and
assert the right answer — and both would have let the rule be deleted silently. The captured
shape made the guard look covered precisely because the captured shape is the easy case.
Worth applying to the other payload-derived tests as they are written, not retrofitted.

The two armed guards behaved: breaking `is_port_in_use` and dropping `server_down`'s next
step each failed exactly one test, the sweep naming the offending state in its message.

mcp-bridge is now 87 tests. Gate green; landed as `50186c2`. No browser re-verification — the
frontend is byte-identical to what was driven through all five states before briefing. The
pill's colour transition remains unverified by me, for the producer's click-through.

### 2026-08-25 (later) — T-111 verified live and briefed in five; and T-110's launch shape was wrong

Started ComfyUI to verify the models surface and the very first call disproved a line I had
written into MCP-SURFACE the same morning. **`launch_comfyui` success carries no `ok` key:**

```json
{"background": true, "listen": "127.0.0.1", "port": 8188, "url": "http://127.0.0.1:8188", "pid": 23404}
```

T-110 captured the *failure* path live (`[port_in_use]`) and took the *success* shape from the
tool's docstring, which promises `{"ok": true}`. `#[serde(default)]` meant it decoded fine and
read `false` from every real launch; nothing branched on it, so the shipped behaviour was
correct by luck. The test asserted `result.ok` against a mock returning a shape the server
never sends — a guard around a fiction. Fixed in `50186c2`... `5b04e42`, with a second test
pinning the actual rule: success is the `Ok` arm, never a field. `stop_comfyui` has no `ok`
key either. **The lesson is narrower than "verify live" and worth stating exactly: verifying
the error path is not verifying the success path.**

**Then T-111, where four separate findings changed the design.**

**`search_models` needs a running ComfyUI.** Its docstring says "re-read from disk every
call"; it fetches `http://127.0.0.1:8188/models` and fails `[server_not_running]` when the
server is down. So the models step cannot answer anything until the ComfyUI step is green, and
it needs an explicit "cannot check" state. This is the single most damaging confusion available
to this step: ACE-Step is 18.5 GiB, and reporting an empty install to a user whose server is
merely stopped would send them to re-download models they already have.

**Nothing answers "which model files does this workflow need".** `workflow_deps` maps node
classes to node *packs*; `node_dependencies` checks a pack's *Python* requirements. The only
signal is `local_check.errors`, which is English prose. Deciding on a multi-gigabyte download
by parsing that is not acceptable, so the profile declares its own file list.

**`local_check` is worse than merely unhelpful here.** `runnable: false` does not mean models
are missing — MiniMax has all three files and fails on the fp16/int8 filename its own
`slot_overrides` corrects. And `local_check.summary` renders *every* such problem as node-class
advice ("Update ComfyUI and its custom nodes, or pick another template"), which for a missing
model points at something that cannot fix it. It must never be shown to a user.

**A repackaged repo's licence tag is not the model's licence.** `Comfy-Org/MiniMax-Music-3` is
tagged Apache-2.0; the upstream carries a custom community licence with an attribution
obligation and a revenue threshold. Had the UI read the licence from the download host it would
have told users they had no obligations they in fact have.

**Two items in the original T-111 line were disproved and dropped**, rather than built as
written: the quiet "update available" badge (no version or hash data exists for model files,
so it would be invented) and the advanced `search_models` expander (a different feature,
backlogged). Both are recorded in the decisions log.

Verification went further than usual because the machine offered a free case: ACE-Step, the
app's *default* model, is not installed here, while MiniMax's three files are — one profile in
each state. The reference implementation was run against the real comfy-mcp and a real
ComfyUI via an `#[ignore]` test that passes, and all five rendered states were driven through
the real store in a browser. Byte-weighted progress was confirmed live at 8% where a
file-counted bar would have read 25%.

Two process notes. The pill-colour reading needed the `transition: none` clone again
(WORKFLOW section 5) and this time I went straight to it. And my first pass at adding
`comfy.models` ran the profiles through `json.dumps`, which reformatted both files and turned
an 11-line change into 171 lines of noise; reverted and inserted textually.

Also fills the MCP-SURFACE 9.4 gap: the `local_check: {"checked": false}` arm is now verified
live rather than quoted from documentation. It carries a `reason` and `summary` the tool does
not document, and **the template is still written to `out_path`** when the check cannot run.

~1659 lines, so five briefs rather than the usual three. `install.rs` was split out of
`models.rs` mid-way, which improved the module boundary as well as the split — reporting and
acting are different jobs. Gate green.

### 2026-08-25 (later still) — T-111a-e landed; the real install ran, and settled two questions

All five runs came back **byte-identical to the verified reference** on every new file. One
difference, and it was an improvement: `install.rs` gained a blank line before `#[cfg(test)]`.
Test counts hit the briefed targets — create-core 28 to 34, app 12 to 19 (+1 ignored), vitest 28
to 41. My brief said 41 across *8* files; it is 7. My miscount, not the executor's.

**The executor caught a bug I had missed, again.** It converted a pre-existing em dash on line 1
of `profile.rs` to `--`. Correct: CONVENTIONS names em dash explicitly. That is five runs in a
row where an executor was right about this rule. It prompted a proper sweep, which turned up
**four more** in `generation.rs`, `project.rs` and `provenance.rs`, plus one in a `config.test.ts`
comment — all from earlier tasks, all now purged. The em dash in `CoverArt.tsx` stays: it is a
rendered UI string, which the rule explicitly permits, and the distinction is the whole reason
the rule says "code/comments" rather than "files".

**Mutation testing: seven guards, seven caught.** A clean sweep, where T-110 had two survivors
and the fix was to arm them. The instructive one was byte-weighted progress: the file-counted
mutant reported **50%** where the real code says **3%**.

**Then the producer offered their bandwidth, and the real install answered two open questions.**

`"completed"` is no longer inferred. Four concurrent downloads reported `starting` at submit,
then `downloading`, then `completed`, and nothing else. `isTerminal` was right as written — but
it was right on an assumption, and the cost of being wrong was an install UI spinning forever on
a finished download.

And **freshly downloaded files appear with no ComfyUI restart.** The readiness check flipped from
four-missing to Ready the moment the transfer finished. That was the live risk in the design: had
ComfyUI cached its folder listing, a user would have downloaded 18.5 GiB and still been told
"Not installed" — the exact failure the whole step is built to avoid, arriving through a door I
had not checked.

**A number worth keeping: 821 seconds.** 18.5 GiB at roughly 23 MB/s aggregate, on a 2 Gbit
line. The host throttles, so this is a minutes-long operation no matter how fast the user's
connection is. The progress UI is not a nicety.

**Two new traps found while confirming the install, neither affecting T-111.** `search_models`
returns `name` as a **relative path with the OS-native separator** — this install has
`loragoth\checkpoint-epoch-105\adapter\adapter_model.safetensors`, three levels deep — so a
nested file cannot be named portably in a profile, and `ModelFileSpec` now says to declare
top-level files only. And `subfolders` comes back `[]` from list-folders **even for folders that
demonstrably have subfolders**, so it answers nothing. Both matter for the Phase 3 LoRA picker
and are recorded in MCP-SURFACE 11.1. The listing is also unfiltered: `loras` returns
`training_state.pt` files beside the adapters.

ACE-Step 1.5 XL Turbo is now installed on the producer's machine, which makes T-113's live
milestone reachable and leaves the remaining VRAM open question answerable by an actual run.
Gate green; landed as `ca610ad`, with the install findings following.

### 2026-08-25 (later still) — T-112 verified live and briefed in four; T-109 paid for itself

The LLM step was verified against the producer's real Ollama, 0.32.15 with 13 models. That
catalogue turned out to be an unusually good test case, and it settled the design in four
places.

**T-109's `ollama_native` work paid for itself, and the numbers are stark.** `/v1/models`
returns four keys per row — id, object, created, owned_by — and nothing else. Of the 13
models here, **2 cannot chat at all** (`all-minilm`, `nomic-embed-text`) and **8 run on
Ollama's servers**. The OpenAI-compatible list presents all 13 identically. Without enrichment
the wizard offers two models that fail later at lyric time, far from the screen where the
choice was made, and says nothing at all when a user picks one that ships their unreleased
lyrics to a third party. A live test now asserts exactly this: 13 ids, 13 enriched, 2 unusable
removed, 8 remote disclosed.

**The privacy half is the sharper one.** Over the OpenAI API there is no way to tell a remote
model from a local one; the only hint is the `:cloud` suffix, which is a naming convention, not
a contract. `remote_host` from `/api/tags` is the only reliable signal, and it comes in two
forms (`https://ollama.com` and `https://ollama.com:443`). That drove the rule that unknown is
never rendered as false: on a non-Ollama endpoint the app cannot check, and a silent absence of
disclosure reads to a user as "this is private".

**A thinking model spends the token budget on reasoning first.** Section 2 recorded this for
generation; it bites the *test call* just as hard, and now with numbers. Asking `gemma4:12b-32k`
to "Reply with exactly: ok" returned **empty content** with `finish_reason: length` at 20
tokens, and `"ok"` after 108 characters of reasoning at 400. A test call that asserts non-empty
content reports a broken endpoint to a user whose setup is fine. Success is now a well-formed
response, and an ignored live test pins it.

**Recommendation matching cannot be equality.** MODELS.md asks for a "Gemma 4 12B" chip. This
machine has two of them — `gemma4:12b-32k` and `gemma4:12b-it-qat` — and **neither is named
`gemma4:12b`**. Equality would have recommended nothing while the recommended model sat
installed. Prefix matching, deterministic preselect (lowest id), and a configured model always
wins over a suggestion.

**A doc correction found along the way.** LLM-SURFACE section 10 still listed "`/api/pull` of a
model already up to date" as unverified, but T-109 shipped
`test_live_pull_of_an_installed_model_reaches_success`, which runs green. The list of unknowns
had gone stale in the direction that matters least — claiming less coverage than exists — but
it is the same class of error as claiming more, so it is corrected.

Also settled a small interpretation: MODELS.md said the suggestion list "lives in this file and
the wizard reads it as data". Parsing a markdown table at runtime would be fragile, so the
machine-readable list is now `data/lyric-llms.json`, shipped as a bundle resource beside
`profiles/`, and MODELS.md's table is explicitly its human-readable twin. `data/` is kept out of
`profiles/`, which is scanned for model profiles and would report a stray file as malformed.

~1405 lines of code, so four briefs. Gate green; vitest 41 to 51, create-core 34 to 41, library
19 to 22, app 20 to 29.

### 2026-08-25 (later still) — T-112a-d landed; and a fixture that could not fail

All four runs came back **byte-identical to the verified reference** on every new file, and the
`create-core`/`library` wiring diff matched exactly. Two cosmetic differences: an extra blank
line in `theme.css`, and `Cargo.lock` arriving unbuilt, which the first gate run fixed. Nothing
to correct.

**Mutation testing: eight guards, seven caught, one survivor — and the survivor is the same
mistake as last time, wearing different clothes.** Replacing the deterministic `.min()` in
`preselect` with `.next()`, so the picker follows whatever order the endpoint returned, passed
all 41 tests. The reason: my `INSTALLED` fixture is written in sorted order, so "lowest id" and
"first one seen" give the same answer against it. The test asserted an outcome that **both**
the correct and the broken implementation produce.

T-110's lesson was "a test written from a captured payload guards the payload, not the rule".
This is that lesson again at a different angle: **a fixture in sorted order cannot prove
sorting.** The fix is one line of input — the same two variants listed worst-first — which is
the only shape that can tell the two implementations apart. Armed and re-mutated; it fails now.

The seven that were caught are the ones the step exists for: unknown capability rendered as
`false` (twice, once for `can_chat` and once for the privacy flag), prefix matching degraded to
equality, a suggestion overriding the user's own configured model, the missing-`/v1` hint going
silent, a reasoning-only test call reported as failure, and an unchecked model losing the chip
that says so.

**Two errors of mine in the briefs, both in predicted test counts.** I wrote "51 across 9 files"
(it is 8) and "20 -> 29" for the app crate (it is 21 -> 30; I forgot the second ignored test I
had added in the T-111 follow-up). I made the same file-count slip in T-111d, saying 8 where it
was 7. Predicted counts are supposed to be a cheap check that the executor landed everything,
and one that is wrong by default trains the reviewer to ignore it. **Derive them from a run
before writing the brief, never from arithmetic.**

Live tests re-run against the landed code: 13 ids, 13 enriched, 2 unusable removed, 8 remote
disclosed; the test call returned `ok=true saw_reasoning=true content="ok"`. Gate green.
Final counts: create-core 41, library 21 (+1 ignored), llm-bridge 34 (+3), mcp-bridge 88,
app 26 (+4), vitest 51 across 8 files.

### 2026-08-25 — T-113 done; Phase 1 complete, tagged `phase1-done`

**Producer, live on the real install:** the wizard opened from cold, **ComfyUI started from the
app's own button**, server info rendered, the models step read Ready, and the LLM test call
returned. `cargo test -p llm-bridge -- --ignored` and `cargo test -p app -- --ignored` both
green.

**Architect, same session:** the two checks T-113 asks for that are verifiable from here. A
freshly fetched `audio_ace_step1_5_xl_turbo` now reports **`local_check: runnable: true` with
zero errors** — it had four, one per missing model file, when T-111 was written. That is the
cleanest possible end-to-end confirmation that the models step's declared-file list was correct:
the app downloaded exactly what the template needed, nothing more, nothing missing. And **all 17
slot addresses** the `ace-step-1.5-turbo` profile declares still resolve against that template.
No gallery drift, which was the specific risk T-113 named (24 h TTL).

**One seam recorded rather than glossed.** `models_install` and `models_progress` have never run
through the Tauri boundary. The 18.5 GiB download used the same `download_model` calls they
wrap, but the click-through came afterwards, when the models were present and the Install button
was therefore never offered. Verified by construction and unit tests, not by a click —
backlogged, because "the code underneath is tested" is exactly the reasoning that let the
`launch_comfyui` payload be wrong for a day.

**Phase 1 in one line: the app can now talk to both of the user's services and get them from a
clean install to "ready to generate".** Three wizard steps, each of which turned out to be
mostly about telling the truth when a service could not answer — ComfyUI down is not "no
models", an unreadable capability is not "local", a stopped server is not an empty catalogue.

**What the phase actually cost, and where.** Thirteen tasks became **34 executor runs**. Every
run but a handful came back byte-identical to a reference implementation the architect had
already compiled, gate-run and driven live, which is the loop working as designed. The expensive
mistakes were never executor mistakes:

- **Guessing a payload shape from documentation.** `ServerInfo` at T-101 (three opaque `Value`s
  where the live payload has seven blocks) and `LaunchResult` at T-110 (`{"ok": true}`, which
  the server never sends). Both cost a rewrite. The narrower lesson from the second: **verifying
  the error path is not verifying the success path.**
- **Tests that could not fail.** Four guards across T-110 and T-112 passed against mutations
  because the fixture was already in the state that made the rule invisible — an unsupported
  freshness block with no `core` to outrank, a model list already in sorted order. Mutation
  testing caught all four; nothing else would have.
- **Prose where a check belonged.** The ASCII rule, five tasks running.

**Handoff state:** working tree clean, gate green, `phase1-done` tagged and pushed. ComfyUI is
left **running** (the producer started it from the app); Ollama is running with 13 models.
ACE-Step 1.5 XL Turbo and MiniMax Music 3 are both fully installed.

### 2026-08-25 (later) — Phase 2 opened; the lyric surface verified before a line of it was planned

**Drift check first, as the ritual requires.** One commit since the last entry
(`3f84b1d`, the phase-1.md header reconcile), tree clean, `phase1-done` tagged. Docs and git
agree; nothing to fix.

**Then the phase-start rule: read the surface.** Phase 2's surface is not a tool catalogue —
it is what a real model does when asked for a real song, which nobody here had measured. Four
captures against `gemma4:12b-32k`, the model this app recommends for lyrics, with a system
prompt assembled the way ARCHITECTURE 6 specifies.

**The headline is that the phase's obvious implementation would have shipped broken.** A full
brief with a 2000-token budget returned **85 characters of lyrics and 7458 characters of
reasoning**, `finish_reason: length` — the song cut off eight words in — and the **first
content delta arrived 44.08 s into a 44.65 s stream**. Written the obvious way, the Lyrics
Studio shows an empty document for 44 seconds and then saves a truncated fragment as version 1.
None of those three failures is visible in code review; all three are visible in one capture.

**And the fix is not the one that looks right.** Ollama's own `think: false` is **accepted and
silently ignored** over the OpenAI-compatible endpoint — byte-for-byte the baseline, no error,
no warning — as is `reasoning_effort: "low"`. Only `reasoning_effort: "none"` works, and when
it does the same request is 6.6x faster and actually answers: 8.2 s, `stop`, ~400 completion
tokens, a complete `V-C-V-C-B-C` song. A client that had set `think: false` and moved on would
have believed thinking was off while paying for every thinking token.

**The limit of that finding is recorded with it.** `reasoning_effort` is verified against
Ollama and nothing else. Rather than defend an unverified path, the field is sent **only when
`thinks` is true** — a fact only the native enrichment can supply, which means it is only ever
sent to the endpoint it was verified against. The Phase 1 capability flags turned out to have
a second job.

**One finding came from the other side of the app.** `TextEncodeAceStepAudio1.5.lyrics` is a
bare STRING: empty `choices`, empty description. **Nothing in ComfyUI publishes the structure
tags ACE-Step accepts**, and the shipped template's own example numbers its verses
(`[Verse 1]`) while the profile declares `[Verse]` — so a literal validator would reject the
model's own example, and any blocking validator would enforce a guess against the user's
lyrics. Advisory, numbering-tolerant. It is still load-bearing: with the profile's
"cues belong in tags, not lyrics" rule stated plainly in the system prompt, the model wrote
`[Vocal style: ethereal, airy]` into the lyrics in **every single capture**.

**Planned, not briefed.** [tasks/phase-2.md](tasks/phase-2.md) carries T-201 … T-211 with the
four findings folded into the tasks they change, plus two decisions taken at the boundary: one
JSON file per lyric document (ARCHITECTURE 8's `lyrics/<v>.md` sketch predates `LyricDoc`), and
the brief's `language` as a writing instruction rather than a slot value, so the Lyrics Studio
form needs no running ComfyUI. **T-201 is the store**, first because `LyricDoc` has existed
since T-003b with nothing to persist it and Phase 3's provenance points at a `LyricRef` that a
Zustand store cannot keep.

**Handoff state:** gate green, docs committed, no brief written yet. ComfyUI is up (core is one
release behind, v0.33.4 vs v0.34.0 — worth updating before Phase 3 touches the pipeline, it does
not affect Phase 2). Ollama is up with 13 models.

### 2026-08-25 (later still) — T-201 landed whole: the project and lyric store

**Briefed as three, landed as one.** T-201a's brief was written the usual way -- reference
code compiled, `cargo fmt` clean, clippy clean, gate green, guards mutation-tested -- and
by the time it was finished the same was true of T-201b's and T-201c's code, because
deriving the brief meant writing the store. The producer's call was to land T-201 whole as
architect work rather than spend three executor runs transcribing code that was already
verified. [tasks/t-201a-brief.md](tasks/t-201a-brief.md) stays as the design record for the
split.

**What landed.** `library::atomic` (one `write_json`, now shared with `config::save`, which
had the only other hand-rolled rename dance in the crate), `library::projects` (slug rules,
path safety, create/save/load/list) and `library::lyrics` (one JSON file per document).
Plus, in `create-core`: `Project::new`, `Project::next_lyric_seq`, and
`LyricDoc::push_version`/`approve`.

**Three decisions inside it worth naming, because each prevents a specific wrong answer:**

- **Lyric ids come from a counter on the project, never from the files present.** Deriving
  the next id from the surviving documents hands a deleted document's id to a later one,
  and Phase 3's provenance `LyricRef` then resolves to lyrics written for a different song.
  The counter is monotonic and `#[serde(default)]`s to 1, so older project files still load.
- **`list_docs` walks `Project::lyrics`, not the directory.** A stray file left by a failed
  write is therefore invisible rather than appearing as a document, and an id with no file
  behind it becomes a warning rather than a silent omission -- the user is told a document
  is missing instead of being shown a list that quietly lost one.
- **Slugs and doc ids are validated against a whitelist**, because both arrive from the
  frontend and `..` or a separator would otherwise reach outside the library. A project
  named `CON` still gets a creatable directory, which on Windows it would not otherwise
  have.

**Nine mutations, nine caught -- but only after one was rewritten.** `push_version`
numbering from `versions.len() + 1` survived the first pass: it is indistinguishable from
numbering off the highest version until a document has a gap, and the test had no gap in
it. That is the same shape as the four fixtures-that-could-not-fail from T-110 and T-112,
found the same way. The replacement test starts from versions numbered 1 and 5.

**Next:** T-202, the brief type and system-prompt assembly, which is where the captured
prompt shape from this session's verification turns into code.

### 2026-08-25 (later still) — T-202 briefed in two, after the prompt was measured rather than argued about

**The brief needed a prompt, and a prompt is a third-party surface.** ARCHITECTURE 6 says
what goes in the system prompt; it does not say whether any of it works. So the assembled
prompt was run against `gemma4:12b-32k` before the brief was written -- and the run that
mattered was the one testing the line I had added myself.

**The obvious fix made it worse.** The model writes production and vocal-style cues into
the lyrics, which the profile's own contract forbids, so the prompt gained a hard rule
against it. Over **14 live generations** across three prompt variants, the runs carrying
that rule averaged **more** stray direction blocks than the runs without it -- 5.7 against
3.4. Per-run counts swung 0 to 10 on identical prompts, so the ordering is inside the
noise; what is not inside the noise is that the rule never helped in any grouping. Naming
the forbidden thing appears to prime it. The rule is gone, and
`test_no_rule_against_production_directions` exists so it cannot come back on intuition.
That is now a repo rule: **a prompt change is a change to a third-party surface and gets
measured like one.**

**The same runs sized T-203.** No run ever broke the requested order, and the additions
were smaller and more uniform than first written: one extra `[Outro]` in 9 of the 13 saved
generations, nothing else. So the lint can check "the requested sections appear, in order"
and must not fail a lyric for "and nothing else".

**One mutation survived, for the third time in the same shape.** The test asserting that
structure tags come from the profile passed with the tag line deleted entirely, because
both shipped profiles carry a worked example that already contains their tags -- the
fixture was already in the state that made the rule invisible. Same failure as T-110's
freshness block, T-112's sorted model list and T-201's contiguous version numbers. The
test now pulls out the tags line and asserts on that.

**Briefed in two** because the file is 567 lines: [T-202a](tasks/t-202a-brief.md) is the
brief type, `expand_structure` and `token_budget`; [T-202b](tasks/t-202b-brief.md) is the
assembly. Seven mutations, seven caught after the fix. Reference code compiled, fmt and
clippy clean, gate green.

**Handoff state:** the reference implementation is **not** in the working tree -- it is
saved under the session scratchpad, and the briefs carry it verbatim. Say the word if you
would rather land T-202 directly the way T-201 went, and it comes back in one step.

### 2026-08-25 (later still) — T-202a/b reviewed and landed; the first run in this phase to go through the executor

**Both briefs came back faithful.** Against the reference the only content differences were
a reflowed module doc comment, `use crate::profile` sorted before `use serde`, and the two
tasks' tests sitting in a different order within `mod tests`. Nothing semantic. That is the
loop working exactly as WORKFLOW describes it: the expensive thinking happened while the
brief was being written, and the run was transcription.

**One defect, fixed directly rather than re-run.** Both files arrived **CRLF** while every
other source file in the repo is LF, which turned a faithful transcription into a 566-line
phantom rewrite in `diff`. This is the failure WORKFLOW section 2 already documents from
T-002, and the reason it says to check the line endings before reading a large diff as a
rewrite -- it cost a minute here because that note exists. Normalised both files; the
committed content is unchanged either way, since `.gitattributes` pins `eol=lf`.

**The ASCII rule held with no review round.** First task in five where it did not have to be
raised. Worth noting because the backlog item to enforce it in `npm run gate` was written
when it was failing every time; the case for it is now weaker, not stronger.

**Verified rather than assumed, on the two things that matter:**

- All 14 tests present and green, and the **eight mutations from the acceptance criteria
  re-run against the landed file** -- eight caught. Including the one added during review:
  making whitespace a separator again in `expand_structure`, which would silently split a
  section the user named "Spoken word" into two.
- The assembly functions are byte-identical to the reference, so the prompt this code
  builds is the same string that was measured over 14 live generations. No re-run needed to
  know that; the diff is the proof.

**Next:** T-203, the lint. It is the only defence against the stray production directions,
now that the prompt has been measured and cannot suppress them.

### 2026-08-25 (later still) — T-203 briefed in two; the corpus broke my own rule

**The lint had a corpus to be built against, and that changed it.** The 13 generations
saved from T-202's prompt runs are the only real evidence anywhere of what this model puts
in a lyric, so the lint was written, then run over all 13 before the brief was finished.

**It caught a defect I had reasoned my way into.** The scanner's first rule was "a line is
structure only if it is nothing but bracket tokens", which is tidy and wrong: one
generation wrote every direction as `[Verse] (dreamy female vocals, ethereal synth pads)`,
and that file -- a correctly structured song, one of only three in the corpus with no
bracketed strays -- came back reported as having **no structure at all**. The best-behaved
file in the corpus got the worst possible answer. The scanner now reads the leading tags
and reports the trailing text as its own finding, `TextAfterTag`, and that generation is
`testdata/lyrics/generated-parenthesised-directions.txt`.

**The corpus also corrected something I had already written down.** Three committed
documents said every run added 2 to 4 sections beyond the six requested. Counted properly,
excluding `[inst]` markers and per-occurrence double counting: an extra section appeared in
**9 of 13**, and it was **always an `[Outro]`**; the other 4 matched the brief exactly. The
design conclusion is unchanged -- an extra section is Info, not a warning -- but it now
rests on 9 of 13 rather than on "no lyric passes". Corrected in LLM-SURFACE 12.5, the
decisions log and the phase file.

**A fourth thing the corpus settled:** across 99 declared tags the model **never once
numbered one**. So the lint's numbering tolerance is not for the model at all -- it is for
the shipped ACE-Step template, which writes `[Verse 1]`, and for songwriters who number out
of habit. That is now written on the function, because otherwise it reads as dead code.

**Verification:** eight mutations, eight caught after one rewrite (the trailing-text rule
had an untested branch), and a sweep over all 13 files whose counts matched an independent
analysis exactly -- 46 unknown tags, order clean 13 of 13, extra section in exactly the 9
that added an outro, and no file misread as untagged.

**Briefed in two** because the file is 663 lines. Reference implementation is in the
session scratchpad, not the working tree; the three fixtures **are** committed, since they
are captured data rather than executor output.

### 2026-08-25 (later still) — T-203a/b landed directly; the executor produced an empty file

**Both Aider runs produced nothing.** The working tree came back with a single untracked,
**0-byte** `crates/create-core/src/lyrics/lint.rs` and no `pub mod lint;` line in `lyrics.rs`
-- the executor created the file and wrote nothing into it, so the crate never compiled it and
the gate passed vacuously. This is the first run to fail this way; every prior run at least
transcribed. The producer chose to land T-203a/b directly as architect work rather than re-run
(the same call made for T-201): the reference code in the two briefs was already compiled,
`cargo fmt`-clean, clippy-clean, mutation-tested and swept over all 13 saved generations, so a
retry would have been transcribing already-verified text.

**What landed.** `create-core/src/lyrics/lint.rs` (653 lines): the tag scanner
(`split_tag_line`/`scan_tag_lines`/`normalize_name`), the two direction rules
(`UnknownTag`/`TextAfterTag`), and the three structure rules (`MissingSection`/`OutOfOrder`/
`ExtraSection`) with severities set by the corpus -- extra section is `Info` because 9 of 13
generations added an `[Outro]`. `LintSeverity` has no `Error` variant and nothing here edits or
blocks, per the phase-boundary decision. `create-core` 41 -> **74 tests** (15 new, 12 + 3).

**Guards re-armed against the landed tree, not just re-asserted from the brief.** Because the
file was assembled by hand from two briefs rather than copied from one scratch file, two
mutations were re-run: `ExtraSection` -> `Warning` fails only
`test_an_added_outro_is_info_not_a_warning`, and gating the order check on `false` fails only
`test_out_of_order_is_reported_when_nothing_is_missing`. Both reverts done with the edit tool,
not regex (the T-104b lesson).

**Line endings were clean this time.** The new file is LF-only on first check -- the CRLF
phantom-rewrite that cost a round in T-202 did not recur, because the architect wrote it, not
the executor.

**Next:** T-204 (`llm-bridge::reasoning_effort`), the last piece before the Tauri streaming
command (T-205).

### 2026-08-25 (later still) — T-204 landed directly; the policy field, with its evidence kept live

**Producer's standing call applied:** a task this small, written and tested by the architect,
does not get an executor round trip. T-204 added one `Option<String>` field to `ChatRequest`
plus a live test, so it was landed directly (like T-201 and T-203 before it).

**What landed.** `ChatRequest.reasoning_effort: Option<String>`, `#[serde(default,
skip_serializing_if = "Option::is_none")]` so it is absent from the wire unless set. The field
carries the policy as a doc comment: the one value verified is `"none"`, against Ollama only
(LLM-SURFACE 12.2), and it must be set only when the model is known to think -- an endpoint the
app has not verified may reject an unknown field rather than ignore it. `stream_body` needed no
change: it serialises the request whole, so the field is included/omitted automatically.

**The type is `Option<String>`, not an enum, and that is deliberate.** The value is a
provider's vocabulary string forwarded verbatim (the same treatment `finish_reason` already
gets), not this app's own vocabulary, and the app only ever sends `"none"`. A one-variant enum
would model the single verified value but force a rename if a future provider surfaces a
different effort level; the policy that constrains *when* to send it lives in T-205's call site,
not in the wire type.

**Two tests, both aimed at the two halves of "omitted when unset":** `test_reasoning_effort_is_sent_when_set`
guards that `Some("none")` reaches the wire, and `test_unset_options_are_omitted_not_null` was
extended to guard that `None` does not (a mutation that dropped `skip_serializing_if` serialised
`"reasoning_effort": null` and failed exactly that test). The existing `llm_test` call site
deliberately leaves it `None` -- the wizard's test call *wants* to see reasoning, because
`saw_reasoning` is what proves the reasoning split works.

**The evidence is kept live, not just recorded.** `test_live_reasoning_effort_none_suppresses_reasoning`
(`#[ignore]`) asserts that `"none"` leaves a thinking `gemma4` model with empty reasoning and a
real answer, which is the whole reason the field exists and the one thing no offline test can
show. `llm-bridge` 34 + 3 -> **35 + 4 live**.

**Next:** T-205, the Tauri lyric streaming command and event pump, where the
`reasoning_effort` policy (send only when `thinks`) is actually applied.

### 2026-08-25 (later still) — T-205 landed directly; the streaming command applies the policy T-204 only added

**Landed directly, on the same call as T-204.** This is the larger half of the pair -- a new
`src-tauri/src/lyrics.rs` (381 lines) plus three small wiring edits -- but it is all internal
wiring over surfaces already verified: the pump is modelled on `jobs.rs`, the streaming and
enrichment on `llm.rs`, and the event names (`lyrics://*`) use the same charset T-104c verified.
No new third-party surface, so there was nothing to capture live.

**What landed.** `lyrics_generate` / `lyrics_cancel`, `LyricsState` (a single abort handle --
one generation at a time, a second generate aborts the first), and the four events
`lyrics://delta` (content only), `lyrics://thinking` (reasoning), `lyrics://done { finish_reason,
usage }`, `lyrics://failed`. `TokenUsage` gained a re-export in `llm-bridge` so the `done` payload
can carry it, and `llm::enrich` became `pub(crate)` so the command can read the `thinks` flag.

**The `reasoning_effort` policy is applied here, not in T-204.** `reasoning_effort_for(thinks)`
returns `Some("none")` only when `thinks == Some(true)`, and `thinks` is read fresh from the
Ollama enrichment (`model_thinks`) rather than trusted from the frontend -- a model set can
change between the wizard and a generation. Unknown (`None`) and non-thinking (`Some(false)`)
both leave the field unset, so the unverified path is never taken.

**A refusal is a failure, not silence and not content.** `ChatDelta::Refusal` was the one delta
the phase file did not name. Routing it to `content` would put the model's "I can't write that"
into the lyric; ignoring it would emit a clean `done` with an empty document. It becomes
`lyrics://failed` with the model's own wording, which is what the user needs to see.

**Guards armed by mutation, two of them:** widening `reasoning_effort_for` to always send fails
only `test_reasoning_effort_is_sent_only_when_the_model_known_to_think`, and dropping the
`finish_reason` assignment fails only `test_stream_emits_deltas_and_returns_done_with_reason_and_usage`
-- the finish reason reaching the frontend intact is the one thing the phase file calls out, and
it is enforced rather than asserted. `app` crate 26 -> **31 tests** (5 new).

**One type change worth recording:** `stream_lyrics`/`pump_lyrics` are generic over
`impl Stream<Item = Result<ChatDelta, LlmError>>` rather than naming `BoxStream`, because the
shell crate has no `futures-core` dependency (only `futures-util`). Naming the concrete type
would have added a dependency for no behaviour.

**Next:** T-206, the frontend bridge and lyrics store, which consumes these events and is where
the event-name spelling (`lyrics://*`) first has to agree across the Rust/frontend boundary.

### 2026-08-25 (later still) — T-206 landed directly; the store the events stream into

**Landed directly, as with T-204/T-205.** Four new files, no changes to existing code:
`bridge/lyrics.ts` (the typed wrappers + wire types), `state/lyrics.ts` (the store), and a test
for each. vitest 51 -> **64 tests** across 10 files.

**The two halves of the streaming state are split the way the events themselves are.** `Content`
folds into `draft`, `Reasoning` into a bounded `thinking` trace (last 50 deltas, so a model that
thinks for 44 seconds cannot grow memory without bound), and `done`/`failed` are terminal. The
`truncated` flag is set from `finish_reason === "length"` and nothing else -- the signal the
truncation banner (T-208) reads, so it is folded rather than swallowed. `applyLyricEvent` is a
pure function of `(snapshot, event)`, the same seam `state/jobs.ts` uses, so it is tested without
a store or a bridge.

**The event-name spelling is now pinned on the frontend side.** `bridge/lyrics.test.ts` asserts
`subscribeLyrics` registers exactly `lyrics://delta|thinking|done|failed` -- the same four names
T-205 emits. This is the cross-boundary string T-104c warned about: pinned by a mock, not a
shared fixture, and the only thing a producer live smoke check (T-211) can confirm end to end.

**"version list, approve" moved to T-209.** The phase file listed them under T-206, but a
version's `LyricSource::Llm { model }` needs the model name, which the backend reads from config
(not passed back on the events), and persisting a `LyricDoc` needs Tauri commands that wrap
`library::lyrics` -- neither exists yet. They belong with T-209's versioned editor, which now
explicitly carries them plus that wiring. Recorded in the phase file so there is no drift.

**Two test-infra facts worth keeping:** `vi.hoisted` is required for any non-`vi.fn()` value the
`vi.mock` factory references -- a plain `const` object hit "Cannot access before initialization"
because `vi.mock` hoists above it while `vi.fn()` calls are hoisted with it. And the `mock*`
prefix convention (from T-104c) applies only to `vi.fn()`s and `let` flags, not to data literals.

**Next:** T-207, the LyricsStudio brief form, which binds the store's `brief` to actual inputs.

### 2026-08-25 (later still) — T-207 landed directly; the brief form, and two gaps it exposed

**Landed directly, as with T-204-T-206.** The first UI of the phase: `LyricsStudio.tsx` is now a
brief form over the T-206 store (`setBrief` per field), with a structure picker, a plain-text
language field, and one primary action (Generate). vitest 64 -> **70 tests**; `app` crate 31 ->
**33 tests**.

**Two pre-existing gaps the form exposed, both fixed here rather than worked around:**

1. **`default_profile_id` was never read at runtime.** `load_config` existed but no production
   code called `load()` -- the config store was only ever exercised by tests and the wizard's
   `save_config`. The brief form needs a selected profile to prefill from, so `App.tsx` now
   loads config once on mount, and the form falls back to `DEFAULT_PROFILE_ID`
   (`ace-step-1.5-turbo`) when none is configured. This is the same class of gap T-006 caught in
   Phase 0 -- a command existed with no caller.
2. **The profile's `prompt_guide` reached the frontend nowhere.** `models_status` returns
   readiness rows, not the authoring guide, so a new `profile_guide` command returns
   `display_name` + `tag_style` + `examples`, and the form prefills `style_tags` from the first
   example. This matters because the two shipped profiles disagree about what a style tag is --
   ACE-Step wants comma-separated short tags, MiniMax wants a structured caption -- so the
   prefill must come from the profile, never a constant.

**The prefill respects "never modify the user's words."** `prefillFrom` replaces the `style_tags`
only when it still equals the built-in default; an edit the user already made is left alone. A
test pins it (and the `styleTagsFromGuide`/`structureOptions` helpers are pure and tested).

**The form is verified by `tsc`/`oxlint`/build and the store tests; its rendering is not.** The
component logic is thin (store projections), and per WORKFLOW 5 the visual claims are for the
producer's click-through, not something I can composite here. The Generate button is wired and
disabled while `generating`, but the streaming result is T-208.

**Next:** T-208, the generation UI -- streaming the draft, the thinking trace, cancel, and the
truncation banner.

### 2026-08-25 (later still) — T-208 landed directly; the generation UI renders what the model is already sending

**Landed directly, as with T-204-T-207.** Frontend-only: a `LyricOutput` section in the
LyricsStudio below the brief form, plus two pure helpers in the store. vitest 70 -> **76 tests**.

**The one idea this task exists for: reasoning is proof of life.** `generationPhase` derives
`starting -> thinking -> writing` from the snapshot, with `thinking` (reasoning flowing, no
content yet) taking precedence over `starting` because that window is the 44 seconds during
which an otherwise-healthy generation shows nothing (LLM-SURFACE 12.1). `thinkingTail` shows the
newest reasoning on the status line -- the fix is the content the model is already sending, not
a spinner. The `thinking`-beats-`starting` guard is armed by mutation (collapsing it fails
`test_starting_then_thinking_then_writing` and nothing else).

**The truncation banner is a suggestion, not a second action.** The frontend cannot raise
`max_tokens` (the backend computes it from the brief via `token_budget`), so the banner says
"try a longer length, then generate again" and the retry is the existing Generate button plus
the Length field. This is the honest shape of "retry with more budget" given where the budget
actually lives.

**Rendering is producer-click-through, as always.** The draft, status, cancel button and banner
are thin store projections verified by `tsc`/`oxlint`/build; the visual claims are WORKFLOW 5
territory. The cancel button reuses the existing `.job-cancel` style rather than a new token.

**Next:** T-209, the versioned editor -- which also wires `library::lyrics` to Tauri commands
(`create_doc`/`save_doc`/`list_docs` have no frontend path yet) and carries the version
list/approve deferred from T-206.

### 2026-08-25 (later still) — T-209 landed directly in three parts; the versioned editor and the lyric store wiring

**The largest phase-2 task, landed in three commits** (T-209a backend, T-209b store, T-209c
UI), each gate-green. `library::lyrics` finally has a frontend path, the version list/approve
deferred from T-206 landed, and the LyricsStudio draft became an editor.

**T-209a -- the seam.** `lyrics_open` / `lyrics_save` / `lyrics_lint`, plus a `default_project`
helper that creates "My First Song" on first use and reuses it after -- there is exactly one
project and one working document until Phase 4. `lyrics_save` validates the doc id against the
whitelist before it touches a path, so a bogus id from the frontend cannot write outside the
project. `lyrics_lint` runs `create-core`'s lint against the profile + brief and returns an empty
vec on a missing profile -- the lint is advisory, and nothing to check against is not a fault.

**T-209b -- the store.** `bridge/lyricdoc.ts` mirrors `LyricDoc`/`LyricVersion`/`LyricSource`/
`LintFinding` (severity re-derived frontend-side, since the backend's `severity()` is not on the
wire). The store gains `doc`, `findings`, and the version actions: `loadDoc`, `commit(source)`,
`commitGenerated` (auto on `done`, reading the model from config), `saveDraft` (human without
versions, edited with), `restore`, `approve`, `lint`. The handoff is `approvedText(doc)` -- a pure
selector Phase 3's AudioStudio reads, no navigation side effect.

**Two design decisions worth naming.** (1) **Generation auto-commits** on `done` with source
`Llm`, model read from `useConfigStore` -- the alternative (an explicit "save generation" step)
adds a click for the common case. (2) **`LyricSource::Edited` is chosen by `saveDraft`**, not by
the component: an edit of an existing version is `edited from vN`, typing into an empty document
is `human`, and the branch lives in the store where it is tested.

**T-209c -- the UI.** The draft is now a textarea; the version list shows number, source label,
a one-line preview, and per-version Restore/Approve; lint findings render as warning vs info
advisories; Save and Check buttons sit under the draft. The approve handoff is a store action
(`approve` sets `doc.approved`, `approvedText` exposes it). One layout note: `saveDraft`'s
"human vs edited" test is the one that pins the `LyricSource` rule.

**Test counts:** `app` crate 33 -> **35** (2 backend), vitest 76 -> **87** (11: version helpers,
the document-store actions, `saveDraft`). `tempfile` added to `src-tauri` dev-dependencies -- the
only new dependency, already in the workspace via `library`.

**Rendering is producer-click-through.** The editor is thin store projections, verified by
`tsc`/`oxlint`/build and store tests; the visual claims are WORKFLOW 5 territory. The
end-to-end flow (generate -> edit -> approve) is exactly what T-211's live milestone checks.

**Next:** T-210, the consent-gated prompt optimizer and the shared `<PromptDiff>` component.

### 2026-08-26 -- T-210 landed directly in two parts; the consent gate is the whole feature

**Landed directly, as with T-204-T-209**, in two gate-green commits: T-210a (backend),
T-210b (the diff, the component and the store). The last piece of Phase 2 before the live
milestone.

**What is optimized is the assembled brief, not the lyrics.** T-202 chose labelled lines for
the user message partly so this diff would read well, and this is the task that spends that:
the optimizer is handed the assembled brief, told which four lines it may rewrite (Theme,
Genre and style tags, Mood, Era and references) and which five it must reproduce word for
word (Structure, Language, Point of view, Explicit content allowed, Target duration), and its
answer comes back beside the original. `test_every_brief_label_is_classified_as_rewritable_or_fixed`
walks the real `assemble_user_message` output and fails if a brief field ever reaches the
model with no rule attached -- the mutation that matters, since adding a field is the way this
quietly breaks.

**No backend check enforces the fixed lines, and that is the design.** The obvious addition is
a validator that rejects a rewrite touching Target duration. It would be a second answer to a
question the consent step already answers: a model that rewrites a settings line produces a
highlighted change the user has to accept before anything is sent. The diff is the gate, so
the diff had better be honest -- which is what the one test the whole component rests on is
for. `test_panes_reassemble_both_texts_exactly` asserts each pane's spans concatenate back to
the exact text; a diff that renders a lossy picture of the prompt would have the user
accepting something other than what gets sent.

**A word diff, not a line diff.** The optimizer rewrites the middle of a labelled line, so a
line diff reports every touched line as wholly replaced and shows the user nothing. LCS over
word-and-whitespace tokens, spans merged so a rewritten phrase is one highlight, with a 1500-
token ceiling that degrades to a whole-text replacement rather than allocating a table sized
by a paste.

**Three product rules that only look small.** (1) Editing any brief field drops an accepted
prompt -- it was written against the old brief, and keeping it would leave the form describing
one song while Generate sent another. (2) `prompt_optimized` records the *accepted* prompt,
not that the optimizer ran; a reverted rewrite never reached the model and a sidecar claiming
otherwise is a false record. (3) One rewrite in play at a time: Optimize is disabled while a
proposal is on screen or a prompt is accepted, so the text being replaced is always the one
the user can see. All three have tests; (1) and (2) are the ones that would have shipped
wrong.

**`<PromptDiff>` knows nothing about lyrics** -- two strings and three callbacks, plus
optional pane labels and a note. Phase 3's audio tags use it unchanged, which is what the
phase file asked for.

**One naming collision worth remembering:** `promptDiff.ts` beside `PromptDiff.tsx` fails
`tsc` on a case-insensitive filesystem (TS1149/TS1261) even though both files exist happily on
disk. The pure module is `wordDiff.ts`.

**The optimizer prompt has never met a model.** The lyric prompt was captured working before
it was written down; this one is a first draft, said plainly in its module docs so the
confident wording is not mistaken for evidence. T-211 now carries a measurement as well as a
click-through: does the rewrite come back as the same labelled lines, does it reproduce the
five fixed lines, and does the rewritten brief actually produce a better song.

**Test counts:** `app` crate 35 -> **41** (6), `create-core` 74 -> **80** (6), vitest 87 ->
**101** (14). No new dependencies.

**Rendering is producer click-through.** The diff panes, the edit toggle and the accepted
banner are verified by `tsc`/`oxlint`/build and the pure tests; the visual claims are
WORKFLOW 5 territory.

**Next:** T-211, the Phase 2 live milestone -- and the close of the phase.

### 2026-08-26 (later) -- T-211 part one: both automated measurements run, both pass

**The two halves of the milestone that could be automated were, and they were run against
`gemma4:12b-32k` on the local Ollama.** Steps 2, 3 and 5 -- the click-through and the on-disk
check -- remain for the producer; the checklist is in [tasks/phase-2.md](tasks/phase-2.md).

**The optimizer prompt is now a measured surface.** Five round trips: the rewrite came back as
a well-formed brief in **5 of 5**, and the five fixed lines (Structure, Language, Point of
view, Explicit content allowed, Target duration) were reproduced word for word in **5 of 5**.
No truncation, no commentary, no fences, 3.4-3.6 s per call. `OPTIMIZER_MAX_TOKENS = 1024` was
a guess and is now measured adequate. The module docs no longer say the prompt is unverified,
because it no longer is -- leaving that caveat in would have been as misleading as the
overconfidence it was written to prevent.

**The first run of that harness failed, and the harness was what was wrong.** It reported
"labels intact 0/5". The cause: the model **adds** an `Era and references` line when the brief
leaves that field empty, in 5 of 5 runs -- and the check tested the label list for equality.
Era is on the rewritable list, the added line is well-formed, and it reaches the user as an
added line in the diff, so that is the optimizer doing its job on a field the user left blank.
`LabelReport` now separates the three failures that actually make a rewrite undiffable
(dropped, invented, shuffled) from the one that does not. **Second time this phase that a rule
about model output had to be run against model output before it was right** -- the lint
scanner was the first. The lesson is not "write better checks", it is that this class of check
cannot be finished offline.

**The `reasoning_effort` policy works end to end, and the numbers are not close.** Three live
lyric generations from the real assembled prompt: 1333 / 1726 / 1592 characters,
`finish_reason: stop` every time, **0 characters of reasoning**, first content delta at
**0.19-0.43 s**. The baseline this replaces was 85 characters and a first delta 44.08 s into a
44.65 s stream (LLM-SURFACE 12.1). Whole generation 6.9-9.2 s, consistent with the 8.2 s
recorded at the phase boundary.

**The lint earns its place.** Over those three generations it made 4, 6 and 1 findings, every
one a production cue the model wrote inside the lyrics -- `[dreamy female vocals]`,
`[driving beat]`, `[slow build]`, `[fade out]` -- plus an `ExtraSection` for `[Outro]`. Stray
directions in **3 of 3**, against the 10-of-13 rate measured at the phase boundary. The model
is still breaking the profile's own contract with the contract stated plainly in its system
prompt, which is exactly why T-202b's decision to catch this after generation rather than
forbid it in the prompt stands.

**Both measurements are ignored tests, not scripts**, so they live with the code they measure
and are re-runnable after any prompt, lint or policy change:
```
cargo test -p app -- --ignored optimizer --nocapture
cargo test -p app -- --ignored lyric_generation --nocapture
```

**Next:** steps 2, 3 and 5 -- the producer's click-through, and the on-disk check that
`prompt_optimized` records consent. Then `phase2-done`.

### 2026-08-26 (later still) -- T-211 steps 2, 3 and 5: the click-through, and what it found

**The producer ran the three steps no test can make.** Everything the phase set out to build
works: generation, editing, versioning, the lint, approve, the optimizer diff, accept, revert,
the brief-edit reset, and the on-disk record.

**Step 5 is the one worth reading in full**, because it is the T-210 claim only a real run
proves. The document on disk after the session:
```
approved: 3
v1 {"kind":"llm","model":"gemma4:12b-32k","prompt_optimized":false}
v2 {"kind":"edited","from_version":1}
v3 {"kind":"llm","model":"qwen3.5:397b-cloud","prompt_optimized":true}
```
v1 generated before optimizing, v3 from a prompt the user accepted, and the flag records the
difference. **`Edited` carries no `prompt_optimized` and should not** -- the producer flagged
its absence on v2 as possibly wrong. v2's provenance is "edited from v1", and v1 carries its
own flag; copying it onto the edit would be the two-sources-of-truth hazard the sidecar rules
exist to prevent. The chain is the record.

**The lint's hit rate is model-dependent, and the spread is large.** `gemma4:12b-32k` produced
**8 findings** on one generation -- seven production cues written inside the lyrics plus an
extra `[Outro]`. `qwen3.5:397b-cloud` on the same brief produced **none**. Both are healthy
outcomes and neither is a bug: the phase-boundary measurement (10 of 13) and the T-211
measurement (3 of 3) were both gemma4. The lint is not dead code for a well-behaved model, and
it is not noise for a badly-behaved one -- but "the model writes production cues" is a fact
about a model, not about models, and Phase 3's profile docs should not state it as universal.

**Three UI defects, all found by clicking, all fixed in T-213.** Each is worth naming because
none of them could have been caught any other way:
1. **The draft textarea rendered black on the dark ground.** A textarea does not inherit the
   page colour, and `.lyrics-draft` never set one. Every other textarea in the app happens to
   sit on a class that does.
2. **The approval notice was invisible in practice, while being correct in code.** It rendered,
   `approvedText` is right and tested, and the badge proved `doc.approved` was set -- but it sat
   at the foot of the panel *below the lint findings*, so a lyric carrying eight advisories
   pushed it off screen. The producer reasonably concluded the feature did not exist. **A
   correct component in the wrong place is indistinguishable from a missing one**, and no test
   in this repo can see layout.
3. **A check that found nothing said nothing.** Empty findings meant both "clean" and "never
   ran". A `linted` flag separates them, and any draft change clears it -- findings carry line
   numbers, so a stale one points at a line the user has since edited.

**Still open before `phase2-done`:** the producer re-runs steps 2 and 3 against the T-213
fixes. Nothing else is outstanding.

**One thing deliberately not built, now in the backlog:** the Lyrics Studio does not say when
the configured model is remote. The wizard does, which satisfies the 2026-08-24 decision as
written -- but this session generated an unreleased lyric on `qwen3.5:397b-cloud` from a screen
that never mentions it. Raised for the owner rather than decided at a phase close.

### 2026-08-26 (later still) -- T-214: the approval notice, and what two false reports were really saying

**Reported missing twice; rendering both times.** The document on disk carries `approved: 1`
with version 1 present and 1765 characters of text, so `approvedText` returns a string and the
line was on screen for both reports. Two causes, and the first is mine:

1. **T-213 changed the copy and not the checklist.** The step said to look for the "ready for
   audio" line; T-213 had reworded it to "...is what audio will use", so the phrase existed
   nowhere in the app. A checklist and a UI that disagree turn a working feature into a failed
   step -- and the producer was right to report it as one.
2. **The treatment was too quiet to find.** T-213's fix was to move the line above the lint
   findings, on the theory that eight advisories had pushed it off screen. That theory was
   probably right and still insufficient: a small green sentence sitting among other small
   green sentences does not register. **Twice reported missing is a fact about the design, not
   the reader.**

Approval is a property of the document, so it now renders as a `vN approved` **status pill in
the output panel's header**, beside the generation status -- the same primitive the wizard
uses, in the one part of the panel that is always in view. The sentence stays, reworded to the
words the checklist actually uses.

**The general fix is `approvedLabel`.** Both rounds were correct logic derived inline in a view
no test can see. It is now a pure selector with tests, like `approvedText` and
`generationPhase` before it. The rule this phase keeps re-teaching: **anything a view decides
inline is a thing no test in this repo can check**, and the visible-state decisions are exactly
the ones worth pulling into the store.

**Two owner decisions recorded**, both from the same session: the remote-model disclosure stays
in the wizard only (closing the question T-211 raised), and the Gemma lyric recommendation goes
under review as OQ-7 -- it was measured with a hand-tuned system prompt this app does not
reproduce, and unaided against this app's own prompt, qwen wrote clean lyrics where gemma wrote
stray production cues.

**Phase 2 status:** steps 1, 3, 4 and 5 pass. Step 2 passes except the approval notice, which
is what this task fixes. One re-check of step 2.6 and the phase tags.

### 2026-08-26 (session close) -- Phase 2 complete, tagged `phase2-done`

**The milestone passed on the re-check.** The approval pill was found where T-214 put it; the
producer confirms the earlier line had been on screen and they were looking for different
words. All five T-211 steps pass. Phase 2 is closed and tagged.

**What Phase 2 shipped:** a brief form with profile-driven prefills, streaming generation that
shows the model's reasoning as proof of life, a versioned editor with restore and approve, an
advisory structure-tag lint, a consent-gated prompt optimizer with a shared `<PromptDiff>` that
Phase 3 reuses for audio tags, and one JSON file per lyric document carrying every version and
its provenance. Test counts across the phase: `create-core` to **84**, `app` crate to **41**
plus 2 live measurements, vitest to **109**.

**The lesson of the milestone, stated once so Phase 3 inherits it.** Steps 1 and 4 were
automated, passed first time, and found nothing. **Every defect came from a person clicking**,
and three of the four were invisible to `tsc`, `oxlint` and 109 tests because they were about
where something sat on screen and whether config had ever been written:
- **T-212**: the wizard let a model be picked and tested while never writing `config.json`. The
  test call could not catch it -- `llm_test` takes the endpoint as an argument, so it passed
  against a config that did not exist. Third instance in this repo of a command with no caller.
- **T-213**: a textarea rendering black on the dark ground; the approval notice below eight
  lint advisories; a clean check saying nothing.
- **T-214**: that notice again, reported missing while rendering, half of it caused by a
  checklist I reworded the UI out from under.

The recurring shape is **correct logic derived inline in a view**. `approvedLabel` was the
answer, as `generationPhase` and `approvedText` were before it: pull the decision into the
store where a test can reach it. Phase 3's param panel and LoRA stack are far more stateful
than anything here, so this is the habit to carry, not the exception.

**Open for Phase 3, in the order they will bite:**
1. **Re-verify the comfy-mcp surface against the live server before writing T-301.** It has
   moved once already, and the pipeline touches more of it than Phase 1 did.
2. **`SaveAudioAdvanced.format` is a V3 dynamic combo** and unresolved (MCP-SURFACE 5). The
   lossless save-node swap is a correctness requirement, not a nicety, so this blocks the
   pipeline rather than decorating it.
3. **OQ-7**: which model `data/lyric-llms.json` should suggest. Not a Phase 3 blocker -- a JSON
   and docs edit whenever the owner's comparison is done.
4. **`default_profile_id` is still never persisted**, the same class as T-212 but degrading
   silently to `ace-step-1.5-turbo`. Phase 3 owns the profile picker and should fix it there.

**Session ends here.** Working tree clean, gate green, everything pushed.
### 2026-08-27 -- Phase 3 opened: the surface re-verified, and the blocker cleared by running it

Session ritual first: PROJECT.md, ARCHITECTURE.md and the ROADMAP all agreed with `git log`
at `37cd446`, tree clean, in sync with origin. **No drift to fix** -- the first session in a
while where that was true on the first check.

**The verification pass, and what it changed.** Full evidence in
[docs/MCP-SURFACE.md 16](docs/MCP-SURFACE.md).

- **Versions:** comfy-cli **unchanged at 1.16.0** -- which is why the tool *names* held.
  ComfyUI went v0.33.3 -> **v0.34.1**. Worth knowing for the wizard's health pill: reading
  `freshness` with the server **down** reported `outdated: true`, and `launch_comfyui` then
  brought it up current, because the owner updates as part of launching. A stale reading on a
  stopped server is not a stale install.
- **What did not move:** the ACE-Step turbo template still `runnable: true` with **33 slots at
  identical addresses**, both duration slots and both seeds where the profile expects them.
  MiniMax still fails on exactly one hardcoded `fp16` filename with the same three
  `COMFY_MATCHTYPE_V3` warnings. Both shipped profiles are still correct as written.
- **What did move:** the LoRA list went **95 entries to 53** and the case-variant directory
  disappeared. The picker's design requirements are unaffected -- epoch checkpoints still
  dominate, `training_state.pt` files are still listed and still not loadable -- but
  ARCHITECTURE 5a's numbers were stale and are now marked historical. Also four tools exist
  that MCP-SURFACE 1 never listed (`discover`, `free_memory`, `upload_file`, a local
  `run_template`), `run_workflow` grew `confirm_spend`/`timeout_seconds`, and **`job` grew
  `action="error"`** -- a normalized failure view the queue panel should read instead of
  parsing status.

**The `SaveAudioAdvanced.format` blocker is closed, and the answer was not the expected one.**
It cannot be set through `set_workflow_slot`: the dynamic combo is not surfaced as a slot at
all, and the attempt errors `[workflow_slot_invalid]` naming the widgets that do exist. So the
format is a **graph edit** -- a positional `widgets_values` entry whose **array length varies
by format**, because `flac` has no sub-widget while `mp3`/`opus` carry a `quality` sub-combo.
`flac` is the only lossless option the node offers; there is no WAV, and no bit-depth control,
so the ceiling is 16-bit/48 kHz and the UI must not imply otherwise.

I did not stop at validating it. `validate_workflow` **documents dynamic-combo sub-inputs as
one of its own blind spots**, so a clean validate proves nothing about the format -- exactly
the "checked nothing, reported valid" hazard 9.3 already records in another form. So the swap
was run: template copy, node 107 retyped, 10-second generation, output parsed from the file
header -- `fLaC` magic, 48 kHz, 16-bit stereo, **480000 samples = 10.000 s exactly**, ratio
0.471. Real lossless, and the two duration slots stayed in sync through the edit.

**The finding that would have shipped a bug.** The MiniMax template carries
`SaveAudioAdvanced` **already configured to `mp3`/`V0`**. ARCHITECTURE 7 step 3 said the
pipeline intervenes where the template disagrees with the profile's `output` block and
described MiniMax as the one that "already ships `SaveAudioAdvanced`" -- a **node-class**
test. That test passes MiniMax and hands MP3 to the mastering chain, which is the precise
outcome the lossless rule exists to prevent. The condition is now the **format value**.
This is the same shape as T-212 and the two before it: a check written against the thing that
was easy to observe rather than the thing that mattered.

**Owner decisions this session.**

1. **No lyric-model recommendations at all** -- OQ-7 withdrawn rather than answered. The app
   is not a place to promote models; its users already have a go-to, many of them on APIs, and
   **assuming everyone runs Ollama is not logical**. What the app owes them is connecting to
   whatever they already use. For the record, his own finding was that local **qwen** is the
   best he has tested with no prompt adjustment -- but it does not become a suggestion.
2. **Testing another API is not a blocker.** Breadth of endpoint support is the goal; where a
   provider question arises, connect to one and find out. ComfyUI's HTTP API and any cloud
   endpoint are equally available -- **neither has ever been tested here**, only local stdio.

**A live consequence of decision 1 that needs deciding, not assuming.**
`reasoning_effort: "none"` -- the fix for a whole song arriving as 99% chain-of-thought -- is
sent **only where `thinks` is true**, and `thinks` exists only where Ollama's native
enrichment answered. That was a safe rule when Ollama was the assumed path. If most users are
on OpenAI-compatible APIs the app cannot enrich, then **most users never get the field**, and
the 44-second-before-first-token behaviour is theirs by default. Not a Phase 3 blocker, but it
is the first thing decision 1 breaks, and it belongs in the same task as the suggestion
removal. Recorded rather than fixed on a guess -- the repo's rule is that a prompt/parameter
change against a third-party surface gets measured, and the measurement here needs a
non-Ollama endpoint.

**State at close:** ComfyUI left running at 127.0.0.1:8188 (I launched it; `stop_comfyui`
ends it). No code changed -- docs only. `tasks/phase-3.md` does not exist yet; the briefs are
the next artifact, and they can now be written against a verified surface with the save-node
mechanism known rather than open.

### 2026-08-27 (later) -- Phase 3 briefed; T-301 landed, and my brief put the copy in a dead state

Phase 3's breakdown is written ([tasks/phase-3.md](tasks/phase-3.md)), **T-301 ... T-314**,
ordered so everything testable without a running ComfyUI comes first. T-301 is the first
task to land in the phase.

**T-301 -- the app recommends no lyric model.** The suggestion layer is gone whole:
`data/lyric-llms.json`, both `suggestions.rs` modules, `Suggested`/`MissingSuggestion`, the
"recommended for lyrics" chip, and the help text carrying an `ollama pull` command. What
survives is what was never a recommendation -- the remote-model privacy disclosure,
`Option<bool>` capabilities with unknown never rendered as false, and `preselect`'s
**settings** half (a configured model wins; an uninstalled one selects nothing), now three
tests in `src-tauri`. `app` crate 41 -> 43 tests, vitest 109 -> 108.

**Two things the brief found that the phase entry had not**, both by reading the code rather
than reasoning about it:

- **`DataDir` had exactly one consumer** -- the suggestion load. Left behind it is dead code,
  and the gate runs `clippy -D warnings`.
- **`bundle.resources` listed `"../data/*.json"`** while `data/` held only that one file.
  Deleting it leaves the glob pointing at a directory a fresh clone will not have, and
  **`npm run gate` cannot see it**: the gate runs `vite build`, never `tauri build`. Called
  out as a producer click-through item rather than trusted to CI.

**The defect in this task was mine, and it is the same shape as T-213/T-214.** I wrote the
new empty-state copy into the `not_configured` branch. `Setup.tsx` always calls `probe` with
a non-empty `DEFAULT_BASE_URL` constant, so **`not_configured` is unreachable from this
wizard** -- a user with no local model lands on `unreachable`, which showed only a raw
connection error. The executor transcribed the brief faithfully; the brief was wrong about
which state the user reaches. The guidance now renders on `unreachable`, where it also names
the address, because nothing else on screen reveals it.

Third time in three tasks that the defect was **a correct-looking thing attached to the wrong
state**, and the second time the state in question was one no test exercised because no test
could reach it. The Phase 2 lesson said to pull decisions into the store where a test can
reach them; this adds a corollary for the views that remain: **when writing copy for a state,
check the state is reachable.**

Also changed after the run: an unrequested sweep replacing every section sign in MODELS.md
with the word "section", reverted on rows the task never touched; `llm_probe`'s doc comment,
which described an `Err` arm for reading shipped data it no longer reads and can no longer
take at all; one `cargo fmt` miss on a call left multi-line after losing an argument -- the
sixth instance of that class; and a stale comment describing `preselect` as beating a
suggestion.

**T-301b is the task that actually delivers the owner's decision, and it came out of writing
T-301's brief.** `DEFAULT_BASE_URL` is hardcoded in five places and **the wizard has no
endpoint field at all**, nor one for the API key, though `has_key` already rides on
`LlmStatus::Ready` and `SecretKey::LlmApiKey` has been plumbed since T-004. So the LLM step
can only ever reach a local Ollama on the default port: a user on a hosted API cannot connect,
which is the one capability the owner named. Removing the suggestion list without this would
have left the Ollama assumption fully load-bearing and merely invisible. **Owner decision: the
field ships prefilled with the Ollama address** -- nothing regresses for local users, and a
prefilled field still shows everyone else what the app had been assuming.

**Outstanding for T-301:** the producer click-through in the brief -- `npm run dev` starts and
the step renders (the real check on the `tauri.conf.json` change), the model list and
disclosure still read correctly against a running Ollama, and the new copy appears with
nothing listening on 11434.

### 2026-08-27 (later still) -- T-301b landed; the executor built a test stack this repo does not have

The LLM step now has an endpoint field and a write-only API-key field, both persisted, so
the app can reach any OpenAI-compatible endpoint. Until today `DEFAULT_BASE_URL` was a
constant in five places with no way to point it anywhere else -- the load-bearing half of
the Ollama assumption, where the suggestion list T-301 removed was only the visible half.
Frontend only: `llm_probe`/`llm_test` already took `base_url`, the three secret commands were
already registered, `SecretKey::LlmApiKey` already whitelisted. vitest 108 -> 113.

**The executor's run did not compile, and the reason is worth keeping.** My acceptance
criterion asked for a test that the key input is never populated from the backend. It
answered by importing `@testing-library/react` and rendering the component -- inside a `.ts`
file, which cannot hold JSX -- against a repo that has **no DOM test stack at all**: vitest
runs in `node`, there is no jsdom, and none of the three packages it needs are installed.
Every existing test in this app is pure logic, by construction.

The executor was not wrong about what the criterion asked for. **The criterion asked for
something this repo cannot express**, and the honest version of it is a store selector --
`keyField(status)` -- with two pure tests, which is also exactly what this phase file's own
opening note demands. The write-only property itself is **guaranteed by construction**: no
Tauri command returns a secret value, and the input reads only from local draft state. There
is no code path a test could catch, so it is a review item, not a test. Saying that plainly
beats a test that appears to prove it.

**Second correction, and it is the same mistake twice.** I specified `not_configured` as the
state a cleared field produces. It is not: blank means the **default**, since the prefill is
the app's baseline and there is no useful state where the step points at nothing. As briefed,
clearing probed null while the sync effect refilled the box -- the message read "enter an
address" beside a filled-in address. One rule now. `not_configured` is therefore unreachable
again and is commented as type-complete only. **That is twice in two tasks that I put
user-facing copy into a branch nothing can reach**, which is why the corollary from the last
entry is now written into the brief itself rather than just the log.

**Outstanding, and it is the whole point of the task:** point the app at a **non-Ollama**
endpoint -- a hosted API with a key, or LM Studio -- and confirm the list and a test call.
That path has never been exercised in this repo's life. It is also what makes **T-302**
measurable, since Ollama's own cloud models still go through native enrichment and so do not
answer the question about endpoints the app cannot enrich.

### 2026-08-27 (later still) -- T-301b verified live: the app reached a non-Ollama endpoint

The click-through passed, including **the item that had never been exercised in this repo's
life**: a hosted OpenAI-compatible API listed its catalogue and returned a good test call.
The API-key badge survives a restart and offers Remove, and the key never reappears in the
input. T-301b is done.

**A lyric run on `qwen3.8-flash` produced the finding, and it is not the one the click-through
was looking for.** The model reasoned at length; the reasoning rendered as status text above
the editor; the lyrics then arrived clean in the box with **no reasoning text in the
document**. That is `ChatDelta`'s `Content`/`Reasoning` split (T-108) holding against a
**second provider's wire format** -- until today the rule that both spellings are read, and
that only `Content` may reach the user's document, was justified by one vendor's stream.
Another vendor's stream fed the same code and the document received only content.

It also confirms **T-302's premise and answers none of it.** `reasoning_effort: "none"` is
sent only where `thinks` is true, and `thinks` comes only from Ollama's native enrichment --
so on this endpoint the field was never sent, and the long think the producer sat through is
the unsuppressed default. The conservatism is now visibly costing something. What is still
unmeasured: whether that endpoint honours the field, ignores it the way Ollama ignores its own
`think: false`, or errors on it; which spelling its stream uses; and the first-content-delta
timing with and without. Recorded as [LLM-SURFACE 13](docs/LLM-SURFACE.md), with 13.1 naming
the three measurements. **T-302 is now cheap to run** and should go next, while the endpoint
is configured.

Open and small: the streamed reasoning renders between the approval badge and the lyric box,
which is where T-208 put it. With a model that thinks *a lot* that block can be long, and
nobody has yet looked at whether it should cap or scroll. Not reported as a problem -- noted
so it is looked at deliberately rather than discovered.

### 2026-08-27 (later still) -- T-302 measured: the conservative rule is costing real money

Ran against the endpoint T-301b made reachable. Harness committed as an `--ignored` test
beside T-211's (`cargo test -p app -- --ignored reasoning_effort --nocapture`); it reads the
endpoint from `config.json` and the key from the keychain, and **never prints the key**.
`reqwest` added as a **dev-dependency** of `src-tauri` for the raw-SSE half -- dev-only,
already in the tree via `llm-bridge`, nothing in the app talks HTTP directly.

**The answer is possibility 1 of the three: QwenCloud honours the field.** 33.12 s -> 1.13 s
to first content, 2771 -> 235 completion tokens, both runs a complete song. The rule that
sends `reasoning_effort` only to endpoints the app can enrich was written when the cost was
patience on a local model. On a paid endpoint it is **11.8x the billed tokens on every
generation**, and the user watches a model think for half a minute first.

**I did not change the rule, and the reason is the rule's own logic.** Two providers honour
the field; that is not evidence a third will not reject it, and an unsupported parameter sent
blindly turns lyric generation into an error for whoever's endpoint is strict. The move the
evidence actually supports is **discovering acceptance per endpoint instead of inferring it
from enrichment** -- and the app already makes exactly the right call to discover it in, the
wizard's test call. Proposed as **T-302b**, not taken unilaterally: it trades robustness
against cost, and the cost is the owner's.

**The second finding was not on the list.** QwenCloud streams **`reasoning_content`**, never
`reasoning`. Every prior capture was Ollama's `reasoning`. The 2026-08-24 rule to read both
spellings was written from documentation, defensively, with no provider in hand that needed
it -- and the first hosted endpoint this app ever reached needed it. Had it read only
`reasoning`, the producer's qwen run would have shown a blank panel for 33 seconds rather
than the thinking text they described. Worth recording in a repo whose habit is to delete
defensive code that never fires.

Also from the producer: the streamed reasoning **is already capped and scrolls**, so the
long-think case does not swamp the editor. Styling to make that reassuring rather than merely
tolerable goes to the backlog rather than a task. And QwenCloud publishes an
**Anthropic-compatible** endpoint alongside the OpenAI-compatible one -- which is the second
wire format `LlmProvider` has been deferred against since T-109, now available whenever that
question is picked up.

### 2026-08-27 (session close) -- T-302b verified live: 33 seconds became 1 to 2

The payoff T-302 measured is real in the app. The producer ran the wizard's test call against
QwenCloud and generated a lyric: **back in 1-2 seconds**, against the 33.12 s to first content
that the same endpoint gave with the field unsent (LLM-SURFACE 13.1). `config.json` carries
`"accepts_reasoning_effort": true`, so the verdict reached disk -- the half of this that the
T-212 class of bug lives in, checked rather than assumed.

**An unplanned confirmation of the design's central distinction.** By the time the check ran
the producer had switched models, from `qwen3.8-flash` to **`glm-5.2`** -- a different
vendor's model on the same gateway -- and the verdict was still there and still applied. That
is exactly what "acceptance is per endpoint, honouring is per model" (LLM-SURFACE 13.4) was
built for: the endpoint fact survives a model change, `choose` preserves it while
`saveEndpoint` clears it, and a third model on a second vendor honoured the field without
anything being re-probed.

**The arc, end to end.** T-301 removed the app's opinion about which model; T-301b removed the
assumption about where it runs; T-302 measured what that assumption had been costing; T-302b
made the app find out for itself instead of inferring. The through-line is the same one the
repo keeps rediscovering: **the app should verify a third-party fact rather than derive it
from something adjacent.** `thinks` was a good proxy for one provider and wrong as a rule.

Also this session: [docs/CSS-TODO.md](docs/CSS-TODO.md) opened, so styling gaps get written
down when they are noticed instead of being rediscovered at the Phase 5 polish pass. Two
entries, both from click-throughs -- the model list's unstyled scrollbar (the list itself
handles the producer's **163-model** endpoint with no lag) and the streamed-reasoning panel.

**Next: T-303**, `default_profile_id` persistence and the profile picker -- the last of the
Phase 2 carry-overs, and the same "never written to config" class as T-212.

### 2026-08-27 (later) -- T-303 verified live; T-304 briefed, and the type was already there

**T-303 passed every check**, including the one it was written around: with ComfyUI stopped
the profiles still list, tagged "cannot check", and the Audio page carries the not-running
notice -- readiness stayed information rather than becoming a gate. `default_profile_id` is
written on selection, changes as the model changes, survives a restart, and the Lyrics Studio
follows it. **Fourth reader-with-no-writer in this repo, and the first one checked against the
file rather than the screen.**

**T-304 turned out narrower than the phase file said.** `GenerationSpec`, `InputValue`,
`LoraRef`, `LyricRef` and the `ResolvedSlots` alias have existed since T-003; what was never
written is `resolve_slots`. The brief is therefore about the **fan-out** alone -- and the
fan-out is where the two traps the profile abstraction exists to hide actually live:
`duration_s` writes `94.duration` **and** `98.seconds`, one seed writes `94.seed` **and**
`3.seed`. Neither failure shows up until a track exists at the wrong length or refuses to
reproduce, so the acceptance criteria name the invariant (*every* declared address carries the
value) rather than the mechanics.

Three decisions the brief settles, each recorded because the opposite is defensible:

- **Only what the spec sets is written.** The template already carries defaults, so writing
  every declared slot would make a profile's `default` a second source of truth against the
  template's.
- **Types are matched exactly, never widened.** `set_workflow_slot`'s structured form
  preserves the type it is given (MCP-SURFACE 9.1), so an `Int` accepted for a `Float` control
  lands as an integer in a FLOAT slot -- and a `Seed` demoted to `Int` is the unreproducible
  track that `InputValue`'s adjacent tagging was introduced to prevent.
- **`create-core` gains `thiserror`, its second dependency ever.** The crate has been
  serde-only with no error type at all; `ResolveError` is its first. Noted in the brief rather
  than done quietly, because "create-core has one dependency" was a property worth noticing
  before it stopped being true.

### 2026-08-27 (later still) -- T-304 landed; mutation testing found the guard that mattered

`ModelProfile::resolve_slots` exists: the fan-out from semantic choices to the slot values
actually submitted. `create-core` 77 -> 94 tests, and it gained `thiserror` as its second
dependency ever (`Cargo.lock` grew exactly one line -- an edge to a package already in the
tree, as briefed).

The executor's run was faithful and its tests were **not** vacuous: the two fan-out tests
assert both addresses with non-default values, so mutating `resolve_slots` to write only the
first address failed both immediately.

**Then a second mutation found a real hole.** Loosening the seed arm so an
`InputValue::Int` is accepted where a `Seed` belongs -- the precise demotion that makes a
track unreproducible, and the reason `InputValue` is adjacently tagged at all (T-003) --
**passed all 22 tests**. `test_type_mismatch_errors` existed, but it exercised a *float*
control; nothing guarded the seed. Two tests added, both re-checked by re-running the
mutation.

Second time in this repo that mutation testing has found guards written and never armed
(T-110 was the first), and the shape is identical both times: a test named for a *mechanism*
covers one instance and reads as if it covers the class. **The habit to keep: after a task
whose whole point is a correctness rule, mutate the rule and watch the suite fail.** A green
suite is evidence only against the mutations someone tried.

Also this run: the seventh `cargo fmt` miss, and an unused `BTreeSet` import that was unused
in the lib and used in a test -- it belonged inside `mod tests`.

### 2026-08-27 (later still) -- T-305a landed; the mutations the brief named all died, and two more did not

`ensure_lossless_output` exists in the new `create-core::graph`: every audio save node in a
workflow is rewritten to `SaveAudioAdvanced` with `widgets_values` **rebuilt** to
`[filename_prefix, "flac"]`. `create-core` 94 -> 104 tests, and it gained `serde_json` as its
third dependency (promoted from dev-dependency; `Cargo.lock` unchanged, the package was
already in the tree).

The executor's run was faithful to the brief and the fixtures are the real templates. **All
three mutations the brief named turned the suite red**, and the middle one is the evidence
the whole task was shaped around: patching `widgets_values[1]` in place instead of rebuilding
the array **passed the ACE-Step test and failed only MiniMax**. Exactly the trap MCP-SURFACE
16.3 predicted -- a suite with one fixture would have shipped the stale `"V0"`.

**Two further mutations found holes the briefed three did not reach:**

1. **Deleting the entire `links` array passed every test.** The executor's
   `assert_other_nodes_unchanged` walked the nodes arrays pairwise, so nothing outside them
   was compared -- not `links`, not `extra`, not `last_node_id`. A workflow with no links is
   a disconnected graph, and T-306 would submit it. Replaced with `without_node` +
   whole-document equality, plus an `assert_ne!` guard so the comparison cannot go vacuous if
   the node id ever stops matching.
2. **Stopping after the first save node in each array passed every test.** Neither shipped
   template has two, so nothing enforced the "every" in the function's own contract. Added a
   synthetic three-save-node workflow (two top-level, one nested).

Both were re-checked by re-running the mutation against the new tests.

**The pattern worth carrying**: the briefed mutations test what the brief already understood.
The ones that find something are the mutations aimed at what the *tests* assume -- here, that
"unchanged" meant "the nodes are unchanged" and that "every" was covered by fixtures that
each have one. Third and fourth holes mutation testing has found (T-110, T-304 before them).

Also this run: the eighth `cargo fmt` miss and a `clippy::needless_lifetimes` failure, both in
the executor's own test helpers, neither in the briefed reference code.

### 2026-08-27 (later still) -- T-305b briefed; the splice was run live, and the near-miss was the finding

`tasks/t-305b-brief.md` is ready. The reference implementation was compiled, run against the
ACE-Step fixture, and its output **submitted to the live ComfyUI** -- `valid: true`,
`converted_node_count` 11 -> 13, completed in ~19 s, audio written.

**Then the near-miss, which is the real output of this session.** I built the same splice with
one plausible mistake -- loaders inserted, consumer link left sourced at the anchor -- expecting
validation to reject it. It did not. `valid: true`, zero errors, same converted node count, job
`completed`, `error: null`, audio written, **and not one byte of it touched by either LoRA**.
ComfyUI prunes unreachable nodes silently. Recorded as MCP-SURFACE 17.1 and as a standing
decision, because it generalises past LoRAs to every graph edit the pipeline will make.

Getting to that answer cost three dead ends, each worth not repeating:

1. **Compare the audio.** Two runs of the *unmodified* template, same seed, sampling forced
   greedy, differ in 98.1% of their bytes. ACE-Step is not reproducible run-to-run at all
   (17.3) -- which is now a constraint on what `provenance` may claim.
2. **Read the engine log.** `get_logs` returned a plausible run with `0 patches attached`. Its
   `mtime` predated every submission by nine hours: comfy-cli only captures a server it
   launched itself, and the owner launches his own (17.4). I nearly reported that stale line as
   evidence the LoRA had not applied.
3. **Poison the LoRA.** Point the splice at a `training_state.pt`, expecting a load failure to
   prove the node executes. It succeeded -- ComfyUI warns on unmatched keys and continues. That
   corrects MCP-SURFACE 4, which claimed those files cause failures (17.6). The design
   consequence is stronger, not weaker: picking one now yields a silent no-op.

What settled it was `GET /history/<prompt_id>`, the executed API prompt. Correct:
`78.model=["112",0]`. Dangling: `78.model=["104",0]`, with 111 and 112 present, correctly
configured, and feeding nothing.

**Why this took a long session and was worth it:** three of the four things I tried to verify
with returned a confident, wrong-shaped answer -- a clean validation, a stale log, a successful
poison run. Any one of them, taken at face value, produces a brief that ships the bug. The
brief now leads with the comparison table and requires the chain test as a traversal, because
'the loaders are present with the right names' is true of the broken graph.

Also settled while in there: `widgets_values` is `[lora_name, strength_model]` (live schema),
spliced loaders become ordinary addressable slots so T-308 can change a strength without
re-splicing (17.5), and `last_node_id` can exceed the top-level maximum -- MiniMax declares 43
against a top-level max of 40 -- so id allocation takes the max of declared and present.

### 2026-08-27 (later still) -- T-305b landed; the chain test was checking the field the engine ignores

`splice_loras` exists. `create-core` 104 -> 118 tests. The executor reproduced the reference
implementation faithfully and its own test coverage was good -- fourteen tests, every acceptance
criterion, including the fan-out case and a synthetic stale-high-water-mark graph I had only
described in prose.

**All four briefed mutations died**, and the first one died hard: the dangling splice took out
five tests including both chain tests. That is the failure the whole brief was built around, so
it mattering was the point.

**Then a fifth mutation found the hole, and it was in the chain test itself.** Setting every
loader's `inputs[0].link` to null -- leaving the `links` array perfectly correct -- **passed all
118 tests.** `assert_model_chain` read only the `links` array.

Two runs on the live install established which representation actually matters (17.8):

- Anchor's `outputs[].links` left stale -> `valid: true`, and the **executed prompt is identical
  to the correct splice**. Cosmetic; it only renders wrong if the graph is opened in ComfyUI,
  which the owner does routinely.
- Loaders' `inputs[0].link` null -> **`valid: false`**, `required_input_missing` on node 112.

So the UI-to-API converter builds from `inputs[].link`, and the chain test was asserting the one
of the three edge records the engine ignores. It now checks all three, with the two live results
written into the doc comment so the next person does not re-derive them. Both mutations now fail.

**Worth naming, because it is a pattern now.** The brief demanded a chain test *because* a
field-by-field check would pass the dangling graph -- and the chain test that resulted had the
same shape of flaw one level down: it verified the representation that was convenient to read
rather than the one that is load-bearing. Making a test 'about the real invariant' does not make
it about the real invariant; only checking what the consumer consumes does. Fifth and sixth holes
mutation testing has found (T-110, T-304, twice in T-305a, now here).

Also this run: the ninth `cargo fmt` miss, the same `clippy::needless_lifetimes` on a test helper
as last time, and two drive-bys reverted -- a `section`-wording sweep across T-305a's landed doc
comments (against the crate's own `(MCP-SURFACE 9.1)` convention) and `SaveNodeChange` shuffled
above the error enum for no reason.

### 2026-08-27 (later still) -- T-306 briefed and split; the seed the app would have lied about

Briefing the pipeline meant resolving the shipped ACE-Step profile against the real template for
the first time. Two of the seven addresses it writes **do nothing**: `3.seed` and `94.seed` are
link-fed from `PrimitiveInt` 109, `set_workflow_slot` reports both `applied`, and the engine's
executed prompt reads `seed: ["109", 0]`. Every generation would have used the template's seed
while the sidecar recorded the user's -- and batches, which are N seeds of one spec, would have
been N identical jobs.

**The near-miss inside the near-miss:** the obvious guard, "flag any link-fed slot", is wrong.
The same template feeds `94.duration` and `98.seconds` by link too, and those writes land,
because node 99 is a frontend-only `PrimitiveNode` whose links are dropped at conversion. Proof:
99 holds 120, the consumers were written 10, the engine ran 10.0. A guard that condemned all
four would have been a false alarm on half of them, and false alarms are how guards get deleted.
So `audit_slots` keys on the source node's class, and reports what it could not check rather
than skipping it.

Also verified for the brief: `serde_json::to_value(InputValue)` sends the adjacent tag over the
wire and is rejected for INT and STRING alike -- a wrong conversion that fails closed (18.2);
an over-range value warns on write but fails validation (18.3); and `KSampler.seed` really does
declare the full `u64` T-003 claimed, while `PrimitiveInt.value` caps at `i64::MAX`, so this
template's usable seed range is narrower than the node's (18.4).

Split into **T-306a** (the pure seam plus the profile fix, briefed) and **T-306b** (the Tauri
command). T-306a's regression test is the one that matters: resolve the shipped profile against
the real fixture and assert no address is inert. It fails on the profile as it stands.

**The pattern, now three tasks running:** T-305a asked whether the format value was right rather
than the node class; T-305b asked whether the chain reached the consumer rather than whether the
nodes existed; this asks whether a write is read rather than whether it was accepted. Every one
of them is the same question -- *does the thing downstream actually see this?* -- and every time
the convenient signal said yes.

### 2026-08-27 (later still) -- T-306a stalled twice on my brief, not on the code

Two runs, no edits. Both stops were mine.

**Run one** asked for `profile.rs`: my file list named three files and the seed change reaches
five sites. Corrected, and the correction found a site the executor had not: adding
`109.value` to `VERIFIED_ACE_STEP_SLOTS`, without which the typo guard fails after the gate.

**Run two** asked whether line 30 was the only doc comment to change (it is), and then said it
would output the full updated files -- and stopped. That question was answerable; the real
problem was underneath it. **Aider runs in `whole` edit format**, re-emitting every `--file` in
full, and I had scoped a task across `generation.rs` (27 KB), `profile.rs` (27 KB) and
`graph.rs` (49 KB): ~102 KB to emit before writing a line of new code.

`graph.rs` went 18 KB -> 49 KB in a single task (T-305b) and I did not look at what that meant
for the next brief. **The executor lane has a working-set budget and briefs have to be written
against it**, the same way they are written against the ~400-line diff limit.

The fix was also the better design: `audit_slots` moves to a new `audit.rs`. `graph.rs`'s own
module doc says *"pure workflow graph **edits**"*, and an audit edits nothing -- so the module
boundary was wrong on merit before it was wrong on size. `graph.rs` now drops out of the task
entirely, and the run's working set falls to ~60 KB. Reference code compiled and linted
standalone in the new module before the brief went back.

Also switching this run to `--edit-format diff`, with a note to fall back to `whole` if the
model handles it badly. `whole` will not survive the crate getting bigger.

**Worth keeping:** two stalls cost nothing but time, because the executor asked instead of
guessing -- the "If unclear, do not guess" clause earning its place twice in one task. The
failure mode to watch is the opposite one, where a brief is *just* answerable enough that the
executor proceeds on a wrong assumption.

### 2026-08-27 (later still) -- T-306a landed on the third attempt; the seed bug is closed

`--edit-format diff` worked: small targeted hunks, `graph.rs` untouched, and the run completed
instead of stalling. `create-core` 118 -> 126 tests, and the shipped ACE-Step profile now writes
its seed to `109.value`, the one address that reaches the sampler.

**One miss, and it was in the site list I wrote.** §4 item 5 said the expected-address set swaps
`3.seed` and `94.seed` for `109.value`; the executor swapped `3.seed` and left `94.seed`. The
gate caught it -- one failing test, one line to fix. Worth noting the shape: the instruction
named two addresses in one sentence and only one got acted on. Naming each edit on its own line
would have been harder to half-apply.

**All six briefed mutations killed.** Two more from review:

- Reading the link's **target** node type instead of its source -- caught.
- **`audit_slots` returning an empty audit** -- caught by four tests, but *not* by
  `test_no_inert_slots_in_shipped_ace_step_profile`, the test this whole task exists for. An
  empty audit has no inert slots, so the headline assertion passed on a function that did
  nothing. Added vacuity guards -- addresses non-empty, `unchecked` empty, `link_fed` non-empty
  -- and re-ran the mutation to confirm it now bites. Same fix as T-305a's `assert_ne!`, and the
  same lesson: an assertion of the form "nothing bad was found" is only as good as the proof
  that something was looked at.

Also moved the two `to_slot_value` tests from `audit.rs` to `generation.rs`, beside the method
they cover. Every module in this crate keeps its own tests; a test that lives one module away
from its subject is one the next editor will not see.

### 2026-08-27 (session close) -- handoff: what the next session should carry forward

Phase 3's **pure half is done**. `create-core` can resolve a spec to slot values, make the save
node write FLAC, splice a LoRA stack into the MODEL chain, and tell you whether a slot write
will actually reach the engine. **Nothing generates audio through the app yet** -- T-306b is the
seam that wires it, and it is unbriefed.

**Read before writing any pipeline code.** Three things were established by running them, and
each contradicts a reasonable assumption:

1. **A clean `validate_workflow` does not mean an edit took effect.** A LoRA chain spliced in but
   feeding nothing validates clean, runs, and writes audio with no LoRA applied. It *is* good for
   enum, range and missing-input errors. MCP-SURFACE 17.1.
2. **`applied` from `set_workflow_slot` does not mean the value is read.** ACE-Step's seed wrote
   two addresses that the engine ignored. Fixed, and `audit_slots` is the standing guard --
   but it reports subgraph interiors as `unchecked`, so **MiniMax's seed is unverified, not
   working** (18.5, backlogged).
3. **ACE-Step is not reproducible run-to-run.** Two identical runs, fixed seed, greedy sampling:
   98.1% of bytes differ. No check may rest on two runs matching, and whatever the UI says about
   seeds must not promise the same waveform back. 17.3.

`GET /history/<prompt_id>` is the only surface that shows what the engine actually ran (17.2).
It settled all three. Reach for it whenever the question is "did that edit land".

**Operational notes for the executor lane:**

- **Aider now runs with `--edit-format diff`.** The default `whole` format re-emits every
  `--file` in full and stalled T-306a twice; `graph.rs` alone is 49 KB. Keep `diff`, and keep
  briefs' file sets small. **The executor lane has a working-set budget** and briefs have to be
  written against it, the same way they are written against the ~400-line diff limit.
- **Name each edit on its own line.** T-306a's site list put two address swaps in one sentence
  and only one was applied. The gate caught it, but the shape is worth avoiding.
- **Mutation testing after every correctness task is now standing practice**, and it has found a
  real hole six times (T-110, T-304, twice in T-305a, T-305b, T-306a). The mutations a brief
  names test what the brief already understood; the ones that find something are aimed at **what
  the tests assume**. Three tasks running, the same flaw appeared: an assertion of the form
  "nothing bad was found" passing because nothing was looked at. Check for vacuity explicitly.

**Two `.md` files are the authority over anything remembered or inferred:**
[docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) for anything comfy-mcp or ComfyUI (18 sections now),
and [docs/LLM-SURFACE.md](docs/LLM-SURFACE.md) for endpoints and streaming. ARCHITECTURE 7 has
been corrected twice this phase by findings in those files; if it disagrees with them, they win.

**Left deliberately undone:** MiniMax seed verification and a declared range for
`InputSpec::Seed` (both in the backlog); the two styling items in
[docs/CSS-TODO.md](docs/CSS-TODO.md). Test tracks named `T305B_*`, `det_*`, `poison_*`,
`stale_anchor` and `null_input` are sitting in the producer's ComfyUI `output/audio` and can be
deleted.

### 2026-08-27 (later still) -- T-306b briefed, and the phase file was wrong about `local_check`

Session ritual first: PROJECT.md and ARCHITECTURE.md against `git log` -- no drift, tree clean,
`1482590` is the session-close commit the snapshot describes.

**The brief's headline is a correction.** The T-306 stub said the pipeline should gate on
`local_check` before running. Following that would have made MiniMax Music 3 ungenerable: the
check runs at fetch time, before the profile's `slot_overrides` are applied, and MiniMax is
`runnable: false` over precisely the filename its override fixes. `models.rs` already opens with
a paragraph on why readiness never reads that field; the pipeline inherits the trap and adds one
of its own, because it fetches before it fixes anything. Fourth time this phase that an
available signal answered a different question than the one being asked.

**The reference code was written, compiled, run and mutation-checked before the brief went out**
-- 6 new tests green, `fmt`/`clippy`/`cargo test --workspace` clean at 51 tests for `app`, then
the tree reverted. Five mutations were run and all five bite. Two are worth naming:

- **Dropping the write-back** of the edited graph is caught *only* by re-reading the submitted
  file. The returned `output_format` says `flac` either way. That is the fifth consecutive task
  where "nothing bad was found" would have passed on a function that did nothing -- the check
  is now written into the brief as a criterion, not left to review.
- **Moving the audit below `set_slots`** is caught only by asserting the *call count* on the
  refusal path. It is the difference between refusing a bad run and performing it.

**The one structural change:** `mcp-bridge`'s mock transport is exposed behind a `test-support`
feature and taken as a dev-dependency of `src-tauri`. Four `cfg` lines. Every command so far
made one MCP call; this one makes four in order against one file, and ordering is the only thing
that can go wrong in it. `cargo build -p app --lib` was watched recompiling `mcp-bridge` without
the feature, so nothing reaches a shipped binary.

**Working set for the run: ~36 KB across seven files**, four of them a few lines each -- under
the ~60 KB the successful T-306a run carried. `create-core` is not passed at all; every
signature the task needs is in the brief.

**Not verified live, and deliberately:** no generation was run. The four-call sequence is proven
against the mock; that it produces audio is T-314's job, and it is also the first chance to
settle `vram_gb_min: 8`.

### 2026-08-27 (evening) -- T-306b landed; the app can queue a job, and has never run one

The executor reproduced the brief's reference implementation exactly -- byte-identical modulo
line endings -- so the review was not about whether the code matched the brief. It was about
what the brief's own tests could not see.

**The finding: the LoRA splice had no positive test.** The suite proved a *bypassed* LoRA is
not spliced. Two mutations pass it:

1. Remove the splice branch. (Caught only by an unused-import warning -- an accident, not a
   test.)
2. Splice into `graph.clone()`. **No warning, gate green, `lora_nodes` correctly populated in
   the `Submission`, and the submitted file carries no LoRA at all.**

The second is the exact failure MCP-SURFACE 17.1 documents -- a track with none of the user's
LoRAs and nothing anywhere saying so -- occurring inside the module written to respect it. Added
`test_an_enabled_lora_reaches_the_submitted_file`, which finds the reported loader id **in the
file that was submitted** and checks its class, name and strength. Both mutations now fail.

`app` 45 -> 52 tests. Gate green.

**What is true now:** `generate_audio` fetches a template to a per-job copy, refuses a spec whose
writes the engine would ignore before writing anything, sets every addressable slot, splices the
LoRA stack, makes the save node write FLAC, validates, submits, and hands the prompt id to the
existing pump. **What is not true yet:** any of it having produced a sound. There is no UI
calling it (T-308), nothing ingests its output (T-311), and no GPU has seen one of these graphs.

**Push check, asked and answered.** 23 commits were sitting unpushed -- all of Phase 3, not just
this session. Scanned the range and the whole history: no key literals, no `sk-` strings, no
bearer tokens, no home paths or usernames, and the captured workflow fixtures carry no absolute
paths. The QwenCloud key is out of reach by construction -- the two credit-spending live tests
read it from the OS keychain via `library::secrets::get_secret`, `config.json` holds endpoint and
model only and lives in the app data dir, and the only `sk-` in the repo is the `"sk-secret"`
fixture asserting the session log redacts it. Safe to push.

### 2026-08-28 -- T-307 briefed, and the fixture it needed

Wrote [tasks/t-307-brief.md](tasks/t-307-brief.md) and, first, captured the list it is about.

The phase file had been saying since T-301 that the 53-entry LoRA list was captured into
`testdata/mcp/`. It was not. Read it live -- ComfyUI was down, so comfy-cli answered from its
`object_info` cache; the 53 choices and the `strength_model` range match 16.5 and 17.7 exactly,
so it is a faithful copy of the 2026-08-27 read and the fixture keeps the `stale: true` flag
that says so. The case-variant pair behind the dedupe rule still cannot be captured (seen once
on 2026-08-23, described, gone since before the 24th), so it is a second file carrying
`"_synthetic": true` and a `_why` field, with a test asserting that flag survives.

**The catalog:** 53 raw choices -> 12 pickable entries in 6 groups, 21 exclusions each with a
reason. 21 `training_state.pt` files excluded (17.6: picking one does not fail, it silently
applies no LoRA), 20 epoch checkpoints folded behind an expander, one `final/` promoted, paths
carried verbatim because the path is what `splice_loras` writes into the loader.

**The thing worth remembering:** the real fixture cannot catch the likeliest bug in the module.
Because `loragoth` has a `final/`, every epoch is superseded and the epoch number is never
compared -- so a lexicographic comparison, where `epoch-90` beats `epoch-300`, passes the whole
suite. The test that catches it filters `final/` out of the real list: the same directory, mid
training run. Reference implementation written, formatted, clippy-clean at 136 create-core tests,
and all seven mutations killed before the brief was written.

Ready for the Aider run.

### 2026-08-28 (later) -- T-307 landed, and two rules the owner asked to be written down

`create-core` 126 -> 137 tests, gate green. The catalog turns 53 raw `lora_name` choices into 12
pickable entries in 6 groups with 21 reasoned exclusions.

**Review found two more sorts the captured list cannot test.** ComfyUI hands back `choices`
already sorted, so the group ordering and the within-group ordering are both satisfied by
accident on the fixture -- delete either sort outright and all fourteen other tests still pass.
Both mutations survived the briefed suite. Closed with one test that runs the same real list
**reversed** and asserts the groups come out identical, which states the real invariant: the
catalog is a function of the set of choices, not the order they arrive in. Ten of ten mutations
killed.

That is the third task running where a suite proved an absence and never the presence, and the
second where the input's own tidiness hid the rule. The generalisation, now in phase-3.md for
T-308 onward: **when the data a fixture captures already satisfies a rule, the rule is
untested** -- feed it the same real data with that property removed.

**Two owner rules written into the docs.** Aider is a token-saving device only, and the lane is
chosen before the brief is written (WORKFLOW 1, AGENTS hard rules). And doc freshness got the
rule it was missing: verify a doc's *claim* against the repo, not against another doc (WORKFLOW
6). The existing rule only ever checked docs against `git log`, which by construction cannot see
a doc that was wrong the day it was written -- which is what both T-306b and T-307 hit.

**Cleared the stale claims that prompted it**, rather than only writing the rule: AGENTS.md item
5 still described Phase 3 as not started and carried a "trust PROJECT.md if we disagree" escape
hatch; ROADMAP said Phase 1 delivered a `ComfyBackend` trait that was deferred twice and does not
exist in the code, still quoted the stale 95-entry LoRA figure, and said "Phase 0 briefs exist
now".

### 2026-08-28 (later still) -- T-308 split, T-308a landed

Whole-of-T-308 costs about 1100 lines across two Rust commands, the bridge, the panel model,
the component and its CSS -- nearly three times the 400-line rule, and T-306a stalled on brief
size once already. Split into **T-308a** (the pure model, no ComfyUI needed) and **T-308b**
(the commands and the panel). Same ordering that made T-304, T-305 and T-307 possible.

T-308a is the **first task in the architect-direct lane** the owner defined this morning. Its
brief therefore does not restate the reference implementation -- the code is the code, and
duplicating it into a brief is exactly the cost the lane rule exists to avoid. What the brief
carries is what does not survive in source: the findings, the rejected alternatives, and the
invariant behind each test. Frontend 128 -> 141 tests, gate green, seven mutations run and
seven killed.

**The finding: a `u64` seed cannot survive JavaScript.** `InputValue::Seed` exists in
`create-core` so a seed cannot be demoted to another number type, and its own tests pin
`Seed(u64::MAX)`. None of that binds the webview -- above 2^53-1 a JS number changes on the
way through, JSON cannot carry a BigInt, and a seed typed as 18446744073709551615 would arrive
in Rust as ...616, generate, and be written into the sidecar as fact. The panel refuses those
seeds instead of clamping them. Third time this phase that a guard held in the layer that owns
it and not in the layer above.

Also caught in passing: the first draft added eight `oxlint` warnings (`no-shadow`,
`unicorn/no-array-sort`). Non-fatal, and the gate would have passed with them. Fixed anyway --
a repo at zero warnings stays there or it is not a signal.

### 2026-08-28 (evening) -- T-308b's data path landed, the panel briefed

Split T-308b by lane rather than by layer, which is the lane rule doing its job. The
`profile_inputs` command, the bridge call and the panel store are small and test-bearing, so
they were written and verified here and are landed: 141 -> 151 frontend tests, 52 -> 54 app
tests, six mutations run and six killed. `<ParamPanel>` is ~300 lines of JSX and CSS with no
logic in it -- because T-308a put every derivation in `params.ts` and this put every piece of
state in `paramPanel.ts` -- so it is briefed for Aider with an exact class list, the copy
strings written out, and a producer click-through.

**Found while writing it:** the profile knows the node *instance*, not the *class*, so the
three `from_node_choices` enums cannot be filled without resolving `94` against the template.
That is T-308c, with the fix named. Verified the live schema while checking:
`TextEncodeAceStepAudio1.5` has keyscale (34), language (51, default `en`) and timesignature
(**4 values, `2 3 4 6` -- numerators, not `4/4`**). Two things noted in passing: that node's
`seed` max is `18446744073709551615`, so ComfyUI itself corroborates T-308a's ceiling, and its
`duration` runs to 2000 s while the profile caps at 300 -- the profile is deliberately
narrower and should not be "fixed" to match.

The reference Rust needed `cargo fmt` before the gate went green -- the exact failure
WORKFLOW 1 warns about, on the first Rust I had written in this lane.

### 2026-08-28 (night) -- T-308b landed; the panel exists

The Audio view now shows a real settings panel built from the profile's own declarations.
Frontend 151 -> 154 tests, gate green.

**The gate came back red, and it was the brief's fault.** `Control` carried
`range: Range | null`, so nothing narrowed it on `kind`, and the JSX this brief specified
verbatim -- `min={control.range.min}` -- did not compile. Fixed by making `Control` a
discriminated union rather than by adding a null check for an impossible state; a guard like
that reads as if the bounds were optional and leaves a dead branch behind forever. Second time
in two tasks that the executor reproduced the brief exactly and the brief was the thing that
was wrong.

**Review moved one derivation out of the view.** `distinctGroups` was in the component,
deciding which fieldsets render and in what order -- and vitest runs in `node` with no DOM, so
nothing in the gate could reach it. Now `groupsOf` in `params.ts`, with tests. Its ordering
rule was untestable against the shipped profile, which has exactly one group: sort them
alphabetically and nothing notices. Same trap as the LoRA catalog in T-307, same answer -- the
real declarations plus one more group, labelled so the two orders disagree. Three mutations,
three killed.

**And the run deleted a comment it had no business touching**, the note in `AudioStudio.tsx`
explaining why the unknown-profile wording must not promise a fallback the app does not
perform. Restored. Worth watching: an executor given a file to modify will tidy things it was
not asked about.

**Nothing here has been looked at by a person yet.** The gate cannot see any of it and neither
can vitest without a DOM -- the click-through list is in the brief, and the seed-refusal row is
the one that matters most.

### 2026-08-28 -- T-308b click-through passed (producer, live app)

All seven rows of the brief's list, run by the producer against the running app. First Phase 3
work a person has actually looked at.

- Controls render in musician order: tags, lyrics, duration, bpm, key, time signature,
  language, seed.
- **No negative-prompt box**, and "Not offered by this model" carries the profile's recorded
  reason.
- Key, time signature and language are disabled and say to start ComfyUI -- and read as a
  different situation from the negative-prompt line, which was the point of keeping
  `fromNode` and `omitted` apart.
- Advanced collapsed by default; opening it shows steps, shift and the five-control
  **Planner sampling** fieldset.
- The seed is filled on open, differs between sessions, and **Reroll** changes only it.
- **A seed of `18446744073709551615` is refused with a message.** The T-308a finding is now
  confirmed behaviour rather than a code-reading argument: nothing is rounded, and no sidecar
  will record a seed the user did not choose.
- Switching to Lyrics and back keeps typed tags and the seed -- the store's reload guard
  holding in the real remount path, not just in a test.

**What this does not mean.** No audio has been generated. The panel builds a `GenerationSpec`
nothing submits yet (T-310), three of its controls have no options until T-308c, and no GPU
has seen one of these graphs. T-314 is still the first live run.

### 2026-08-28 (late) -- T-308c: the panel is complete, and a cache stopped lying

Key, time signature and language now fill from the node registry. `InputSpec::Enum` gained the
`node` field the last session identified as missing, the ACE-Step profile names
`TextEncodeAceStepAudio1.5` on all three, and one schema read serves all of them. Entirely
architect-direct: every piece was small and test-bearing, so there was nothing for an executor
to save.

**The finding is bigger than the task.** `nodes(action="get")` succeeds while ComfyUI is down,
answering in full from comfy-cli's cache with `stale: true` and a warning naming the
connection that failed -- and `mcp-bridge` was throwing both away. Every caller was treating a
cache as the installed truth with no way to tell. The fixture captured for T-307 turns out to
be exactly such a response, so it is also the test for this.

For key signatures a stale list is nearly harmless. The same call enumerates LoRAs, and there a
cached list hides the one the user trained an hour ago -- so the warning had to exist **before**
T-309 builds the picker on the same path. *(This paragraph also claimed a cached list offers
deleted files and that picking one completes silently. Measured 2026-08-28 and wrong: the
pipeline's `validate_workflow` step rejects an unknown `lora_name` outright. 19.3.)*

Every wording decision sits in `withChoices` rather than JSX, so all four states are testable
in a repo whose vitest has no DOM. Retry is wired because ComfyUI is usually started after the
app, and options that can only be fetched once leave three dead dropdowns with no way back.
Seven mutations, seven killed.

**Owing a click-through** -- specifically that the three dropdowns fill once ComfyUI is
running, and that with it down they say the list is cached rather than presenting it as fact.

### 2026-08-28 -- T-308c click-through: the warning was firing on every healthy install

The producer ran the panel with ComfyUI up and down, which settled the question T-308c left
open and exposed two defects at once.

**A live read carries neither signal.** No `stale` key, no warning -- there is no
`stale: false`. The tri-state reading ("did not say" is not fresh) therefore warned every
single time ComfyUI was running perfectly. Worse than silence: a caution that is always on is
one nobody reads by the time the LoRA picker needs it. Absence is now evidence, because the
live shape has been observed rather than guessed at, and MCP-SURFACE 19.1 carries the two
shapes as a table instead of a hedge.

A mutation then caught that consulting **either** signal alone passed the whole suite -- they
have arrived together on every response so far -- so each now has a test for the case where
the other is missing.

**And the note was unreadable.** On screen it ran: "...may be out of date. served from cache
(http://127.0.0.1:8188): cannot reach http://127.0.0.1:8188/object_info: [WinError 10061] No
connection could be made because the target machine actively refused it Start ComfyUI and
retry to refresh them." Lowercase, unterminated, the URL twice, a Windows error number, and
the one instruction that mattered stranded past all of it. The transport detail is out of the
sentence -- which endpoint failed is the status pill's job -- and a test now asserts the note
stays one sentence with no URL in it.

**Worth keeping:** both defects were invisible to the gate and to seven passing mutations, and
both took one person looking at the screen twice. The click-through is not a formality at the
end of a UI task; for anything whose correctness is a *sentence*, it is the only test there
is.

### 2026-08-28 (session close) -- handoff: the T-310b run, and what follows

**First action next session: run the Aider command at the bottom of
[tasks/t-310b-brief.md](tasks/t-310b-brief.md).** Everything it needs is landed and committed;
working tree clean, gate green (create-core 148, mcp-bridge 96, src-tauri 73, frontend 268).
ComfyUI is up at `127.0.0.1:8188`, **v0.34.2**, comfy-cli **1.16.0**.

**Then:** review the run, producer click-through (six rows, listed in the brief), and the sixth is
the one that matters -- a cancelled row must not present itself as a failure. After that the phase
file's order is **T-311** (output ingestion and the provenance sidecar), which is the next
substantial task and the one whose acceptance bar is "a two-LoRA run reproduces from its sidecar
alone".

**What this session changed about how the next one should work.**

1. **The phase file is not a specification; it is a set of hypotheses.** T-309e's entry named the
   wrong defect, and T-310's entry told the implementer to read a surface that would have
   reintroduced a bug we had just fixed. Both were written before the evidence existed and both
   read as instructions. **Check a phase-file claim against the code or the live surface before
   building on it.** Two for two this session.

2. **A fixture written from the code's assumptions tests the assumption, not the surface.** This is
   now the clearest recurring lesson in the project. `failure_reason` had a green suite and would
   have rendered every node failure as the bare word `"error"`, because its only fixture was a
   hand-written string the server has never sent. The fix is not more tests -- it is **making the
   third-party surface actually produce the case**, even when that takes a deliberate act
   (MCP-SURFACE 24). The four real job outcomes are now in `testdata/mcp/job_outcomes.json`; use
   them rather than writing new JSON by hand.

3. **An absent key is not a value.** Third and fourth occurrences this phase: `action="error"`
   returns two shapes whose keys are mutually exclusive, and `??` guards `undefined` but not `''`.
   Both were caught by tests written to be awkward rather than confirmatory.

4. **The dangerous mutation is the one that restores an absence.** M49 (cancel must not abort the
   pump), M59 (three profile addresses no longer written), M68 (a `profileId` that must survive a
   hop). Each needed a test aimed at a *missing* thing, and two of them needed the code split
   before any test could reach them.

**Standing operational notes, unchanged:** Aider runs `--edit-format diff` and has a working-set
budget -- `theme.css` is now **1514 lines** and is the constraint in the T-310b run. Name each edit
on its own line. Mutation-test after every correctness task, with a deliberate no-op control to
prove the harness. [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) (now 24 sections) and
[docs/LLM-SURFACE.md](docs/LLM-SURFACE.md) outrank ARCHITECTURE and the phase files wherever they
disagree.

**Left deliberately undone, and each is honest rather than forgotten:**

- **`server_died` is unobserved.** Producing it means killing ComfyUI mid-job, which is T-314's own
  check. T-310b's failure rendering is correct for an ordinary node failure and provisional for a
  crash.
- **`get_logs` may have nothing to read.** It returned a log a day stale -- v0.34.1 against a
  running v0.34.2 -- while comfy-cli's own trust signals both said it was fine. A ComfyUI restarted
  by hand is not writing to the file comfy-cli serves, and nothing in the response reveals that.
  T-314 planned to read across a crash; it should check `mtime` first (24.5).
- **Which of comfy-cli's two stores a cancelled job lands in** (23.3). Interrupted-while-running
  versus deleted-while-queued is the likely discriminator; two deliberate cancels would settle it.
- **`action="watch"`** as a progress source (23.5). Nothing the app reads today carries progress at
  all, which is why the queue shows elapsed time.
- **T-309c** (favourites, user display names) -- still recommended for the backlog rather than the
  phase; the click-through said the mechanical labels are fine.
- One probe job, `b72f5438`, sits in the ComfyUI queue history with zero outputs. That is the
  deliberate failure of section 24, not a real run.

### 2026-08-29 -- T-310 finished: one Aider run, and two defects only a person could find

**T-310b ran and landed clean.** The one Aider run of the session, and a faithful transcription:
three files, no scope creep, and the test count held at 268 -- which was the real acceptance test,
since this task's whole premise was that the component decides nothing. One thing changed after the
run, and it was the brief's defect rather than the executor's: the brief's sketch used
`className="panel-title"` without listing it as a new class, so the executor correctly added a rule
rather than shipping a class with no CSS -- but under the most generic name in a file where all
three sibling panels use `<component>-title`. Renamed to `.job-panel-title`.

**Then the click-through found two defects, and both were in `state/` -- the half T-310b's brief
deliberately fenced off.** That fence is the reason they were not T-310b regressions: the panel was
faithfully rendering bad data.

1. **`pending`.** A job waiting behind another read "Running". The producer queued three jobs behind
   a slow MiniMax and saw four rows all claiming the GPU while VRAM sat at 4 GB.
2. **The clock never stopped.** A cancelled row was still counting past twenty minutes.

**The first one was measured, not reasoned about.** Two MiniMax jobs submitted back to back, then
both polled while the second waited, then both cancelled before either finished (MCP-SURFACE 25).
The poll says `running` for the job on the GPU and **`pending`** for the one behind it -- while
`queued`, the only waiting word the app knew, turns out to be what the *submit response* says and
what `newJob` sets locally. So a row read Queued for about a second, the first poll wrote `pending`,
and `statusLabel`'s `default -> RUNNING` took it from there.

**This is the third time this project has been caught assuming it knew ComfyUI's status
vocabulary**, after the missing `cancelled` (section 21) and `failure_reason` reading the error
payload as a string (24.3). The shape is identical every time: a doc comment listing "observed
values" that were never observed, and a green suite. `jobs.ts` said
`Observed values: queued, running, completed, cancelled, error` -- one value the poll does not send,
missing the one it sends most often. **A comment claiming a third-party fact is a claim about a
surface, and WORKFLOW section 6 already says to check those. It does not currently say that a
comment counts.** It should.

**What the session changed about how the next one should work.**

1. **Ask what a producer can see that a test cannot, and put that in the click-through list.** Both
   defects were invisible to `tsc`, oxlint and 268 tests, and both were obvious within seconds of
   watching the panel. The elapsed clock is the sharper example: no test asserted the label twice at
   two different times, so "counts up" passed and "ever stops" was never asked.

2. **A question from the producer may be a defect report that neither party has recognised yet.**
   "Should Queued be on top or bottom?" read as a preference. Underneath it, live jobs were ordered
   newest-first, which lists a pending queue in the reverse of the order ComfyUI runs it. Worth
   answering the question *and* checking what makes it askable.

3. **Mutation testing found a gap in the existing suite, not the new code.** Dropping the
   live/finished split entirely survived every ordering test, because all of them had the live job
   *older* than the finished ones -- where the live group's own ordering lands it on top by
   coincidence. The distinguishing case is the commonest sequence there is: generate, watch it
   finish, generate again. **Mutate the code the change touches, not only the lines it adds.**

4. **The gate caught what vitest accepted.** An `as const` in a new test passed the suite and failed
   `tsc -b`. Checklist item 8 continues to earn its place.

**Left deliberately undone:** `queue_position` is confirmed real (25.2) and deliberately unused --
it lives only on `action="queue"`, which the pump does not read, so "2nd in queue" would mean
polling a second surface on a timer. Recorded as available. `server_died` remains unobserved and is
still T-314's. The T-310b brief's click-through wording ("the running one stays on top") was
ambiguous about the pending case; briefs should name the case, not the vibe.

**Docs corrected this session beyond the session log:** AGENTS.md item 5 still said "T-308 next"
four tasks later, and PROJECT.md's own Phase bullet still said no generation had ever been run --
contradicted by the very next bullet in the same file. Both fixed. The session-start drift check
catches a doc that fell behind a commit; neither of these would have been caught by `git log`.

### 2026-08-29 -- T-311 complete: a track, its recipe, and the app that can show both

**What landed.** Five parts, four Aider runs and one architect-direct change:

- **T-311a** -- `Project::next_track_seq`, `create_core::audio::flac_duration_s`, `library::tracks`.
- **T-311b** -- ingestion: outputs fetched into the project's `tracks/`, the audio filed, the
  sidecar written, on the completion path in Rust.
- **T-311d** -- `Provenance.prompt_id` (architect-direct; numbered `d`, landed before `c`).
- **T-311c** -- `list_tracks`, the `library_tracks` command, the bridge, and `state/library.ts`.
- **T-311e** -- `<Library>`, and its click-through passed all five steps.

**The milestone bar was met and checked against the engine, not against our own tests.** A
two-LoRA ACE-Step run generated from the app wrote a real FLAC (48 kHz, 120.000 s, duration read
from the file's own header) and a sidecar whose every field matches
`GET /history/<prompt_id>`: both LoRA files with strengths and order, the seed at `109.value`, the
duration fanned out to `94.duration` **and** `98.seconds`, tags, the full 1436-character lyric, and
`SaveAudioAdvanced` at `format: flac` (MCP-SURFACE 27).

That also **closed the oldest open question in MCP-SURFACE**: 17.1 recorded that a LoRA splice
feeding nothing validates clean, runs and writes audio, and 20.1 could only call the evidence
against it circumstantial. The executed graph reads `104 -> 111 -> 112` -- each loader's `model`
input names the previous node. 17.1 stays true about `validate_workflow`; what is settled is that
this app's splice is correct.

**Counts, 2026-08-29:** create-core 154, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 83,
frontend 285.

**What this session should change about the next one.**

1. **A background task's "exit code 0" is the wrapper's, not the command's.** Twice a gate that had
   actually failed was reported as succeeding, and both times only an explicit
   `echo "GATE EXIT: $?"` inside the command caught it. **Never treat the notification as the
   gate's verdict.** Read the log or the echoed code.

2. **Four of the five breakages in T-311b were the brief's, not the executor's.** A missing file in
   the `--file` list, a dependency the crate did not have, two private modules, and a test that
   needed an `AppHandle` no test in the crate builds. The pattern: **the brief named things without
   checking they existed or were reachable**. Before writing a launch command, confirm every file
   it names, every crate-level dependency the reference code needs, and that the types are actually
   public at the path used.

3. **Naming a new module after a crate you depend on breaks the whole crate.** `mod library;` in
   `src-tauri` shadowed the `library` crate for every `library::...` path -- ten errors, none of
   them pointing at the new file. The house pattern already avoided this and the brief did not
   follow it.

4. **Mutation testing keeps finding vacuous tests that reading does not.** Three this session: the
   FLAC magic-byte check (a ten-byte ID3 sample never reached it), `is_safe_track_id` (never
   exercised with a bad id), and the counter-order test (it called the helpers itself and never
   drove `ingest_outputs`). All three had names describing what they did not test. **Mutate the
   code the change touches, not only the lines it adds.**

5. **"Omit an empty field, never name it" is now a rule.** A component writing "None" or
   "Not recorded" is authoring *wording*, which belongs in the tested pure module. Showing or
   hiding is a rendering choice; naming an absence is not.

**Left deliberately undone, each honest rather than forgotten:**

- ~~**`server_died` is observed but unrendered.**~~ **Done the same day** -- the producer closed
  ComfyUI mid-generation (MCP-SURFACE 28). T-310b's failure line was provisional for a crash and
  turned out to be exactly that: the row shows ~400 characters of tool diagnostics with the code
  doubled. Now **T-315**. The finding that matters: **the app never sees `server_died`** -- a live
  crash arrives as `server_not_running` from the failing tool call, and `server_died` only appears
  in the state file after recovery, once the pump has already retired.
- **The existing `tr-0001` keeps `prompt_id: None`.** Backfilling by matching timestamps would put a
  guess into a provenance record.
- **Three identical retry rules** in `theme.css` -- in the backlog, with the note that the `2px`
  padding has no token.
- **`resolved_slots` is not shown in the UI.** `94.duration` means nothing to a reader; the values
  stay in the file where reproduction needs them.
- **No playback.** ARCHITECTURE section 9 (`AnalyserNode` + canvas) still has no T-number.
- **Delete, rename, export, reveal, Send to** -- each its own task; delete goes to OS trash.

### 2026-08-29 (session close) -- handoff

**First action next session:** the usual ritual -- PROJECT.md, then check it and ARCHITECTURE.md
against `git log` since this entry. Working tree clean, gate green, everything pushed.

**Then: T-312 (batch by seeds), and T-315 after it** -- the crash path's error copy, briefed in the
phase file with its evidence in MCP-SURFACE 28. T-315 is the smaller of the two and is the last
thing between a crash and a queue row a person can act on.

**On T-312, batch by seeds.** The phase file describes it as N jobs from one spec differing only
in seed, sharing the queue and the ingestion path -- "small, and the feature that makes the two-seed
trap (T-304) visible if it was got wrong." **Check that claim before building on it**, the way
T-311's entry was checked: `GenerationSpec::with_seed` already exists, the queue orders live jobs
oldest-first (T-310d), and ingestion mints one track per output, so most of the machinery may be
there already. The phase file is a set of hypotheses, not a specification -- that has now been true
for T-309e, T-310, T-311, and each time the brief changed once the code was read.

**Standing operational notes:** Aider runs `--edit-format diff`; `theme.css` is now **1646 lines** (2026-08-29)
and is the working-set risk in any UI run. Name each edit on its own line. Mutation-test after every
correctness task, with a deliberate no-op control to prove the harness. Executors replace import
blocks rather than adding to them -- it has now cost two runs, so check the imports first when a
build fails oddly. [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) (27 sections) and
[docs/LLM-SURFACE.md](docs/LLM-SURFACE.md) outrank ARCHITECTURE and the phase files wherever they
disagree.

### 2026-08-29 (later) -- the crash path, produced on purpose

The producer closed ComfyUI while a MiniMax job ran -- the kill-mid-job check T-314 owed and
T-310b's failure rendering was explicitly provisional for. Full evidence: MCP-SURFACE 28.

**Three things were right.** The pump retired within seconds rather than hanging (the behaviour
section 21 exists to protect); the row settled to a failure rather than staying "Running"; and the
library was left **clean** -- no partial track, no stray download in `tracks/`, `next_track_seq`
unmoved. Ingestion runs only on `Done`, and this is the first live confirmation of that rather than
a reading of the match arm.

**One thing was wrong, and only a real crash could have shown it.** The row rendered roughly 400
characters of tool diagnostics -- prompt id, two ISO timestamps, a backticked shell command -- with
the error code and the word "failed" appearing **twice**, because `terminal_outcome`'s `Err` arm
renders `ComfyError::Tool` verbatim and comfy-mcp's own message already opens with the same code.
The single actionable phrase, `run: comfy launch`, is buried in the middle. That is **T-315**.

**The finding that changes an assumption:** *the app never sees `server_died`.* MCP-SURFACE 24.5
assumed a crash would reach the app under that code. It does not. During the outage the tool call
itself fails with **`server_not_running`**; the structured `server_died` record appears only in the
state file **after** the server returns, by which time the pump has retired. Two codes, one event,
two moments -- the same shape as 23.1's three surfaces disagreeing about one cancelled job. Anything
built around `server_died` as the app's crash signal would be built on a code the app cannot
observe.

**Also confirmed incidentally:** `tr-0002`, the track from T-311e's click-through step 3, carries
`prompt_id: 245e9cbf-...`, two LoRAs and 14 resolved slots -- so T-311d's field populates on the
real path, and the "appears without a reload" step was genuine rather than a redraw.

### 2026-08-29 (later still) -- T-312 briefed: the task turned out to be a quarter of what the phase file described

Session ritual clean: HEAD `55157f0` is the commit the last entry describes, working tree clean,
no docs-vs-git drift. So the whole session went into checking the T-312 entry against the code
before writing anything -- the handoff asked for exactly that, and it was right to.

**The phase file's two sentences contained two wrong claims.**

1. *"Sharing the queue and the ingestion path"* reads like work. It is already true. `mint_job_id`
   is epoch-millis plus an atomic counter with a test pinning that two calls in one millisecond
   differ, so N calls are N independent working copies; `pump` files a `PendingTrack` per prompt
   id, so N jobs are N provenance records; `ingest_outputs` mints one track per output file; and
   `queueRows` has listed live jobs oldest-first since T-310d. **No Rust changes.** T-312 is the
   frontend loop nobody wrote -- four files, all in `app/src`.
2. *"The feature that makes the two-seed trap (T-304) visible if it was got wrong."* The trap is
   closed and cannot be the check. Both shipped profiles resolve the seed to a **single** address
   -- `109.value` on ACE-Step since T-306a's `PrimitiveInt` redirect, `37/38.seed` on MiniMax since
   18.5 was settled live. The one surviving fan-out is `duration_s -> ["94.duration",
   "98.seconds"]`, which a batch holds constant.

**And the check a reasonable person would reach for does not work.** "Four variations that sound
different" proves nothing on ACE-Step: two runs on a *fixed* seed already differ in 98.1% of bytes
(17.3). The brief's acceptance is therefore **four sidecars carrying four different seeds** --
provenance, not audio. That is the third time this phase that 17.3 has quietly invalidated an
obvious-looking test.

**`GenerationSpec::with_seed` has no production caller** and, under this brief, still will not: the
loop varies the panel's `values` and calls the existing `specFor`, so `specInputs` keeps sole
ownership of the `{type:'seed'}` tagging that stops a seed being demoted to an `Int`. A second
place building that object is a second place to get a sidecar wrong. The Rust helper stays a
tested, unused convenience -- worth saying out loud rather than letting a future session assume it
is on the path.

**One finding worth its own number, and deliberately not fixed here.** `ingest_outputs` does an
unguarded read-modify-write of `project.json` -- load the project, mint the id, save -- with one
tokio task per job and no lock between them. Two overlapping completions could mint the same
`tr-NNNN`. It has **never been observed**, and the window is narrow: ComfyUI runs one job at a
time, and an ingest is seconds against a minutes-long generation. Batching is the first feature
that makes back-to-back completions ordinary, so T-312's click-through is the first honest evidence
about that gap -- and the producer is asked to report the timing rather than to assume a bug.
Written up as **T-312b**, to be briefed on what the run shows. Calling it a blocker on reasoning
alone would be the thing WORKFLOW 6 exists to stop.

**Next:** run T-312 (the launch command is at the foot of its brief), then T-315, then T-312b if
warranted. Standing notes unchanged: `theme.css` is 1646 lines and is the working-set risk in this
run; executors replace import blocks rather than adding to them. docs/MCP-SURFACE.md is now
**28 sections**.

### 2026-08-29 (later still) -- T-312 landed and passed its click-through

One Aider run against [the brief](tasks/t-312-brief.md), then review, then the producer. Frontend
285 -> 299; no Rust changed, which was the brief's whole finding.

**The click-through passed on the check that could actually work:** the batched tracks carry a
**different seed each** in their Library recipe cards, and the queue listed the batch as expected.
Audio difference was never going to prove anything here -- ACE-Step differs run-to-run on a *fixed*
seed (17.3) -- so provenance was the only witness available, and it held.

**Review found four things, and the most interesting one was mine.** The brief said "do not clear
`last` on a failure", which is right for a *partial* batch -- two jobs really are on the GPU and
the screen should say so -- and wrong for a total one. Generate once, kill ComfyUI, press Generate
again, and the bar showed the transport error and `Queued.` in the same breath, both describing
the *previous* run. The old single-job code had no such bug; the instruction introduced it. Fixed
as a `queued === 0` guard in `notesFor` rather than a clear in the `catch`, so the decision stays
in the pure layer where a test can reach it.

The other three: **the gate was red** on two unused imports, so the run was handed over without
`tsc` passing; the button could count `1 of 4` for a model that can only ever queue one, now owned
by `effectiveCount` and read by both `specsFor` and the bar; and `Queueing…` had its ellipsis
replaced by three ASCII dots while the new select shipped without a focus ring -- the only control
in the app without one.

**A mutation-testing lesson worth more than the mutations.** The first pass reported three
survivors. All three were false: the files are CRLF, and the `perl`/`sed` patterns ended in `
`,
so the edits never applied and I was reading a clean run as a surviving mutant. Verifying with
`git diff --numstat` after each mutation turned three survivors into one. **A mutation you did not
confirm was applied is not evidence of anything** -- and this is the second time this project has
been fooled by an edit that silently did nothing -- the first was a PowerShell `-replace` with a
single-quoted `
` during the T-104b review (2026-08-24), which reverted a mutation only in
appearance. The rule written then was "use the edit tool, never ad-hoc regex on multi-line code";
the amendment is that when a regex *is* used, the diff is the proof, not the exit code.

Of the six real mutations, five died: `notesFor`'s zero guard, `effectiveCount`'s `canBatch` check,
`register` inside the loop, keeping `last` through a failure, and sequential vs `Promise.all`. The
survivor is honest: dropping `specsFor`'s `name === null` passes all 299 tests and is killed by
`tsc` instead. It narrows the computed key, and `effectiveCount` now covers the behaviour it used
to guard.

**T-312b has its evidence, and it is negative.** The click-through was asked to report whether two
jobs' ingests ever overlap. **They did not** -- the tracks appeared in the Library one at a time,
never two arriving together. So the `project.json` read-modify-write race is real in the code and
now *measured* as not opening under an ordinary batch, which is what ComfyUI running one job at a
time predicts. **T-312b stays unbriefed on the strength of that**, not on an absence of evidence;
it is a ten-line mutex if T-313's imported workflows or a remote `comfy_target` ever widen the
window.

*(Corrected within the session: this paragraph first recorded the observation as never having come
back. It had -- "the click-through passed" from this producer covers every step of the written
list, including the thing the list asked to be watched. Reading a summary as a partial report is
the mistake, not the reporting.)*

**Next: T-315**, the crash path's error copy, with its evidence in MCP-SURFACE 28. Then T-313 or
T-314. Standing notes unchanged, except that `theme.css` is now **1683 lines**.

### 2026-08-29 (session close) -- handoff

**First action next session:** the ritual -- PROJECT.md, then check it and ARCHITECTURE.md against
`git log` since this entry. Working tree clean, `npm run gate` green, everything pushed. Counts
verified against a real run at close, not copied forward: **create-core 154, library 55,
mcp-bridge 96, llm-bridge 35, src-tauri 83, frontend 299**, and the 13 `#[ignore]` harnesses the
Working-commands section claims are still 13 (8 + 1 + 4).

**Phase 3 stands at T-301 … T-312 landed.** A person can pick a model, set its inputs, stack LoRAs,
attach an approved lyric, queue one generation or four variations, watch them in a queue that lists
them in the order the GPU will run them, and find each finished track in the Library with the
recipe that made it. Everything in that sentence has been clicked through by the producer.

**Next: T-315**, the crash path's error copy. It is the smallest thing left and the last thing
between a crash and a queue row a person can act on. Evidence is captured (MCP-SURFACE 28) so no
live work is needed to brief it -- but **read the code first, as every task this phase has needed**:
`terminal_outcome`'s `Err` arm in `src-tauri/src/jobs.rs` renders `ComfyError::Tool` verbatim while
`failure_reason` beside it does careful work for the *node* failure path, and the string reaches
the screen through `JobFailed` -> `applyJobEvent` -> `state/queue.ts`. Two things the brief must not
get wrong: **the app never sees `server_died`** (28.1) -- a live crash arrives as
`server_not_running` -- and comfy-mcp's own message already opens with the error code, which is why
the row said it twice.

**Then T-313** (custom workflow import + input mapping), the largest task in the phase and the one
most likely to need splitting, and **T-314**, the live milestone. T-314's checklist is already
partly discharged out of order: the sidecar reproduction and the kill-mid-job check are both done
and recorded. What it still owes is a full-length run, an imported workflow generating, and
settling `vram_gb_min: 8`.

**T-312b is measured and not warranted.** The batch's ingests ran one at a time; the
`project.json` read-modify-write window did not open. It stays in the phase file with the
conditions that would reopen it.

**Three doc corrections this session**, all drift the `git log` check could not have caught because
none of them was ever true:

1. **ARCHITECTURE's two-way mapping rule used the seed as its example** -- "two independent seeds
   (`94.seed` planner, `3.seed` sampler)" -- and its profile JSON mapped `seed` to both. That is the
   arrangement T-306a disproved, and §2a of the *same file* records the correction. Fan-out and
   redirect look identical in a slot list and are opposites in the graph; the example is now
   duration, with the seed kept as the cautionary note.
2. **ARCHITECTURE §5.5 said "batch = N seeds of the same spec"** with no owner. It now says where
   that lives -- the frontend, `specsFor`, one `generate_audio` per spec -- and that
   `GenerationSpec::with_seed` is *not* on the path, so nobody goes looking for a Rust batch command.
3. **AGENTS.md's status line and the Snapshot's test counts** were a task and fourteen tests behind.

**Standing operational notes for the next session:**
- `theme.css` is **1683 lines** and is the working-set risk in any UI run. Aider runs
  `--edit-format diff`; name each edit on its own line.
- Executors replace import blocks rather than adding to them, and this run added a third data point:
  it also left **two unused imports** that failed `tsc`. Check the gate yourself before reviewing
  the diff -- a red gate is faster to find than to read past.
- **Mutation testing: verify the mutation applied.** These files are CRLF, and a `sed`/`perl`
  pattern ending in `
` silently does nothing, so a clean run reads as a surviving mutant. Check
  `git diff --numstat` after each mutation. This has now cost two sessions.
- **"Click-through passed" means every step of the written list passed**, including any item the
  brief asked to be watched. Do not read a short reply as a partial report.
- [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) (**28 sections**) and
  [docs/LLM-SURFACE.md](docs/LLM-SURFACE.md) outrank ARCHITECTURE and the phase files wherever they
  disagree.

### 2026-08-29 (later) -- T-315: the crash path says what to do about it

Ritual first: `git log` since the last entry was the session-close commit itself, working tree
clean, no drift to fix. T-315 confirmed next in both PROJECT.md and the phase file.

**Architect-direct lane**, decided before the brief was written (WORKFLOW section 1). One pure
function and a call-site change is exactly the shape where writing the reference *is* writing the
task, and sending it out is a round trip that cannot change the outcome.

**What landed.** `transport_reason(&ComfyError) -> String` in `src-tauri/src/jobs.rs`, directly
below `failure_reason`, so the two failure paths read as the pair they are. `terminal_outcome`'s
`Err` arm calls it instead of `e.to_string()`. src-tauri 83 -> 87.

The evidence was already captured (MCP-SURFACE 28) so no live work was needed, but reading the
code first -- as the handoff insisted -- is what set the two boundaries the brief was built on:

- **`server_died` never reaches the app** (28.1). It is the code that names this exact event and
  the obvious thing to map, and it exists only in comfy-cli's state file after the server is back,
  by which time the pump has retired. Mapping it would have produced dead code for the one
  situation it describes, and a crash would still have rendered raw.
- **comfy-mcp's message already opens with the code**, and `ComfyError::Tool`'s Display prepends
  it again. That is the doubling, and it is structural rather than a slip -- which is why the
  unknown-code fallback reads `message` and never `to_string()`. Dropping the wrapper fixes the
  doubling even for codes we do not map.

**Two mapped codes, both verified**, and no third invented: `server_not_running` (observed, 28.2)
and `prompt_not_found` (MCP-SURFACE 437, 462). `parse_error_code`'s doc already records why a
wrong slug is worse than none, and the same logic applies one level up -- guessing a code guesses
a remedy.

**The 400 characters were moved, not deleted.** `monitor_job`'s `Failed` arm writes the original
error to `session.log` via the same `SessionLog::open` shape `log_ingest_failure` already uses.
That is what makes shortening the row safe rather than lossy, and it is the half a brief could
easily have skipped.

**Review changed two things, both in the direction of claiming less.** The `prompt_not_found` copy
first read "it was most likely restarted" -- the *code* is verified, the reason an id goes missing
is not, and a queue row is the wrong place to publish an inference. And the crash fixture's comment
stopped calling itself byte-for-byte when it is the recorded message reflowed into a Rust literal.

**Four mutations, four killed.** The fourth is the one worth recording: replacing
`transport_reason(e)` with `e.to_string()` at the call site is caught by *only* the updated wiring
test. I had drafted a note to weaken that test to `matches!(.., Failed { .. })` on the grounds that
it now duplicates the dedicated `Transport` test -- running the mutation is what showed the
duplication is the point. Nothing else covers the wiring, and the weaker version would have let the
entire defect back in through the seam it was reported at.

**Not unit-tested, and said so rather than faked:** the `session.log` write needs an `AppHandle`
and no test in this crate builds one. It is verified by construction and by the click-through.

**Click-through owed** -- the same gesture that found the defect: queue a generation, close ComfyUI
while it runs, confirm the row is one sentence with a next step, confirm the full diagnostic is in
`session.log`, confirm a restart-and-requeue generates, and confirm the library is still clean.
The list is at the foot of the brief.

**Counts after this task:** create-core 154, library 55, mcp-bridge 96, llm-bridge 35,
**src-tauri 87**, frontend 299.

**Next: T-313** (custom workflow import + input mapping), the largest task in the phase and the one
most likely to need splitting, then **T-314**, the live milestone -- whose checklist should absorb
this click-through if it has not been run by then.

### 2026-08-29 (later still) -- T-315 click-through: all five steps

Run by the producer, step by step rather than as a summary. All passed.

The row after a killed ComfyUI, in full: **"ComfyUI stopped while this was generating. Start
ComfyUI, then queue it again."** at 6s under a Failed heading. One sentence, ending in the next
step. No prompt id, no timestamps, no `comfy jobs ls`.

**Step 3 is the one that mattered** and it is why the brief asked for it separately: the ~400
characters are in `session.log` as a `job_status` entry with `ok:false`, carrying the whole
original diagnostic. That is the difference between shortening a message and losing one, and it
was the half of this task a brief could most easily have skipped. Recorded as MCP-SURFACE 28.4,
with the point that matters going forward: **the app's record of a crash and its display of one
are now different strings on purpose** -- the log line is what to ask a user for, and the row is
deliberately not a bug report.

Steps 4 and 5: the next run generated and wrote its FLAC (`fetch_outputs` returned a 12.1 MB file
into `tracks/`), and no partial track appeared for the killed job. 28.3's clean-library finding is
now observed on a second occurrence rather than resting on one.

**This discharges a T-314 milestone line early** -- "kill ComfyUI mid-job -> clean failed state and
retry" is now observed twice, once as the defect and once as the fix. T-314's remaining live work
is the full-length run, the imported-workflow generation (which needs T-313 first), and settling
`vram_gb_min: 8`.

**T-315 is complete.** Counts unchanged from the entry above: create-core 154, library 55,
mcp-bridge 96, llm-bridge 35, src-tauri 87, frontend 299.

**Next: T-313** (custom workflow import + input mapping), the largest task in the phase and the one
most likely to need splitting.

### 2026-08-30 -- T-313 scoped live, split five ways, and T-313a landed

**The scoping changed the design before a line was written**, which is the whole reason this phase
verifies surfaces before briefing. ARCHITECTURE 5b has said "pick an exported **API-format**
workflow JSON" since 2026-08-23. It is wrong: `list_workflow_slots` **refuses** an API export
(`workflow_not_frontend_format`), and slots are the entire parameter mechanism -- so 5b's stated
flow would have reached the mapping screen with **zero** mappable parameters and nothing to map.
Import takes the **frontend** format (`File > Save (As)`). Full evidence MCP-SURFACE 29;
ARCHITECTURE 5b and the decisions log both corrected.

The trap is that this is not a mistake `validate_workflow` would have caught for us: it is the one
tool that accepts **both** formats, and it reports an API export as `valid: true`. A brief written
from the architecture doc alone would have produced an import screen that validated the user's file,
declared it good, and then offered nothing to map.

Three more things the scoping settled, each of which shrank the task:

- **`ComfySpec.workflow` already exists** in the profile schema, unread since T-107.
- **`list_workflow_slots` already reports each slot's node class and widget type**, already modelled
  as `mcp_bridge::Slot`. 5b's "candidates pre-suggested by node class and input name" needs **no new
  bridge work at all** -- the signal is typed and already captured as a fixture.
- **A real, working graph validates with false warnings.** The executed MiniMax graph from the T-315
  run -- which produced a playable FLAC -- carries three `edge_type_mismatch` warnings from
  `COMFY_MATCHTYPE_V3` dynamic matching. So the import gate reads `valid`/`errors` only; blocking on
  warnings would reject this project's own reference model (29.3).

**Split five ways** (phase file): a the pipeline seam, b import and inspect, c role suggestion,
d profile emission, e the UI.

**T-313a landed** ([brief](tasks/t-313a-brief.md), architect-direct). `place_working_copy` replaces
`build_and_submit`'s opening refusal -- *"declares no gallery template; imported workflows are not
wired up yet"* -- with a working copy from either source. Every step after it is unchanged, which is
what made the seam worth putting there. Declaring both sources is an **error** rather than a
precedence rule; declaring neither has a message that no longer promises the feature is coming.
src-tauri 87 -> **93**, three mutations, three killed.

**Deliberately first, and not the UI.** User profiles already load from `config_dir/profiles` and
the T-303 picker already lists what it finds, so this alone lets a person hand-write a profile
pointing at any workflow on disk and generate from it -- 5b's actual purpose, three tasks before
5b has a screen. It is also the only part T-314's "an imported user workflow generates successfully"
strictly needs.

**Review found one defect the brief's own reference code carried.** The format check ran through
`read_workflow`, which reports against the path it is given -- the working copy under `jobs/<id>/`.
Someone who picked a PNG would have been shown an internal path and `expected value at line 1
column 1`: not their file, and no next step, which is the exact CONVENTIONS rule the task exists to
satisfy for the *format* mistake. Now parsed inline, naming the user's file and pointing at
`File > Save (As)`. That is twice in two tasks that reviewing my own reference code as if someone
else wrote it has caught something -- the practice is earning its place.

**Click-through owed** (foot of the brief): hand-write a user profile with `comfy.workflow`,
generate from it, then repoint it at a `File > Export (API)` export and confirm the refusal names
the right menu item. Step 5 is the one to watch -- it is the mistake a real user will make.

**Counts:** create-core 154, library 55, mcp-bridge 96, llm-bridge 35, **src-tauri 93**,
frontend 299.

**Next: T-313b** (import and inspect) -- take a path, decide the format, validate live, read the
slots. The negative case has a real fixture now: `testdata/workflows/minimax_music3.api-format.json`
is a genuine API export, the executed T-315 graph, rather than something hand-made.

### 2026-08-30 (later) -- T-313a click-through passed, and the copy defect it found

Both halves passed. A hand-written `my-import.json` pointing at a `File > Save (As)` export
**generated fine** -- the first time this app has run a graph it did not fetch, and the whole point
of ARCHITECTURE 5b, reached before 5b has a single screen. Repointing the same profile at a
`File > Export (API)` export produced the refusal naming the right menu item.

**The click-through found one defect, in the copy rather than the behaviour.** Seeing the message
rendered rather than read as a string literal:

```
ace-turbo-workflow's workflow is not the format latentCreate can edit. In ComfyUI use
File > Save (As) to export the editing format -- the File > Export (API) output cannot be used here.
```

The `--` is this repo's convention for an em dash **in comments and docs**, and it leaked into
user-facing copy. Grepping settled it rather than taste: every other `--` in `state/` and
`src-tauri/src/` is inside a comment, and every user-facing string in the app uses a sentence break
(`"ComfyUI is not running. Start it, then Retry."`). This one string was the only exception in the
codebase. Now three sentences.

Small, but this is the second time in three tasks that a producer *looking* at a string caught
something no test could: a test asserting `err.contains("File > Save (As)")` passes just as happily
either way. T-315 was an entire task created the same way.

**Counts unchanged:** create-core 154, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 93,
frontend 299.

**T-313a is complete. Next: T-313b** (import and inspect).

### 2026-08-30 (later still) -- T-313b: import and inspect

**Owner decision taken first** (decisions log): an imported workflow is **copied** into app storage,
not referenced in place. The reason is provenance rather than tidiness -- a profile pointing at a
live file in the user's ComfyUI folder would silently change behaviour when they edited it there,
and every sidecar written before that edit would quietly become a lie. The cost is explicit and the
UI will have to say it: editing in ComfyUI does not flow through, re-importing is how you pick up
changes.

**Landed** ([brief](tasks/t-313b-brief.md), architect-direct): `create_core::workflow::detect_format`
plus `import_workflow`. create-core 154 -> **157**, src-tauri 93 -> **101**.

`detect_format` recognises the API shape **positively** rather than as "not frontend", because the
three outcomes are three different messages -- proceed, "use File > Save (As)", and "this is not a
ComfyUI workflow". Collapsing the last two would tell someone who picked their tax return to
re-export it from ComfyUI.

The import order is the design: parse -> decide the shape -> **stage** a copy -> validate and read
slots **on the staged copy** -> commit, deleting the staging file on any refusal. Validating the
source and copying after would describe bytes we did not keep; copying into place and validating
after would leave rubbish behind on refusal.

**The finding worth recording: the brief's own mutation list caught a decorative test suite.**
Swapping `inspect(comfy, &staged)` for `inspect(comfy, source)` -- validating the file the user
picked instead of the copy that was kept -- **passed all 101 tests**. Every test compared the stored
copy against its own source, which is equal either way, so nothing ever observed *which* file
ComfyUI was asked about. The single guarantee the whole stage-then-commit order exists to provide
was unasserted. Fixed by having the happy path assert every recorded call names a `.staging-` path.

That is the third time this phase a mutation has exposed a test that reads as though it covers
something because the code around it happens to be right (T-310a and T-311d were the others).
Running the mutations the brief asks for is not ceremony.

Two smaller deviations from the brief, both recorded in it: the `is_safe_slug` guard was **dropped**
rather than made public, because `slugify` guarantees a safe slug by construction and its own test
pins that; and `generate.rs`'s T-313a format check now delegates to the shared `detect_format`,
since two copies of that rule could drift.

**No click-through**: a Tauri command with no caller is not worth a hand-run. It is folded into
T-313e's, noted at the foot of the brief so it is not lost.

**Counts:** create-core 157, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 101, frontend 299.

**Next: T-313c** -- role suggestion, ranking these slots into candidates per semantic role. Entirely
pure and offline, against two real captured slot lists.

### 2026-08-30 -- T-313c: role suggestion, and the mapping that would not have run

**Landed** ([brief](tasks/t-313c-brief.md), architect-direct): `create_core::roles::suggest_roles`.
create-core 157 -> **164**.

**Scoping it found the rule that decides the whole design, and it is not the obvious one.** Reading
the shipped ACE-Step profile raised a question -- why is `seed` mapped to `109.value`, a slot named
`value` on a `PrimitiveInt`, when the graph has two slots literally named `seed`? The answer is that
both of those are **inert**:

| slot | driven by | writing it |
|---|---|---|
| `3.seed`, `94.seed` | `PrimitiveInt` 109 | accepted, persisted, **never read** |
| `109.value` | -- | **this is the seed** |

`build_and_submit` *refuses to generate* on an inert address, so a name-matching suggester would
have confidently produced a profile that **cannot run** -- on this project's own reference model,
for its most important single input.

And the trap is sharper than "skip link-fed slots", because duration goes the other way: `94.duration`
and `98.seconds` are both link-fed and both **land**, because their driver is a `PrimitiveNode` --
frontend-only, link dropped on conversion. **`PrimitiveNode` and `PrimitiveInt`: same idea, opposite
behaviour, one word apart.** `create_core::audit` already encodes exactly this, which is why
suggestion delegates to it rather than re-deriving a rule that is this easy to get backwards.

So `suggest_roles` reads the graph as well as the slot list, drops what the audit calls inert, and
**hops to the driver** -- which is what turns `3.seed` into `109.value`, an answer no name-based
rule could ever reach.

**The hop is offered as `Possible`, never `Strong`**, and the distinction is load-bearing rather
than decorative: confidence is the UI's pre-tick rule. Nothing about `109.value` says "seed" -- it
is right because of the graph's shape -- so it goes top of the list with the reason "drives 3.seed,
94.seed" for a person to confirm, rather than being ticked on their behalf.

**Which the brief's third mutation caught me not testing.** Promoting the hop to `Strong` passed
all 164 tests. The seed test asserted the address, the class and the reason, and never the one
field that decides whether the app selects it for you. Now asserted.

That is **two tasks running** where the mutation list found tests agreeing with the code rather
than checking it (T-313b's staging path was the other). Both times the gap was in the invariant the
task existed to protect, not in an edge case.

Two smaller notes, both in the brief: `audit::link_origin` was added so the graph walk stays in one
module, and `SlotInfo` restates `mcp_bridge::Slot` so `create-core` stays free of the transport
crate for a pure ranking pass. The ACE-Step slot fixture is the live 33-slot payload with the
900-character demo lyric trimmed -- recorded so nobody later reads it as byte-exact.

**Counts:** create-core 164, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 101, frontend 299.

**Next: T-313d** -- profile emission. Accepted candidates become a `ModelProfile` with
`comfy.workflow` set, written to the user profile dir. It must not emit a profile declaring both a
template and a workflow; T-313a already refuses that, and the test naming T-313d is already written.

### 2026-08-30 -- T-313d: profile emission

**Landed** ([brief](tasks/t-313d-brief.md), architect-direct): `create_core::emit::build_profile`
and the `save_imported_profile` command. create-core 164 -> **173**, src-tauri 101 -> **104**.

Reading the shipped ACE-Step profile before writing the builder settled the design and produced
**two honest limits, stated rather than hidden**:

- **Emitted bounds come out wider.** The shipped profile declares `steps: 1..100`; the node really
  accepts `1..10000` (read live). That narrowing is a human curating a model they know, and emission
  cannot reproduce it -- the alternative is inventing a range for a graph nobody here has seen. A
  numeric role whose bounds the registry does not report at all is **refused**, not filled in: a
  slider with invented limits looks authoritative and is not.
- **Lyrics never get a default, tags do.** Not an inconsistency: the shipped profile's own reason is
  that prefilled lyrics are words the app put in the user's mouth, while the tags in someone's own
  graph *are* their prompt. MCP-SURFACE 20.2 is about a *template's* demo text running invisibly
  under an empty box, which is the opposite situation.

**The key names turned out to be free.** `app/src/state/generate.ts` finds the lyrics control **by
kind, not by the name "lyrics"** -- its comment says so outright. So the binding contract is the
`InputSpec` variant, not the map key, and emission uses the shipped names only because a person
reads the file.

**The test that actually means something is the one the brief did not ask for.** The brief specified
a serde round trip, which proves the *struct*. 5b's bar is a profile indistinguishable from a
shipped one, so the emitted **file** is now loaded back through `library::profiles::load` -- the
same call five commands make, from the directory the picker really reads. A round trip inside
`create-core` would pass even if the profile landed somewhere nothing looks.

Two things writing the tests caught: `has_audio_save_node` had to scan **subgraph interiors**, or it
would refuse MiniMax, whose save node lives in one; and `bounds_of` treats a half-open range as no
range, since filling in a missing end would defeat the refusal by the back door.

Three mutations, three killed. One had to be re-run -- the first attempt inserted a duplicate struct
field and did not compile, which is a *broken* mutation rather than a surviving one. Worth
distinguishing: "no test failed" looks identical in both cases, and only one of them is good news.

**Counts:** create-core 173, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 104, frontend 299.

**Next: T-313e** -- the UI, and the last part of T-313. It also carries the click-throughs deferred
from T-313b and T-313d, which have no caller until it exists.

### 2026-08-30 -- T-313e: the import data path and its store

**Landed** ([brief](tasks/t-313e-brief.md), architect-direct). `ImportReport` now carries ranked
suggestions -- built inside `import_into`, which already holds both the graph and the slots, so it
costs no extra round trip -- plus `bridge/import.ts` and `state/import.ts`. Frontend 299 -> **310**.

**Split from the view deliberately** (T-313f), the same way every UI task this phase has split, for
the reason the phase file gives: every Phase 2 milestone defect was correct logic derived inline in
a view, invisible to `tsc`, oxlint and the whole suite.

**The rule this task exists to carry.** T-313c labels a link-followed candidate `possible` rather
than `strong`, because nothing about `109.value` says "seed" -- it is right because of the graph's
shape. `create-core` can only *label*; the store is where that label becomes behaviour or is quietly
lost. If `initialSelection` pre-ticked everything, T-313c's confidence field would be decoration,
and the failure would be **silent and total**: the user saves, the profile is written, generation
works, and the seed they believe they set is the one the app guessed. Nothing errors.

So `initialSelection` ticks every `strong` and no `possible`, and a role whose only candidates are
`possible` starts **empty** -- the honest state: we found something and we are not claiming it. The
mutation that pre-selects everything fails **two** tests, which is the right shape for an invariant
this load-bearing.

Two smaller decisions worth keeping: **`canSave` takes no warnings argument at all**, which turns
"warnings never block saving" (MCP-SURFACE 29.3, already enforced in Rust by T-313b) from a rule
someone must remember into a change someone would have to make deliberately; and a role the app
found **nothing** for is still a row, so a person can see what was not matched rather than wondering
whether it was even looked for.

`suggest_roles` now returns `Vec<RoleSuggestion>` rather than tuples -- a tuple serializes as a
positional array, which is a poor wire type. That meant editing T-313c's tests, which is the right
trade.

**Counts:** create-core 173, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 104,
frontend **310**.

**Next: T-313f** -- the view, and the last part of T-313. It carries the click-throughs deferred
from T-313b, T-313d and T-313e, none of which have ever had a caller. After it, **T-314**, the live
milestone, whose "an imported user workflow generates successfully" line this whole task chain
exists to satisfy.

### 2026-08-30 -- T-313f: the import view, and the file the gate cannot check

**Landed** ([brief](tasks/t-313f-brief.md), architect-direct). `<ImportWorkflow>` sits in the Audio
view's profile-picker section -- an imported workflow *becomes a model profile*, so the import
belongs where someone is already choosing a model, not in the first-run wizard.

**Frontend stays at 310**, and that is the point rather than an omission: the component renders
`roleRows`, `canSave` and `phase` and decides nothing, so there is nothing new to test. Same
evidence T-310b used.

`@tauri-apps/plugin-dialog` turned out to be **wired end to end already** -- npm package, Rust
plugin, and `dialog:default` in the capability file -- though nothing in `app/src` had ever called
it. Checking that before writing the brief is the difference between this being a view and being a
view plus a plugin install.

**The finding worth carrying forward: `theme.css` is the one file where the gate proves nothing.**
The first draft of the styles used eleven CSS custom properties that **do not exist** --
`--space-2`, `--border-subtle`, `--surface-raised`, `--radius-sm`, `--font-sm` and more. `theme.css`
actually defines `--gap-sm`, `--border`, `--panel-hover`, `--radius`. An undefined custom property
resolves to nothing and **fails silently**, so `tsc`, oxlint, 310 tests and `vite build` were all
green while the panel would have rendered with no padding, no borders and no background.

Caught by grepping every `var(--…)` in the new block against the `:root` block, not by the gate.
Worth a standing habit: after touching `theme.css`, check the tokens resolve, because nothing else
will.

One deliberate copy decision: the idle state states the **cost of the owner's copy-not-reference
decision** on screen -- "latentCreate keeps its own copy, so later edits in ComfyUI will not follow
-- re-import to pick them up". That trade is invisible until it surprises someone, and this is the
only place they can learn it first.

Cancelling the file dialog returns to `idle`, never `failed`. Reporting a cancel as an error is the
same mistake as rendering a cancelled *job* as failed, which this project already made once
(MCP-SURFACE 21).

**T-313 is complete across all six parts.** A person can import their own ComfyUI workflow, confirm
what the app guessed about it, save it as a profile indistinguishable from a shipped one, and
generate from it.

**Counts:** create-core 173, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 104, frontend 310.

**Next: the T-313f click-through**, which carries three deferred ones (T-313b, T-313d, T-313e) and
whose step 5 *is* the Phase 3 milestone line "an imported user workflow generates successfully".
Then **T-314**, whose remaining live work is the full-length run and settling `vram_gb_min: 8`
against the 15.93 GiB card (MCP-SURFACE 29.6).

### 2026-08-30 -- T-313f click-through passed, and reading the artifact found two more

**All seven steps passed.** The seed row was **offered but not ticked** showing "drives 3.seed,
94.seed"; duration showed two ticked slots; naming and saving put the profile in the picker without
a reload; **it generated and a track landed in the Library** -- the Phase 3 milestone line *"an
imported user workflow generates successfully"*. An API export was refused naming the right menu
item, and the copy and the profile are both on disk.

Step 7 read at first as a failure -- the producer saw only two files in `profiles/` -- but the
emitted profile **was** there (`ace-turbo-test-workflow-1.json`, 02:50); the other two were leftovers
from T-313a's hand-written click-through (`my-import.json` and a copied `ace-step-1.5-turbo.json`),
not the shipped pair. Checking the directory rather than accepting the report is what settled it.

**Then reading the emitted profile -- the first this app has ever produced -- found two defects no
step asked about.** Both wrong *by default*, which is what matters for a flow whose whole job is a
good default. Fixed as **T-313g** ([brief](tasks/t-313g-brief.md)); create-core 173 -> 174,
frontend 310 -> 313.

**1. `cfg_scale` is not `cfg`.** The profile mapped one control to `["3.cfg", "94.cfg_scale"]` --
the KSampler's diffusion CFG *and* the LM planner's sampling scale, two different knobs on two
different nodes. The shipped profile settles it beyond argument: `cfg_scale` lives in its advanced
`planner` group beside temperature and top_p, and top-level `cfg` is not mapped at all. T-313c's
name table had them as synonyms. Dropped.

**2. A profile with no seed makes "variations" meaningless.** The producer correctly left the seed
unticked -- on an ACE-Step-shaped graph the seed is *always* the `possible` hop, and T-313e is
deliberate that a `possible` candidate is never ticked for someone. The consequence was not thought
through: **no seed input means no seed control, and T-312's "queue N variations by seed" then queues
N runs varying nothing.** It does not error, and ACE-Step's output differs run-to-run anyway
(17.3), so nothing on screen would ever reveal it.

The fix is **not** to pre-tick the seed -- that re-introduces exactly the silent-guess failure the
pre-tick rule exists to prevent. It is to say what the choice costs: `saveNotes` puts an advisory
line above Save, which never disables it.

**What this pair says about the practice.** Every automated check passed, twice, and both defects
were sitting in a 90-line JSON file nobody had opened. The click-through steps did not catch them
either -- the steps verified the *flow*. **Looking at the artifact the flow produced is a distinct
check**, and worth making explicit in future briefs that emit a file.

**Counts:** create-core 174, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 104,
frontend **313**.

**Next: T-314**, the live milestone. Its imported-workflow line is now discharged, and the crash
line was discharged by T-315. What remains is the **full-length run** and settling `vram_gb_min: 8`
against the 15.93 GiB card (MCP-SURFACE 29.6).

### 2026-08-30 -- T-314 briefed: the milestone is mostly already met

Writing the brief established something the phase file did not say: **all five ROADMAP milestone
lines are already discharged**, each by its own dated click-through, and the brief tabulates them
with the evidence rather than asserting it. The two-LoRA line is the strongest -- MCP-SURFACE 27
records that it was *"checked against the engine rather than against our own tests"*.

So T-314 is **not** the checklist. It is the two extras the phase file named -- a full-length run
and settling `vram_gb_min` -- plus one gap that a table of dated evidence actively hides:

**T-313a changed the first step of `build_and_submit` for every profile, not just imported ones.**
The gallery arm now goes through `place_working_copy`. Its tests were unchanged and pass, but the
only live generation since that refactor used the **imported** path (T-313f step 5). A shipped
profile has not been generated from since the shared code under it moved. Every line in the table is
true, and none of them was run against today's code. That is run 1, and it is cheap.

**VRAM baseline, captured before any run** (`system_stats`, read-only and safe to poll):
`vram_total` 17,102,733,312 = **15.93 GiB**, `vram_free` 15,429,016,404 = **14.37 GiB idle** -- so
about **1.56 GiB is already resident** before this app asks for anything.

Two limits on whatever number comes back, written into the brief because they decide how it is used:
**polling can miss the true peak**, so the figure is a *lower bound* and a minimum-VRAM requirement
derived from it must be rounded up; and `vram_free` reflects the caching allocator's reservations
under `cudaMallocAsync`, so it answers "how much of the card was unavailable" rather than "how much
the model needs". The first is the right question for a floor; neither is an exact figure.

`vram_gb_min: 8` is the oldest open question in the repo -- the XL turbo DiT alone is 9.3 GiB. It
gets set from the measurement, or stays at 8 with a recorded reason. What must not happen is the
number changing on argument rather than measurement, which is how it got here.

**Ready for the producer.** The runs are: a shipped profile still generates (regression check on
T-313a), a full-length run at 180 s or more, and the VRAM poll during it.

### 2026-08-30 (session close) -- handoff

**First action next session:** the ritual -- PROJECT.md, then check it and ARCHITECTURE.md against
`git log` since this entry. Working tree clean, `npm run gate` green, everything committed.
**`origin/master` is at `5cd046a` (T-313g)** -- the producer pushed mid-session -- so the two
commits after it are local: the T-314 brief and this entry. Pushing is the producer's call.

**Counts verified against a real run at close, not copied forward:** create-core **174**,
library **55**, mcp-bridge **96**, llm-bridge **35**, src-tauri **104**, frontend **313**. The 13
`#[ignore]` harnesses the Working-commands section claims are still 13 (8 + 1 + 4), counted rather
than assumed.

**This session landed T-315 and T-313 (a-g).** Phase 3 now stands at T-301 ... T-315, with **all
five ROADMAP milestone lines discharged**.

**The two things worth carrying forward, because both changed how the work is done:**

1. **Scoping against the live server before briefing corrected an architecture doc.** ARCHITECTURE
   5b had said "API-format workflow" since 2026-08-23. `list_workflow_slots` **refuses** an API
   export, and slots are the entire parameter mechanism -- so the documented flow would have reached
   the mapping screen with **zero** mappable parameters. `validate_workflow` would not have caught
   it: it accepts *both* shapes and calls an API export valid. A brief written from the doc alone
   would have shipped an import screen that validated the file, declared it good, and offered
   nothing to map.
2. **Looking at the artifact is a distinct check from clicking through the flow.** T-313f's
   click-through passed all seven steps; reading the emitted profile afterwards found two defects
   (T-313g) sitting in a 90-line JSON file nobody had opened. Future briefs that emit a file should
   ask for the file to be read, not just for the flow to be exercised.

**Three mutation findings, one per task, all the same shape:** T-313b's staging path, T-313c's
confidence field and T-313e's pre-tick rule each had tests that *read* as though they covered the
invariant while agreeing with the code instead of checking it. Each was caught by running the
brief's own mutation list, and each was in the invariant the task existed to protect -- not an edge
case. Running the mutations is not ceremony.

**One standing check added:** `theme.css` is the one file where the gate proves nothing. T-313f's
first draft used eleven CSS custom properties that do not exist; `tsc`, oxlint, 313 tests and
`vite build` were all green while the panel would have rendered with no padding, borders or
background. After touching `theme.css`, grep every `var(--…)` against the `:root` block.

**Next: T-314** ([brief](tasks/t-314-brief.md)), briefed and waiting on the producer. It is **not**
the ROADMAP checklist, which is discharged -- it is three runs:

1. **A shipped profile still generates.** A regression check, not a milestone line: T-313a moved
   `build_and_submit`'s first step for *every* profile, and the only live generation since used the
   **imported** path. Nothing has exercised the gallery arm since the code under it moved.
2. **A full-length run**, 180 s or more. Every generation this project has made has been ~10 s.
   Report wall-clock time, whether the elapsed clock stays sensible over minutes, and whether the
   Library's duration matches what was asked for.
3. **VRAM during run 2.** Baseline captured this session: **15.93 GiB total, 14.37 GiB free idle**
   (~1.56 GiB already resident). `system_stats` is read-only and safe to poll. Two limits are
   written into the brief and decide how the number is used: polling can miss the true peak, so the
   figure is a **lower bound** that must be rounded up; and `vram_free` reflects the caching
   allocator's reservations, so it answers "how much of the card was unavailable", not "how much the
   model needs".

`vram_gb_min: 8` is the oldest open question in the repo -- the XL turbo DiT alone is 9.3 GiB. It
gets set from the measurement or stays at 8 with a recorded reason. **What must not happen is the
number changing on argument rather than measurement**, which is how it got there.

**One decision needs your confirmation next session:** OQ-3, the raw ComfyUI API fallback, which the ROADMAP asked Phase 3 to settle on evidence. Recorded in the decisions log as **recommend no for v1** -- `reqwest` appears only in `llm-bridge`, the app has never made an HTTP call to ComfyUI, and both entries in OQ-3's evidence column were architect verification tools rather than runtime needs. Left recorded rather than closed because it is yours to decide, and reversing it costs nothing.

**Standing notes unchanged**, except that `theme.css` is now **1793 lines** and Phase 3's task list
runs T-301 ... T-315 with T-314 the only one open.

### 2026-08-30 (later) -- T-314 run live: the first full-length generations, and the VRAM question survives

**T-314 is complete.** All three producer runs done, with the architect polling `GET /system_stats`
at 1 Hz throughout. Full evidence: [docs/MCP-SURFACE.md](docs/MCP-SURFACE.md) 30; results appended
to [the brief](tasks/t-314-brief.md).

**Run 1 passed** -- the gallery-template arm still generates after T-313a moved
`build_and_submit`'s first step to `place_working_copy`. The gap a dated table hid is closed.

**Run 2 passed, and produced the first numbers the repo has for a real song.** Four submissions,
read from `GET /history` because `get_logs` was unusable (below): **185 s and 200 s of audio in
36-40 s wall clock**, roughly **5x realtime**. Nothing degraded with length -- no stalls, no
poll-interval trouble, no memory growth across four runs. **Duration is exact, checked against the
artifact rather than the app**: every sidecar's `duration_s` equals the STREAMINFO duration of its
own FLAC (185.00, 185.00, 185.00, 200.00, 200.00 at 48 kHz/16-bit/stereo), and the lossless swap
holds on post-T-313a code.

**Run 3 measured VRAM and the answer was to change nothing.** 139 samples over 165 s, no gap wider
than 2 s. Both 200 s runs traced the same curve: ~3 s ramp, ~22 s plateau at **11.25 GiB**, ~5 s
decode spike, full release. **Peak 15.49 GiB of 15.93 GiB -- the card at 97% full.**

That figure is not the floor, and writing it in would have been the exact failure the brief warned
against. The brief's two honesty limits both made the number a conservative *lower bound*; a third,
read off ComfyUI's startup banner rather than reasoned about, **breaks their direction**:
`DynamicVRAM`, `NORMAL_VRAM`, async weight offloading and `9510MB Staged` mean ComfyUI **expands to
fill free VRAM**. An unconstrained run measures **the card, not the model**. `vram_gb_min` stays at
**8** with that reason recorded, and **T-317** carries the constrained bisect that can settle it.

**The lesson that generalises: a measurement plan can be honest about its error bars and still be
pointed at the wrong quantity.** Both limits in the brief were correct and both were about
*precision*. The thing that invalidated the number was a property of the system under test, and it
was sitting in a banner the log prints at every startup.

**Three things found outside the runs, two of them by looking at artifacts rather than at the app:**

1. **`get_logs` served a three-day-old log** for ComfyUI 0.34.1 while the live server ran 0.34.2 --
   and reported `source: "explicit_port"` and `port_mismatch: false`, the two fields its own docs
   call trustworthy. The running server is the **Desktop** instance, which logs outside the
   comfy-cli workspace. `mtime` and a `comfyui_version` cross-check are what catch it (30.5).
   `/history` remains the only surface for "what actually ran" -- 17.2 holding for the fourth time.
2. **An unchanged resubmission is cached and filed as a new track** (30.6, now **T-316**). The
   producer spotted it; hashing the files proved it. Not a provenance defect and not a counterexample
   to 17.3 -- a fresh Generate simply does not re-roll the seed.
3. **Three stale doc comments**, each contradicting something already verified: `profile.rs` still
   called the import format **API-format** (T-313/29 disproved that on 2026-08-30) and claimed
   `vram_gb_min` warns "before a doomed run"; `health.rs` called `vram_bytes` "the number a
   profile's `vram_gb_min` is checked against". **Nothing compares them.** All three corrected.

**One correction to the record, and it was mine.** The T-314 brief asserted "every generation this
project has ever made has been ~10 seconds". **False**, and the producer said so: they had been
testing 2-minute-plus songs routinely, and a **120 s** track from 05:44 that morning was sitting in
the output folder. The brief read the session log -- which only ever recorded *app-driven*
generations -- and restated it as a fact about the project. What was actually true is narrower and
was worth saying plainly: **no full-length run had been recorded, measured, or driven end-to-end
through the app.** Struck through in the brief rather than deleted.

### 2026-08-30 (session close) -- handoff, after T-314

**Read this first. Everything below is short on purpose.**

**State:** working tree clean, `npm run gate` green, all committed. `origin/master` is at `3ab5b0d`;
two commits after it are **local and unpushed** (the T-314 write-up and this one). Pushing is the
producer's call.

**Counts, verified against a real run:** create-core 174, library 55, mcp-bridge 96, llm-bridge 35,
src-tauri 104, frontend 313. The 13 `#[ignore]` harnesses still count 8 + 1 + 4.

**Phase 3 is T-301 ... T-317. All five ROADMAP milestone lines are discharged. T-314 is done.**

#### The three open items

| | what | who decides | blocked on |
|---|---|---|---|
| **T-316** | A fresh Generate does not re-roll the seed, so clicking twice makes a duplicate track for zero GPU time. | **Owner** | Pick one: re-roll unless pinned (recommended), refuse the duplicate, or ingest and label it. Then a small frontend change. [brief](tasks/t-316-brief.md) |
| **T-317** | `vram_gb_min` is still unmeasured. | Producer run | Relaunch ComfyUI with `--reserve-vram`, bisect, take the tightest budget that completes a 200 s run, round up. [brief](tasks/t-317-brief.md) |
| **OQ-3** | Raw ComfyUI API fallback. | **Owner** | Recorded as *recommend no for v1*. Just needs a yes/no. |

#### The one thing to understand about T-314

VRAM was measured: **peak 15.49 GiB of 15.93 GiB.** `vram_gb_min` was **left at 8 anyway**, on
purpose.

Why: ComfyUI expands to fill whatever VRAM is free. So the run measured **the card, not the model** —
on a 12 GiB card the same generation would have peaked near 12. The number says nothing about the
floor in either direction. Getting a real answer needs a run where the card is deliberately starved,
which is T-317.

Raw data kept at [docs/measurements/t-314-vram-1hz.csv](docs/measurements/t-314-vram-1hz.csv) so
T-317 can compare instead of re-arguing.

#### Two habits that keep paying off

- **Look at the file, not just the app.** Today: the exact durations came from parsing FLAC headers,
  and the duplicate-track finding came from hashing two files. Neither needed the producer.
- **Check a third-party tool before trusting it.** `get_logs` served a three-day-old log while
  reporting both of its own "trustworthy" signals as clean (MCP-SURFACE 30.5). `/history` is still
  the only surface that shows what actually ran.

#### One trap, if you add a VRAM check

After a job releases, `vram_free` has been seen **larger than `vram_total`**. `vram_total -
vram_free` unsigned will underflow. MCP-SURFACE 30.4.

### 2026-08-30 (later) -- T-316 landed, OQ-3 closed, T-317 run: Phase 3 is complete

**First session under deepseek-v4-pro** (the owner dropped Claude Code - Opus). Ritual first:
PROJECT.md and ARCHITECTURE.md against `git log` -- no drift, tree clean, `origin/master` at
`10452ce`. Three open items were waiting, all owner/producer decisions; the owner answered all
three up front: T-316 re-roll unless pinned, OQ-3 no for v1, T-317 driven via comfy-mcp.

**T-316 landed** (architect-direct, frontend only). A fresh Generate now re-rolls the seed unless
the user pinned it. The pin is a `seedPinned` flag on the param-panel store: typing a seed or
hitting Reroll sets it, loading a profile clears it, and `specsFor` re-rolls the first spec's seed
when it is false. `setSeed` (Generate's own re-roll) deliberately does **not** pin, or the
duplicate would return one click later. The screen is kept truthful: after a re-roll the panel's
seed is updated to the value that actually ran. Frontend 313 -> **322** tests; the flagship guard
(dropping the re-roll) fails two tests. Gate green.

**OQ-3 closed** -- no for v1, recorded in the decisions log, the open-questions list, ROADMAP and
phase-3.md.

**T-317 run** (the constrained bisect, driven via comfy-mcp). The running ComfyUI was the **Desktop
instance**, which comfy-cli cannot stop or relaunch with `--reserve-vram`; the owner closed it and
I launched a comfy-cli instance on 8188. The workspace `models/` already held every ACE-Step file,
so no shared-model config was needed. Five budgets, each a relaunch + a 200 s generation:

| reserve | effective budget | peak used | wall clock | completed |
|---|---|---|---|---|
| 8 | ~8 GiB | 9.03 GiB | 259 s | yes |
| 10 | ~6 GiB | 7.03 GiB | 443 s | yes |
| 12 | ~4 GiB | 5.00 GiB | 546 s | yes |
| 14 | ~2 GiB | 4.64 GiB | 698 s | yes |
| 15 | ~1 GiB | 2.94 GiB | 702 s | yes |

**The finding: ACE-Step never fails -- it offloads and slows down.** Every budget down to ~1 GiB
completed a full 200 s run; the wall clock climbs monotonically (259 -> 702 s) as the card is
starved, but there is no hard floor. `vram_gb_min` stays at 8, now measured as a *comfort* floor
rather than a "will it run" gate. `minimax-music-3.json`'s `16` is still wrong in the other
direction and untouched. Evidence: MCP-SURFACE 31, CSVs in `docs/measurements/`.

**Two process notes worth keeping.** (1) My first VRAM poll loop never detected completion -- the
PowerShell `$hist[$prompt]` index on a `PSCustomObject` returns null, so the loop ran its full
budget while the job had already finished. The VRAM columns were still valid (the point of the
run), but the status column was empty. The fix was `$hist.PSObject.Properties | Where-Object
Name -eq $prompt`. (2) The reserve-15 run looked like a hang at ~11 minutes; it was the model
genuinely offloading at 1.48 it/s over 1000 LM-sampling steps -- the brief's "expect minutes, not
39 s" caveat, observed rather than read.

**Phase 3 is complete.** T-301 ... T-317 all landed, all five ROADMAP milestone lines discharged,
and the three open items that were waiting at the start of the session are closed. The next phase
is Phase 4 (Library & Player, T-401 ...), which the ROADMAP already sketches.

**Counts, verified against a real run:** create-core 174, library 55, mcp-bridge 96, llm-bridge 35,
src-tauri 104, frontend **322**. The 13 `#[ignore]` harnesses still count 8 + 1 + 4.

### 2026-08-30 (later still) -- Phase 4 opened: the plan, and the phase-start check

Ritual first: PROJECT.md and ARCHITECTURE.md against `git log` -- no drift, tree clean. Phase 3
closed last session; the next phase is Phase 4 (Library & Player).

**Phase-start check (ROADMAP Phase 4).** Re-read the mixing/mastering repos for a file-handoff
protocol. **Neither has one** -- both are web-first (browser, `vite`/`wasm-pack`, no desktop
handoff), and the closest thing is a shared feedback endpoint. So Send-to stays the v1 link-out +
reveal-file exactly as ARCHITECTURE 8 already says. No change.

**Two owner decisions, asked up front because they shape the whole phase:**
1. **Projects become first-class** -- multiple projects, create/switch, generation targets the
   selected project. Not the single-project model.
2. **Milestone-first ordering** -- playback+visualizer, album list, and send-to land before
   delete/rename/export/reveal and the provenance inspector.

**What the plan rests on, verified against the repo rather than assumed:** `library::tracks` has
mint/save/load/list/duration but no rename/delete/export; `AlbumList` exists in the schema with no
functions or UI; `projectctx::default_project` is the single-project seam every command resolves
through; `Track.file` is relative so playback needs a path-resolving command; the asset protocol is
not enabled (`tauri.conf.json` has `csp: null`, no `assetProtocol`); `tauri-plugin-opener` (2.5.4)
and `tauri-plugin-dialog` are already registered; `trash` 5.2.6 (MIT) is the OS-trash delete crate.

**Wrote [tasks/phase-4.md](tasks/phase-4.md)** with T-401 … T-406, ordered milestone-first with
the multi-project foundation (T-401) first because every later task operates on a project. Each
task names the trap to design against, the Phase 3 habit of naming the invariant rather than the
mechanism. No brief written yet -- T-401 is the next artifact.

**Counts unchanged** (docs only this session): create-core 174, library 55, mcp-bridge 96,
llm-bridge 35, src-tauri 104, frontend 322.

### 2026-08-30 (later still) -- T-401 briefed: projects become first-class

Architect-only session (docs, no code). Wrote [t-401a-brief.md](tasks/t-401a-brief.md) — the
backend seam: `default_project_slug` in config, `projectctx::default_project` renamed
`selected_project` (reads the config itself, so all four call sites share one seam), the
`projects_list`/`projects_create` commands, and the shared wire fixture — and
[t-401b-brief.md](tasks/t-401b-brief.md) — the Library picker plus `state/projects.ts` with the
selection derived from config the way the backend resolves it.

Two decisions, recorded in the decisions log:
1. **`projects_select` is not built.** The selection persists through `save_config` exactly like
   `default_profile_id` (T-303); the config store stays the single writer of config.
2. **T-401 splits into T-401a/T-401b.** The phase file's one "touches every command" task is
   ~540 lines as a single diff; the backend seam and the frontend picker ship as two runs, each
   under the ~400-line rule.

Also fixed the stale AGENTS.md phase summary (it still said "Phase 3 is in progress" and
"T-314 is briefed, waiting on the producer" — both superseded 2026-08-30) and amended
`tasks/phase-4.md`'s T-401 section to record the split and the selection mechanism.

**Verified against the repo, not assumed** (WORKFLOW §6): every "What already exists" claim in
phase-4.md checked by opening the file — `library::tracks`/`projects` surface, `AlbumList` in the
schema, the four `projectctx::default_project` call sites, the opener/dialog plugin registrations,
and `Project`'s serde shape for the bridge mirror. ARCHITECTURE.md has no single-project claim to
update for T-401a. `default_project` disappears from the tree with T-401a's grep check.

**Counts unchanged** (docs only this session): create-core 174, library 55, mcp-bridge 96,
llm-bridge 35, src-tauri 104, frontend 322.

### 2026-08-30 (later still) -- T-401a landed: the backend seam

Aider transcribed the brief faithfully; the gate needed three architect fixes, all upstream of the
executor and all done directly (WORKFLOW §2):

1. **`cargo fmt`** — three formatting diffs in the brief's own reference code (`projectctx.rs`,
   `projects.rs`), the T-101/T-102 pattern repeating.
2. **Clippy `field_reassign_with_default`** — the brief's `write_config` test helper did
   `let mut config = Config::default(); config.default_project_slug = ...;`; `-D warnings`
   rejects it. Now a struct-update literal.
3. **Three TypeScript `Config` literals the brief's file list missed** — adding the required
   `default_project_slug` field to the `Config` interface broke `llm.test.ts`, `lyrics.test.ts`
   and `profiles.test.ts`, each of which constructs a full `Config`. The brief grepped the Rust
   side for `Config` literals but not the frontend; the lesson is that an interface field addition
   needs a frontend-wide grep in the brief, not just the shared-fixture trio.

**Review pass (against the brief):** the resolution chain, the five tests and the wire fixture
trio match the brief's reference verbatim; `grep "fn default_project"` finds nothing (the old name
is gone, `default_project_slug` the field remains); the mutation check from the brief's acceptance
criteria was run for real — deleting the `if let Ok` block in `resolve_selected` fails **two**
tests (`test_selected_project_uses_the_configured_slug` and
`test_every_caller_resolves_to_the_same_project`), and the three fallback tests still pass.
**Gate green** (`npm run gate`, full access required for vitest's esbuild spawn under the DSH
sandbox).

**Counts:** src-tauri 104 → **107** (three new `projectctx` tests); everything else unchanged:
create-core 174, library 55, mcp-bridge 96, llm-bridge 35, frontend 322.

### 2026-08-30 (later still) -- T-401b landed: the picker

Aider transcribed the brief faithfully; the gate needed **one** architect fix, again in the brief's
own reference code (WORKFLOW §2): `projectWarningLine` rendered `` `${count} project ${noun}` `` —
"2 project projects" — a literal `project` beside the pluralised noun, copied from the library
store's compound-noun pattern ("track sidecar", which parses as a compound and is fine) where the
noun *is* "project". The executor's test, written to the brief's spec ("two → a sentence
containing `2 projects`"), caught it. Now `` `${count} ${noun}` ``.

**Review pass (against the brief):** bridge mirror, store, selectors and view match the reference
verbatim (including the `projectSet`-not-`set` naming); every new className has a rule and no
existing `theme.css` rule changed; `invoke` appears only in `bridge/*.ts` (WORKFLOW §4 item 5);
the frontend mutation check from the brief's acceptance criteria was run for real — making
`effectiveProjectSlug` ignore the configured slug fails exactly its flagship test
(`returns the configured slug when it is still in the list`) and nothing else. **Gate green**
(`npm run gate`, full access required for vitest's esbuild spawn under the DSH sandbox).

**Counts:** frontend 322 → **336** (14 new `projects.test.ts` tests); everything else unchanged:
create-core 174, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 107.

### 2026-08-30 (session close) -- handoff, T-401 complete

**Read this first. Everything below is short on purpose.**

**State:** working tree clean, `npm run gate` green, all pushed — `origin/master` is at `e8289aa`.

**Counts:** create-core 174, library 55, mcp-bridge 96, llm-bridge 35, src-tauri 107, frontend 336.

**T-401 (projects become first-class) is complete: T-401a + T-401b + click-through, all done
2026-08-30.** The producer's end-state: a track generated with the second project selected lands
in `projects/testproject/tracks/`, and the Library shows it under that project. Projects are
first-class.

#### What the next session does first (off-peak, a few hours later)

1. **Session ritual:** check PROJECT.md + ARCHITECTURE.md against `git log` since this entry
   (tree should be clean at `e8289aa`); fix drift before new work.
2. **Write the T-402 brief (playback + visualizer)** — the next task in
   [tasks/phase-4.md](tasks/phase-4.md), and the first ROADMAP milestone line. Nothing else is
   briefed; the phase file's ordering principle stands (milestone lines first).

#### What T-402's brief will need (all already verified in phase-4.md's "What already exists")

- **The asset protocol is not enabled.** `tauri.conf.json` has `csp: null` and no
  `assetProtocol` block. Playback needs `assetProtocol: { enable: true, scope: [...] }`, a CSP
  `media-src asset: http://asset.localhost`, and `convertFileSrc`. **The gate cannot check this**
  (`npm run gate` runs `vite build`, never `tauri build`) — it is a producer click-through item.
- **`Track.file` is relative** (`tracks/tr-0001.flac`); nothing resolves it to an absolute path.
  T-402 adds a `track_audio_path` command with the same whitelist discipline as `sidecar_path`,
  resolving through `projectctx::selected_project` (T-401a) so it follows the selected project.
- **`tauri-plugin-opener` (2.5.4) and `tauri-plugin-dialog` are already registered** (`lib.rs`).
- **`trash` 5.2.6 (MIT) is not yet a dependency** — that is T-405's (delete), not T-402's.
- **The webview review environment cannot composite frames or fire `requestAnimationFrame`**
  (WORKFLOW §5): the visualizer's *drawing* is verified by `getBoundingClientRect`/store reads or
  listed as unverified for the producer's click-through — never silently assumed. The player's
  *state machine* (play/pause/seek/end) is pure and tested.

#### Two habits from this session that paid off

- **Run the gate and git push with the DSH sandbox's full access.** vitest's esbuild child-spawn
  is blocked by the confined mode's named-pipe rule (`spawn EPERM`); `npm run gate` and
  `git push` pass with `danger-full-access`.
- **Both T-401 gate failures were the brief's own reference code** (fmt, a clippy lint, a grammar
  bug in a user-facing string) — caught by executor tests written to the brief's invariants. And
  the mutation checks in the acceptance criteria are worth running for real: both failed exactly
  the flagship test (the configured slug being ignored), which is the point of them.

### 2026-08-30 (session close) -- T-402 briefed: playback + visualizer, split three ways

Ritual first: PROJECT.md and ARCHITECTURE.md checked against `git log` -- tree clean at `c64f71c`,
no drift. Then the next task in the handoff: write the T-402 brief.

**Verified the third-party surface rather than recalling it** (CONVENTIONS rule, now applied to
Tauri's asset protocol for the first time): `convertFileSrc(filePath, protocol?)` lives in
`@tauri-apps/api/core` (2.11.1 installed) and requires `asset:`/`http://asset.localhost` in the
CSP plus `assetProtocol.enable` + a `scope` array. `AssetProtocolConfig` is `{ enable, scope }`
under `app.security.assetProtocol`; scope entries are globs that may start with a base-directory
variable, and `$APPCONFIG` = `app_config_dir()` -- exactly where `library` writes projects. The
scope matcher uses native separators and `require_literal_separator`, so `$APPCONFIG/projects/**`
matches nested track files. On Windows/Android the asset protocol is served as
`http://asset.localhost`, on macOS/Linux as `asset://localhost`, so the CSP carries both.

**Two design decisions, recorded rather than guessed:**
1. **`track_audio_path` returns the absolute path; the bridge converts it.** `convertFileSrc`
   stays in `bridge/player.ts` (`trackAudioUrl`), so `invoke` and `@tauri-apps/*` never leak into
   the store or components (CONVENTIONS). The command resolves `selected_project` ->
   `load_track` (id whitelist) -> `resolve_track_file` (the stored `file`), all through one
   `project` value, so there is no cross-caller drift to test at the command level -- it is thin
   glue, like `library_tracks`.
2. **`resolve_track_file` is lexical, not `canonicalize`.** `canonicalize` requires the file to
   exist (so a missing audio file would surface as an opaque command error instead of a media
   error) and returns Windows `\\?\` verbatim paths that could fight `convertFileSrc`. Rejecting
   absolute paths and any `ParentDir` component is sufficient, because the asset protocol scope is
   the second, independent gate -- it only serves `$APPCONFIG/projects/**` whatever the command
   returns.

**Split three ways** (the T-401 pattern), each under ~400 lines: **T-402a** (backend + config:
`tauri.conf.json` CSP + asset protocol, `resolve_track_file`, the `track_audio_path` command),
**T-402b** (the player state machine: `bridge/player.ts`, `state/player.ts` with a pure
`applyPlayerEvent`/`togglePlayer` fold, 15 tests), **T-402c** (the `Player` + `Visualizer`
components, the Library play button, CSS). The state machine is pure and tested; the visualizer's
drawing and the asset-protocol playback are producer click-through items, the same split Phase 3
used. Three traps are named in the briefs: `createMediaElementSource` re-routes audio and must
connect back to `context.destination` or it goes silent; the audio element is held in state (a
ref assignment does not re-render); and the seek handler must set `currentTime` imperatively.

Wrote [t-402a-brief.md](tasks/t-402a-brief.md), [t-402b-brief.md](tasks/t-402b-brief.md) and
[t-402c-brief.md](tasks/t-402c-brief.md); recorded the split in [phase-4.md](tasks/phase-4.md).

**Next session, first action:** run the T-402a launch command at the bottom of
`tasks/t-402a-brief.md`, then gate + review + commit, then T-402b, then T-402c. The
asset-protocol + CSP half of T-402a is a producer click-through on a **built** app -- the gate
runs `vite build`, never `tauri build`.

**Counts unchanged** (docs only this session): create-core 174, library 55, mcp-bridge 96,
llm-bridge 35, src-tauri 107, frontend 336.

### 2026-08-30 (later still) -- T-402a landed: the asset protocol and the audio path

Aider transcribed the brief faithfully -- the diff touched only the four listed files and matched
the reference byte for byte. The gate then found **one defect in the brief's own reference**,
fixed directly (WORKFLOW section 2): enabling `assetProtocol` requires the `tauri` crate's
`protocol-asset` feature, which the brief omitted. `tauri-build` refuses the mismatch at compile
time ("add the `protocol-asset` feature"), so the gate **did** catch this half of the config
change -- the one part of T-402a `npm run gate` can see, because it compiles `src-tauri`. The fix
is one Cargo.toml line and its `http-range 0.1.5` transitive dep (MIT, permissive). The brief is
corrected to list `src-tauri/Cargo.toml` and note the feature.

**Review pass (against the brief):** the four files match the reference verbatim; the two
mutation checks from the acceptance criteria were run for real -- deleting the `rel.is_absolute()`
check fails `test_resolve_track_file_refuses_an_absolute_path` only, and deleting the `ParentDir`
check fails `test_resolve_track_file_refuses_a_parent_escape` only. **Gate green** (`npm run
gate`, full access required for vitest's esbuild spawn).

**Counts:** library 55 -> **58** (three new `resolve_track_file` tests); everything else
unchanged: create-core 174, mcp-bridge 96, llm-bridge 35, src-tauri 107, frontend 336.

**Still pending:** T-402b (the player state machine) then T-402c (the components). The
asset-protocol + CSP half of T-402a remains a producer click-through item on a **built** app --
playback cannot be verified until T-402c exists, but the scope and CSP are now in place.

### 2026-08-30 (later still) -- T-402b landed: the player state machine

Aider transcribed the brief faithfully -- all three new files (`bridge/player.ts`,
`state/player.ts`, `state/player.test.ts`) match the reference verbatim, and the diff touched
nothing else. Review checklist items confirmed by grep: `invoke`/`convertFileSrc` appear only in
`bridge/player.ts`; the `play` action's `catch` narrows `unknown` without `any`.

**One count in the brief was wrong, not the code:** the acceptance criteria said "15 new" tests,
but the reference test file carries **19** `it` blocks. The landed count is what matters --
frontend 336 -> **355**. The brief is corrected to say so.

**Mutation check run for real:** changing `togglePlayer`'s ended-restart condition from
`status === 'ended'` to `status === 'error'` fails exactly `restarts an ended track from zero`
(18 pass, 1 fails) -- the flagship guard is genuinely enforced, not vacuously asserted.

**Gate green** (`npm run gate`): frontend **355** tests, everything else unchanged: create-core
174, library 58, mcp-bridge 96, llm-bridge 35, src-tauri 107.

**Still pending:** T-402c (the `Player` + `Visualizer` components, the Library play button, CSS)
-- the last piece before playback is click-through-able on a built app.

### 2026-08-30 (later still) -- T-402c landed: the Player and Visualizer components

Aider transcribed the brief faithfully: both new files (`Player.tsx`, `Visualizer.tsx`) match the
reference verbatim, and the Library edits match the brief's anchors. The gate's build output grew
from 72 to **76 modules** -- the two new components are actually in the bundle.

**One review finding, the executor's own and fixed directly** (WORKFLOW section 2): the run
changed an **existing** `theme.css` rule -- `.generate-button:disabled` had `border-color:
var(--border)` rewritten as the `border: 1px solid var(--border)` shorthand, functionally
identical under the base rule but a violation of the brief's explicit "no existing theme.css rule
may change". Same shape as the T-107a executor-edits-lines-it-transcribes-past defect. Reverted;
the theme.css diff is now purely additive (113 insertions, 0 deletions).

**Review checklist:** `invoke`/`listen`/`convertFileSrc` absent from `components/` and `views/`
(grep); the audio element is held in state (not a ref) and handed to the Visualizer as a prop;
`analyser.connect(context.destination)` is present (the silent-audio trap); every new className
has a rule and no existing rule changed. **Gate green** (`npm run gate`): frontend stays **355**
(no new tests -- this brief is wiring), create-core 174, library 58, mcp-bridge 96, llm-bridge 35,
src-tauri 107.

**T-402 is code-complete across a, b and c.** What remains is the producer click-through on a
**built** app (`tauri build`, not `tauri dev` -- the CSP is only injected into the HTML Tauri
serves), from the checklist at the bottom of `tasks/t-402c-brief.md`: play audibly, spectrum +
waveform move, pause/resume, replay-from-zero after end, seek follows, and a missing audio file
surfaces the player's error text. That click-through discharges the first ROADMAP Phase 4
milestone line (generate -> play with visualizer -> ...).

### 2026-08-30 (later still) -- T-402d landed: the click-through found a silent player, fixed

The producer ran the built app: the playhead advanced and pause stopped it, but the track was
**not audible** and the spectrum was flat. That is the exact signature of `createMediaElementSource`
over a cross-origin media element -- the element's `currentTime` still moves, but the audio
re-routed into the Web Audio graph is silent, so nothing reaches `context.destination` and the
analyser reads all zeros.

**Root cause, verified against the tauri 2.11.5 source rather than assumed:** the asset protocol is
cross-origin by construction. On Windows the frontend is `http://tauri.localhost` while
`convertFileSrc` produces `http://asset.localhost/...`; the Web Audio spec silences a
`MediaElementAudioSourceNode` whose element was not fetched CORS-clean. The fix is
`crossOrigin="anonymous"` on the `<audio>` element, and it is *sufficient* on the response side
because tauri's asset protocol already builds every response with
`Access-Control-Allow-Origin: <window_origin>` (and `Access-Control-Expose-Headers: content-range`
on range responses) -- so the CORS-approved request gets a CORS-approved answer. The second cause is
latent, not observed, and was already flagged in the T-402c brief as a producer-confirm item: the
`AudioContext` is created in the Visualizer's effect, after the Play click's gesture, so a strict
autoplay policy can start it `suspended`; it now resumes on the element's `play` event and the
listener is removed with the context.

**Scope:** `Player.tsx` gains one attribute; `Visualizer.tsx` gains the resume-on-play listener and
its cleanup. No new tests (browser wiring the gate cannot exercise). **Gate green** (`npm run
gate`): frontend stays **355**, create-core 174, library 58, mcp-bridge 96, llm-bridge 35,
src-tauri 107.

**Still pending:** the producer click-through on a built app, now expected to pass (audible play +
moving spectrum). That discharges the first ROADMAP Phase 4 milestone line.

### 2026-08-30 (later still) -- T-402 click-through PASSED, first Phase 4 milestone line discharged

The producer rebuilt and ran the checklist from `tasks/t-402c-brief.md`: tracks play **audibly**,
the spectrum bars and waveform move during playback, pause/resume works, a finished track restarts
from zero, and the seek bar drags the playhead with the audio following. **The milestone line
"generate -> play with visualizer" is discharged.**

**One checklist item needed its copy fixed before it counts as green:** step 5 asked for a "say
what to do next" message when a track's audio file is deleted, and CONVENTIONS requires that of
every user-facing error. The landed string -- "This track could not be played." -- only said what
failed. Fixed directly (WORKFLOW section 2, small review defect): the player now says the file is
missing or unreadable and to re-generate the track. `tasks/t-402c-brief.md`'s reference code
corrected to match. No behavior change beyond the string; the error fold is untouched.

**Gate green** (`npm run gate`): frontend stays **355**, create-core 174, library 58, mcp-bridge
96, llm-bridge 35, src-tauri 107.

**Next:** T-403 (album lists), the second Phase 4 milestone line.

### 2026-08-31 -- T-403 briefed: album lists, split three ways

Wrote [t-403a-brief.md](tasks/t-403a-brief.md) (backend: `library::albums` + the six
`albums_*`/`album_*` commands, 16 new library tests), [t-403b-brief.md](tasks/t-403b-brief.md)
(`bridge/albums.ts`, `state/albums.ts` with pure `albumRows`/`moveTrackId`, 18 new frontend
tests), and [t-403c-brief.md](tasks/t-403c-brief.md) (the Library album panel + CSS). Split for
the ~400-line rule, executed one per Aider run. Recorded the split and three design decisions in
[phase-4.md](tasks/phase-4.md).

**Counts unchanged** (docs only this session): create-core 174, library 58, mcp-bridge 96,
llm-bridge 35, src-tauri 107, frontend 355.

**Next session, first action:** run the T-403a launch command at the bottom of
`tasks/t-403a-brief.md`, then gate + review + commit, then T-403b, then T-403c, then the
producer click-through (which discharges the "album list" milestone line).

### 2026-08-31 -- T-403 landed: album lists, backend + store + panel

Ran T-403a/b/c through Aider, one per launch command. Reviewed the working tree against the three
briefs: the implementation matches the reference code. Two review defects found and fixed directly
(WORKFLOW section 2): **(1)** the T-403a reference was not rustfmt-clean -- `cargo fmt` rewrapped
six test blocks and sorted the `mod` declarations (`pub mod albums;` before `mod atomic;`), and
[t-403a-brief.md](tasks/t-403a-brief.md)'s reference corrected to match (fence now byte-identical
to the file); **(2)** three `no-shadow` oxlint warnings from the mock factory's `album` parameters
in `albums.test.ts`, fixed by renaming them `albumName`; [t-403b-brief.md](tasks/t-403b-brief.md)'s
reference corrected too. No behavior change from either fix.

**Gate green** (`npm run gate`): library **58 -> 74** (16 new album tests), frontend **355 -> 373**
(18 new), create-core 174, mcp-bridge 96, llm-bridge 35, src-tauri 107. Vite build ok.

**Next:** the producer click-through on a built app -- the six steps at the bottom of
`tasks/t-403c-brief.md`. On pass, the "album list" Phase 4 milestone line discharges; then T-404.

### 2026-08-31 -- T-403 click-through passed: the album list milestone line discharges

Producer ran the six steps from `tasks/t-403c-brief.md` on a built app; all six pass and the
wording was correct (no error-copy defect this time): create album + duplicate name refused with
the "already exists" error; add tracks with the picker no longer offering what is in the album;
move up/down with the order persisting across a project switch; remove returning the track to the
picker; deleting a track's audio file + sidecar and reloading the Library renders **"Missing
track"** in place, not dropped; rename following the open album and refusing a taken name.

**T-403 is complete and the second Phase 4 milestone line ("album list") is discharged.** Two of
the three milestone lines remain (send-to, T-404).

**Next:** T-404 (Send-to), the last milestone line; brief it and run it through Aider.

### 2026-09-01 -- T-407: shared scrollbar styling (CSS-TODO debt pulled forward)

The producer asked for the first [docs/CSS-TODO.md](docs/CSS-TODO.md) entry to be paid now
rather than at the Phase 5 polish pass. Briefed as **T-407** in
[phase-4.md](tasks/phase-4.md) and landed directly as architect work (the T-207/T-208 lane --
a ~40-line CSS-only change is not worth an executor round trip). One shared rule in
`theme.css`: standard `scrollbar-width: thin` / `scrollbar-color: var(--border-bright)
transparent` for Firefox, plus a `::-webkit-scrollbar` treatment (10px, rounded thumb in
border-bright, muted-text hover, transparent track) for the WebView2/Chromium the shipped app
runs in. Global, so every pane that can overflow -- nav rail, content pane, the
model/profile/project lists, the lyric draft -- is covered once, including views that do not
exist yet. Tokens only; nothing forked or hardcoded. The CSS-TODO entry is deleted (its
history is this commit); the ledger now holds only the streamed-reasoning panel.

**Gate green** (`npm run gate`): all suites and counts unchanged (docs + CSS only):
create-core 174, library 74, mcp-bridge 96, llm-bridge 35, src-tauri 107, frontend 373.
Vite build ok.

**Producer click-through owed:** the model-list scrollbar on a built app (thin rounded thumb
against the dark ground, brightens on hover), per the manual-verify list in the T-407 brief.

**Next:** T-404 (Send-to), the last milestone line; brief it and run it through Aider.

### 2026-09-01 (later) — double `comfy-mcp` spawn on cold start fixed; console window hidden

The producer reported that launching the built app opens **two** windows — one closing immediately,
one persisting for the session. Tracked to a check-then-act race in `ensure_connected`
(`src-tauri/src/comfy.rs`): the Setup view's ComfyUI and Models steps both probe on mount, so
`comfy_status` and `models_status` hit the connect path concurrently, both observed `comfy == None`,
both spawned a `comfy-mcp`, and the second `store` dropped the first `Arc` — whose rmcp
`TokioChildProcess` then killed its child (the closing window). Fixed by serialising
check-connect-store under a `tokio::sync::Mutex<()>` (`ComfyState::connect`), re-checking
`connected()` after acquiring; `connect_comfy` shares the lock and now calls `store()`. Second,
related fix: `mcp-bridge` spawns the child with `CREATE_NO_WINDOW` on Windows, so the surviving
process no longer flashes a console for the whole session.

**Gate green** (`npm run gate`); counts unchanged (no new tests): create-core 174, library 74,
mcp-bridge 96, llm-bridge 35, src-tauri 107, frontend 373. The race is a multi-command timing bug
the single-command unit tests cannot reach, and the console flag is a Windows spawn attribute with
nothing offline to assert. Producer confirmed on a built app: one launch, one window, gone.

**Next:** T-404 (Send-to), the last Phase 4 milestone line.

### 2026-09-01 (later still) -- planning pass: what remains, and two tasks the phase file was missing

No code. The producer asked for a progress review and named three things: the pass-off to
`../latent-mastering` and `../latent-mixing`, a delete for created content, and a song title that
survives from lyrics to the exported file. The review read tasks/phase-4.md against the repo and
against the app's own data on disk rather than against the docs, which is what found the gaps.

**The pass-off is two tasks in two repos, and only one is here.** Re-checked both siblings today:
still no import surface, and latent-mixing's docs plan a *mixing -> mastering* handoff, not a
*create ->* one. So T-404 ships as the v1 link-out now (owner agreed) and the real handoff opens
as a separate task once those repos have something to implement against. Nothing about the last
milestone line depends on them.

**Delete was scoped to tracks and needed to be scoped to everything.** `library` has no delete
function at all -- projects, lyric documents, lyric versions and albums all lack one, including
`delete_album`, which T-403 simply did not build. Opened as **T-408** (a: lyric version, b: many
lyric docs per project + doc delete, c: album, d: project). Owner's rule for a lyric version a
track points at: **refuse and say why**.

**The measurement that made the shape obvious.** `%APPDATA%\com.latentbeats.create` holds
`my-first-song` with **31 versions in one document** and 20 tracks, and `testproject` with 1 and 2.
The 31 are versions, not documents -- a project can only hold one document, because `lyrics_open`
returns `project.lyrics.first()` and there is no `lyrics_create`. **19 of the 20 sidecars reference
`ld-0001` version 31**, the approved one, and one references no lyric at all. So under the refusal
rule 30 of the 31 versions are deletable and version 31 is pinned, which is the right answer and
would have been guesswork from the docs alone; and the lyric-less track is what rules out resolving
a title at ingest.

**The title exists at both ends and connects to nothing.** `Track.title` and `LyricDoc.title` are
both in the schema, both always `null`: `ingest.rs:147` hardcodes `title: None` and nothing writes
the lyric one. Opened as **T-409**, carrying it on `GenerationSpec` (owner agreed) so a track made
without lyrics can still be named and so provenance records the user's choice. The file on disk
keeps its id name -- a title in the filename is precisely the two-files-disagreeing hazard
ARCHITECTURE 8 exists to prevent -- so the title is a display-and-export name only.

**Order set: T-404 -> T-405 -> T-408 -> T-409 -> T-406.** The owner left it to judgement; the
dependencies decide it. T-405 brings `trash` into the workspace once and T-408 reuses it, T-405's
rename is the only way the 20 existing tracks ever get titles (T-409 does not backfill), and
T-409's export half needs T-405's export to exist.

**Doc-only commit** -- tasks/phase-4.md (the decisions, the measured facts, T-408, T-409, the
ordering block), this file, and ROADMAP's Phase 4 line. Counts unchanged.

**Next:** T-404 (Send-to), the last Phase 4 milestone line -- unchanged by any of this.

### 2026-09-01 (later still) -- T-404 briefed and split by lane; its backend landed

The brief is [tasks/t-404-brief.md](tasks/t-404-brief.md). Split **a/b by lane, not by size**
(WORKFLOW 1): verifying the reference code is what put the backend in the architect-direct lane,
because by the time it compiled, was tested, clippy-clean and fmt-clean there was nothing left for
an executor to save. **T-404a is in the tree**; T-404b -- bridge, store, the `TrackCard`
affordance and the CSS -- is the Aider run.

**T-404a.** `SendTarget` (`"mixing"` / `"mastering"` on the wire), `target_url` as the single place
this app names the siblings' addresses, and `send_to`, which resolves the id through the same three
calls as `track_audio_path`, **refuses a file that is not on disk**, reveals, then opens the URL.
**The ordering is the design**: reveal first with an early return, so a missing file never leaves
someone with a browser tab and nothing to drag into it. Four tests, src-tauri 107 -> **111**.

**Three things verified rather than recalled, each of which would have cost a round otherwise.**
(1) **No capability change is needed.** `opener:default` already grants `allow-open-url` and
`allow-reveal-item-in-dir`, and it is moot regardless: capabilities gate the plugin's *JS*
commands, and this calls the *Rust* API, which never consults the scope. (2)
**`reveal_item_in_dir` canonicalizes the path first**, so a deleted file is an io error, not a
silent no-op -- hence the explicit `is_file()` check and its own sentence, rather than surfacing a
canonicalize error. (3) The plugin's own commands are `async`, so `send_to` is too, and a COM call
does not run on the webview's thread.

**The URL check was the one that mattered.** `../latent-mixing`'s docs say `latentmixing.com` 59
times against `latentmixer.com` 17 -- and **the majority is stale**. That repo's 2026-08-08 entry
records the app deployed at `app.latentmixer.com`, taking alpha traffic, with a doc sweep owed on
every older reference, and `../website/latentbeats.com/index.html` -- the branding source of truth
-- links `app.latentmixer.com` and `app.latentmastering.com`. **ARCHITECTURE 8 is right.** A
majority vote would have shipped a dead link on the one line the whole feature consists of; the
"prefer the most recently dated number" rule (AGENTS) is what decided it.

Gate green; the brief, the phase-file entry and T-404a land in one commit.

**Next:** T-404b -- the Aider run, launch command in the brief. Then its click-through, which
discharges the third and last Phase 4 milestone line.

### 2026-09-01 (later still) -- T-404b landed; review found a deleted CSS rule and two live mutations

The executor transcribed `bridge/sendto.ts` and `state/sendto.ts` **byte for byte** from the
brief -- the third time this has happened (T-306b, T-307) and more evidence for WORKFLOW 1's rule
that pre-written reference code is a round trip. Everything the brief did *not* write out is where
the review earned its keep.

**Defect 1 -- the run deleted `.track-head-actions`.** Merging `.track-send` into `.track-play`'s
selector list, it removed the flex rule sitting directly above: the container that gives the Play
button, the Send-to label, the two destination buttons and the duration their row layout and gap.
**Nothing in the gate can see this.** `tsc`, `oxlint` and vitest never read `theme.css`, and
CONVENTIONS' "every className used in TSX has a rule in theme.css" is a review rule, not a checked
one. Restored verbatim. Worth noting the shape: the brief asked for exactly one CSS edit and got
it, plus a deletion nobody asked for, two lines away.

**Defects 2 and 3 -- two mutations survived its seven tests**, both found by running them rather
than by reading:
- `await sendTo(trackId, target)` -> `await sendTo(trackId, 'mixing')`: **7/7 still passed.**
  Choosing between two destinations is the entire job of this store, and nothing asserted the
  argument reached the bridge. The Mastering button would have opened the Mixing site with a green
  suite -- and the click-through's step 2 is the only thing that would ever have caught it.
- dropping `set({ sending: null })` from the success path: **7/7 still passed.** The failure path's
  reset was tested; the success path's was not, so a working send would have left the row's buttons
  disabled forever.

Two tests added, both mutations re-run and now dead. The gap is instructive: the brief named seven
tests by invariant and the executor wrote all seven correctly. Both survivors were in the space
*between* the named tests -- the happy path, which the brief never asked anyone to cover because
every listed invariant was about failure.

**Also fixed: the run wrote CRLF into all five files it touched** (`state/library.ts`, untouched,
is LF). `.gitattributes` normalizes on commit so the history is unaffected, but WORKFLOW already
records this executor habit from T-002; the working tree is back to LF.

Gate green, frontend 373 -> **382**, src-tauri 111. oxlint's one warning is the pre-existing
`llm.test.ts` scoping note.

**Next:** the T-404 click-through -- five steps in the brief. Step 1's real check is that Explorer
opens with the `.flac` **selected**, not just the folder showing. Passing it discharges the third
and last Phase 4 milestone line, and Phase 4 moves to T-405.

### 2026-09-01 (session close) -- T-404 click-through passed; Phase 4's milestone check is met

All five steps, on a built app. Both destinations open their own site with the file revealed; a
missing file gives the mapped sentence and opens **nothing**, and works again once the file is
restored; the window order is good enough to drag from; and the error moves with the row instead of
multiplying across rows. **T-404 is complete (a/b) and the third and last Phase 4 milestone line is
discharged.**

**The phase's milestone check is now met in full** -- generate -> play with visualizer -> album list
-> send-to -- across four dated click-throughs (T-311, T-402, T-403, T-404) rather than one sitting.
**The phase is not finished.** T-405 (track actions), T-408 (delete for every kind of created
content), T-409 (the song title, carried) and T-406 (the provenance inspector) remain, and they are
the half of Phase 4's scope the milestone line never covered.

**Step 2 is the one worth recording.** It confirms the Mastering button reaches
`app.latentmastering.com` -- the exact behaviour the surviving mutation would have broken, silently,
with a green suite. Review caught it first and the click-through confirmed the fix independently,
which is the two-gate shape this phase keeps proving: neither gate alone would have held. The
milestone line has now cost four click-throughs and every one of them found or confirmed something
the suite could not see.

**Counts at session close:** create-core 174, library 74, mcp-bridge 96, llm-bridge 35, src-tauri
**111**, frontend **382**.

**Next:** T-405 -- track actions (delete to OS trash, rename, export, reveal). It brings the `trash`
crate into the workspace, which T-408 then reuses, and its rename is the only way the 20 tracks that
already exist ever get titles. **One thing to carry into its brief from T-404b's review:** name
happy-path invariants as well as failure ones. Both mutations that survived T-404b's seven tests sat
in the space between named invariants, and every invariant that brief named was about failure --
which for a task whose whole job is deleting files is a gap worth closing before it is written.

### 2026-09-01 (later still) -- T-405 briefed and split 3 ways; its backend landed

The brief is [tasks/t-405-brief.md](tasks/t-405-brief.md). Split a/b/c: **a** backend
(architect-direct, landed), **b** the action store, **c** the `TrackCard` controls -- b and c the
Aider runs. Delete is the one destructive action in the app, so the backend was pre-written and
mutation-tested rather than sent out.

**T-405a landed.** `library::tracks` gained `delete_track`, `rename_track`, `export_track`,
`trash_to_os`; `crates/library/Cargo.toml` gained `trash = "5.2"` (MIT); `LibraryError` gained a
`Trash` variant; and `src-tauri/src/tracks.rs` gained the four commands (`delete_track`,
`rename_track`, `export_track`, `reveal_track`, all registered). **library 74 -> 84**, src-tauri
unchanged at 111 (the commands are thin wrappers over tested functions, like `library_tracks`).

**The trap the brief closed, carried over from T-404b's review:** name happy-path invariants, not
only failure ones. So T-405a's tests include `rename` setting a title and reading it back, and
`export` copying while leaving the original -- and the five mutations run by hand target exactly
those: the album cleanup, the `project.tracks` cleanup, the `exists()` guard, the blank-title clear,
and copy-vs-move. All five died.

**Two facts verified from `trash-5.2.6/src` rather than assumed**, both load-bearing: `trash::delete`
moves to the real Recycle Bin (so the trasher is injected, not called -- see the decisions log), and
it canonicalizes and errors on a missing path (so delete guards `exists()` and self-heals on retry).

Gate green: create-core 174, **library 84**, mcp-bridge 96, llm-bridge 35, src-tauri 111, frontend
382. The brief, the phase-file entry and T-405a land in one commit.

**Next:** T-405b -- the action store (Aider), launch command in the brief. Then T-405c (the
controls + CSS) and its click-through, which is where delete actually reaching the OS trash, the
save dialog and the reveal are confirmed -- none of which the gate can see.

### 2026-09-01 (later still) -- T-405b and T-405c landed; a vacuous-test fix

Both Aider runs came back with the store and `TrackCard` **byte-identical to the brief's
reference** (the fourth such run this phase), and the CSS shared the `.track-send` selector list
rather than forking it, as the brief demanded. The gate went red on two tests, and the fix is the
T-404b lesson turning up one layer over: **the two failure tests never armed their precondition.**
`confirmDelete`/`submitRename` do not set `confirming`/`renaming` -- `askDelete`/`startRename` do,
and the failure path merely refrains from clearing them. The tests called the action directly after
a `reset()` to null, so "keeps confirming set" asserted null-is-'tr-0001' and failed; and the
matching success tests passed **vacuously**, asserting null-is-null without ever arming the marker.
Fixed by arming the marker first in all four (success and failure), which also makes the success
assertions real. Confirmed by running the mutation that clears the marker on failure: it survived
before the fix and dies after.

The store itself needed no change -- it was correct, and the review caught a test that would have
let a real regression through. Also normalized CRLF back to LF in the five touched files (the
executor's habit, WORKFLOW). Gate green: frontend **395**, src-tauri 111, library 84.

**Next:** the T-405 click-through -- six steps at the end of the brief. The ones the gate cannot
see: the `.flac` and its sidecar actually reaching the OS Recycle Bin (not vanishing), the save
dialog defaulting to the track's name, and reveal selecting the file. When those pass, T-405 is
complete and Phase 4 moves to T-408.

### 2026-09-01 (session close) -- T-405 click-through passed; delete-to-trash is real

All six steps, on a built app, no issues. The three the gate cannot see, confirmed by hand: a
deleted track's `.flac` **and** its `.json` sidecar land in the OS Recycle Bin rather than
vanishing (the CONVENTIONS rule, now observed and not just asserted through the injected fake); the
save dialog defaults to the track's name and export leaves the original in the Library; and reveal
opens the file manager with the file selected. Also confirmed: a deleted id is not reused (the next
generation took the next number), rename persists across a reopen and clears back to the id, and a
forced error stayed on its own row. **T-405 is complete across a/b/c.**

The one destructive action in the app now works end to end and safely. What made it hold: the
trasher injected so a test could assert the call without filling the developer's trash (decisions
log), and the files-first/record-last order that makes a mid-delete crash self-heal through T-403's
"Missing track" state. Both were design choices the click-through then confirmed rather than
discovered -- the shape this phase keeps aiming for.

**Counts:** create-core 174, library 84, mcp-bridge 96, llm-bridge 35, src-tauri 111, frontend 395.

**Next:** T-408 -- delete for every other kind of created content (lyric versions, lyric documents,
albums, projects). It reuses `trash_to_os` and the files-first/record-last discipline T-405
established, and it is where the producer's 31 accumulated lyric versions finally become
deletable -- with a version a track's provenance points at **refused, naming the track**, per the
owner decision. T-405's `library::albums` still has no `delete_album`; T-408c adds it.

### 2026-09-01 (later still) -- T-408a briefed and split; the version-delete backend landed

The brief is [tasks/t-408a-brief.md](tasks/t-408a-brief.md). Split like T-405: **a-back** the
backend (architect-direct, landed) and **a-front** the Lyrics Studio affordance (the Aider run).
The refusal rule is the safety-critical core of the whole T-408 family -- delete a version and a
track's `provenance.spec.lyrics` that points at it is stranded -- so it was pre-written and
mutation-tested rather than sent out, the T-405a call.

**T-408a-back landed.** `library::lyrics::delete_version` scans `list_tracks` for any track whose
`spec.lyrics` matches `(doc_id, version)` exactly and, if any do, returns the new
`LibraryError::VersionReferenced { doc_id, version, tracks }` naming them -- the owner's "refuse and
say why" (19 of the producer's 20 sidecars point at `ld-0001` v31, so a delete-and-strand policy
would break nearly the whole library's provenance). The `lyrics_delete_version` command returns the
updated `LyricDoc`. **library 84 -> 92**, src-tauri unchanged at 111 (the command is a thin wrapper,
like `lyrics_save`).

**Four design points pinned in the brief, three of them not obvious from the phase file:**
- **No OS trash for a version** -- it is an element inside the document JSON, not a file, so the
  delete is an in-file `save_doc`. T-408 trap 1 ("OS trash, never `fs::remove_file`") applies to
  b/c/d, which remove whole files/trees; not to a version.
- **Top-number reuse is possible and is safe.** `push_version` counts from `latest()`, so deleting
  the highest version frees its number for reuse -- safe *because* the refusal guaranteed no sidecar
  referenced it. A per-document version counter is deliberately not added; a test documents the
  property rather than guarding against it.
- **Deleting the approved version clears `approved`** rather than being refused: approval is the
  user's working pointer, not provenance, and a document with none is an ordinary state. The
  track-reference rule is the only bar to deletion.
- **The delete must round-trip through the backend.** A frontend that removed the version locally
  and called `lyrics_save` would bypass the refusal entirely -- so the command returns the new doc
  and the store replaces its copy, never edits `versions` in place. This is written into the
  a-front spec and its acceptance criteria.

**Six mutations run by hand, all killed** (the destructive-path discipline; a `git checkout` used
mid-run to revert a mutation wiped the uncommitted function and tests once -- caught, restored from
the conversation, and the mutations redone against a file-copy backup so the same slip can't recur).
Killed: the refusal guard skipped, each half of the `(doc_id, version)` match dropped (the second
caught only after adding a two-document test -- a track referencing doc B's v1 must not block
deleting doc A's v1), the approval-clear removed, the `retain` predicate inverted, and the
`NotFound` guard skipped. Eight new tests, happy paths named on purpose (T-404b/T-405b lesson).

Gate green: create-core 174, **library 92**, mcp-bridge 96, llm-bridge 35, src-tauri 111, frontend
395. The brief, this entry and T-408a-back land in one commit.

**Next:** T-408a-front -- the Lyrics Studio delete affordance (Aider), launch command in the brief.
Its click-through is where the refusal against the producer's real v31 (19 sidecars) is confirmed,
which the gate cannot see. Then T-408 b (many docs + doc delete), c (`delete_album`), d (project).

### 2026-09-01 (later still) -- T-408a-front landed; the version delete is on screen

Implemented **architect-direct, not through Aider.** The brief called a-front "the Aider run", but
the reference implementation was already written in the brief and WORKFLOW 1 is explicit that
already-written work skips the executor (Aider exists to save architect context, which was already
spent writing the reference). The four files match the brief; two deliberate deviations, below.

`bridge/lyricdoc.ts` gained `deleteLyricVersion(docId, number)`; `state/lyrics.ts` gained
`confirmingVersion`, `askDeleteVersion`, `cancelDeleteVersion` and `deleteVersion`; `VersionRow`
gained a **Delete** button with an inline **Delete this version? / Delete / Cancel** confirm (the
T-405 two-step shape); `theme.css` gained `.lyrics-version-confirm(-prompt)`. Frontend **395 -> 399**
(four store tests: the confirm toggle, a success that replaces `doc` with the backend's result, a
refusal that keeps `doc` and records the message, and the no-doc no-op -- happy paths named, the
T-405b lesson).

**Deviation 1 -- a dedicated `deleteError`, not the shared `error`.** The brief said reuse the
existing `error` path. Reading it first (AGENTS "verify a doc's claim before building on it") showed
`error` is part of `LyricsSnapshot` and feeds `generationPhase`: routing a refusal through it would
flip the editor's status pill to **"Failed"** and surface the message up in the editor header, away
from the version the user clicked. So the refusal has its own `deleteError` field (outside the
snapshot, so `generationPhase` is untouched) rendered at the version list. This is *fewer* surfaces
in spirit, not more: one error element, in the right place, and the generation status stays honest.

**Deviation 2 -- no `.setup-button-danger`.** The brief allowed a danger tint "only if one does not
already exist". It does not, and T-405's own destructive flow (`Library.tsx` "Trash it") uses a
plain button with a `--warning`-toned prompt, so the version confirm matches that rather than
inventing a red button class. `.lyrics-version-confirm-prompt` reuses the `.track-action-confirm
span` treatment.

Gate green: create-core 174, library 92, mcp-bridge 96, llm-bridge 35, src-tauri 111, **frontend
399**. The brief update, this entry and a-front land in one commit.

**Next:** the T-408a producer click-through (five steps at the end of [the
brief](tasks/t-408a-brief.md)) -- the part the gate cannot see, above all the refusal against
`my-first-song`'s v31 that 19 sidecars point at. When it passes, T-408 moves to b (many lyric
documents per project + document delete), then c (`delete_album`), then d (project delete).

### 2026-09-01 (session close) -- T-408a click-through passed; refusal-message placement fixed

All five steps passed on the built app: an unreferenced version deletes and the rest keep their
numbers (a hole, not a renumber); **v31 was correctly refused, naming the track**; an older
unreferenced version deletes without touching the approved one; deleting the approved version clears
the approval; Cancel leaves everything untouched. The refusal logic -- the whole point of the task
-- held against the producer's real 31-version document where 19 sidecars point at v31.

**One defect the click-through caught, now fixed:** the refusal message rendered at the *top* of the
version list, while the row acted on sits far down a 31-item list -- so the user had to scroll up to
see why the delete did nothing, which most people would not do. `deleteError` now carries the
`version` it belongs to (`{ version, message }`), and `VersionRow` renders it **inline at that row**,
directly under the actions. Same reason the T-402 player error and the T-315 crash copy were placed
where the user is already looking: a message off-screen is a message that does not exist. Frontend
stays 399 (the two store tests updated for the keyed shape; the toggle test now also asserts a stale
refusal clears when a new confirm arms). Gate green.

**T-408a is complete.** **Next:** T-408b -- many lyric documents per project and a document delete,
retiring the Phase 2 `lyrics_open -> first()` one-document shortcut (`lyrics_create`, `lyrics_list`,
`lyrics_open(id)` and a document picker; a document deletable only when none of its versions is
referenced, the same rule as a-back applied to the whole file).

### 2026-09-01 (later still) -- T-408b briefed and split; the document-delete backend landed

The brief is [tasks/t-408b-brief.md](tasks/t-408b-brief.md). Split like a: **b-back** the backend
(architect-direct, landed) and **b-front** the document picker (the next run). `delete_doc` trashes a
file, so the destructive half was pre-written and mutation-tested rather than sent out.

**T-408b-back landed.** The reference scan is now **one helper** -- `tracks_referencing(root,
project, doc_id, version)`, `Some(v)` for the version delete and `None` for the whole document -- so
the two refusals cannot drift; `delete_version` was refactored onto it and its own tests and the six
T-408a mutations still pass. `library::lyrics::delete_doc` is the `delete_track` discipline for a
lyric file: injected trasher, **file first / record last / missing file tolerated**, `next_lyric_seq`
untouched so a deleted id is never reissued; it returns the remaining `LyricDocSet`. New
`LibraryError::DocumentReferenced` names the blocking tracks. The commands `lyrics_list`,
`lyrics_create` and `lyrics_delete_doc` landed, and **`lyrics_open` gained an optional id rather than
being replaced** -- the no-id branch stays the first-open default, which is what lets this backend
land without breaking the current frontend (still calling `lyrics_open` with no argument until
b-front). **library 92 -> 100** (8 tests), src-tauri unchanged at 111.

**Six mutations run by hand, all killed** (file-copy backup, the T-408a lesson): the helper's
`doc_id` match dropped and its version-narrowing forced true (both shared paths), `delete_doc`'s
refusal guard skipped, its `retain` unlist inverted, its `exists()` guard removed, and its `NotFound`
guard skipped. Gate green: create-core 174, **library 100**, mcp-bridge 96, llm-bridge 35, src-tauri
111, frontend 399. The brief, this entry and b-back land in one commit.

**Next:** T-408b-front -- the document picker (switch / New / Delete-document with an inline confirm
and an inline refusal), and the store's multi-document model. Its click-through is where the refusal
against `my-first-song`'s one document (19 tracks on v31) and the multi-document switching are
confirmed. Then T-408c (`delete_album`) and T-408d (project delete).

### 2026-09-01 (later still) -- T-408b-front landed; a project holds many lyric documents

Implemented architect-direct (the reference was in the brief; WORKFLOW 1). A `DocumentPicker` sits
above the brief form in Lyrics Studio: a `<select>` over the project's documents, **New**, and
**Delete document** with an inline confirm and -- on a refusal -- the message at the picker (the
T-408a placement rule). The store gained `docs`, `selectedDocId`, `loadDocs` (replacing the single
`loadDoc` on mount), `selectDoc`, `createDoc`, `deleteDoc`, a `confirmingDocDelete` marker and a
dedicated `deleteDocError`. Frontend **399 -> 405** (six store tests; the old single-doc load test
became the multi-doc one, happy paths named).

**Two design choices worth recording:**
- **`selectDoc` re-opens the document from disk, not from the cached `docs` list.** `lyrics_list`
  returns full documents, but a `commit`/`approve` since the list was fetched saved a newer version
  to disk that the cache would not have. Reading the cache on a switch would silently drop that
  version; `openLyricDoc(id)` always reads the current file. The `docs` list is the picker's index
  only. This also resets the draft on every switch, so an unsaved edit never bleeds between documents.
- **The selection is session-only.** The studio opens the first document each launch; persisting the
  chosen document across restarts (the config-field shape T-401 used for projects) is deferred, not
  built -- noted in the brief's out-of-scope.

Gate green: create-core 174, library 100, mcp-bridge 96, llm-bridge 35, src-tauri 111, **frontend
405**. **Next:** the T-408b producer click-through (five steps at the end of
[the brief](tasks/t-408b-brief.md)) -- multi-document switching, and the document delete refused
against `my-first-song`'s one document (19 tracks on v31). Then T-408c (`delete_album`), T-408d
(project delete).

### 2026-09-01 (later still) -- T-408b click-through passed; T-408c (album delete) landed

The producer reported **T-408b passed all five steps**. Picked up T-408c the same turn.

T-408c is the **pattern-breaker of the T-408 group, and the brief leads with why.** Every other
part deletes a file and refuses when something references it. An album does neither: it is a
**named entry in `project.albums`** (`AlbumList { name, tracks }`, name-addressed since T-403
precisely so it never maps to a path), with no file of its own. Three things follow, all recorded
in the brief so nobody re-adds machinery the shape does not want:
- **No trasher.** The roadmap's "T-408 ... reusing `trash_to_os`" is about the document (b) and the
  project tree (d). An album has nothing on disk to move; injecting a trasher here would be dead code.
- **No refusal, no new `LibraryError`.** a and b refuse because a track points *at* the
  version/document; nothing points *at* an album, so an existing album always deletes.
- **The tracks are never touched.** The one invariant that matters, and the mutation a reviewer
  would most want to break: `delete_album` removes the `AlbumList` and nothing else, leaving every
  id it held in `project.tracks`. `test_delete_album_leaves_its_tracks_in_the_project` is its guard.

Implemented architect-direct (WORKFLOW 1). `library::albums::delete_album` (three tests, **library
100 -> 103**); the `album_delete` command; bridge `deleteAlbum`; the store gained `confirmingDelete`
(store-held so one row confirms at a time, the a/b shape) with `askDelete`/`cancelDelete`/`deleteAlbum`,
which closes the album if the deleted one was open; and an `AlbumDelete` inline confirm beside Rename
whose copy -- "Delete 'X'? Its tracks stay in the library." -- carries the one reassurance a user
needs (frontend **405 -> 410**, five store tests). **Three mutations killed** against a **file-copy
backup** (`remove(0)` for `remove(index)`, the removal no-op'd, the `save_project` dropped -- not
`git checkout`, the T-408a trap).

Gate green: create-core 174, **library 103**, mcp-bridge 96, llm-bridge 35, src-tauri 111, **frontend
410**. **Next:** the T-408c producer click-through (five steps at the end of
[the brief](tasks/t-408c-brief.md)) -- above all, delete an album with tracks and confirm every one
of them is still in the library. Then T-408d (project delete: the whole `projects/<slug>/` tree to
OS trash, exercising `selected_project`'s never-yet-reached "configured slug no longer exists" arm).

### 2026-09-01 (session close) -- T-408c click-through passed; only T-408d remains in T-408

The producer reported **T-408c passed all steps** -- deleting an album (empty and with tracks) left
every one of its tracks in the library, and nothing reached the Recycle Bin (no file was ever
involved). **T-408c is complete.**

**Where T-408 stands:** a (lyric version), b (lyric document) and c (album) are done and
click-through-passed. **Only d (delete a project) remains, and it is not yet briefed.** It is the
one part that most fully exercises the delete-to-trash discipline: the whole `projects/<slug>/` tree
-- tracks, sidecars, lyrics, `project.json` -- moves to OS trash via `trash_to_os`, and it is the
**first thing in the repo that can reach `selected_project`'s "configured slug no longer exists"
arm** (decisions log 2026-08-30), built and tested but never yet exercised. Deleting the *selected*
project must land the app on another project (or the no-project state), not on a dangling slug.

**Starting the next session:** briefs are written one at a time, each after the previous lands, so
the first action is to **write the T-408d brief** (there is no `tasks/t-408d-brief.md` yet) against
the existing `delete_track`/`delete_doc` pattern -- injected trasher, file-first/record-last, id
never reused -- extended to a whole directory tree, then implement architect-direct and mutation-test
the destructive path against a file-copy backup (not `git checkout`, the T-408a trap). After T-408d,
T-408 closes and the phase moves to **T-409** (the song title, carried) then **T-406** (provenance
inspector). Two noted-not-scheduled items still stand: the Library player below-the-fold layout
(docs/CSS-TODO.md) and persisting the selected lyric document across restarts.

Gate green at close: create-core 174, library 103, mcp-bridge 96, llm-bridge 35, src-tauri 111,
frontend 410. Tree clean.

### 2026-09-01 (later still) -- T-408d briefed and landed; T-408 is code-complete end to end

Wrote [tasks/t-408d-brief.md](tasks/t-408d-brief.md) and implemented it architect-direct the same
session. **T-408d takes the delete pattern furthest by needing the least of it.** The earlier parts
trash files *and* edit an outer `project.json`, which is why they carry the file-first/record-last
discipline. A project **is its directory**, so there is no outer record to keep in step
(`list_projects` reads the filesystem) and no id counter to preserve: `delete_project` moves the
whole `projects/<slug>/` tree to the OS trash in **one** `trash` call, and the project lands in the
Recycle Bin as a single restorable folder. Three design points, each pinned by a test that kills the
mutation away from it:

- **Existence is checked on the directory, not the record.** Unlike `delete_track`/`delete_doc`,
  `delete_project` does **not** `load_project` first -- a project whose `project.json` is malformed
  must stay deletable, or the one project the user most wants gone is the one they cannot remove.
  `project_dir` still whitelists the slug. (Mutation: swap the `dir.exists()` check for a
  `load_project` guard -> the malformed-project test fails.)
- **The selection is left alone, on purpose.** Deleting the *selected* project leaves
  `config.default_project_slug` naming a gone slug; both `projectctx::selected_project` and the
  frontend's `effectiveProjectSlug` already resolve that to the first remaining project -- the same
  fallback a hand-edited config hits. **This is the first flow to reach that arm from a real
  deletion** (decisions log 2026-08-30). Reconciling config here would duplicate a resolution the app
  already trusts and couple a filesystem op to the config store, so the command doesn't write config
  and the frontend `deleteProject` re-lists rather than re-selecting. A new `projectctx` test
  produces the condition the real way (delete the configured project, assert `selected_project` lands
  on the sibling), where the pre-existing unit test only *simulated* a gone slug.
- **The confirm names the whole scope.** The most destructive delete gets the strongest copy:
  "Delete 'X'? This trashes the whole project -- every track, lyric and album in it -- to the Recycle
  Bin." Store-held confirm, one row at a time, mirroring a/b/c.

Mutation pass by hand against a **file-copy backup** (not `git checkout` -- the T-408a trap): the
existence guard flipped (killed by the unknown-slug + malformed tests), the guard swapped to
`load_project` (killed by the malformed test), and the return value taken before the trash instead of
after (killed by the remaining-projects test). All three killed. **T-408 is now code-complete across
all four parts;** only the T-408d producer click-through remains before the phase moves on.

**Starting the next session:** if the producer reports the **T-408d click-through** passed
(five steps in the brief -- delete a non-selected project, delete the *selected* project and confirm
the app lands on another with no restart, and the trashed folders whole in the Recycle Bin), mark
T-408d complete and **T-408 closes**; the phase then moves to **T-409** (the song title, carried from
Lyrics Studio to the export filename) then **T-406** (provenance inspector, last). T-409 has no brief
yet -- write it first, one brief at a time. Two noted-not-scheduled items still stand: the Library
player below-the-fold layout (docs/CSS-TODO.md) and persisting the selected lyric document across
restarts.

Gate green: create-core 174, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 112, frontend 414.
Tree clean.

### 2026-09-01 (session close) -- T-408d click-through passed; T-408 is complete, phase moves to T-409

The producer reported **T-408d passed all five steps**: a non-selected project deleted cleanly and
the others stayed; **deleting the *selected* project landed the app on another with no restart** (the
fallback arm reached from a real deletion for the first time, exactly as designed); and the trashed
project folders were whole and restorable in the Recycle Bin, never hard-deleted. **T-408d is
complete, and with it T-408 closes -- all four parts (a lyric version, b lyric document, c album,
d project) are done and click-through-passed.** The app can now delete every kind of content it
makes, each to the OS trash (except the album, which has no file), each refusing or reassuring where
the reference graph demands.

**Where the phase stands:** the milestone check was already met at T-405; T-408 was the scope
owner-decision-4 added. **Remaining: T-406 (the last task).** **T-409 (the song title, carried) is COMPLETE** --
briefed ([tasks/t-409-brief.md](tasks/t-409-brief.md)), split into three lanes, all three landed
2026-09-01 architect-direct, and its **producer click-through passed all six steps 2026-09-02** (a
titled document's title reached the track and its export filename; a `/`- and `:`-bearing title
exported to a legal filename; an untitled track still exported by its id; and retitling the source
document left an existing track's title alone). -- `GenerationSpec` gained `title: Option<String>` (`#[serde(default)]`,
so every pre-T-409 sidecar stays readable), `ingest.rs` now copies it to `Track.title` instead of
hardcoding `None`, the TS type and ARCHITECTURE §5 interface doc match, and `specFor` carries the
selected doc's title onto the spec. The ~30 `GenerationSpec` construction sites (nearly all tests)
took a mechanical `title: None`. create-core 174->175, src-tauri 112->114; the ingest-copies-the-title
mutation was killed. **Lane b** added a Title input in the Lyrics Studio document picker (bound to the
open doc, persisted through the existing `saveLyricDoc` on blur -- no new command). **Lane c** added
the editable Title field in the Audio Studio (an override prefilled from the selected doc, one title
across a batch) and `filenameSafe`, which sanitises the export default name **before** the OS dialog
(trap 4) and falls back to the always-safe id when a title is all-illegal. Counts: create-core 175,
src-tauri 114, frontend 414->426. The full task was checked against the phase-4.md scope, not a
one-liner: a title named once in Lyrics Studio must reach
the track, the Library and the exported file, and the field exists at both ends connected to nothing
-- `Track.title` is hardcoded `None` at ingest and `LyricDoc.title` has never been writable. Five
scope points: (1) a `LyricDoc.title` **input** in Lyrics Studio (schema + `bridge/lyricdoc.ts`
already have the field; only the UI is missing); (2) **`GenerationSpec` gains `title: Option<String>`**,
prefilled in the Audio Studio from the selected lyric document and editable there -- resolving it at
ingest from `spec.lyrics.doc_id` is **rejected on evidence** (one of the producer's 20 tracks has no
lyric ref, so ingest would have no title source, and provenance should record what the user *chose*);
(3) `ingest.rs` sets `Track.title` from the spec; (4) **export offers the title as the default
filename, sanitised before the dialog** (a `/`/`:`/trailing-dot title is legal in a doc, illegal as a
Windows filename); (5) the Library shows it, id fallback kept. Traps: the **audio file keeps its id
name** (`tracks/tr-0007.flac`, never `Midnight.flac` -- title is display-and-export only, ARCHITECTURE
8); `Track.title` is a **snapshot, not a link** (renaming the doc later must not retitle existing
tracks); and the new `GenerationSpec` field is an **ARCHITECTURE 5/7 interface change**, so that doc
edit lands in the same commit as the code. It will likely **split into lanes** the way T-404/T-405
did (schema+ingest / studio prefill / export+display). **T-406 (provenance inspector)** is the last
task, then Phase 4 closes. Two noted-not-scheduled items still stand: the Library player below-the-fold layout
(docs/CSS-TODO.md) and persisting the selected lyric document across restarts.

Gate green: create-core 174, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 112, frontend 414.
Tree clean.

### 2026-09-01 (later still) -- T-409 briefed and split into lanes; lane a landed

Wrote [tasks/t-409-brief.md](tasks/t-409-brief.md) and landed lane a architect-direct. **Briefing it
against the actual code corrected two impressions.** First, T-409 is not the small export-only tweak
a one-liner implied -- it spans a schema field, ingest, a Lyrics Studio input, an Audio Studio field
and the export name. Second, two surfaces are **already wired**, which shrinks it: the export default
name already flows from the title (`Library.tsx` passes ``${row.name}.${ext}`` and `row.name` is
already `title ?? id`), so once `Track.title` is set the filename follows for free -- only the
**sanitise** step (trap 4) remains there; and `specFor` already threads the selected `doc` in, so
prefilling a title is a one-field add, not new plumbing.

**Lane a -- the field flows.** `GenerationSpec` gained `title: Option<String>` (`#[serde(default)]`,
so every pre-T-409 sidecar deserialises with `title: None` rather than failing), `ingest.rs`'s
`build_track` copies `pending.spec.title` onto `Track.title` instead of the hardcoded `None`, the TS
`GenerationSpec` type and the **ARCHITECTURE §5 interface doc** match (same commit, per the rule), and
`specFor` carries `doc?.title ?? null` onto the spec. The interface change forced `title: None` onto
~30 `GenerationSpec` struct literals (nearly all in test modules) -- a compiler-checked mechanical
spread done with a small script, one false positive (an `impl` block) caught and fixed. Two new tests:
a create-core serde round-trip that also asserts the missing-key default, and an ingest test that the
spec's title reaches the track (its mutation -- re-hardcoding `None` -- killed via file-copy backup).
create-core 174->175, src-tauri 112->114; `tsc -b` caught one frontend spec literal missing the field
(a test helper), now fixed.

**Also fixed a formatting nit that had slipped into the T-408d commit** (`8b9271d`): two `assert_eq!`
calls in `projects.rs` tests were not rustfmt-clean. `cargo fmt --all --check` flags them, so the
T-408d commit was not in fact fmt-green as its session note claimed -- nothing was pushed, so CI never
saw it, and lane a's gate caught it. The reflow rides this commit.

**Lanes remaining:** **b** -- a title input at the top of the Lyrics Studio document, bound to the
open doc and saved through the existing `saveLyricDoc` (no new command). **c** -- an editable title
field in the Audio Studio (prefilled from the selected doc, so a batch shares one title) and a
`filenameSafe` helper applied to the export default name **before** the dialog (trap 4). Then T-409's
click-through, then **T-406** (provenance inspector) and Phase 4 closes.

Gate green: create-core 175, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 114, frontend 414.
Tree clean.

### 2026-09-01 (later still) -- T-409 lane b: a title input in Lyrics Studio

Landed lane b architect-direct, frontend-only. A **Title** input sits beside the Document dropdown in
the Lyrics Studio picker, bound to the open document. `setTitle` updates it locally as the user types
(empty clears to untitled at once); `saveTitle` on blur trims (whitespace-only -> null), persists
through the existing `saveLyricDoc` -- **no new command** -- and updates both `doc` and its entry in
`docs`, because the picker reads its option label from the list (commit and approve leave the label
unchanged, so they update `doc` alone -- this is the one doc mutation the list must reflect). Three
store tests: set-title updates and empty clears (no save while typing); save trims, persists and
updates the list; a whitespace-only title saves as null. Frontend 414 -> 417. No backend, no
mutation-testable path -- lane a already carries the title from the spec to the track, so once a doc
has a title, generating from it produces a titled track and the Library and export follow.

**Lane c remains:** an editable title field in the Audio Studio (prefilled from the selected doc, so
a batch shares one title and the user can override before generating) and a `filenameSafe` helper
applied to the export default name **before** the save dialog (trap 4 -- a `/` or `:` in a title is
legal in a doc, illegal as a Windows filename). Then T-409's click-through, then T-406.

Gate green: create-core 175, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 114, frontend 417.
Tree clean.

### 2026-09-01 (later still) -- T-409 lane c: title in the Audio Studio, sanitised for export; T-409 code-complete

Landed lane c architect-direct, frontend-only. The **Audio Studio** grew a **Title** field
(`GenerateBar`), and `specFor`/`specsFor` now take an explicit `title` so it can be an **override**
rather than always the document's: the generate store resolves `override ?? doc?.title ?? null` and
`cleanTitle` normalises it (trim; empty/whitespace -> untitled). The override is `null` until the user
types (then it shows and uses the selected doc's title), and any string -- `''` included, meaning a
deliberate untitled -- persists across a document switch. **One title across a batch** (the seed
varies per variation, the title does not). For **export**, `filenameSafe` (in `trackActions`) maps the
Windows-illegal set `\ / : * ? " < > |` and control characters to `_`, strips a trailing dot/space and
leading/trailing underscores, and reduces an all-illegal title to `''` so the caller falls back to the
always-safe track id -- applied **before** the save dialog (trap 4), where `Library.tsx` builds the
default name. The default name already flowed from `row.name` (`title ?? id`), so lane a's ingest
wiring plus this sanitiser is the whole export half.

Adding the `title` param shifted `specsFor`'s positional signature; 11 test call sites took the new
arg (a script for the 8 `specsFor` calls, three `specFor` by hand). Nine new tests: `filenameSafe`
(illegal -> `_`, all-illegal -> id fallback, clean unchanged, trailing dot stripped), `specFor`
carries+normalises the title, a batch shares the one title, and `submit` uses the doc title / prefers
the override / treats an emptied override as untitled. Two oxlint findings from the new code fixed:
a control-char regex (rewritten to filter by char code) and a `doc` shadow in the picker's `map`.
frontend 417 -> 426.

**T-409 is code-complete across all three lanes.** End to end: title a document (or type one in the
Audio Studio), generate, and the track carries that title in the Library and as its sanitised export
filename; a batch shares it; retitling the document later leaves existing tracks alone (the title is a
snapshot on the spec, copied at ingest). **Its producer click-through is pending** -- six steps in
[tasks/t-409-brief.md](tasks/t-409-brief.md), including a title with a `/` or `:` exporting to a legal
filename, and an untitled track still exporting by its id. When it passes, the phase moves to **T-406**
(provenance inspector, the last task -- it will surface the new `title` field), after which Phase 4
closes.

Gate green: create-core 175, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 114, frontend 426.
Tree clean.

### 2026-09-02 -- T-409 click-through passed; only T-406 remains in Phase 4

The producer reported **T-409 passed all six steps**: a document titled in Lyrics Studio carried its
title to the generated track and to the Library; the Audio Studio Title prefilled from it and was
editable; a title with a `/` and a `:` exported to a **legal** filename (sanitised before the dialog);
an **untitled** track still showed and exported by its id; and **retitling the source document left an
existing track's title unchanged** -- the snapshot-not-a-link property, confirmed live. **T-409 is
complete.**

**Where Phase 4 stands:** the milestone check was met back at T-405, and everything owner-decision-4
and -5 added (T-408 delete-for-everything, T-409 the title) is now done. **Only T-406 (the provenance
inspector) remains, and it is the last task in the phase.** It has **no brief yet** -- write it first
(one brief at a time). Scope, from tasks/phase-4.md: a read-only "how was this made" view over a
track's sidecar -- the `GenerationSpec` (profile, inputs, LoRA stack, lyric ref, and now the
**title** T-409 just added), the resolved slots, the Comfy server info and `prompt_id` -- and a
"re-use these settings" affordance that seeds a new generation from a past track's spec. Verify the
sidecar surface (`create_core::provenance::Track`/`Provenance`) against the code before briefing, as
always. When T-406 lands and passes, **Phase 4 closes.** Two noted-not-scheduled items still stand:
the Library player below-the-fold layout (docs/CSS-TODO.md) and persisting the selected lyric document
across restarts.

Gate green: create-core 175, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 114, frontend 426.
Tree clean.

### 2026-09-02 -- T-406 briefed and split; lane a (the inspector) landed

Wrote [tasks/t-406-brief.md](tasks/t-406-brief.md) and landed lane a architect-direct. Verifying the
surface first settled the shape: **T-406 is entirely frontend.** `listTracks()` already returns the
full sidecar (`provenance.spec` with every input, the LoRA stack, the lyric ref, the title;
`resolved_slots`; `comfy`; `template`), and the library store was **discarding** all of it in
`trackRows`, keeping only the flattened display `TrackRow`. No Rust, no bridge change.

**Lane a -- the read-only inspector.** The store now keeps `byId: Record<string, Track>` (the raw
tracks, built in `load` beside `tracks`), a pure `provenanceView(track)` builds the display as omit-
when-empty sections (Inputs / Lyrics / Resolved slots / Server), and a **Details** disclosure on each
`TrackCard` renders them (local open/closed state -- a read-only toggle needs no cross-row exclusivity,
unlike the store-held delete/rename confirms). `formatValue` stringifies a tagged `InputValue` by its
`.value`, **never `String(v)`**, which would print `[object Object]` for the `{type,value}` wrapper --
the one real trap in the display, and the thing a test pins. Long slot addresses and LoRA paths wrap
inside an `overflow-x:auto` body, so the page never scrolls sideways (the T-407 rule). Four tests:
`byId` carries the raw track through `load`; `provenanceView` renders a seed as its number, builds
every section from a full sidecar, and returns `[]` for a bare older sidecar (no inputs, ref, slots or
comfy). frontend 426 -> 430.

**Lane b remains: "re-use these settings"** -- the inverse of `specFor`. `controlValues` reverses
`specInputs`, `stackFromLoras` reverses `specLoras`, `paramPanel.hydrate` / `loraPanel.hydrate` load a
past spec into the panels, a `reuse(spec)` orchestrator on the generatePanel store carries the title
override and navigates to the Audio Studio, and a "Re-use these settings" button lives in the Details
panel. **The one behavioural trap:** re-use lands with `seedPinned: true` (the opposite of a fresh
Generate, which re-rolls, T-316), so the reproduced track uses the sidecar's exact seed -- the test
asserts the loaded seed is verbatim and pinned. When lane b's click-through passes, **Phase 4 closes.**

Gate green: create-core 175, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 114, frontend 430.
Tree clean.

### 2026-09-02 -- T-406 lane b: "re-use these settings"; T-406 code-complete

Landed lane b architect-direct, frontend-only -- the inverse of `specFor`. Two pure reversers in
`state/generate.ts`: `controlValues` unwraps a spec's tagged `InputValue`s back to panel values (a bool
input is skipped -- the panel has no boolean control, `specInputs` emits none), and `stackFromLoras`
turns `LoraRef`s back into `StackRow`s (label derived from the file stem). Two `hydrate` actions load a
past spec into the panels: `paramPanel.hydrate` merges the spec's values over the profile's defaults
and -- **the one behavioural trap** -- sets `seedPinned: true`, so the next Generate reproduces the
track rather than re-rolling the seed (T-316's opposite); `loraPanel.hydrate` loads the catalog and
sets the stack (a re-used LoRA the catalog no longer offers stays, flagged by `missingFrom`). Both
overwrite even when the same profile is already selected, unlike `load`. A `reuse(spec)` orchestrator
on the generatePanel store calls both, sets the Audio Studio title override from `spec.title`
(T-409), and navigates to the Audio Studio; a **Re-use these settings** button in the inspector's
Details wires it.

Five tests: `controlValues`/`stackFromLoras` invert `specInputs`/`specLoras`; `reuse` loads the spec
with the seed **verbatim and pinned**, the stack, the title, and navigates; a `submit` right after
`reuse` sends the reused seed (not a fresh one); and a `reuse` of a spec whose profile was removed
surfaces the panel's "no profile answers to …" error, not a blank form. The seed-pin trap was
mutation-checked by hand (file-copy backup): flipping `hydrate` to `seedPinned: false` is killed by
both the pin assertion and the submit-after-reuse verbatim-seed test. `tsc -b` caught the bool-value
type gap in `controlValues`, now handled. frontend 430 -> 435.

**T-406 is code-complete across both lanes.** End to end: open a track's Details to read its full
recipe, click Re-use these settings, and the Audio Studio opens with the profile, inputs, LoRA stack,
title and **exact seed** loaded -- Generate reproduces the track. **Its producer click-through is
pending** (five steps in [tasks/t-406-brief.md](tasks/t-406-brief.md), the key one being that the
re-used seed is the sidecar's, not a fresh roll). **When it passes, T-406 is done and Phase 4 closes**
-- every milestone line and both owner-decision additions (delete-for-everything, the carried title,
the inspector) complete. The two noted-not-scheduled items would remain for a later phase: the Library
player below-the-fold layout (docs/CSS-TODO.md) and persisting the selected lyric document across
restarts.

Gate green: create-core 175, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 114, frontend 435.
Tree clean.

### 2026-09-02 (phase close) -- T-406 click-through passed; Phase 4 is COMPLETE

The producer reported **T-406 passed all steps**: a track's Details showed its full recipe (inputs,
resolved slots, lyric ref, ComfyUI version/url), a titled track read cleanly (slots as `address: value`,
not `[object Object]`), **Re-use these settings** opened the Audio Studio with the profile, inputs,
LoRA stack, title and **the same seed** loaded, a Generate from there reproduced the track (seed not
re-rolled), and re-using a removed profile showed the panel's error rather than a blank form. **T-406
is complete, and with it Phase 4 (Library & Player) closes.**

**What Phase 4 delivered** (all click-through-passed): projects became first-class (T-401); playback
with an AnalyserNode visualizer (T-402); album lists (T-403); Send-to link-outs (T-404); track actions
-- delete-to-trash, rename, export, reveal (T-405); shared scrollbar styling (T-407, debt pulled
forward); **delete for every kind of created content** -- lyric versions, documents, albums, projects
(T-408, four parts); **the song title carried** from Lyrics Studio through the spec to the track, the
Library and the sanitised export filename (T-409, three lanes); and **the provenance inspector +
"re-use these settings"** (T-406, two lanes). The milestone check was met at T-405; T-406/T-408/T-409
were the owner-decision additions that finished the phase.

**Phase 4 is not git-tagged.** Phases 0-2 carry `phaseN-done` tags, but Phase 3 was closed
2026-08-30 with a docs-only close and no tag -- the recent precedent -- so this close matches it.
Tagging `phase4-done` (and, if wanted, a retroactive `phase3-done`) is a one-command step left to the
owner; say the word.

**Starting the next session: open Phase 5** (cover art, polish, packaging -- T-501...). There is **no
`tasks/phase-5.md` yet** and **no phase-start check has been done.** Per the session ritual, the first
work is the phase-start check (verify the image/cover-art surface the way each phase has re-verified
its third-party surfaces -- comfy-mcp for image generation here -- before writing any T-brief), then
open `tasks/phase-5.md` from the ROADMAP scope: a cover-art view over the image profile, a first-run
polish pass, an empty/degraded-states audit, installer builds (Windows NSIS/MSIX first, then macOS dmg
+ Linux AppImage via CI), THIRD-PARTY-LICENSES generation, and public-repo readiness (CONTRIBUTING,
issue templates). Milestone: an installable build on a machine that never had the dev toolchain. Two
noted-not-scheduled Phase 4 items carry forward as backlog: the Library player below-the-fold layout
(docs/CSS-TODO.md) and persisting the selected lyric document across restarts.

Gate green at phase close: create-core 175, library 109, mcp-bridge 96, llm-bridge 35, src-tauri 114,
frontend 435. Tree clean.

### 2026-09-02 (later) -- Phase 5 opened; model catalog scoped from a live surface re-verification

The owner opened Phase 5 by flagging four things before any build. Grounded each against the code
rather than memory, ran the phase-start check live, and wrote the design -- **docs first, build
order deferred** (owner's chosen sequence).

**The four flags, verified:**
1. **Lyrics doc-picker floats without a card** -- `DocumentPicker` is a bare `<div class="doc-picker">`
   ([app/src/views/LyricsStudio.tsx:300](app/src/views/LyricsStudio.tsx)) with only `margin-bottom`;
   every sibling block is a `panel`. At full width its actions push to the far side. -> **T-501**.
2. **The model catalog was dropped from the plan** -- see the decisions-log entry above. It was the
   point of the Setup page beyond LLM selection, survived as a mis-stated half-line in ARCHITECTURE
   §10, and was never built. -> designed in **ARCHITECTURE §10a**, tasks **T-504/T-505**.
3. **The Library player sits off-screen** -- `<Player/>` is the last in-flow element
   ([app/src/views/Library.tsx:122](app/src/views/Library.tsx)); `.player` is not sticky/fixed.
   Already noted as backlog at the Phase 4 close (CSS-TODO). -> **T-502**.
4. **The visualizer blurs in full screen** -- canvas backing store hard-coded `640x120`
   ([app/src/components/Visualizer.tsx:91](app/src/components/Visualizer.tsx)) while CSS stretches it
   to `width:100%`; the bitmap upscales. -> **T-503** (DPR-sized backing store + a visual-quality pass).

**Phase-start check (live), recorded in [docs/MCP-SURFACE.md §32](docs/MCP-SURFACE.md):** ComfyUI up
(RTX 5060 Ti, comfy-cli 1.16.0, core v0.34.2 current). The headline finding: **comfy-mcp has no
model-hub search.** The browsable catalog surface is the built-in **template gallery**
(`search_templates`) -- each row a *workflow + model* bundle -- and it is the same gallery Phases 1-3
used for audio, so **one surface serves both audio and image** (a `flux` query returned 13 local
image templates). `search_models` is local-readiness only; `download_model` needs a known URL;
`list_partner_models` is a paid cloud tier.

**Design written:** ARCHITECTURE §10 corrected + **§10a** (the catalog rides the gallery, filtered
`api:false`, split by `output_type`, adopting via the T-313 import-to-profile path; local-only for
v1). ROADMAP Phase 5 line expanded, paid cloud tier moved to Future. **tasks/phase-5.md opened** with
the phase-start record, owner decisions, a "what already exists" audit, and a scoped task map
(T-501…T-510) -- **no Aider briefs yet** (one at a time). No code this session; docs-only, so the
gate and counts are unchanged from the Phase 4 close. Next: owner sets build order, then the first
brief.

### 2026-09-02 (later still) -- build order: polish first; T-501/T-502/T-503 landed architect-direct

Owner set build order to **polish first**. All three Phase-4 carryover items landed in one green tree
(architect-direct -- CSS + small view edits, no Aider), awaiting a single producer click-through:

- **T-501** -- lyrics doc-picker is now a `panel` card capped at `max-width: 720px`. Root cause of
  "sticks out to the side": it was a bare `<div>` with no width cap while its sibling cards
  (`lyrics-form`/`lyrics-output`) cap at 720px, so at full width it alone ran edge-to-edge.
- **T-502** -- `.player` is `position: sticky; bottom: 0; z-index: 5` with a lift shadow. The
  transport stays docked at the foot of the scroll pane while a track plays; it pins only when a
  track is loaded (Player returns null otherwise), so nothing is pinned when idle.
- **T-503** -- the visualizer canvas backing store is sized to client-size × `devicePixelRatio` via a
  `ResizeObserver`, ending the full-screen blur (was a fixed `640x120` bitmap upscaled to
  `width:100%`). Draw upgraded to gradient bars + a centered oscilloscope line; audio-graph wiring
  untouched.

Gate green (Rust + app; frontend **435** tests unchanged -- no new tests, a canvas draw and CSS are
click-through items per WORKFLOW §5, and T-501/502 add no logic). **Awaiting producer click-through**
on the Library player/visualizer and the Lyrics doc-picker; then the catalog (T-504) is next.

### 2026-09-02 (later still) -- polish click-through passed; T-504 scoped from a second live check and briefed

Producer click-through **passed** -- T-501/502/503 complete. Moved to the catalog and did the live
scoping the "verify before briefing" rule demands, which **found a second constraint** and reshaped
the feature (recorded [MCP-SURFACE §33](docs/MCP-SURFACE.md)): a not-installed gallery template's
`local_check` names the **missing file** (`flux1-schnell-fp8.safetensors`) but comfy-mcp gives **no
download URL** -- `template.models` is just family labels, notes carry only usage prose, and
`download_model` is URL-only. So auto-installing an arbitrary gallery model is impossible; the honest
design is **curated-first + gallery browse** (owner picked it): one-click install only for an
app-curated set with hand-verified URLs (the shipped-profile pattern, reusing `install.rs`), and the
wider gallery is a **readiness browser** (browse by kind via `search_templates` `type`+`exclude_api`
-- 163 image / 19 audio rows live; adopt an installed row via the T-313 path; show missing files for
the rest). ARCHITECTURE §10a rewritten to this; the earlier "install is `download_model` on the
template's manifest URLs" line was wrong and is gone.

**T-504 briefed** ([tasks/t-504-brief.md](tasks/t-504-brief.md)) as the backend seam only:
`browse_templates` (a `search_templates` variant sending `type`+`exclude_api:true`+`offset`) and two
thin Tauri commands (`catalog_browse`, `catalog_readiness` returning the raw `LocalCheck`). The
Ready/Not-ready/Unknown **verdict derives in the T-505 store (TS)** -- `create-core` has no mcp-bridge
dep, and the repo derives display state in stores. Three files, mock-tested + one `#[ignore]` live
test. Verified while briefing: the template types are re-exported at the mcp-bridge crate root (not
`mcp_bridge::templates::`), `search_templates`/`get_template` have **no callers yet** (only
`fetch_template`, in generate.rs), and the models step must **stay** off `local_check` (an acceptance
grep guards it). Curated install + adopt + the UI are **T-505**. Docs-only commit; gate unaffected.

### 2026-09-02 (later still) -- T-504 landed: the catalog gallery browse + readiness seam

Ran Aider on the T-504 brief; the working tree was **the brief's three files and nothing else**.
Review: `browse_templates` sends `type`+`exclude_api:true`+`offset` (query omitted when `None`); the
two commands mirror the models-step structure (`ensure_connected`/`EnsureError`, never `Err` for a
service state -- `catalog_readiness` returns `LocalCheck::Unknown`, not an error, when no comparison
was made); `create-core` untouched (verdict derives in the T-505 store); the models step still reads
`local_check` only in its doc comment (the MiniMax guard holds). One rustfmt line-wrap in the live
test was the only gate miss -- `cargo fmt` fixed it. Gate green; **mcp-bridge 96->98, app 114->117**,
frontend 435 unchanged. Backend seam only -- **no click-through** until T-505 puts a UI on it. Next:
**T-505** brief (catalog list + store verdict, curated one-click install reusing `install.rs`, adopt
via the T-313 path).

### 2026-09-02 (later still) -- T-505 split into four lanes; T-505a (the store) briefed

T-505 is UI-heavy and splits the way the repo splits stateful surfaces (store then view, as T-403 /
T-309 / T-310 did): **a** the browse/readiness store, **b** the `<ModelCatalog>` component + Setup
wiring (Music-models audio, a new Cover-art step image), **c** curated one-click install reusing the
existing `models_install`/`models_progress` path, **d** adopt an installed gallery row into a profile
via the T-313 import path. **T-505a briefed** ([tasks/t-505a-brief.md](tasks/t-505a-brief.md)):
`bridge/catalog.ts` (the TS mirrors of `CatalogKind`/`TemplateInfo`/`CatalogPage`/`LocalCheck` + the
two invoke wrappers) and `state/catalog.ts` (a pure `verdictFor(LocalCheck)` -> Ready/Not-ready/
Unknown, `rowViewFor`, and the store: open/search/reload/lazy `checkReadiness`), fully unit-tested
against a mocked bridge -- no component. The verdict derives in TS because `create-core` has no
mcp-bridge dep (T-504); `not_ready` carries `local_check.errors` **verbatim** (never parsed for a
URL, §33); `unknown` is "can't tell", never "not installed" (the models-step rule). Verified while
briefing: no existing TS mirror of these types, `isTauri` is in `bridge/comfy.ts`, and the
store-test mock pattern is `state/projects.test.ts`'s. Docs/brief only; gate unaffected.

### 2026-09-02 (later still) -- T-505a landed: the catalog browse/readiness store

Ran Aider on the T-505a brief; the tree was **the brief's three new files and nothing else**, matched
closely. Review: `bridge/catalog.ts` mirrors the T-504 types + two invoke wrappers; `verdictFor` maps
`runnable:true`->ready, `runnable:false`->not_ready carrying `errors` **verbatim** (summary fallback
when empty, non-string errors coerced), `{state:'unknown'}`->unknown; `rowViewFor` never labels an
uncheckable row "Not installed"; the store guards on `isTauri`, sends `undefined` for an empty query,
resets readiness when rows change, dedupes `checkReadiness`, and maps a failed readiness poll to
`unknown` not not-installed. 13 tests (5 verdict / 2 row-view / 6 store). Gate green (frontend-only;
gate:rust unaffected), **frontend 435->448**. No click-through -- still no UI. Next: **T-505b** (the
`<ModelCatalog>` component + Setup wiring), where the catalog first becomes visible and clickable.

### 2026-09-02 (later still) -- T-505b briefed: the catalog component + Setup wiring

Briefed ([tasks/t-505b-brief.md](tasks/t-505b-brief.md)). One design call the store shape forced:
T-505a's store is a **singleton** (one kind's page), but the owner wants **both audio and image on
the Setup page**. Rather than refactor the just-landed store or run two instances (rules-of-hooks
awkward), the catalog is **one "Model catalog" step with an Audio | Image toggle** -- one kind shown
at a time, singleton stays correct, requirement met. The step renders the store's rows with a
debounced search and per-row readiness pills resolved **lazily via an IntersectionObserver** (the
image gallery is ~163 rows; checking all on load would be 163 `get_template` calls -- so a row checks
itself when it first scrolls into view, store dedupes). No install/adopt buttons yet (c/d). Three
files: new `components/ModelCatalog.tsx`, `views/Setup.tsx` (one line after `ModelsStep`, which stays
as the curated set), `theme.css` (verified the referenced tokens exist). **First catalog lane with a
producer click-through.** Consequence to record when it lands: ARCHITECTURE §10 currently names a
separate step-4 Cover-art model picker; the toggle catalog supersedes it, so §10/§10a get a wording
pass at T-505b close. Docs/brief only; gate unaffected.

### 2026-09-02 (later still) -- T-505b landed: the catalog is on screen (awaiting click-through)

Ran Aider on T-505b; the tree was **the brief's three files and nothing else**, matched faithfully.
Review: `<ModelCatalog>` renders the singleton store with an Audio | Image toggle (one kind at a
time), a debounced search, and per-row readiness pills resolved lazily via an IntersectionObserver
(disconnect-after-first, store dedupes); rows show the missing files verbatim; no install/adopt
buttons (c/d). Wiring is one import + `<ModelCatalog />` after `<ModelsStep />` (which stays as the
curated set). CSS reuses existing tokens; `status-pill-neutral` has no dedicated rule and falls back
to the base muted pill -- the same thing the models step already does, so consistent, not a gap. Gate
green (view component, not unit-tested per WORKFLOW §5; **frontend 448 unchanged**, 86 modules).
**ARCHITECTURE §10/§10a updated in the same commit** to the toggle-step layout (the separate step-4
Cover-art picker is gone; image models come via the catalog's Image tab, and the CoverArt view
generates -- T-506). **Awaiting the producer click-through** (toggle, 163-image gallery, search,
readiness pills, stopped-ComfyUI reads "Can't check"). Next after it passes: **T-505c** (curated
one-click install on a catalog row, reusing `install.rs`).

### 2026-09-02 (later still) -- T-505b click-through passed; a Models-step fix-up

**T-505b click-through passed** -- the catalog toggle, the 163-row image gallery, search, and the
readiness pills all worked, and a stopped ComfyUI read "Can't check" (the catalog's own stopped-state
handling is correct). The click-through surfaced one defect, **pre-existing and outside the catalog**:
the **Models step** (not the catalog) rendered the raw `server_not_running` tool diagnostic -- ~300
characters of `urlopen`/`WinError` prose ending in "check `--where` and network connectivity" -- when
ComfyUI is stopped. Same ugliness class T-315 fixed for the job path. Fixed same-session
(architect-direct): a new `models::inventory_detail` helper returns `None` for `server_not_running`,
so the frontend falls back to its own clean "Start ComfyUI above." line; any *other* (genuinely
unexpected) error keeps its detail, where the diagnostic is the only clue. One test; **app 117->118**,
gate green. The catalog itself was untouched. Next: **T-505c** (curated one-click install on a catalog
row).

### 2026-09-02 (later still) -- T-505c briefed: curated one-click install on a catalog row

Briefed [T-505c](tasks/t-505c-brief.md). The design fell out of two live checks + a repo read. **The
join:** a shipped profile already carries `comfy.template` (the gallery template it rides), and those
strings are the **exact** `name` the catalog's browse returns -- verified live against the running
gallery: `audio_ace_step1_5_xl_turbo` and `audio_minimax_music_3` come back as those literal names.
So a catalog row is "curated" iff a loaded profile's `template` equals its `name`. **The reuse:** the
Models step's `ModelRow` already does the whole install UX from the singleton `useModelsStore`
(`install`/`installView`/`rowFor`), so a curated catalog row reuses it verbatim -- an install from the
catalog *is* the Models step's install, one transfer, both surfaces reflecting it. No new Tauri
command, no new install code. **The one correctness rule carried forward:** a curated row's readiness
is the profile's, never `local_check` -- MiniMax reads Installed despite its template's fp16/int8
`runnable:false` (the MiniMax lesson). The only backend change is one field, `ProfileStatus.template`
(Rust + TS mirror), the join key; the join itself is a pure, tested TS helper `curatedIndex(view)`.
Bare rows keep T-505b's `local_check` path untouched. Seven files, has a click-through. Docs/brief
only; gate unaffected.

### 2026-09-02 (later still) -- T-505c landed (awaiting click-through); a rules-of-hooks fix

Ran Aider on T-505c; the five non-component files matched the brief exactly -- the `template` field
(Rust + TS mirror), the pure `curatedIndex` join, the `refresh` busy-guard, and both test files
(three `curatedIndex` cases + the dedupe-race and busy-guard store tests). **Review caught a
rules-of-hooks violation the gate could not** -- and it was **my error in the brief**: I specified a
`CatalogRow` that early-returns `<CuratedRow>` *before* calling the bare-row hooks
(`useCatalogStore`/`useRef`/`useEffect`). The catalog fires two independent async loads (the gallery
browse and the models view); whichever order they resolve in, a row that starts bare and turns
curated when the view lands would flip the same instance from three hooks to zero -- React throws
*"Rendered fewer hooks than expected"*. Race-dependent, so `tsc`/oxlint/vitest all pass and it
detonates only in the click-through. Fixed by branching in the parent `.map` between two sibling
components (`BareRow` / `CuratedRow`), each of which always runs its own hooks; a row turning curated
is now a clean remount (same key, different type), never a hook-order change. Adding a **required**
`ProfileStatus.template` field also broke an untouched fixture (`state/profiles.test.ts`) -- an
eighth file, necessary fallout, one `template: null` line. **src-tauri 118->119, frontend 448->453**;
`npm run gate` green, tree clean. The curated readiness-from-profile rule (the MiniMax lesson) and the
shared-install reuse are the click-through's watch-items. Next: producer click-through, then **T-505d**
(adopt an installed bare gallery row into a profile).

### 2026-09-02 (later still) -- T-505c click-through passed (observable parts); T-505d-a briefed

**T-505c click-through: passed for everything observable, one instruction retracted.** Both curated
rows (ACE turbo + MiniMax) read **Installed** and matched the Models step, and -- the lane's key
correctness proof -- **MiniMax read Installed, not the `local_check` `runnable:false` trap**. The
Install button could not be *seen* fire, and that was **my error, not the code's**: my click-through
step said "click Install on the ACE-Step row", but ACE turbo is fully installed on this machine (all
four files verified present against the live inventory: `acestep_v1.5_xl_turbo_bf16`, `qwen_0.6b_ace15`,
`qwen_4b_ace15`, `ace_1.5_vae`), so no curated row is `missing` and the button correctly hides -- as
it does on the Models step too. The install path is the same verbatim gate as the (proven) Models-step
button; it will be seen live at T-506, whose first image profile won't be pre-installed. No code change.

**T-505d-a briefed** ([t-505d-a-brief.md](tasks/t-505d-a-brief.md)) -- the adopt backend seam, split
out first per the T-504→T-505 cadence. Adopt reuses the **whole** T-313 import path: the only new
backend is `catalog_adopt_begin(name)`, which fetches a gallery template to a temp file and hands it to
`import_into` unchanged. Two facts verified live 2026-09-03, not recalled: **(1)** `fetch_template`
writes **frontend format** (`nodes[]`+`links`), so `import_into`'s format gate accepts it -- fetched
`audio_ace_step_1_5_split` and inspected the file; **(2)** an un-installed row is refused at
`validate_workflow` naming the missing file (same live fetch reported `runnable:false` on
`acestep_v1.5_turbo.safetensors`, which this install lacks), so adopt never emits a broken profile --
the UI's ready-only gate is a convenience, not the safety. Also confirmed the machine has **no ready
bare row** to adopt (the bare ACE variants want checkpoints it doesn't have), so **T-505d-b's
click-through waits on an installed-but-unshipped model** -- which T-506 needs regardless. A factored
`adopt_from_fetched` helper carries temp-cleanup so it's testable, since `fetch_template` writes via
comfy-cli and can't be mocked into producing a file. Three files, no click-through (no UI). Docs/brief
only; gate unaffected.

### 2026-09-02 (later still) -- T-505d-a landed: the adopt backend seam

Ran Aider on T-505d-a; the diff matched the brief -- `catalog_adopt_begin(name)` (ensure-connected →
`fetch_template` to a temp → the factored `adopt_from_fetched` → `import_into`, temp removed on every
path), the bridge mirror, the registration, two mock tests (import + cleanup, refusal + cleanup) and
an `#[ignore]` live test. Review found **no defects** -- the reuse held, `import.rs` is untouched, and
the deref from the `Arc<LocalComfy>` `ensure_connected` returns to `import_into`'s `&LocalComfy`
compiled clean. Two gate nits, both from **my brief's own test code**: a rustfmt line-wrap and a
clippy `len() >= 1` → `!is_empty()`; fixed. Aider also made one unrequested cosmetic doc edit (a module
comment's `state/queue.ts` → `state/library.ts` example reference) -- harmless, left in. src-tauri
119→121; gate green, tree clean. Next: **T-505d-b** (the "Bring in" button + adopt mapping UI),
whose click-through waits on an installed-but-unshipped model.

### 2026-09-03 -- Klein 9B installed; emit found audio-only; owner picks "generalize emit"

The producer installed **Flux.2 Klein 9B** and corrected a process habit worth keeping ([[latent-install-dont-defer]]):
this is a dev PC they add/remove models on freely, comfy-mcp is wired for Claude, and a task that only
needs a download should **not** be deferred -- say so and install (with a permission line), don't park
it. Verified live: `image_flux2_text_to_image_9b` (Klein **9B**) is `runnable: true`; the 4B variant is
not installed and not needed. That one model unblocks the whole remaining image path (T-505d-c adopt +
T-506 cover art); nothing else is needed.

**Scoping the adopt UI surfaced a blocker:** `emit::build_profile` is **audio-only** -- it refuses any
graph with no *audio* save node (`EmitError::NoSaveNode`) and hardcodes `kind: Music`. Klein is a
`SaveImage` graph, so T-505d-a's adopt *begin* works (it stops before emit) but **Save would fail**.
So "adopt an image model" is not a pure-frontend lane. **Owner decision 2026-09-03: generalize emit**
(keep the single bring-your-own mechanism), not hand-author a curated image profile. Briefed
**T-505d-b** ([t-505d-b-brief.md](tasks/t-505d-b-brief.md)): a single-file `create-core` change teaching
`build_profile` to detect the output kind (audio vs image save node), accept image graphs, and emit
`kind: image` with an image `OutputSpec`. `graph.rs` is untouched -- its audio lossless-swap
(`ensure_lossless_output`) runs only in `generate_audio` and never sees an image profile (T-506 owns
image output). Verified Klein's `SaveImage` sits at the **top level** (its prompt/seed/steps live in a
subgraph, MiniMax-shaped -- a T-505d-c role-suggestion concern, not this lane's). Adopt lanes renumbered:
a (seam, landed), **b (emit, briefed)**, c (adopt UI, has the click-through, now verifiable against
Klein). Docs/brief only; gate unaffected.

### 2026-09-03 (later) -- T-505d-b landed: emit generalized for images

Ran Aider on T-505d-b; the diff matched the brief exactly and touched only `emit.rs` as scoped.
`graph_has_save_node` factors the top-level/subgraph node scan that `has_audio_save_node` and the new
`detect_output_kind` both use; `detect_output_kind` returns `Music` when an audio save node is present
(even alongside an image one -- audio wins on the rare graph with both, not worth a knob), `Image` when
only an image save node (`SaveImage`/`SaveImageWebP`) is present, `None` otherwise. `build_profile`
now emits `kind: image` with `output.save_node: "SaveImage"`, `prefer_lossless: false` for an image
graph, and unchanged `Music`/`SaveAudioAdvanced`/lossless for audio; `EmitError::NoSaveNode`'s message
now names both Save Image and Save Audio. Tests: the no-save-node test renamed and now asserts both
substrings, a new `test_an_image_graph_emits_an_image_profile` (Klein-shaped minimal graph, confirms
`kind`, `output`, `template: None`/`workflow: Some`), and a `kind: Music` guard added to the existing
no-both-sources test. `graph.rs`, `import.rs`, the bridge, and the frontend are all untouched, as
required -- the audio lossless-swap still never sees an image profile. Review found no defects; nothing
to fix. create-core emit tests 8→10; full gate (`gate:rust` + `gate:app`) green, tree otherwise clean.

Next: the adopt UI, click-through-ready against the installed Klein 9B row -- but first its open
subgraph question had to be answered, which is the entry below.

### 2026-09-03 (later still) -- the subgraph risk cleared, a silent mis-mapping found; briefed T-505d-c

Verified the flagged T-505d-c risk live rather than briefing around it. **Subgraph slots do reach
`suggest_roles`** -- `list_workflow_slots` on Klein 9B returns 20 slots, its controls addressed
`75/NN.name` -- so that risk is closed. Checking *what* they map to found a worse defect, and the
reason to look was that image graphs have a shape no audio graph has:

**Klein exposes two `CLIPTextEncode` nodes whose inputs are both named `text`, both `STRING`.**
`75/74.text` feeds `CFGGuider.positive` (link 140), `75/67.text` feeds `.negative` (link 141).
Name-and-type matching cannot separate them, so **both** match `Role::Tags`'s name table, **both**
rank `Strong`, and `initialSelection` pre-ticks every `Strong` candidate -- the adopted profile would
write the user's prompt into the negative conditioning as well, silently, with nothing on screen
saying so. Meanwhile `Role::Negative` (name table `negative`/`negative_prompt`) matches **nothing**,
so the negative prompt is unmappable. Also confirmed `75/74.text` is boundary-fed (link origin `-10`,
the host's `widgets_values[0]`), i.e. `LinkSource::Boundary` and **not inert** -- a real write target
that must be reclassified, never dropped. This is the standard SD/SDXL/Flux shape, not a Klein quirk.

Briefed **T-505d-c** ([t-505d-c-brief.md](tasks/t-505d-c-brief.md)): add `audit::output_targets` (the
mirror of `link_origin` -- forward one hop to the input names a node drives) and let conditioning
polarity outrank the name table for the two prompt roles. Deliberately **one hop and exact names**:
a deeper walk would follow ACE-Step's encoder through `ConditioningZeroOut` and call it negative too.
Checked both audio fixtures -- ACE-Step and MiniMax each drive their negative side from
`ConditioningZeroOut`, which exposes **no `STRING` slot** -- so the rule is provably inert for audio,
and the brief makes those two regressions load-bearing tests. Froze the fixtures myself ahead of the
lane (captured live data is architect work, not executor work): `testdata/workflows/flux2_klein_9b.json`
+ `testdata/mcp/list_workflow_slots.flux2-klein-9b.json`, with a README section recording provenance
and why the file is worth keeping. Adopt lanes renumbered again: a (seam, landed), b (emit, landed),
**c (polarity, briefed)**, d (adopt UI, has the click-through). Docs/fixtures only; gate unaffected.

### 2026-09-03 (last) -- T-505d-c landed: the prompt reaches the right encoder

Ran Aider on T-505d-c; the diff matched the brief and touched only the two files scoped.
`audit::output_targets` walks one hop forward to the input names a node drives, handling both link
shapes (top-level positional arrays, interior objects) through a `target_input_name` helper, and the
subgraph hop is now a shared `resolve_subgraph` that `resolve_in_subgraph` also uses -- a factoring
the brief asked for and Aider did without changing the original's behaviour. `roles.rs` computes
polarity once per slot before the role loop and lets it outrank the name table for `Tags` and
`Negative` only.

Review found **one latent defect and one bit of churn**, both fixed before commit. The defect:
`output_targets` compared `origin_id` as an `Option<i64>` built with `parse().ok()`, so a
non-numeric instance id would have matched every link whose origin field was *missing* rather than
returning nothing -- the exact opposite of the "no opinion" the function documents. Not reachable
from comfy-cli's numeric ids, but it made the doc false; now parsed up front with an early return,
and the unresolvable-instance test covers `"abc"` and `"75/abc"`. The churn: Aider reworded an
untouched sentence of the module header ("dropped on conversion"), reverted; the new paragraph was
also rewritten to state the rule in both directions and to record *why* it matters (both encoders
score `Strong`, so the import screen pre-ticks both).

Klein now maps tags→`75/74.text`, negative→`75/67.text` (`Strong`, reason naming the negative
conditioning), and seed/steps/cfg to its subgraph controls; ACE-Step and MiniMax are unchanged with
`Negative` still absent, which is the guard that makes this safe. create-core 176→184; full gate
green, fmt and clippy clean.

All three backend prerequisites for adopting an image model are now landed. Briefed **T-505d-d**
([t-505d-d-brief.md](tasks/t-505d-d-brief.md)) -- the "Bring in" button + adopt mapping UI, the first
lane in this chain with a real click-through, against the installed Klein 9B row.

Reading the frontend before writing the brief settled three things that were not obvious:

- **`ImportWorkflow` is mounted in Audio Studio, `ModelCatalog` in Setup** -- two views over one
  singleton import store. Without a marker, a file import started in the studio would draw a mapping
  screen under an unrelated catalog row. So the store records `adopting`, the row that started the
  flow, and each surface renders the screen only for its own. The in-progress screen is lifted into a
  shared `RoleMapping` component rather than duplicated.
- **The name must be seeded from the gallery title, not `report.workflow_id`.**
  `catalog_adopt_begin` fetches to `latentcreate-adopt-<row>.json`, so `workflow_id` is the slug of
  *that*; and `emit_profile` derives the **profile id from the display name** (`free_profile_id(root,
  display_name)`), not from the workflow id. Seeding the id would have produced a model called and
  ided `latentcreate-adopt-image-flux2-text-to-image-9b`. That is the brief's headline test and a
  named click-through check.
- **Bare rows adopt, curated rows install.** A curated row already has a shipped profile and the
  T-505c one-click install; adopting one would emit a second, worse profile for a model the app
  already describes.

Also noted as expected-not-a-defect for the click-through: the role list is the same for every model,
so an image adopt shows "Lyrics" and "Duration (s)" with the "no input looks like this" note. That is
the deliberate T-313 design (a person must see what was *not* matched); a kind-aware role list is a
later question. Docs/brief only; gate unaffected.

### 2026-09-03 (last) -- T-505d-d landed: Bring in, pending the click-through

Ran Aider on T-505d-d; the diff matched the brief across all five files -- the `adopting` marker and
`adopt` action, the lifted `RoleMapping` component, both surfaces rendering it, and six store tests.
Review found five things, fixed before commit.

Two were gate failures, caught by running it rather than by reading: an unused import (`tsc`), and a
**vacuous test guard** -- vitest is not configured to clear mocks between tests, so call counts
accumulated down the file and `expect(catalogAdoptBegin).not.toHaveBeenCalled()` was reading the four
earlier tests' calls, not this one's. `vi.clearAllMocks()` in `beforeEach`, matching what
`catalog.test.ts` already does by hand.

Two were unrequested changes to existing behaviour, made while lifting code that was supposed to move
verbatim: the `failed` branch picked up the saved branch's button label, so a *failed* import offered
"Import another" for something that had not happened (restored to "Back"); and an em dash in an
existing **UI string** was ASCII-ed to `--`, where CONVENTIONS explicitly allows Unicode in UI strings
(it is code and comments that must be ASCII). The executor strips non-ASCII on every run, which is
correct for comments and wrong here -- worth watching whenever a lane moves user-facing prose.

The fifth was **a dead end my brief did not anticipate.** The mapping screen renders under the row
that owns it, but `open`/`search` replace `page` -- so switching the Audio|Image toggle, or searching
past the row, unmounts it and takes the screen with it. Because the store deliberately allows one
flow at a time, the user could then reach neither Cancel nor any new import, in the studio or the
catalog: a restart. The step now keeps the screen, with a line naming the row, whenever the row it
belongs to is not listed. My gap, not Aider's -- the brief specified row-level placement without
asking what happens when the row leaves.

frontend 453->459; full gate green.

### 2026-09-03 (end of session) -- T-505d-d click-through passed; adopt works end to end

The producer ran it. **Passed**, and I verified it independently against the emitted profile on disk
(`%APPDATA%/com.latentbeats.create/profiles/flux-2-klein-9b-text-to-image.json`) rather than taking
the screen's word for it. That one file confirms all three lanes at once:

- `kind: image`, `output: {save_node: "SaveImage", prefer_lossless: false}` -- **T-505d-b**.
- `tags -> 75/74.text` (the positive encoder) and `negative -> 75/67.text` (the negative one), plus
  seed/steps/cfg on their subgraph addresses -- **T-505d-c**, exactly as designed.
- `id: flux-2-klein-9b-text-to-image`, from the gallery title and not the adopt temp file -- the
  **T-505d-d** headline. `template: None`, `workflow:` the stored copy.

Two findings, one real and one not:

**Not a defect.** The Models step shows the new profile as "Cannot check" / "This profile does not
list the model files it needs", with the licence line "Not declared (imported workflow)". Both are
pre-existing and deliberate: the licence string is `emit.rs`'s (the app cannot know what someone's
own graph is licensed under), and the readiness is `ProfileReadiness::Undeclared` because `emit` sets
`models: []` for **every** imported profile and has since T-313 -- not a regression from this chain.
Checked every consumer of readiness (`generate.ts`, `generatePanel.ts`, `GenerateBar.tsx`,
`generate.rs`, `profiles.ts`): **nothing gates on it**, so the profile is selectable and generable and
T-506 is not blocked. Logged against **T-507** with the concrete fix (declare `comfy.models` from the
graph's loader COMBO slots, folders via `search_models`, leaving `source_url`/`size_bytes` `None`).

**A real visual defect, fixed.** The row's action button used the wizard's `.setup-actions` /
`.setup-button`: no top margin -- and `.catalog-row` is a plain block where every other child sets its
own -- plus step-sized padding, so it sat oversized and flush against the tag chips. Added
`.catalog-row-actions` with a compact button override. **The same bug was sitting in `CuratedRow`'s
Install button and had never been seen**, because T-505c's click-through found nothing missing so
that button never rendered; both rows now use the new class. I could not verify this one visually --
the app is Tauri-gated so the preview pane cannot run it, and a static CSS harness only rendered as a
stale snapshot under the pane's CSP -- so **the button's appearance still wants the producer's eye**,
even though the reasoning and the gate are sound.

Phase 5's adopt chain (T-505d a-d) is complete. Next: **T-506, cover art generation** over this
profile -- the largest single feature left, and expected to split.

### 2026-09-03 (later) -- T-506 opened: the image pipeline run end to end, outside the app

Session ritual first: PROJECT.md, ARCHITECTURE.md and the phase file all agree with `git log` since
the last entry -- no drift to fix, the T-505d chain is recorded exactly as it landed.

Then scoped T-506 (cover art) the way this project is supposed to: **not by reading our own code and
reasoning about it, but by running the thing**. The adopted Klein profile's stored workflow copy was
put through the same sequence `build_and_submit` performs -- `set_workflow_slot` -> `validate` ->
`run` -> `fetch_outputs` -- and then `GET /history/<prompt_id>` was read, because that is the only
surface that says what actually executed. Full write-up: **docs/MCP-SURFACE.md 35**. It produced a
real 768x768 cover in 22 s and changed the shape of the task three times over.

**The Rust generation half needs no change at all.** `ensure_lossless_output` is a clean no-op at
`prefer_lossless: false` (what T-505d-b emits for an image graph), the LoRA splice is skipped for a
profile with no `loras` block, `validate_workflow` passed, and the prompt, negative, seed and steps
writes **all reached the engine** -- confirming T-505d-c's mapping and 34.4's boundary-fed rule live
on an image graph rather than by analogy with MiniMax. `build_and_submit` is reusable verbatim.

**So the work is entirely on the far side of the output, and one part of it is silent.** `ingest.rs`
files an output only when its extension is in `AUDIO_EXTS` and returns `None` for anything else
**without an error** -- an image job run through the app as it stands completes, reports Done, and
saves nothing, anywhere. There is no artwork record, and `Project` has no art list. That is why the
first lanes are storage and ingest rather than generation, and why this is a task and not a detail.

**The size trap, found before it was written.** Klein exposes four size-shaped slots and **all four
are inert**: `75/62.width|height` (`Flux2Scheduler`) and `75/66.width|height` (`EmptyFlux2LatentImage`)
are link-fed from interior `PrimitiveInt`s, and the effective addresses are `75/68.value` /
`75/69.value`. Proved rather than argued, in one run: 1536 written to the obvious addresses and 768
to the primitives, and the PNG on disk is **768x768**. This is 18.1 again -- ACE-Step's seed, one
model over -- and `audit_slots` already classifies it correctly with no change, so the pipeline would
have refused a naive size profile rather than recording a size the engine ignored. The consequence is
a planning one: **image size stays the graph's own for v1** (1024 square on Klein, which is the right
shape for a cover anyway), and a size control is deferred **with its evidence** as a role-suggestion
problem of the T-505d-c kind, not a UI one. Owner's call whether it joins this phase.

T-506 is now five lanes (phase-5.md): **a** the artwork record + storage, **b** `generate_image` +
art ingest, **c** the art generation store, **d** the CoverArt view -- the lane with the
click-through -- and **e** attach-to-track/album plus `delete_art`. Two decisions taken while
splitting: `Provenance` is **reused verbatim** for artwork (it already records a generated *asset*,
none of which is audio), and a cover reference belongs in the **track sidecar**, not on the artwork,
per ARCHITECTURE 8's one-source-of-truth rule. A third is named for lane c: `paramPanel.ts` is a
module-level singleton, so a CoverArt view loading an image profile into it would reset the Audio
Studio's values on every view switch -- the T-505d-d singleton lesson, one store over.

**T-506a is briefed** ([tasks/t-506a-brief.md](tasks/t-506a-brief.md)) in the Aider lane -- it is
mechanical mirroring of `tracks.rs` across two crates, which is what the executor is for. Its
fixture is frozen ahead of the run the way Klein's was for T-505d-c: `testdata/images/klein-cover.png.head`
is the first 33 bytes of the cover this session generated, so the PNG header parser is tested
against a real file rather than a hand-built one.

### 2026-09-03 (last) -- T-506a landed: a generated image has somewhere to go

The artwork half of the library exists. `ArtId`, `Artwork` (reusing `Provenance` **verbatim** --
it records a generated *asset*, and nothing in it is audio-specific), `create-core::image` with a
hand-rolled PNG IHDR reader the way `audio.rs` reads a FLAC header, and `library::art` mirroring
`tracks.rs` function for function. `Project` gains `art` and `next_art_seq`, both serde-defaulted,
so every project on disk still loads. ARCHITECTURE 8 updated in the same commit.

Two things the executor did that the **brief had wrong**, and it was right both times:
`#[serde(transparent)]` on `ArtId` (the brief's reference code dropped it; `TrackId` has it, and
without it every stored id would have been an object) and `pub mod art;` **after** `albums` rather
than the "before `albums`" the brief asked for, which is where alphabetical order actually puts it.

Three defects fixed in review, the first two of which mean **the gate was not run before the diff
came back**:

- **`pub use albums::AlbumSet;`** -- an unrequested re-export of a type that does not exist.
  `albums.rs` has only functions. A compile error.
- **Two test-only imports at module scope.** `art.rs` copied `tracks.rs`'s import line, but
  `tracks.rs` needs `load_project`/`save_project` for `delete_track`, which this lane does not
  have; only its tests use them. `-D warnings` refuses that, correctly.
- **A vacuous test.** `test_artwork_sidecar_roundtrips` built a fully populated `Artwork`,
  serialised it, read it straight back and compared -- which cannot fail unless a derive is
  removed, and duplicated the round-trip `library` already had. Rewritten to assert the invariant
  the three `#[serde(default)]`s exist for: the keys are stripped from the JSON and the sidecar
  must still load with `None` for each and its provenance intact. This is WORKFLOW 4.2's question
  applied literally -- would it fail if the thing it guards were broken?

**Eight mutations, eight killed**, against the guards a wrong one would be found by a user rather
than the suite: the zero-dimension check, the PNG magic and IHDR markers, the id length bound, the
missing-sidecar warning, the id counter's advance, the `..` escape check, and -- the one worth
naming -- `#[serde(default = "default_art_seq")]` weakened to `#[serde(default)]`, which would
default the counter to 0 and mint `ar-0000`.

create-core 184 -> **191**, library 109 -> **124**; gate green. Next: **T-506b**, `generate_image`
plus the art ingest, which is where the silence found in 35.4 gets closed.

### 2026-09-03 (last) -- T-506b landed: the silent PNG drop is closed

An image generation now ends where an audio one does. `PendingTrack` became `PendingOutput`
carrying a `ModelKind`, and **the record decides which ingest runs, never the file extension**;
`ingest_outputs` returns a `Saved` per asset so the pump emits `track://saved` or `art://saved`;
the download directory is chosen by kind; and a pure `kind_error` refuses a profile queued by the
wrong command **before `ensure_connected`**, so a mismatch never starts a `comfy-mcp`.
`build_and_submit` was not touched -- the live scoping run had already shown it needs nothing for
an image profile. ARCHITECTURE 7 gained the shared-pipeline step in the same commit.

**The first defect was mine.** The brief's `queue_generation` reference signature took
`&ComfyState`/`&ConfigDir` where `ensure_connected` wants the `State` wrappers; the executor
transcribed it faithfully and it did not compile. That is the WORKFLOW 3 rule about reference code
biting on a signature I wrote from memory instead of from the callee -- `comfy.rs` was one grep
away.

Three test defects, all fixed directly:

- **Two kind-guard tests were named for the opposite of what they assert** --
  `kind_error(&ace(), ModelKind::Image)` is a *music* profile on the *image* command, and the test
  called it the reverse. A test whose name contradicts its body is a trap for whoever reads it
  next. One of them also expected the fixture's **filename** (`flux2-klein-9b-image`) where the
  profile's **id** (`flux-2-klein-9b-text-to-image`) belongs.
- **The pipeline test used the input name `prompt`** where the profile declares `tags`, so it
  failed at `resolve_slots` rather than exercising the copy-not-fetch branch it exists for.
- **The title test ingested the same file twice.** Ingest **moves** the output into place, so the
  second run read a path that was no longer there -- a real property of the code the test was
  written against, and worth the comment it now carries.

**Seven mutations, seven killed** -- but one only after rewriting a test. The art counter test
minted and wrote **by hand**, in the order the test chose, so moving the counter save *after* the
file write in the production path left it green. It is now the art mirror of the track burn test,
driven through `ingest_outputs` with a download that is not there. The repo's own doc comment on
that track test already said a hand-ordered test cannot see a reordering; the lesson was written
down and not applied one function over.

Also consolidated in review: `audio_extension` and `image_extension` differed only in the constant
they consulted, and a filter fixed in one copy is a filter the other kind silently does not get.

**Two production lines have no unit test and are click-through items for T-506d**, said plainly
rather than papered over: the download-directory choice and the two-event dispatch both live in
`ingest_if_pending`, which needs an `AppHandle` no test in this crate builds. Every decision either
one makes is derived from the pending record's kind, which *is* tested; what is unproven is the
wiring. **Both proved 2026-09-03** by T-506d's click-through, steps 5 and 6.

One narrow silence survives **by design**: an image job whose outputs are all non-images files
nothing and says nothing, the mirror of the audio path skipping ComfyUI's preview PNGs. Making it
loud would fire on every audio generation that emits a preview, which is most of them.

src-tauri 121 -> **133**; gate green. Next: **T-506c**, the art generation store -- where
`paramPanel.ts` stops being a singleton.

### 2026-09-03 (last) -- T-506c split; c-a landed: Cover Art can remember a model and read its work

T-506c was one lane on paper and two in fact: the stores need a config field and two read commands
that do not exist, and putting Rust in the store lane is what the T-504 -> T-505a cadence exists to
avoid. Split, and **c-a landed architect-direct** -- writing its reference *was* writing it, which
WORKFLOW 1 says not to send out.

`Config.default_image_profile_id` is its own field rather than a reuse of `default_profile_id`,
for two reasons. The studios choose independently, so one field would make picking an image model
in Cover Art change the model the Audio Studio generates with. And **the image side has no default
to fall back to**: `ace-step-1.5-turbo` ships, but the app ships no image profile at all -- the only
way to have one is to adopt it from the catalog. So `None` stays `None`, and the view will say
there is no image model yet rather than generating with one the user never chose.

`src-tauri/src/art.rs` is `tracks.rs`'s two read commands with the nouns changed. Checked rather
than assumed while briefing: the asset-protocol scope is already `$APPCONFIG/projects/**`, so
`projects/<slug>/art/` needs no change -- worth recording so the view lane does not go looking.

**The brief's file list was short by five, and the tripwire is what found it.** Adding a required
field to a type mirrored in TypeScript touches every test that builds a `Config` literal -- five of
them. `test_wire_fixture_matches_current_types` failed first, exactly as designed, and its own
message says the TypeScript types must change in the same commit. This is the first time that
tripwire has fired for a new field since T-005 built it, and it worked.

**Two mutations, both equivalent, and saying so is the point.** Removing `#[serde(default)]` from
the new field changes nothing -- serde already defaults a missing `Option` to `None`, so that
attribute is style, not guarantee. A control mutation confirmed the mechanism rather than assuming
it: the same deletion on the **non-`Option`** `schema_version` also survived, because no test in
the file feeds a config missing that key. That is a real (pre-existing) gap and is now in the
backlog. What the new tests do pin is the behaviour that matters: an old config loads clean with
`None`, and the two profile choices survive a save/load with their own values -- the test a
copy-paste writing one field into the other would fail.

library 124 -> **126**; gate green. Next: **T-506c-b**, the frontend stores, where `paramPanel.ts`
stops being a singleton.

### 2026-09-03 (last) -- T-506c-b landed: the panel stops being a singleton

`paramPanel.ts` is now `createParamPanelStore()` with two instances, and the store body did not
change by a line -- so every existing importer of `useParamPanelStore` kept working and the lane
landed safely with no view to show for it. `state/artGenerate.ts` is the Audio Studio's `submit`
with four differences and their reasons in comments: the art panel, an empty LoRA stack and no
lyric document (an adopted image profile declares neither, so `specsFor` is reused rather than
forked), the title field as the only title source, and `generateImage`. Everything else is verbatim
because each line is a rule already paid for -- `register` inside the loop, sequential `await`, the
seed written back with `setSeed` so it is not pinned.

**Two defects, one of them a deletion.** The executor **overwrote `pickable`** -- an existing
export the brief never mentioned -- by replacing it in place with `effectiveImageProfileId`, which
broke `AudioStudio.tsx`. `tsc` caught it immediately, and the irony is that `pickable`'s own doc
comment says it takes a `kind` parameter *because CoverArt will want the same list filtered the
other way*: the lane deleted the function written for it. Restored verbatim. The second was a seed
test stubbing `global.crypto`, which is getter-only in this Node -- and which the test did not need
at all, since every assertion is about whether the seed **changed** and whether the spec carries
the one on screen, both of which the real generator answers.

**Nine mutations, nine killed, and one of the nine had to be re-run to mean anything.** The first
parallel-submit mutation wrapped the specs in a `Promise.all` that did not actually parallelise the
`generateImage` calls, so its "killed" was not evidence about the sequential-await invariant. Redone
with a real `Promise.all` over the calls themselves, and the concurrency test does catch it. The
other eight: the two panels made one store, the art store reading the audio panel, the missing
`register`, `setSeed` swapped for `setValue` (which would pin a seed the user never chose), the
title dropped, `effectiveImageProfileId` falling back to the audio default, and the busy guard
removed.

frontend 459 -> **476**; gate green. Next: **T-506c-c**, the artwork listing store.

### 2026-09-03 (last) -- T-506c-c briefed: the gallery gets its list

The artwork listing store, mirroring what the Library does for tracks: `bridge/art.ts` over
`library_art` and `art_image_path`, `state/art.ts` holding rows and an asset URL per artwork, and
the `art://saved` subscription so a finished cover appears without a reload.

Three decisions worth the brief's space. The URLs resolve with **`Promise.all` and a per-artwork
catch** -- the sequential-`await` rule `artGenerate.ts` carries is about the one stdio transport to
comfy-mcp and about `submittedAt` ordering the queue, and neither applies to a path lookup; the
catch is there because one hand-edited sidecar must not blank the gallery, which is the same rule
`list_art` already follows on the Rust side by returning a warning instead of an error. The URL map
is **not cached across loads**, because art ids are per-project -- every project has an `ar-0001` --
so a map keyed by id and kept across a switch would render the previous project's cover under the
new project's provenance. And for the same reason `select`/`deleteProject` in `state/projects.ts`
now reload the artwork beside the tracks; the comment there already says the track list belongs to
the selected project, and artwork belongs to it identically.

The lane also **extracts `modelLabel`/`seedText`/`createdDate`/`provenanceView` into
`state/provenance.ts`**. `library.ts`'s own comment calls `queue.ts`'s `modelName` a deliberate
twin; a third copy is where the absent-versus-empty rule drifts, and it would drift in the record a
user reads to prove where a file came from. `provenanceView` takes a `Provenance` after the move
rather than a `Track`, which is also how T-506d gets an artwork inspector without a second one being
written. The extraction is verbatim -- if a moved test needs its assertion edited, the move was
wrong, and that is an acceptance criterion.

### 2026-09-03 (last) -- T-506c-c landed: the gallery has its list

`bridge/art.ts` and `state/art.ts`, mirroring what the Library does for tracks: rows over
`library_art`, an asset URL per artwork over `art_image_path`, `byId` for the inspector T-506d will
want, and the `art://saved` subscription. `state/projects.ts` reloads the artwork beside the tracks
on a project switch and a project delete -- without it the tiles would not merely be stale, they
would render real images from the project the user had just left.

The extraction landed faithfully: `modelLabel`/`seedText`/`createdDate`/`provenanceView` moved to
`state/provenance.ts` keyed on `Provenance`, every moved test kept its assertions, and `trackRows`
produces exactly what it did before.

**The gate was not run before the hand-off** -- two tests failed and four `tsc` errors stood. One of
the two failures is worth writing down, because it is the shape that passes for the wrong reason
when the default happens to line up: `makeArtwork` built its overrides with `??`, so
`width: null` was swallowed and re-defaulted to 768, and the missing-size case the test claimed to
check was never constructed. `library.test.ts` uses the same `??` idiom safely, because there the
default *is* `null`; here the default was a number, and the helper quietly deleted the case. Now
`=== undefined`, with the reason in a comment. The second was a `startListening` test asserting one
subscription while `isTauri` was mocked to a fixed `false` -- the guard refuses before subscribing,
so the assertion was about a call that could never happen. Made togglable, the idiom
`projects.test.ts` already uses, and a second test added for the invariant underneath: outside Tauri
the store must neither subscribe **nor arm `listening`**, or a store that started in a browser could
never listen afterwards.

**Fourteen mutations, fourteen killed** -- one of them only after closing the gap it found.
`modelLabel` dropping its `.trim()` survived: a hole carried in unchanged from `trackModel`, which
mattered more after the move because two stores share the function now, and an emitted profile takes
its display name from a workflow filename, so `'   '` is a value that really arrives. Pinned. The
other thirteen: the size formatter's `&&` loosened to `||` (a tile reading `768 x null`), the title
fallback, the per-artwork catch removed so one bad sidecar rejects the whole gallery, **the URL map
cached across loads** (the cross-project bug the brief refused, and the anti-cache test does catch
it), the empty-warning sentence, `byId` left empty, `listening` armed before the guard, the guard
dropped, `undefined` instead of `null` for an unresolved URL, both `projects.ts` reloads, `seedText`
stringifying the wrapper, and a control on `trackRows` to confirm the library still guards its own
rows after the extraction.

frontend 476 -> **497**; gate green. Next: **T-506d**, the CoverArt view -- **the lane with the
click-through**, and where the two untested lines in `ingest_if_pending` finally get proven.

### 2026-09-03 (last) -- T-506d briefed: the Cover Art view, and the click-through that proves the ingest

The last lane before cover art works end to end. Picker, panel, Generate, the shared queue, and a
grid of what has been made -- plus two extractions that stop it becoming a second Audio Studio.
`ParamPanel` takes its store as a prop, which is the last thing pinning T-506c-b's factory to a
single instance; and `ProfilePickerRow` moves to its own file, because it is the component that
renders the **licence**, and a second copy is where CONVENTIONS' commercial-use rule quietly stops
being true in one of the two studios.

`GenerateArtBar` is deliberately **not** a prop on `GenerateBar`, and the reason is worth being
explicit about after a lane spent arguing the other way: that bar reads a lyric document Cover Art
has none of, and every rule it enforces -- `blockers`, `canBatch`, `effectiveCount`, `queueingLabel`,
`notesFor` -- is already a shared pure function with its own test. The duplication is confined to
JSX, the one layer this repo cannot test in `node` anyway, and unifying would put three permanently
dead props in the component whose button decides what reaches Rust.

Cover Art has more empty states than the Audio Studio, because **the app ships no image profile**: a
first visit can have nothing chosen *and* nothing to choose, and those two want different sentences
-- only one of them sends the user to Setup. So `imageStudioState` names five
(`loading`/`no-profiles`/`none-chosen`/`missing`/`ready`) and `imageStudioNote` holds their wording,
as values rather than assembled inside JSX. That is the only thing in the lane a unit test can
reach, which is exactly why the sentences were pulled out of the markup.

**The click-through is eleven steps, and it reads the files rather than only the screen** -- a tile
on screen proves the webview resolved a URL, not that the record on disk is right. Steps 5 and 6 are
the point of the whole lane: the tile appearing with no reload proves the `Saved::Art` arm of
`ingest_if_pending` emits `art://saved`, and the PNG landing in `art/` rather than `tracks/` proves
`ModelKind::Image => art_dir`. Both are lines no test in `src-tauri` reaches, because they need an
`AppHandle` no test in that crate builds -- named as untested when T-506b landed, and deferred to
here on purpose. The remaining nine cover cross-panel independence (what the factory bought), the
seed on screen being the seed that ran, the sidecar's resolved slots, a batch of two, a project
switch (the reason T-506c-c refused to cache URLs by id), a broken image keeping its facts, and the
Library still working after `provenanceView` changed signature underneath it.

### 2026-09-03 (last) -- T-506d landed: Cover Art is on screen, awaiting the click-through

The view, the two extractions, `GenerateArtBar`, the five-state selector and the gallery, all
matching the brief. `ParamPanel` now takes its store as a prop, so T-506c-b's factory finally has
two live instances; `ProfilePickerRow` moved out of `AudioStudio.tsx` verbatim with a `group` prop
so the two pickers' radios are their own sets.

**The gate was not run** -- one unused-variable error stood. Two review fixes, and both are the same
shape: a value outliving the thing that produced it.

`selectedImageProfile` resolved a configured id against **every** loaded profile, so a *music* id
sitting in `default_image_profile_id` read as `ready`. That is reachable -- the two default fields
are deliberately independent (T-506c-a) and `config.json` is a file a user can open -- and it would
have shown a music param panel inside Cover Art, with nothing to stop it until `generate_image`'s
kind guard refused at submit. It now resolves against the image list, which is what its name always
claimed, and a test pins the case.

`ArtTile`'s `broken` flag never cleared. A tile whose image failed to load once stayed "Image file
not found." for the life of the mount, including after the file came back -- which the
click-through's own step 10 would have walked straight into. Reset on `row` identity: `artRows`
builds fresh row objects on every load, so it changes on exactly a gallery reload and never on an
unrelated re-render.

**Nine mutations, nine killed**, all on the one testable piece: the loading check moved after the
emptiness check (a still-loading app accusing the user of having no models), the state counting
music profiles, an unresolvable id reading as `none-chosen` and nothing-chosen reading as `missing`,
`selectedImageProfile` widened back to every profile, the `missing` sentence dropping the id it
exists to name, `none-chosen` borrowing the `no-profiles` sentence (and with it a pointless trip to
Setup), and `loading`/`ready` speaking when they should say nothing. Everything else in the lane is
JSX, which is why the sentences were pulled into `imageStudioNote` and why the eleven-step
click-through is the real acceptance.

frontend 497 -> **508**; gate green. **Next: the producer click-through**, which is what proves the
two lines in `ingest_if_pending` no `src-tauri` test can reach.

### 2026-09-03 (end of session) -- T-506d click-through passed; cover art works end to end

All eleven steps. The two that the whole phase was pointed at both hold: a finished cover appears in
the gallery **with no reload**, which is the only proof that `ingest_if_pending`'s `Saved::Art` arm
emits `art://saved`; and the PNG lands in `art/` rather than `tracks/`, which is the only proof of
`ModelKind::Image => art_dir`. Both lines were named as untested when T-506b landed rather than
papered over, and both are now discharged -- they need an `AppHandle` no test in `src-tauri` builds,
so this was always going to be a click-through or nothing.

The rest held too: the sidecar's resolved slots and its 768x768 match what actually executed (the
size slots being inert is still the expected behaviour, not a defect this lane owns); the two param
panels stayed independent across a view switch, which is what T-506c-b's factory bought; a batch of
two gave two seeds, two files, two tiles and two sidecars; a project switch changed the gallery,
which is the reason T-506c-c refused to cache URLs by id; a renamed file read as missing and kept
its facts; and the Library was undisturbed by `provenanceView`'s new signature.

**Cover art now works end to end** -- pick an image model, set a prompt, generate, and the result
files itself with a provenance record. Scoping this by running the pipeline outside the app first
(MCP-SURFACE 35) is what made the lane order right: the Rust generation half needed no change at
all, and every line of work was after the output.

**T-506e is the only lane left** in the task: attach artwork to a track (`Track.cover: Option<ArtId>`)
or an album, and `delete_art` following T-408's shape. After that the phase is packaging and
public-repo readiness -- T-507 through T-510.

### 2026-09-03 (last) -- T-506e split; e-a briefed, and the delete rule comes out the other way

Split for the reason T-506c was: the stores need a schema change and three commands that do not
exist, and mixing Rust into a store lane is what the T-504 -> T-505a cadence exists to avoid. e-a is
the backend -- `Track.cover`, `AlbumList.cover`, `set_track_cover`, `set_album_cover`, `delete_art`,
three commands, no frontend.

**The interesting part is that the phase map had the delete rule wrong, and reading the code says
so.** T-506e's entry has said since it was written that `delete_art` would carry "a
`tracks_referencing`-style check" -- the lyric-document shape, where a reference *refuses* the
delete. The repo actually holds two precedents and they point opposite ways. `lyrics::delete_doc`
refuses because a track's `LyricRef` is part of the recipe: deleting the document leaves a sidecar
naming lyrics nobody can show, and the refusal protects a record that has to stay reproducible.
`tracks::delete_track` does the reverse -- it *clears* the id from every album that holds it --
because an album is the user's current arrangement, not a record of how anything was made.

A cover is the second kind. It sits beside `title` as an editable pointer, and nothing about
reproducing a track depends on it; no record becomes unreadable when it goes. Refusing would mean
detaching a bad cover from every track and album before it could be deleted -- friction bought with
no protection at all. So `delete_art` clears, and the phase-5 entry is corrected rather than left to
mislead the next brief. The T-408 shape still governs the file half: to OS trash, trasher injected
so `cargo test` never fills a Recycle Bin, files first and record last, missing files tolerated.

Two things the brief states rather than hides. `cover` goes on `Track`, **never inside
`Provenance`** -- and a test asserts the whole provenance is untouched by setting one, because if
that can fail the field is in the wrong struct. And clearing covers on delete is **N separate atomic
writes, not one transaction**: a crash part-way leaves some tracks with no cover and some naming a
deleted artwork. Both are states the view has to render anyway, which is why it is tolerable -- and
it is named as a requirement on e-b, so a dangling cover is designed for rather than discovered.

### 2026-09-03 (last) -- T-506e-a landed: a cover is a pointer, and deleting an artwork clears it

`Track.cover`, `AlbumList.cover`, `set_track_cover`, `set_album_cover`, `delete_art` and three
commands, all matching the brief. ARCHITECTURE §8 gained the rule the lane exists to state: a cover
is a pointer, not provenance -- it sits beside `title` in the sidecar (and in `project.json` for an
album, which has no file of its own), never inside `Provenance`, which records what *made* an asset
and is never rewritten.

**The gate was not run.** The crate did not compile -- `&proj.slug` and `&mut proj` in one call --
and behind that sat four failing tests with a single cause: `add_artwork_to_project` minted an id
and wrote a sidecar but **never pushed the id onto `Project::art`**, which is the only thing the
cover setters check. So every test that set a cover hit `NotFound`, and the album test asserted the
wrong error kind while looking like it passed for the right reason. Replaced with a four-line
`register_art_id` that does what the code under test actually reads; the setters never load the
artwork, so a fixture that built one was proving nothing. A third hand-built `Artwork` literal in
`art.rs` went back onto its own `sample_artwork` at the same time.

**Fifteen mutations, fifteen killed -- two of them only after the count was made honest.**
`#[serde(default)]` on an `Option<ArtId>` is an **equivalent mutant**: serde already defaults a
missing `Option`, so both legacy-load tests pass with the attribute removed. That is the same fact
T-506c-a logged about `default_image_profile_id`, and the answer is the same -- the attribute stays,
because every other optional field in these structs carries it and dropping one for tidiness would
be the real defect. The other survivor was worth fixing: **files first, record last** had no test at
all, here or in `delete_track`, and it is not purely a crash-ordering rule -- trashing genuinely
fails on a locked file or a volume with no Recycle Bin. A trasher that succeeds on the image and
fails on the sidecar now pins the reachable half: the project still lists the artwork, so the delete
can be retried. Reordering the function kills it.

The thirteen that died first: both ownership checks dropped, the cover argument ignored, the
provenance rewritten while the sidecar was open, an unknown album silently treated as the first one,
track covers not cleared, **every** track cover cleared rather than the matching one, album covers
not cleared, the unknown-id check skipped, `next_art_seq` rewound, a hard delete in place of the
trash, and trashing a file that is not there.

create-core 191 -> **193**, library 126 -> **139**, src-tauri 133 -> **134**; gate green. Next:
**T-506e-b**, the frontend -- attach/detach on a track and an album, delete from the gallery, and a
dangling cover rendered as missing.

### 2026-09-03 (last) -- T-506e-b briefed: the cover stores, and what `missing` has to mean

The frontend half split in two along the seam this phase has used twice: e-b is every rule as a pure
function or a tested store action, e-c is the views and the click-through. Three bridge calls,
`cover` on the two wire types, and `state/covers.ts` -- its own module because these selectors
describe a cover **on something else**, and both the Library and the album panel want them without
pulling in the gallery store.

The decision worth writing down is that `coverView` has **three** states, not two. `missing` is not
`none`: `none` says the row never had a cover, which is a different claim and a false one when the
row names an artwork that has gone. It is not a hypothetical state either -- T-506e-a clears covers
in N separate atomic writes rather than one transaction, so a crash part-way leaves exactly this,
and e-a's brief named rendering it as a requirement on the frontend rather than leaving it to be
discovered. It follows the T-403 rule: render it as missing, never as an error, and never by
dropping the row.

Two smaller ones. `deleteArtPrompt` states the rule unconditionally -- the image and its record go
to the Recycle Bin, and anything using it as a cover loses it -- and appends usage counts only when
there are any, so a view that has not loaded the tracks says less rather than something untrue; a
prompt that reported "0 tracks" from an unloaded store would be a lie in a confirm dialog, which is
the worst place for one. And `art.remove` reloads **three** stores, because `delete_art` rewrites
track sidecars and album lists the frontend is already holding: skipping either leaves a cover on
screen that no longer exists on disk, which is ARCHITECTURE §8's two-files-disagreeing hazard
arriving one layer up.

### 2026-09-03 (last) -- T-506e-b landed: the cover stores, and two tests that passed for the wrong reason

Three bridge calls, `cover` on the two wire types, `state/covers.ts` with its four selectors, and
the four store actions -- all matching the brief. **The gate was not run**: two `tsc` errors, a
missing `afterEach` import and an unused `beforeEach`.

The two review fixes are both the same species, and it is the species this project keeps meeting: a
test that passes without proving what its name claims.

The new delete-flow suite reset only `mockDeleteArt`. But `remove` calls the gallery's own `load`,
so `listArt` still carried whatever resolved value the **previous** describe's last test happened to
leave armed on it -- meaning the suite's `expect(error).toBeNull()` was decided by test order rather
than by the code. It passed, and it would have kept passing until someone reordered the file. It now
resets and arms every mock it touches, and asserts the gallery reload it was named for, which the
original never checked at all.

The other came out of the mutation run: `albumRows` dropping the cover **survived**, because the
fixture gave every album `cover: null` -- so `cover: album.cover` and `cover: null` produce
identical rows and the assertion proved nothing about the join. One album now carries a real id.
This is the third time in this phase a default has quietly emptied the case a test claimed to check
(T-506c-c's `??` swallowing an explicit `null`, T-506d's `broken` flag), and the pattern is worth
naming: **when a fixture's default equals the value under test, the test is decoration.**

**Seventeen mutations, seventeen killed** after that fix -- including the three that matter most
here: `coverView` reading a dangling cover as `none` (which would claim the row never had one),
`remove` skipping any one of its three reloads, and a failed `remove` clearing the confirm so the
tile could not retry.

Also restored the house confirm wording -- curly quotes around the name, as `ProjectDelete` has had
since T-401.

frontend 508 -> **525**; gate green. Next: **T-506e-c**, the views and the click-through -- the last
lane in T-506.

### 2026-09-03 (last) -- T-506e-c briefed: the cover views, and a lane with no tests on purpose

The last lane in T-506. `CoverPicker`, the control on a track card and an album row, Delete with its
confirm on a gallery tile, and the CSS.

`CoverPicker` reads **no store**, which is the one structural decision here: its two callers write
through different ones -- `trackActions.setCover` and `albums.setCover` -- so a store read inside
would make the component pick a side, and the second caller would end up with a near-copy. Values
in, one callback out, the shape `ProfilePickerRow` already uses.

**The lane ships no tests, and the brief says so as a claim rather than an omission.** Everything
decidable already exists as a tested function in `covers.ts`; what is left is markup, and this repo
runs vitest in `node` with no DOM. So "no new exported function anywhere -- if a decision is needed,
stop and ask" is an acceptance criterion, not advice. That is the same bargain T-506d struck when
the five studio states were pulled out of JSX into `imageStudioState`, and it is why the
click-through is the acceptance for a lane like this rather than a formality after it.

One thing worth having caught in the brief rather than in review: Cover Art loads the **library and
albums** stores on mount. It looks like over-fetching for a gallery, and it is not -- `deleteArtPrompt`
can only name what a delete will detach if those two are loaded. e-b made the prompt degrade safely
when they are empty; this lane makes sure they are not, because a confirm dialog that understates
what it is about to do is the worst place in the app for a half-truth.

Twelve click-through steps, reading the files rather than the screen. The ones carrying real weight:
the track sidecar's `provenance` **unchanged** by attaching a cover (the rule the field's placement
exists to keep); three views settling with no manual reload after a delete (what `remove`'s three
store reloads buy -- one skipped leaves a cover on screen that is gone from disk); the trashed files
still in the Recycle Bin rather than erased; and a hand-made dangling cover rendering as missing and
**repairable from the UI**, which is the state e-a's non-atomic cover clearing can genuinely leave
and which e-a's brief named as a frontend requirement so it would be designed for rather than
discovered.

### 2026-09-03 (last) -- T-506e-c landed: the cover views, pending the click-through

`CoverPicker`, the control on a track card and an album row, Delete with its confirm on a tile, and
the CSS. Both acceptance criteria hold: the only new export is the component, and it reads no store.

**The gate was not run.** `art` was subscribed in `Library()` but used inside `TrackCard`, which is
a separate component -- it did not compile. Moved the subscription to where it is read.

The other three fixes were all the same thing: **deleted comments**. The run stripped the T-409
sanitise-before-the-dialog note, the entire `TrackDetails` doc comment, and the `broken`-reset
comment written during T-506d's own review -- none of them near anything the brief asked it to
change. All restored. Worth logging because it is a new failure mode from this executor: earlier
lanes deleted *code* it had not been told about (`pickable` in T-506c-b); this one deleted the
reasons. The reasons are the more expensive loss, because nothing fails when they go.

Two small alignments: `AlbumPanel` imported its sibling as `'../components/CoverPicker'` where every
other sibling import in that directory is `'./X'`, and the cover name span had no class where every
other element in the file has one.

**No mutation run, and that is the lane's own claim rather than a shortcut**: it adds no decidable
logic -- everything it renders comes from `covers.ts`, which was mutation-tested in e-b. That is why
the twelve-step click-through is the acceptance for this one. frontend stays 525.

### 2026-09-03 (end of session) -- T-506e-c click-through passed; T-506 is complete

All twelve steps. A cover attaches to a track and to an album and clears again, with the track
sidecar's `provenance` **untouched** -- the rule the field's placement beside `title` exists to
keep, and the reason `cover` was never allowed inside the recipe. Deleting an artwork that is in use
names both counts in its confirm, then settles **three views with no manual reload**, which is what
`art.remove`'s three store reloads buy: skip one and a cover stays on screen that is gone from disk.
The trashed files are in the Recycle Bin rather than erased (T-408's rule, now covering the fifth
kind of created content). A hand-edited dangling cover renders as missing and is **repairable from
the picker** -- the state T-506e-a's non-atomic cover clearing can genuinely leave, named in that
brief as a frontend requirement so it would be designed for rather than discovered, and it was.
Ids are still not reused after a delete, and covers follow their project across a switch.

**T-506 is complete.** Cover art generates, files itself with a provenance sidecar, appears without
a reload, attaches to tracks and albums, and deletes cleanly. Five lanes, two click-throughs, and
the thing that made the lane order right was scoping it by running the adopted Klein profile end to
end **outside the app** first (MCP-SURFACE §35): that found the Rust generation half needed no
change at all and that every line of work was after the output -- so storage and ingest came first,
not generation.

Phase 5 now has four tasks left, none of them feature work: **T-507** first-run and empty-state
polish (carrying the "Undeclared" `comfy.models` item from T-505d-d's click-through), **T-508**
installers, **T-509** THIRD-PARTY-LICENSES, **T-510** public-repo readiness.

### 2026-09-03 (session close) -- a full docs drift audit before handoff

Every doc read against the repo rather than against itself. Counts re-verified from a live
`npm run gate` (create-core 193, library 139, mcp-bridge 98, llm-bridge 35, src-tauri 134, frontend
525), the three git tags confirmed to be exactly `phase0-done`/`phase1-done`/`phase2-done`, the five
view files confirmed against ARCHITECTURE's nav list, `.player`'s `position: sticky` confirmed
before writing down that T-502 closed its CSS-TODO item, and every relative link in every tracked
`.md` resolved by script (all clean; the only misses were in the gitignored aider log).

**The worst drift was in AGENTS.md, and it is worth naming the mechanism.** Item 5 -- the "which
phase, which task" line -- had grown into a wall of per-task status ending in "**Next: Phase 5** ...
**not yet opened**", written while Phase 4 was closing and never revisited. Phase 5 has since been
opened and had six tasks land in it. Nothing failed; the line simply became false one session at a
time, each session appending rather than replacing. That is the failure mode the session-start
`git log` check is **worst** at catching, because the drift is not in the diff -- it is in a file
nobody touched. So item 5 is now one sentence naming the open phase, and "this file carries no
per-task state" is a hard rule with the reason attached.

Also fixed: README's Status still said Phase 4 was in progress and its data-dir table did not list
`art/`; it gained a Model catalog bullet (a headline feature that was never in the feature list) and
a real Cover art one. ROADMAP's Phase 3 heading had no completion marker and stopped at T-315
(it ran to T-317), its Phase 4 section repeated the "Phase 5 not yet opened" claim while the Phase 5
section below it said OPEN, and Phase 5 had no landed-so-far line. ARCHITECTURE said the mixing
handoff protocol "will exist before this repo's Phase 4" -- Phase 4 came and went, so it now records
what actually happened. CSS-TODO's player item was closed by T-502 and is struck through with the
task rather than deleted. phase-5.md's build-order note was written as a future decision and is now
the record of what ran, and its milestone check says which half is discharged and which waits on
T-508.

CLAUDE.md was a single pointer line. It still delegates to AGENTS.md and still holds **no** state --
that restraint is now written into it with the reason -- but it names the session-start ritual and
summarises the three rules where a mistake is unrecoverable (ship no models, no silent rewrite of a
user's words, no hard deletes), so a session that reads only its auto-loaded file cannot make one.

The repo is ready to hand off: gate green, tree clean, PROJECT.md's Snapshot carries a **Next up**
bullet, and T-507 is the first unfinished task.

### 2026-09-05 -- T-507a + T-507a-2: the empty/degraded-states sweep, and Lyrics learns reachability

T-507's frontend half. The audit read all five views against ARCHITECTURE section 10 ("status
pills, not modal walls") with **CoverArt** (T-506) as the reference: Setup, CoverArt and Library
already handle their cold-start/offline states; the two gaps were **LyricsStudio** (silent about a
missing lyrics model -- the LLM is optional and skippable -- until a generation fails) and
**AudioStudio** (a bare empty profile list before models load). **T-507a** added a pure
`lyricsModelConfigured` cue + Open Setup + disabled Generate/Optimize, and Audio's "Checking for
installed models..." line. Frontend 525 -> 530.

**The click-through corrected the brief's scope**, the useful way. With `config.llm.model` holding a
stale `qwen3.5-27b` from a past session, the cue stayed hidden -- the app correctly saw *a* model
configured -- and Generate failed into a raw banner. The proactive cue as written only ever fires
for a truly first-run user who never touched the LLM step; the state a real user hits is *configured
but unreachable*. Owner chose (decisions log, 2026-09-05) to **reuse Setup's existing probe** rather
than add a mount-time probe (the section 10 rule the owner set in Setup): **T-507a-2** added a
`lyricsModelState(model, status)` machine over the llm store's status -- `none` / `unreachable` /
`not-offered` / `ready` / `unknown` -- disabling the two actions and showing a cue for the three
blocking states, while `unknown` (no probe read yet) preserves prior behaviour. The reason it works
without a probe here: **the app opens on Setup, whose LlmStep probes on mount**, so the status is
populated from launch. Frontend 530 -> 541.

Review caught Aider making **two out-of-scope edits** -- flipping unrelated `prefillFrom` tests to
`async` with no `await`, which would have tripped oxlint's `require-await` -- reverted before commit.
**Both click-throughs passed 2026-09-05, all four steps** each: the stale-model case reads "Model
unavailable" naming the model, a downed endpoint reads "Model unreachable", a model the endpoint
offers clears the cue, and clearing the model entirely still shows "No lyrics model". **T-507's
frontend half is complete; T-507b (the adopted-profile `comfy.models` fix) is the one piece left.**

### 2026-09-05 (later) -- T-507b landed, then the catalog pivot, then T-511 (five curated image models)

**T-507b** landed and click-through-passed: `emit_profile` now enriches an adopted profile's
`comfy.models` by enumerating the model folders (`list_model_folders`), building the same
`ModelInventory` readiness trusts, and matching the graph's COMBO slot values against it -- the
inventory match is the filter, so an adopted gallery row reads **Ready** instead of "Cannot check".
`build_profile` stays pure; the resolution lives at the live seam. create-core 193 -> 198.

**Then the owner reframed the whole catalog** (two decisions-log entries, 2026-09-05). The catalog
existed to *install* models from the app, and the image side could not: the app shipped two audio
profiles and **zero image profiles**, so every image row was adopt-only. Re-verifying comfy-mcp live
(MCP-SURFACE §36) confirmed it still cannot auto-install an arbitrary gallery model -- `download_model`
is URL-only, a template exposes no model URL, and ComfyUI-Manager's model DB is not exposed. So the
catalog is refocused on **what the app can install**: a curated list surfaced through the existing
Setup Models step, and the full gallery browse is removed (**T-512**). A first model shortlist was
made, then **corrected on a licence check** -- Flux.2 Klein 9B and Flux.1 Dev are **non-commercial**,
unusable for cover art on released music -- so the set is **commercial-safe only**.

**T-511 complete: five curated image profiles**, authored as verified content (not Aider), each
`fetch_template` -> `list_workflow_slots` for the exact files/addresses and each download URL
confirmed live on Hugging Face to be **ungated** (a no-auth `download_model` needs that) and
commercial-safe: **Flux.1 Schnell FP8** (Apache-2.0), **Chroma1 HD** (Apache-2.0, 3 files -- its Flux
VAE taken from an ungated Comfy-Org repo because the official BFL schnell repo is gated), **SDXL 1.0**
(Open RAIL++-M), **SD 3.5 Large FP8** (Stability Community), **Qwen-Image** (Apache-2.0, 4 files
including an 8-step Lightning LoRA; the high-VRAM option at `vram_gb_min` 24, and the one that could
**not** be run-verified on the 16 GB dev card -- its promoted-subgraph fast/quality switch is a
BOOLEAN the profile schema has no input type for, so it ships at the template default). All five
install one-click through the Models step (`curatedFirst(view.profiles)`, no kind filter) and are
pinned in `library`'s shipped-profiles guard test, which now also checks non-empty display_name and
licence since curated profiles are hand-authored. **T-512** (strip the gallery) is the remaining
catalog work; import-your-own-workflow (T-313) stays.

### 2026-09-05 (later) -- T-512 stripped the gallery; T-513 broadened the audio catalog

**T-512** removed the gallery browse now that the catalog is curated-only: deleted `ModelCatalog`,
`state/catalog` (+test), `bridge/catalog`, and `src-tauri/catalog.rs` with its three commands, and
cut only the adopt pieces from the shared import code (`adopt`/`adopting`/`catalogAdoptBegin`) so
import-your-own-workflow (T-313) is untouched -- its store tests were rewritten to cover the
file-import `begin`/`reset` path directly. The Setup Models step gained an Audio | Image split and is
now the whole catalog. Frontend 541 -> 522, app 134 -> 129 (deleted code's tests). ARCHITECTURE
§10/§10a/§5b and README were rewritten to match. **Awaiting click-through.**

**T-513** closed the audio/image asymmetry the owner spotted: T-511 shipped five image models but the
audio side was still just ACE Turbo (a test pick) + MiniMax. Added **ACE-Step 1.5 XL Base** and
**SFT** -- the non-distilled variants most people run -- each a clone of the Turbo profile (swapped
unet, 50-step default; shared encoders/VAE/lyrics-contract/LoRA). **Stable Audio was tried and
deferred** (decisions log): SA 3.0's gallery template is an LLM-prompt-expansion subgraph comfy-cli
flags as slot-unreliable, and SA Open 1.0's `t5-base` encoder has no clean ungated ComfyUI source --
both backlog rather than a shipped guess. The curated set is now **nine models** -- audio:
Turbo/Base/SFT/MiniMax, image: Schnell/Chroma/SDXL/SD3.5/Qwen -- all commercial-safe, all pinned in
the guard test. The method throughout: `fetch_template` ->
`list_workflow_slots` for exact files/addresses, every download URL verified live on HF as ungated.

### 2026-09-06 -- the Setup/studio design pass (T-514), and the remote-ComfyUI gap named (T-515)

An owner design session after a stretch of using the app, **run without Aider** (owner's call --
the work was many small coordinated edits across five views, one component family and one
stylesheet, which is the shape a brief-per-run loop handles worst).

**The complaint, and what was actually wrong.** Three separate-looking asks -- make Setup's audio
list look like Audio's, Setup's image list look like Cover Art's, and move Library's project list to
Setup in the same style -- turned out to be one thing on inspection: **Audio and Cover Art already
shared a list**. Both render `ProfilePickerRow` into `.profile-list`, and `.profile-list` and
`.project-list` were byte-identical rules. The odd one out was the Setup Models step, which had its
own `.model-row` layout and no scrolling window. So "three styles" was one style plus one fork, and
the fix was to delete the fork rather than to build two more.

**What landed (T-514).** One `.picker-list` / `.picker-row` family for every list a model or project
is chosen from; `ProfilePickerRow` takes `children`, so Setup hangs its file list, download progress
and **Install** *inside* the shared row instead of forking the style again. Setup's rows became
**selectable** (they write `default_profile_id` / `default_image_profile_id`), Setup gained a
**Projects step** (list, create, delete, moved off Library), and `ImportWorkflow` moved off Audio --
model management now lives in one place. The four Setup cards got the `margin-bottom` they never
had; they had been running together as one long card.

The studios got **`QuickSwap`**, a name-only dropdown over installed models, on Audio, Cover Art,
Lyrics and Library. Two rules in it earn their tests and are the kind of thing this project has been
bitten by before: an **unreadable inventory offers everything, not nothing** (`unknown` is "could
not check", not "not installed" -- filtering on `ready` would hand a user with a perfectly good
install an empty menu), and the **chosen id is always among the options** even when uninstalled,
because a `<select>` whose `value` matches no option renders the *first* one -- the control would
silently claim a model the user never picked, the same fault as substituting a default.

**Owner decision recorded** (decisions log): the studio dropdown writes the **same config field** as
the Setup radio. One value, so the two screens cannot disagree, and a swap survives a restart.

**Library** also got the two things the owner asked for: **Play leads the row** (a round icon button
before the title; Send-to and the duration are pushed right by `margin-left: auto`), and the loaded
track carries a **`nowPlayingLabel`** tag. That one is worth keeping the reason for: the transport
shows a title and nothing else, so eight takes named "Midnight" give eight identical play bars, and
the tag is the only way to tell which row the transport is holding. It marks the **loaded** track,
not only the playing one -- a paused or finished row still has to be findable -- and the row
subscribes to the *label*, not to player state, so a `timeupdate` several times a second does not
re-render the whole list.

Frontend **522 -> 543** tests. Dead rules removed with their markup (`.profile-*`, `.project-list`
/`-row`, `.model-row*`); `.profile-picker-setup` renamed `.setup-link`, the last survivor of a
family that no longer exists. Two stale strings fixed on the way, both left over from the 2026-09-05
catalog pivot: "Bring one in from the model catalog in Setup" (adopt language for a feature T-512
deleted) and two "Pick one below" cues that now point at a menu above them.

**T-515 named, not built.** The owner has raised remote/API ComfyUI several times across this
project and it had never been written down. Checking rather than assuming found the useful half:
**the config schema already carries it and nothing reads it** -- `ComfyMode::{Local, Cloud}`,
`ComfyConfig.url` and a whitelisted `comfy_cloud_api_key` keychain secret all exist, and
`ComfyMode`'s only readers are its own unit tests; `src-tauri/src/comfy.rs` builds a `LocalComfy`
unconditionally. So the task is wiring plus a live surface check. It is scheduled as its own session
because two of the check's answers reshape screens rather than adding a field: comfy-mcp's
`comfy_target` (self-hosted remote) is a **different product** from Comfy Cloud and `ComfyMode::Cloud`
names only the second, and **MCP-SURFACE 36 already records that `download_model` refuses outright
with a remote target configured** -- which makes the entire curated one-click install local-only,
something the Models step would have to say rather than offer. Full scope in
[tasks/phase-5.md](tasks/phase-5.md) T-515. **It blocks v1, not the Phase 5 milestone.**

**Owner review of T-514, same day -- four fixes, all landed.** (1) The two model lists shared one
**Models** card and ran together; they are now **separate cards** per kind, each with its own Retry,
its own one-line purpose ("pick the one the Audio studio starts with" / "...Cover Art starts with")
and its own copy of the inventory warning -- a warning that appears only on the first of two cards
is one half the readers never see. (2) **Import a workflow** got its own card under them, "Your own
workflow": bringing in a model that is *not* on the curated list (ARCHITECTURE 5b) is a different
act from installing one that is, and inside a list it read as that list's footer. (3) The Lyrics
swap panel was **full-bleed** while every other card on that view sits in a 720px column
(`.lyrics-form`, `.doc-picker`, `.lyrics-output`); `.quick-swap-panel-narrow` matches it, as a
modifier -- the studios and Library have no such column. (4) **The approved-lyric offer moved to
the field it fills.** "The Lyrics Studio has vN approved. Use it" was rendered by `GenerateBar`,
several controls below the **Lyrics** box it offers to fill; it is now on that box's own label row,
via a new `ApprovedLyricOffer` passed into `ParamPanel` as `lyricAccessory` (Cover Art passes none,
and an image model has no lyrics control to hang it on anyway). Worth noting for the log because
the owner reported all four against the **Lyrics** page and the last one lives on **Audio** -- the
Lyrics view's own approval line is the separate "vN is approved and ready for audio"; what they
were describing (a Generate button at the foot, a box labelled Lyrics above it) is the Audio view.
Frontend stays 543 tests -- the moved offer is the same `approvedOffer` selector, already covered.

**Then three more owner items (2026-09-06, later).** Two shipped: Cover Art's Queue card and gallery
ran together because **`.art-gallery` had no rule at all** -- a className in TSX with nothing in
`theme.css`, which CONVENTIONS forbids and which no check catches (worth a lint one day); and each
gallery tile gained a **magnifier opening a full-size overlay**, because the grid crops every
thumbnail square and a non-square cover was only ever partly visible. `viewerRow` holds the two
rules a view would get wrong -- it refuses to open an artwork whose URL did not resolve (an overlay
over a broken `<img>` is a black rectangle, while the tile's own "Image file not found" says which
thing broke), and closes when the id is no longer in the gallery, so deleting what you are looking
at does not strand the viewer. Frontend 543 -> 547.

The third was research: **can an exported FLAC carry its cover?** Today it cannot -- `Track.cover`
is an `ArtId` the app renders and `export_track` is `std::fs::copy`, so the file a user hands to
anyone else has no artwork and no title. **`lofty` is the answer, and it is verified rather than
recalled** (the "verify third-party surfaces by compiling and running them" rule, in a throwaway
crate outside the repo): run against a **real 13.4 MB ACE-Step FLAC and a real generated cover**, it
wrote title/artist/album/comment plus a `CoverFront` PNG and read all of them back **from disk**;
**the last 4 MiB of frame data are byte-identical** before and after, so the audio is genuinely
untouched; it **preserved** the `EncoderSoftware = "Lavf62.12.102"` tag ComfyUI's ffmpeg already
writes into our files, which means the implementation must add to the comment block rather than
clear it; and it is `MIT OR Apache-2.0`, MSRV 1.89, eight small pure-Rust crates with no C
dependency. One trap found and recorded: **`default-features = false` does not compile** in 0.25.1,
so the feature set is not trimmable. Scoped as **T-516** (tasks/phase-5.md) with the two owner
decisions it still needs -- which fields to write, and whether send-to gets the tags too.

### 2026-09-06 (later) -- T-516: tags and cover art on an exported track

Built the same day it was scoped, after the owner answered the two questions the research left
open: **a full tag set** rather than artist alone, and **export only** for now.

**Only the artist was actually missing.** Title is on the track, album and track number come from
the album list it sits in, the year from its own `created_at`, and the artwork from `Track.cover`.
So the new configuration is one field -- `config.export.artist`, with a **Release details** card on
Setup -- and everything else is a read of what the app already had. That is why this landed in a
session rather than a phase.

**Three rules, each with a test that names it.** The tags go on **the copy only**: the file under
`tracks/` stays byte-for-byte as generated, because it is the artifact its provenance sidecar claims
to describe, and tagging it would silently change the thing the recipe reproduces. **Tagging never
fails an export**: a deleted cover, an unreadable image, a format `lofty` will not write -- each is a
warning beside a file the user still gets, surfaced on the row as a caution rather than an error.
And the album is the **first list containing the track**, in the project's order: a track can sit in
several, an export names a track rather than a release, and stable beats arbitrary.

**Verified on real data, not only fixtures.** Exporting a real MiniMax track from the developer's
own library gave `AlbumTitle="thisIsATestAlbum"`, `TrackNumber=1`, `Year=2026`, the model/licence
comment, a **1,975,060-byte PNG embedded as `CoverFront`**, ComfyUI's own
`EncoderSoftware="Lavf62.12.102"` **preserved** rather than replaced, and the library original
**unchanged at 12,902,559 bytes**. Two tiny committed fixtures keep that path in CI without shipping
megabytes: `testdata/audio/silence.flac` (42 bytes -- `fLaC` plus a STREAMINFO block and no frames)
and `testdata/images/tiny-cover.png` (69 bytes, 1x1), both generated rather than captured.

**`config.json` gained an `export` section without a schema bump** -- `#[serde(default)]`, so an
existing file loads and gains an empty one, which is what a user who never set an artist should get.
The cross-language wire fixture failed the moment the shape changed and named both files to update,
which is exactly the job it was built for (T-006).

Also in this pass: the **Albums panel moved to the top of the Library**, under the project menu.
Both answer "what am I working on", and at the foot of a long library the panel was off the bottom
of the screen.

create-core 198 -> 206, library 139 -> 143, frontend 547 -> 549. `npm run gate` green. **T-509 must
now carry `lofty`'s licence** (MIT OR Apache-2.0).

**Three spacing bugs of one shape, and the check that would have caught them.** In a single day:
`.art-gallery` had **no rule at all** in `theme.css`; `.job-panel` had no bottom gap because until
Cover Art existed it was always the last thing on its page; and `.album-panel` carried a
`margin-top` from the position it held before T-514 moved it up, so above it doubled the gap
`.quick-swap-panel` already has and below it left nothing between the Albums card and the first
track. All three are the same fault -- **a panel's spacing depending on where it happened to sit**
-- and none is the kind of thing `tsc`, oxlint or vitest can see.

Auditing every className used in TSX against `theme.css` (CONVENTIONS requires a rule for each) found
only two more, `.import-role` and `.track-details`, and **neither is a visible defect**: both are
wrappers whose parent flex container owns the spacing, unlike `.art-gallery`, which was genuinely
laying out nothing. Left as they are rather than padded with empty rules. **The finding worth
keeping is the audit itself** -- roughly twenty lines of regex over the `.tsx` files and the
stylesheet -- which would have caught `.art-gallery` the day it shipped. Worth adding to
`npm run gate` when someone next touches the gate (T-510's neighbourhood).

### 2026-09-06 (close) -- the className check is in the gate; all click-throughs cleared; handoff

**The audit became a test.** `app/src/theme.test.ts` fails the gate when a className used in TSX has
no rule in `theme.css` -- the rule CONVENTIONS has always stated and nothing has ever checked. It is
a vitest test rather than a new gate step, so it runs in the suite that already runs and reports
like any other failure. Three details earned their code:

- **It reads the interpolations.** `` `picker-row ${selected ? 'picker-row-selected' : ''}` `` is
  where half this app's state classes live, so a scanner that stripped `${...}` wholesale would check
  the least-exercised half of the stylesheet and miss the rest.
- **A computed suffix is checked as a prefix.** `` `job-item-${row.status}` `` passes only if some
  rule actually answers to `job-item-`.
- **The exemption list is kept honest by its own test.** `UNSTYLED_BY_DESIGN` holds the two classes
  that really are styled by a parent's flex layout (`.import-role`, `.track-details`), each with its
  reason, and a third test fails if an entry stops being used or starts being styled -- otherwise a
  stale exemption becomes the hiding place for the next genuinely unstyled class.

**Verified by breaking it**, not by watching it pass: deleting the `.art-gallery` rule -- the real
bug from earlier the same day -- fails the test naming the class and the file. Frontend 549 -> 552.

**Every outstanding producer click-through passed** (owner, 2026-09-06): **T-516** (exported files
carry all the proper tags), **T-514** with its three follow-up rounds, and **T-512**, which had been
waiting since 2026-09-05. **T-505c** is discharged rather than run: its own click-through targeted
the gallery UI that T-512 later deleted, while the install path it added survives and is
owner-verified end to end. **Nothing in this repo is now waiting on the owner.**

**Handoff.** Phase 5 has **no feature work left**. What remains is the release arc -- **T-508**
installers (the phase milestone, and the only thing between this repo and a person who is not the
developer), **T-509** THIRD-PARTY-LICENSES (now including `lofty`), **T-510** public-repo readiness --
plus **T-515**, remote ComfyUI, a v1 blocker that wants its own session and blocks the version rather
than the milestone. The Snapshot's "Next up" carries the order and the reasoning; `tasks/phase-5.md`
carries the scope. The next session should still start the way every session starts: PROJECT.md
Snapshot, then this entry, then `git log` against both.

### 2026-09-06 (later) -- T-508 landed: the release workflow

**The milestone's build half is in place.** `.github/workflows/release.yml` builds the four
installers -- Windows NSIS `.exe`, macOS `.dmg` (Apple Silicon + Intel), Linux AppImage -- via
`tauri-action`, on a `v*` tag push or manual run, and attaches them to a **draft** GitHub release.
Two owner decisions shaped it, both taken at the top of the session: **unsigned first** (no code
signing, no MSIX -- SmartScreen and Gatekeeper will warn; signing is a later task gated on the owner
providing a Windows cert and an Apple Developer ID), and **all three platforms at once** (the CI
matrix already runs all three OSes, and `tauri-action` makes the extras cheap).

**The one config change is ad-hoc macOS signing.** `tauri.conf.json` gained
`bundle.macOS.signingIdentity: "-"`, the documented way to stop macOS reporting an unsigned Apple
Silicon build downloaded from GitHub as "damaged" (it still needs the right-click → Open whitelist,
but the app is not reported broken). Verified against the live Tauri docs, not recalled -- the
`signingIdentity` field and the `-` pseudo-identity are both in the macOS signing guide.

**The bundle config was already complete.** `targets: "all"`, the icon set (including the Windows
Store logos), `licenseFile`, and the `profiles/*.json` resource were all present from earlier phases;
nothing there needed to change. The workflow reuses the `ci.yml` conventions (node 22, the same
Linux package set, rust-cache keyed on platform) and adds `patchelf`, which the AppImage bundler
needs and `ci.yml` never installed because it never bundles.

**This is a CI-only change and cannot be exercised by `npm run gate`** -- the gate deliberately does
not run `tauri build`. The real check is the milestone: the owner's one `v*` tag push producing four
installers on a draft release. The workflow is written to fail loudly (matrix `fail-fast: false`) so
one platform's bundling problem does not hide the others. `npm run gate` is green; the `tauri.conf.json`
change is read by `tauri-build` during compilation, so the gate did exercise it.

**What remains in the release arc:** T-509 (THIRD-PARTY-LICENSES) and T-510 (public-repo readiness),
then T-515 (remote ComfyUI) in its own session.

### 2026-09-07 -- T-517: the packaged app could not display an image (v0.1.0 is defective)

**The owner's first `v0.1.0` tag push produced installers that cannot show a cover.** Install,
generate an image, and every tile reads **"Image file not found"** -- the same in
`target/release/app.exe`, the same after deleting `AppData\Roaming\com.latentbeats.create` and
letting it rebuild, and with the PNGs and their sidecars plainly on disk. Under `npm run dev` the
same images load. Audio was unaffected.

**The cause is one missing CSP directive, and it could not have been caught before packaging.**
`app.security.csp` was written for T-402's audio playback and named `media-src asset:
http://asset.localhost`. When T-506 added cover art four months later nobody touched it, so `img-src`
was never declared and fell back to `default-src 'self'` -- which blocks every
`http://asset.localhost` image the asset protocol serves. **Tauri injects the CSP only into responses
its own protocol serves**, and a dev run loads the frontend from Vite's dev server, so **`npm run
dev` applies no CSP at all**. The gate, every unit test and all fourteen producer click-throughs ran
against a page with no CSP on it. T-508's own log entry had already written down the shape of this
blind spot -- "this is a CSP-only change and cannot be exercised by `npm run gate`" -- one task
before it bit.

**Measured, not recalled.** The shipped `app.exe` was read with `strings` to confirm it carries the
old CSP verbatim, and the directive's behaviour was then observed directly: two pages served over
HTTP with the old and new CSP, each with a `securitypolicyviolation` listener and an
`http://asset.localhost` image. The old page reports **`img-src blocked
http://asset.localhost/...`** and fires `onerror` -- which is exactly the `onError` that renders
"Image file not found." in `CoverArt.tsx` and `CoverPicker.tsx`. The new page reports **no violation
at all**. The probe also showed, incidentally, that this CSP blocks *inline* scripts (`script-src`
falls back to `'self'`); the app is unaffected because Vite emits an external module script.

**The fix is one directive and the only regression guard that can exist.**
`img-src 'self' asset: http://asset.localhost` (`'self'` is needed for the favicon, which had been
riding on `default-src`), plus `test_csp_covers_every_asset_protocol_directive` in `src-tauri`, which
asserts that **both** `img-src` and `media-src` name **both** spellings -- `asset:` for macOS and
Linux, `http://asset.localhost` for Windows. Mutation-checked: deleting the directive fails the test
with `CSP has no img-src`. The rule is now written into ARCHITECTURE section 11, where the frontend
rules live, because the next element type to load through the asset protocol will hit the same trap.
A full sweep of the rest of the CSP found nothing else missing: there are no `url()` in `theme.css`,
no `fetch`/WebSocket/`createObjectURL`/`data:` URIs anywhere in `app/src`, no iframes, and the only
two `convertFileSrc` callers are `bridge/art.ts` and `bridge/player.ts`. `src-tauri` 129 -> **130**;
frontend unchanged at 552.

**Click-through passed 2026-09-07, and it is the first one this project has ever run against a
packaged build.** The owner confirmed the art renders in a rebuilt `target/release/app.exe`. That is
the standing lesson, not the CSP line: **every click-through before this one ran under `npm run
dev`**, which is precisely the configuration in which this defect is invisible. A release-shaped
change now needs a look at a *built* app, not a dev run.

**v0.1.0 was withdrawn and re-cut** (owner decision 2026-09-07). The tag was deleted from origin, the
owner deleted the draft release, and the tag was re-pushed at the fix. Deleting the draft outright
mattered: its `targetCommitish` was pinned to `f1f8915`, so publishing it would have anchored the
release to the broken commit no matter what the tag pointed at.

**The re-cut release was verified as an artifact, not as a config.** Run `34121672295` went green on
all four platforms, the new draft is anchored to `1de5cc5`, and the published
`latentCreate_0.1.0_x64_en-US.msi` was **downloaded and unpacked** (`msiexec /a`, which extracts
without installing) so the `app.exe` inside it could be read: it carries
`img-src 'self' asset: http://asset.localhost`. The NSIS `.exe` cannot be checked this way -- its
payload is compressed, so `strings` finds nothing -- which is why the MSI is the one to open. Worth
keeping as the method: a config file saying the right thing and a *shipped binary* saying the right
thing are two different claims, and this whole task exists because the first was never checked
against the second.

**Why the replacement was cheap.** The draft carried **nine** assets, not the four the T-508 entry
implies -- the four platform builds emit nine files (`.exe`, `.msi`, two `.dmg`, two `.app.tar.gz`,
`.AppImage`, `.deb`, `.rpm`), and every one of them carried the defect. Read off the live release
before it was removed, which is also where the reassuring number came from: **no asset had been
downloaded even once** (`downloadCount` 0 across all nine), so nothing defective reached anyone and
the withdrawal cost nothing but a rebuild.

### 2026-11-11 -- drift fixed; npm advisories cleared; why ComfyUI is unreachable off the dev PC

First session in two months, on a freshly wiped Windows PC (Python 3.14, Node 26.13 via nvm,
rustc 1.99, **Comfy Desktop** at `G:\Comfy-Desktop` serving `127.0.0.1:8188`, Ollama on 11434).

**Drift.** `a53251d` (**T-518**, 2026-09-09: Lyrics drops its five 720/960px caps and
`.quick-swap-panel-narrow`, so it fills the pane like Audio, Cover Art and Library) landed with no
log entry. Back-filled in Next up; its click-through (enlarge the window on Lyrics, compare to Audio)
is still owed. `01486f6` was a one-line README edit.

**npm: 5 advisories -> 0.** `npm audit` reported 2 critical (`tinypool` RCE gadget, `vitest`),
2 high (`vite` 8.2.2 / the vite 7 vitest 3 bundles: `launch-editor` command injection on Windows,
cross-origin script via dev middleware, `server.fs` bypasses; `source-map-js` DoS) and 1 moderate
(`@vitest/mocker`). **All dev/test toolchain -- none is in the packaged app's bundle.** Fixed by
vite 8.2.2 -> 8.3.8, vitest 3.2.7 -> 5.1.0, `@vitejs/plugin-react` 6.3, `@types/node` 24.19, plus
`npm audit fix` for `source-map-js`. One break: vitest 3 had been pulling Node's types into the
app's type check implicitly, and `theme.test.ts` (the one frontend file that reads the disk) relied
on it; it now carries its own `/// <reference types="node" />`, deliberately not added to tsconfig
so app code still cannot reach `fs`. Tauri npm packages were **not** bumped -- they must move in
step with the Rust crates, and none has an advisory.

**Node.** Nothing local pinned an old Node (no `.nvmrc`, no `engines`), but **CI and the release
workflow pinned `node-version: 22`** and ran `actions/checkout@v4` / `actions/setup-node@v4` on the
deprecated node20 action runtime. Now `lts/*` and `@v7` for both (v5's breaking change is
auto-caching keyed on a `packageManager` field this repo does not have). Root `package.json` gained
an `engines` floor equal to vitest 5's. Gate green with **identical counts**: create-core 206,
library 143, mcp-bridge 98, llm-bridge 35, src-tauri 130, frontend 552.

**Why the app cannot find ComfyUI on any other PC -- measured on this one.** The app's
`session.log` shows comfy-mcp starting, the MCP handshake succeeding, and then `server_info`
failing with comfy-mcp's own `ComfyCliError: comfy not found on PATH. Install comfy-cli (pip install
"comfy-cli>=1.14.0") or set the COMFY_BIN env var.` The chain is:

- **comfy-mcp 0.10.0 shells out to comfy-cli for every tool** (`env`, `which`, `run`, `templates
  ls/fetch/show`, `model download`, `workflow slots/set-slot`, `launch`) and its wheel's
  `Requires-Dist` is only `mcp`, `pydantic`, `anyio` -- **comfy-cli is not a dependency**. The dev PC
  had it installed separately; nothing in this repo says so.
- **The app's install copy is incomplete.** `ComfyError::NotInstalled` and
  `ComfyStatus::INSTALL_COMMAND` both say only `pip install comfy-mcp`, and they fire only when the
  comfy-mcp *binary* is missing. A missing comfy-cli reaches `ComfyStatus::from_error` as a tool
  error and renders **Unreachable** with a raw detail string -- no next step, against CONVENTIONS.
- **With comfy-cli present it works against Comfy Desktop.** comfy-cli 1.26.0 in a throwaway venv,
  pointed at by `COMFY_BIN`: `server_info` reports `running: true` at `127.0.0.1:8188` and finds the
  Desktop install (`selected_reason: "the only Comfy Desktop install with a ComfyUI checkout on
  disk"`), and `search_models` returns local rows. But its **workspace** is still the nonexistent
  default `~/Documents/comfy/ComfyUI` (warning `workspace_not_found`); the Desktop install is
  reported beside it, not adopted. A manually cloned or portable ComfyUI has no such detection, so
  workspace-dependent tools (model inventory, download destination, Launch) are the likely next
  failure on such a machine -- **inferred, not yet observed**, and the probable reason a
  remove-and-reinstall of ComfyUI broke the dev PC too.
- **Also inferred, not tested:** an app launched from Finder or a desktop launcher on macOS/Linux
  does not inherit the shell PATH, so a `pip --user`/pipx `comfy-mcp` in `~/.local/bin` would read
  as Not installed there even when a terminal finds it.

**ComfyUI's own HTTP API already serves what the app uses comfy-mcp for** (probed live on 0.45.2):
`/system_stats` (health, VRAM), `/object_info` (enums), `/prompt` + `/queue` + `/history` +
`/interrupt` (jobs), `/view` (outputs), `/models` and `/models/<folder>` (inventory, i.e.
readiness), `/internal/folder_paths` (the absolute model directories, i.e. a download destination,
including Desktop's shared-models root), and `/templates/index.json` (the template gallery). The
gaps a direct client would have to own: **templates are frontend-format and execution needs API
format** (comfy-cli does that conversion, including subgraphs), the slot machinery is comfy-cli's,
and download becomes the app's own HTTP fetch into a `folder_paths` directory (local only, as today).
The upside is large: **no Python, pip, comfy-mcp or comfy-cli on the user's machine at all**, and a
remote ComfyUI becomes a URL field, which is most of T-515. Recorded as **T-519** in Next up;
direction is the owner's call before any brief.

### 2026-11-11 (2) -- T-519 lanes b–g: the app talks to ComfyUI directly

**What landed.** The whole app moved off comfy-mcp onto `comfy-bridge`, and `mcp-bridge` is gone.
- **create-core:** addresses split at the first `.`; a write lands iff the input exists and holds a
  literal (a link is refused, so the old "accepted and ignored" seed trap cannot recur); the
  lossless edit and LoRA splice work on API links. The nine curated profiles ship their API
  workflows in `profiles/workflows/`, and `tests/shipped_profiles.rs` checks every address is a
  literal, every audio profile can go lossless, and every LoRA stack stays on the MODEL path.
- **src-tauri:** ComfyUI is found at the configured address, else `127.0.0.1:8188`, else `:8000`.
  `ComfyStatus` is now `not_found` / `unreachable` / `ready`. Generation records the exact graph it
  submits, the pump follows `/queue` + `/history` (cancel remembered, three misses means lost), and
  outputs come over `/view`. Install is the app's own download into the folder
  `/internal/folder_paths` names, local ComfyUI only. Import accepts Export (API) only and turns a
  saved workflow away with the menu path. **Profiles are bundled at `<resources>/profiles`**, with
  a test: CI installers had shipped none.
- **Frontend:** the ComfyUI card has an address field (blank means find it), shows version, VRAM
  and whether ComfyUI is on this computer, and has no Install or Launch step. Model Install hides
  for a remote ComfyUI, with a sentence saying why. Import copy points at Workflow > Export (API).
- **README** no longer asks for comfy-mcp.

**Verified live in the real app** (`tauri dev`, commands driven over WebView2 remote debugging,
ComfyUI Desktop 0.45.2):
- ComfyUI was found with no configuration.
- Readiness matched the files present.
- Flux generated a 768² PNG, filed as `ar-0001` with provenance.
- ACE-Step Turbo generated a 10 s FLAC (the lossless edit applied), filed as `tr-0001`.
- Cancelling a running 120 s job interrupted it, emptied the queue and filed nothing.
- An Export (API) file imported with the right role suggestions; a saved workflow was refused with
  the instruction.
- **The owner's download bug:** Install of a 3 MB file (served locally, temporary profile) landed in
  `G:\Comfy-Desktop\ComfyUI-Shared\models\loras`, and the row went Missing to Ready with no
  restart. The probe file and profile then went to the Recycle Bin.

**Not verified:** a second machine, a remote ComfyUI, a multi-GB real install, and an installer
build's bundled `profiles/`. These are the owner's click-through (Snapshot).

**Leftovers on this PC:**
- The probe outputs in ComfyUI's `output/` folder (`latentcreate_probe/`, `ComfyUI_00001_.png`,
  `audio/ACE_Step1.5_xl_turbo_00001.flac`).
- The two test items in the app's Library (`ar-0001`, `tr-0001` "Probe Track").
- The global `pip install comfy-mcp`, which nothing uses now.

All can be removed by hand.

### 2026-11-21 -- release prep: T-509 and T-510 landed, version 0.2.0

**Drift fixed at session start.** The Snapshot still said the app reaches ComfyUI "via Comfy MCP"
and listed the removed `mcp-bridge` crate; `NOTICE` said the same. All three corrected.
ARCHITECTURE.md's comfy-mcp mentions are deliberate history and were left.

**Owner report.** The current app installs clean on a new PC and finds ComfyUI; friends started
testing on 2026-11-20. That is the first half of T-519's click-through.

**What landed.**
- **T-509:** `scripts/third-party-licenses.mjs` generates `THIRD-PARTY-LICENSES.md` from
  `cargo metadata` (normal deps of `app`, all platforms: 531 crates), `package-lock.json` (8
  production packages) and `profiles/*.json` (9 model licences, marked not bundled). Identical
  texts print once. `npm run licenses:check` is now the first step of `npm run gate` and a step in
  CI's frontend job (which gained a Rust toolchain for `cargo metadata`). The file and `NOTICE`
  are bundled as installer resources.
- **T-510:** `CONTRIBUTING.md`, `.github/ISSUE_TEMPLATE/` (bug form, feature form, a link out to
  ComfyUI's tracker), `.github/pull_request_template.md`, and a README "Try it" section plus an
  updated Status ("Alpha -- early testing").
- **Version 0.2.0** in `package.json`, `app/package.json`, `tauri.conf.json`, the Cargo workspace
  and both lockfiles. Not 0.1.0 again: that tag is already on origin, and moving a tag people may
  have fetched is worse than skipping a number.

**For the owner.** Four MPL-2.0 crates come in through Tauri (`cssparser`, `selectors`,
`dtoa-short`, `option-ext`). CONVENTIONS asks for a decisions-log entry for copyleft deps; they
pre-date this session and are unavoidable with Tauri, so this is recorded as a finding, not a
decision -- confirm or reject it.

**Not done:** the rest of T-519's click-through, deleting the `v0.1.0` draft, pushing `v0.2.0`,
and checking the new assets. See the Snapshot's Order paragraph.

**Later the same day -- v0.2.0 built; CI green again.** The owner reported T-519's click-through
passed on all counts. The `v0.1.0` draft was deleted and `v0.2.0` tagged; the release workflow
built all nine assets into a draft, and the macOS `.app` and Linux `.deb` were unpacked and found
to carry `profiles/` (18 files), `NOTICE` and `THIRD-PARTY-LICENSES.md`. Waiting on it exposed
that **CI had been red on Linux and macOS since T-519 (2026-11-11)**: the
`folder_paths_desktop.json` fixture holds Windows paths, and on Unix a backslashed `PathBuf` is
one component, so `ends_with("diffusion_models")` was false. Fixed by comparing the text, and
`cargo test` now runs with `--no-fail-fast` in the gate and CI, because cargo stops at the first
failing crate and that had hidden whether anything else was broken (nothing was: all four jobs
green). The `v0.2.0` tag sits one commit before that fix; the change is test-only, so the shipped
binaries are the same either way.

### 2026-11-28 -- Send to follows the siblings to app.latentbeats.com

latent-mixing and latent-mastering moved to one origin, `app.latentbeats.com/mixing/` and
`/mastering/`, so they can hand files to each other without a server (cross-origin isolation
severs `window.opener` between two domains, and storage partitioning blocks a shared iframe).
The old `app.latentmixer.com` / `app.latentmastering.com` redirect, so v0.2.0's Send to still
lands; `sendto::target_url` and its test now name the new addresses directly. ARCHITECTURE 8
and the ROADMAP line follow. The real handoff protocol is still the siblings' to publish; the
shared origin is the first step toward it.

### 2026-11-28 -- Send to delivers the track, not a folder

Send to now opens Latent Mixing or Latent Mastering with the track already loading: `send_to`
shares the file once over loopback (`localshare.rs`, new) and opens `<app>?import=<address>`; the
page fetches it and loads it like a dropped file. `send_to` takes the track's filename-safe title
as `name` (the stem Export suggests), so the track arrives as "<title>.<ext>" and the siblings'
exports read "<title>_mixed.wav" / "<title>_mastered.wav". `uuid` (v4) became a direct dependency
for the token; it was already in the graph. Verified end to end with the real listener and both
siblings' production builds on latent-mixing's one-origin server: mastering loaded the track,
the mixer offered separate or load, a reused token reads "already picked up", and an unreachable
one says what to do. Not yet clicked through in the packaged app against the live sites.

### 2026-11-28 -- v0.3.0: the installed program was called `app`

**Owner report.** v0.2.0's installers were named right but installed `app.exe` -- Tauri names the
binary after the Cargo package (`app`), so macOS shipped `Contents/MacOS/app` and the Linux `.deb`
put `/usr/bin/app` on the PATH. Fixed with `mainBinaryName: "latentCreate"` in `tauri.conf.json`
rather than renaming the package: a `[[bin]]` named `latentCreate` trips rustc's snake-case lint
under `-D warnings`, and the package name `app` is referenced by the licence script. Pinned by
`test_installed_binary_is_named_after_the_product`, because only `tauri build` shows the name.

**Upgrades from v0.2.0** are handled by Tauri's NSIS template, read in the generated
`installer.nsi`: it records `MainBinaryName` in the uninstall key, deletes the old binary when the
name changes, and retargets Start-menu shortcuts from the old binary to the new one. Verified by
reading the template, **not** by running an upgrade install on this PC.

**Verified:** a local `tauri build` produced `target/release/latentCreate.exe`, and both the NSIS
script and the WiX source install it. `release.yml`'s draft body is now the standing tester notes
(what is needed, which file, the unsigned-build steps, the bug form), so a draft no longer opens
with one line of boilerplate.

**Version 0.3.0** -- minor, because Send to's loopback handoff (the entry above) is new behaviour
testers should try.
