# The emba CLI's JSON contract

<!-- Generated from src/cli/contract.rs and src/cli/out.rs by `cargo test --bin emba cli_docs` (`cargo xtask gen`). Don't edit. -->

A good CLI instead of an MCP server (ADR 0019): every action is a `emba` command, and every command speaks this
contract, so scripts and agents can drive Emba without scraping text. The full JSON Schema of every command's
output is in [json-schema.json](json-schema.json); the tables below list each one's top-level fields.

- **`--json` on every command.** stdout is then exactly one JSON object, `{"schema": 1, "command": "…", …}`, or for
  commands that run until stopped (or stream progress) one object per line, `{"schema": 1, "event": "…", …}`.
  Messages for people go to stderr.
- **`schema`** is the version of these shapes. It goes up when a shape changes incompatibly; fields may be added
  within a version.
- **Errors**: one object on stderr, `{"schema": 1, "error": {"code", "message", "hint", "exit"}}` (without `--json`,
  a sentence). `code` is stable (table below). A command that partly failed prints its result on stdout *and* the
  error on stderr, and exits 1.
- **Never a prompt without a terminal.** A command that would ask ("Import 240 files?") refuses with exit 4 and
  `needs_confirmation` unless given `--yes`; under `--json` it never asks. Prompts go to stderr.
- **`--dry-run` on every command that changes files, records or settings** (`-n`): the same JSON with
  `"dry_run": true`, nothing changed. Commands that change something without one say why below.
- **Settings are never changed as a side effect.** `import --photos/--videos` apply to that run only (`--save`
  keeps them); `EMBA_CONFIG=<file>` gives a script its own settings file.
- **Progress** is redrawn only on a terminal, on stderr; logs and pipes get none.
- **Secrets are never printed**: `config` hides passwords and keys, `tether` shows the camera's FTP password
  only on a terminal (or with `--show-password`) and never in JSON (nor a phone pairing code: `phone pair` and `mobile pair` are the
  commands for that); sync keys and sign-in tokens never appear.

## Exit status

| code | meaning |
|---|---|
| 0 | Done: everything asked for happened (including "nothing new to do"). |
| 1 | Failed, in part or in whole: the JSON (or the lines above) says which items; re-running retries just those. |
| 2 | Usage: unknown arguments, bad values, or a setting the command needs is missing (e.g. no library). Nothing changed. |
| 3 | Can't run here: something outside the arguments is missing or in the way (no card, no models, Lightroom has the catalog open, not signed in, no space). Nothing changed. |
| 4 | Refused: the command would have to ask (no terminal, or --json) and --yes wasn't given, or you answered no. Nothing changed. |
| 130 | Cancelled (Ctrl+C / SIGTERM): what finished is kept, the rest can be run again. |

The tool contract (docs/tools/contract.md) uses the same 0, 1, 2, 3 and 130.

## Error codes

| code | exit | meaning |
|---|---|---|
| `usage` | 2 | The arguments don't parse or don't make sense together (see --help). |
| `no_library` | 2 | No library was given and none is set: pass --library/--photos, or choose one in Emba ▸ Settings. |
| `not_a_library` | 2 | The folder isn't a Emba library (no .emba folder), or isn't plugged in. |
| `not_found` | 2 | A file, collection, person, tool or job named in the arguments doesn't exist. |
| `no_card` | 3 | No camera card is inserted (or several are, and none was named). |
| `no_space` | 3 | Not enough free space on the destination. |
| `no_hardware` | 3 | A tool can't run on this machine (missing hardware or model; the message says which). |
| `no_models` | 3 | The local AI models (or another component the command needs) aren't installed: emba components --install. |
| `catalog_open` | 3 | Lightroom has the catalog open (a .lrcat.lock beside it) and the command would change it: quit Lightroom, then run it again. |
| `not_installed` | 3 | The app the command hands photos to (Lightroom Classic, LightCraft) isn't installed here: emba editors lists what is. |
| `not_signed_in` | 3 | Not signed in to the site, or the site refused the sign-in. |
| `unreachable` | 3 | A computer or site the command needs isn't reachable. |
| `needs_confirmation` | 4 | The command would ask before changing things and can't (no terminal, or --json): pass --yes. |
| `declined` | 4 | You answered no. |
| `partly_failed` | 1 | Some items failed; the rest were done. The output lists which (re-running retries just those). |
| `failed` | 1 | The command failed; the message says why. |
| `cancelled` | 130 | Stopped by Ctrl+C or SIGTERM. |

The error object, `error`:

| field | type | |
|---|---|---|
| `code` | string | One of the codes in the table below; stable across versions. |
| `exit` | integer | The process's exit status. |
| `hint` | string or null (may be absent) | What to do about it, when there's something to do. |
| `message` | string | The sentence a person would read. |

## Commands

| command | output | writes |
|---|---|---|
| [`emba import`](#import) | one object | yes, `--dry-run` |
| [`emba organize`](#organize) | one object | yes, `--dry-run` |
| [`emba merge`](#merge) | one object | yes, `--dry-run` |
| [`emba cull`](#cull) | one object | no |
| [`emba coverage`](#coverage) | one object | yes, `--dry-run` |
| [`emba stack`](#stack) | one object | yes, `--dry-run` |
| [`emba unstack`](#unstack) | one object | yes, `--dry-run` |
| [`emba clocks list`](#clocks-list) | one object | no |
| [`emba clocks match`](#clocks-match) | one object | yes, `--dry-run` |
| [`emba clocks reset`](#clocks-reset) | one object | yes, `--dry-run` |
| [`emba profile show`](#profile-show) | one object | no |
| [`emba profile reset`](#profile-reset) | one object | yes, `--dry-run` |
| [`emba profile export`](#profile-export) | one object | yes, `--dry-run` |
| [`emba profile import`](#profile-import) | one object | yes, `--dry-run` |
| [`emba profile learn`](#profile-learn) | one object | yes, `--dry-run` |
| [`emba dust`](#dust) | one object | yes, `--dry-run` |
| [`emba picks`](#picks) | one object | yes, `--dry-run` |
| [`emba search`](#search) | one object | no |
| [`emba similar`](#similar) | one object | no |
| [`emba collections list`](#collections-list) | one object | no |
| [`emba collections add`](#collections-add) | one object | yes, `--dry-run` |
| [`emba collections show`](#collections-show) | one object | no |
| [`emba collections remove`](#collections-remove) | one object | yes, `--dry-run` |
| [`emba duplicates`](#duplicates) | one object | no |
| [`emba stats`](#stats) | one object | no |
| [`emba catalog`](#catalog) | one object | yes, no dry run: refreshes the catalog kept off the drive and re-attaches photos moved outside Emba, as the app does by itself; `reattach --dry-run` previews that part |
| [`emba reattach`](#reattach) | one object | yes, `--dry-run` |
| [`emba keywords`](#keywords) | one object | yes, `--dry-run` |
| [`emba mark`](#mark) | one object | yes, `--dry-run` |
| [`emba completions`](#completions) | one object | no |
| [`emba index`](#index) | one object | yes, no dry run: rebuilds derived data only (the AI index and taste model, faces found): safe to run again any time |
| [`emba exports-reorg`](#exports-reorg) | one object | yes, `--dry-run` |
| [`emba watch`](#watch) | JSON lines | yes, no dry run: imports each card as `import` does: run `import --dry-run` on the card to preview |
| [`emba tether`](#tether) | JSON lines | yes, no dry run: receives and files the camera's shots while it runs: that's the job |
| [`emba phone status`](#phone-status) | one object | no |
| [`emba phone pair`](#phone-pair) | one object | yes, `--dry-run` |
| [`emba phone forget`](#phone-forget) | one object | yes, `--dry-run` |
| [`emba mobile status`](#mobile-status) | one object | no |
| [`emba mobile on`](#mobile-on) | one object | yes, `--dry-run` |
| [`emba mobile off`](#mobile-off) | one object | yes, `--dry-run` |
| [`emba mobile pair`](#mobile-pair) | one object | yes, `--dry-run` |
| [`emba mobile qr`](#mobile-qr) | one object | no |
| [`emba mobile revoke`](#mobile-revoke) | one object | yes, `--dry-run` |
| [`emba mobile forget`](#mobile-forget) | one object | yes, `--dry-run` |
| [`emba setup export`](#setup-export) | one object | yes, `--dry-run` |
| [`emba setup import`](#setup-import) | one object | yes, `--dry-run` |
| [`emba watermark list`](#watermark-list) | one object | no |
| [`emba export`](#export) | one object | yes, `--dry-run` |
| [`emba watermark add`](#watermark-add) | one object | yes, `--dry-run` |
| [`emba watermark set`](#watermark-set) | one object | yes, `--dry-run` |
| [`emba watermark remove`](#watermark-remove) | one object | yes, `--dry-run` |
| [`emba watermark clear`](#watermark-clear) | one object | yes, `--dry-run` |
| [`emba segment list`](#segment-list) | one object | no |
| [`emba segment rename`](#segment-rename) | one object | yes, `--dry-run` |
| [`emba config`](#config) | one object | no |
| [`emba sync status`](#sync-status) | one object | no |
| [`emba sync role`](#sync-role) | one object | yes, `--dry-run` |
| [`emba sync serve`](#sync-serve) | JSON lines | yes, no dry run: receives travel machines' photos while it runs: that's the job |
| [`emba sync pair`](#sync-pair) | one object | yes, no dry run: pairing is the change asked for (it needs the code the main library shows) |
| [`emba sync push`](#sync-push) | one object | yes, no dry run: only sends copies; this machine's files go only with --then (or a yes on a terminal) |
| [`emba components`](#components) | one object | yes, no dry run: without --install it changes nothing: that's the preview |
| [`emba info`](#info) | one object | no |
| [`emba lens add-profile`](#lens-add-profile) | one object | yes, `--dry-run` |
| [`emba lens profiles`](#lens-profiles) | one object | no |
| [`emba lens remove-profile`](#lens-remove-profile) | one object | yes, `--dry-run` |
| [`emba tools list`](#tools-list) | one object | no |
| [`emba tools describe`](#tools-describe) | one object | no |
| [`emba tools install`](#tools-install) | JSON lines | yes, no dry run: installs into Emba's own components folder only |
| [`emba tools run`](#tools-run) | JSON lines | yes, no dry run: only writes new files next to its inputs (never changes them); --preview makes a small one in a temporary folder |
| [`emba tools check`](#tools-check) | one object | no |
| [`emba publish nexxara signin`](#publish-nexxara-signin) | JSON lines | yes, no dry run: the sign-in, kept in the keychain, is the change asked for |
| [`emba publish nexxara signout`](#publish-nexxara-signout) | one object | yes, no dry run: forgetting the sign-in is the change asked for |
| [`emba publish nexxara status`](#publish-nexxara-status) | one object | no |
| [`emba publish nexxara destinations`](#publish-nexxara-destinations) | one object | no |
| [`emba publish nexxara create-edition`](#publish-nexxara-create-edition) | one object | yes, `--dry-run` |
| [`emba publish nexxara edition-watermark`](#publish-nexxara-edition-watermark) | one object | yes, `--dry-run` |
| [`emba publish nexxara upload`](#publish-nexxara-upload) | JSON lines | yes, `--dry-run` |
| [`emba publish nexxara match`](#publish-nexxara-match) | one object | yes, `--dry-run` |
| [`emba publish nexxara jobs`](#publish-nexxara-jobs) | one object | no |
| [`emba publish nexxara live`](#publish-nexxara-live) | JSON lines | yes, `--dry-run` |
| [`emba places status`](#places-status) | one object | no |
| [`emba places lookup`](#places-lookup) | one object | no |
| [`emba places find`](#places-find) | one object | no |
| [`emba places list`](#places-list) | one object | yes, no dry run: refreshes the catalog kept off the drive, as `catalog` does; nothing in the library changes |
| [`emba places tag`](#places-tag) | one object | yes, `--dry-run` |
| [`emba people setup`](#people-setup) | one object | yes, `--dry-run` |
| [`emba people index`](#people-index) | one object | yes, no dry run: rebuilds derived data only (the AI index and taste model, faces found): safe to run again any time |
| [`emba people list`](#people-list) | one object | no |
| [`emba people name`](#people-name) | one object | yes, `--dry-run` |
| [`emba people merge`](#people-merge) | one object | yes, `--dry-run` |
| [`emba people forget`](#people-forget) | one object | yes, `--dry-run` |
| [`emba xmp`](#xmp) | one object | yes, `--dry-run` |
| [`emba lightroom import`](#lightroom-import) | one object | yes, `--dry-run` |
| [`emba edit`](#edit) | one object | no |
| [`emba editors`](#editors) | one object | no |
| [`emba look`](#look) | one object | yes, no dry run: writes only small previews into a new temporary folder (or --out); the library isn't changed |
| [`emba suggest-edit`](#suggest-edit) | one object | yes, `--dry-run` |
| [`emba suggest-studio`](#suggest-studio) | one object | yes, `--dry-run` |
| [`emba looks list`](#looks-list) | one object | no |
| [`emba looks apply`](#looks-apply) | one object | yes, `--dry-run` |
| [`emba looks save`](#looks-save) | one object | yes, `--dry-run` |
| [`emba looks rename`](#looks-rename) | one object | yes, `--dry-run` |
| [`emba looks delete`](#looks-delete) | one object | yes, `--dry-run` |
| [`emba looks favourite`](#looks-favourite) | one object | yes, `--dry-run` |
| [`emba render`](#render) | one object | yes, no dry run: writes only the JPEG named by --out; the library isn't changed |
| [`emba migrate-keepouts`](#migrate-keepouts) | one object | yes, `--dry-run` |
| [`emba suggestions`](#suggestions) | one object | no |
| [`emba apply-suggestion`](#apply-suggestion) | one object | yes, `--dry-run` |
| [`emba dismiss-suggestion`](#dismiss-suggestion) | one object | yes, `--dry-run` |
| [`emba subjects`](#subjects) | one object | yes, `--dry-run` |
| [`emba open-in`](#open-in) | one object | yes, no dry run: starts the editor with the photos; Emba changes nothing (the editor may, once you work there) |

### import

`emba import --json`: one object. `import` / `organize` under `--json`: the plan, and (unless a dry run) what happened.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `copies` | array of CopyOut | Every file that would be (dry run) or was planned to be copied/moved. |
| `dry_run` | boolean |  |
| `mode` | string | "copy" (import) or "move" (organize). |
| `result` | ImportResult or null (may be absent) | After a real run: what was done. |
| `saved_settings` | boolean | Whether --save stored --photos/--videos/switches as the app's settings. |
| `skipped` | array of SkipOut | Files left alone and why: already_imported, duplicate, companion_off, stream_off, not_selected, gone. |
| `source` | string |  |
| `streams` | array of StreamOut | Per stream ("photos", "videos"): where it goes and how much is new. |


### organize

`emba organize --json`: one object. `import` / `organize` under `--json`: the plan, and (unless a dry run) what happened.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `copies` | array of CopyOut | Every file that would be (dry run) or was planned to be copied/moved. |
| `dry_run` | boolean |  |
| `mode` | string | "copy" (import) or "move" (organize). |
| `result` | ImportResult or null (may be absent) | After a real run: what was done. |
| `saved_settings` | boolean | Whether --save stored --photos/--videos/switches as the app's settings. |
| `skipped` | array of SkipOut | Files left alone and why: already_imported, duplicate, companion_off, stream_off, not_selected, gone. |
| `source` | string |  |
| `streams` | array of StreamOut | Per stream ("photos", "videos"): where it goes and how much is new. |


### merge

`emba merge --json`: one object. `merge --json`: the plan (every move), and after a real run what happened; `undo` for --undo.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `already_organised` | integer |  |
| `days` | array of string | Library day folders that receive originals. |
| `dry_run` | boolean |  |
| `dumps` | array of string |  |
| `duplicates` | integer | Exact duplicates left where they are. |
| `export_bytes` | integer |  |
| `export_files` | integer |  |
| `exports` | string or null (may be absent) |  |
| `library` | string or null (may be absent) |  |
| `lightroom_tracked` | integer or null (may be absent) | With --lightroom: how many of the moving files the catalog has (relinked on a real run). |
| `moves` | array of CopyOut |  |
| `original_bytes` | integer |  |
| `originals` | integer |  |
| `result` | MergeResult or null (may be absent) |  |
| `undo` | UndoOut or null (may be absent) |  |
| `videos_left` | integer |  |


### cull

`emba cull --json`: one object. `cull --json`: the cull's suggestions in the app's words (Suggested, never "Pick"), beside the
marks you set yourself.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `shots` | array of ShotOut | Every shot (a RAW+JPEG pair is one shot, by its primary file), in time order. |
| `stacks` | array of StackOut | Bursts and brackets, by shot name, with the suggested best. |


### coverage

`emba coverage --json`: one object. `coverage --json`: who's covered on a day.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `day` | string |  |
| `dry_run` | boolean |  |
| `people` | array of Covered | Each name on the list, in its order (empty: the day has no list). |
| `saved` | boolean | `--names` was kept as the day's list (false on a dry run). |


### stack

`emba stack --json`: one object. `stack --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `photos` | array of string |  |
| `stack` | string or null (may be absent) | The new stack's id (null on a dry run). |
| `top` | string | The photo that stands for it. |


### unstack

`emba unstack --json`: one object. `unstack --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `photos` | array of string | The photos now (or, on a dry run, that would be) on their own. |


### clocks-list

`emba clocks list --json`: one object. `clocks list --json`: each body's offset.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `library` | string |  |
| `offsets` | object | Body (make, model, #serial) → milliseconds added to its times. |


### clocks-match

`emba clocks match --json`: one object. `clocks match --json`: the body moved and its offset now.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `before_ms` | number or null (may be absent) | Its offset before (ms; None: it had none), for Undo ([`restore`]). |
| `body` | string | The body whose clock moved. |
| `dry_run` | boolean |  |
| `library` | string |  |
| `offset_ms` | number | Its offset now (ms, added to its times; f64 on the wire). |
| `with` | string | The body it was lined up with. |


### clocks-reset

`emba clocks reset --json`: one object. `clocks reset --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `forgotten` | object | The offsets forgotten (or, on a dry run, that would be). |
| `library` | string |  |


### profile-show

`emba profile show --json`: one object. What the profile is, as Settings and the CLI show it.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `from` | string or null (may be absent) |  |
| `keep_share` | number or null (may be absent) | The share of a day it keeps (None: the default 15%). |
| `learned` | boolean | It has learned something (enough picks): suggestions follow it. |
| `learning` | boolean | Learns from this library's picks (off for an imported profile, until switched on). |
| `path` | string | The file. |
| `picks` | integer | Picks and shots it learned from. |
| `since_ms` | number or null (may be absent) | Learns only from flags set since (unix ms, f64 on the wire): after a reset. |
| `trained_on` | integer |  |


### profile-reset

`emba profile reset --json`: one object. `profile reset|export|import|learn --json`: what changed, and the profile after it.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `done` | string | What was done (or, on a dry run, would be), in words. |
| `dry_run` | boolean |  |
| `from` | string or null (may be absent) |  |
| `keep_share` | number or null (may be absent) | The share of a day it keeps (None: the default 15%). |
| `learned` | boolean | It has learned something (enough picks): suggestions follow it. |
| `learning` | boolean | Learns from this library's picks (off for an imported profile, until switched on). |
| `path` | string | The file. |
| `picks` | integer | Picks and shots it learned from. |
| `since_ms` | number or null (may be absent) | Learns only from flags set since (unix ms, f64 on the wire): after a reset. |
| `trained_on` | integer |  |


### profile-export

`emba profile export --json`: one object. `profile reset|export|import|learn --json`: what changed, and the profile after it.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `done` | string | What was done (or, on a dry run, would be), in words. |
| `dry_run` | boolean |  |
| `from` | string or null (may be absent) |  |
| `keep_share` | number or null (may be absent) | The share of a day it keeps (None: the default 15%). |
| `learned` | boolean | It has learned something (enough picks): suggestions follow it. |
| `learning` | boolean | Learns from this library's picks (off for an imported profile, until switched on). |
| `path` | string | The file. |
| `picks` | integer | Picks and shots it learned from. |
| `since_ms` | number or null (may be absent) | Learns only from flags set since (unix ms, f64 on the wire): after a reset. |
| `trained_on` | integer |  |


### profile-import

`emba profile import --json`: one object. `profile reset|export|import|learn --json`: what changed, and the profile after it.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `done` | string | What was done (or, on a dry run, would be), in words. |
| `dry_run` | boolean |  |
| `from` | string or null (may be absent) |  |
| `keep_share` | number or null (may be absent) | The share of a day it keeps (None: the default 15%). |
| `learned` | boolean | It has learned something (enough picks): suggestions follow it. |
| `learning` | boolean | Learns from this library's picks (off for an imported profile, until switched on). |
| `path` | string | The file. |
| `picks` | integer | Picks and shots it learned from. |
| `since_ms` | number or null (may be absent) | Learns only from flags set since (unix ms, f64 on the wire): after a reset. |
| `trained_on` | integer |  |


### profile-learn

`emba profile learn --json`: one object. `profile reset|export|import|learn --json`: what changed, and the profile after it.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `done` | string | What was done (or, on a dry run, would be), in words. |
| `dry_run` | boolean |  |
| `from` | string or null (may be absent) |  |
| `keep_share` | number or null (may be absent) | The share of a day it keeps (None: the default 15%). |
| `learned` | boolean | It has learned something (enough picks): suggestions follow it. |
| `learning` | boolean | Learns from this library's picks (off for an imported profile, until switched on). |
| `path` | string | The file. |
| `picks` | integer | Picks and shots it learned from. |
| `since_ms` | number or null (may be absent) | Learns only from flags set since (unix ms, f64 on the wire): after a reset. |
| `trained_on` | integer |  |


### dust

`emba dust --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `days` | array of any | Per day: each camera body's specks (sensor position, radius, depth) and the photos they show in. |
| `dry_run` | boolean |  |
| `removed` | array of RemovedOut or null (may be absent) | With --remove: the photos whose edits got (or would get) dust spots. |


### picks

`emba picks --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `exports` | integer |  |
| `record` | string or null (may be absent) | Where the export record was saved (null on a dry run). |
| `shoots` | array of ShootPicks | Per shoot (the export folder): exports, traced to an original, and the library days they came from. |
| `traced` | integer |  |


### search

`emba search --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `analysed` | integer |  |
| `clips` | integer | Clips indexed by what's in them (photo and video libraries). |
| `matches` | integer | All matches (results holds at most --limit of them). |
| `photos` | integer | Photos in the library, and of those analysed by the AI. |
| `query` | any | The query as read: the filters it became (the same object `collections add` saves). |
| `results` | array of ShotHit |  |
| `understood` | array of any | Each part of the phrase that was understood, as the app's chips show it. |


### similar

`emba similar --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `groups` | array of NearGroup | With --duplicates: groups of near-duplicates, each with the one to keep. |
| `photo` | string or null (may be absent) | Without --duplicates: the photo matched against. |
| `similar` | array of Scored | Shots like it, best first (cosine score 0–1). |


### collections-list

`emba collections list --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `collections` | array of CollectionOut |  |


### collections-add

`emba collections add --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `collection` | CollectionOut |  |
| `dry_run` | boolean |  |


### collections-show

`emba collections show --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `collection` | CollectionOut or null (may be absent) |  |
| `photos` | integer |  |
| `shots` | array of ShotHit |  |


### collections-remove

`emba collections remove --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `collection` | CollectionOut |  |
| `dry_run` | boolean |  |


### duplicates

`emba duplicates --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `exact` | array of ExactGroup | Exact copies by content, the suggested keeper first. |
| `near` | array of NearGroup | With --near: look-alikes taken close together. |
| `places` | array of string | Where it looked. |


### stats

`emba stats --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `cameras` | array of Use |  |
| `clips` | integer |  |
| `first` | string or null (may be absent) | Shot dates (`YYYY-MM-DD`), first and last. |
| `focal_lengths` | array of Use | "85 mm", most used first. |
| `keep_rate` | number or null (may be absent) |  |
| `last` | string or null (may be absent) |  |
| `lenses` | array of Use |  |
| `photos` | integer |  |
| `picks` | integer |  |
| `rejects` | integer |  |


### catalog

`emba catalog --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `files` | integer |  |
| `library` | string or null (may be absent) |  |
| `offline` | array of OfflineOut | --offline: the catalogued libraries that aren't plugged in. |
| `reattached` | ReattachOut or null (may be absent) |  |
| `shots` | integer |  |


### reattach

`emba reattach --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `ambiguous` | array of string | Left alone: the same content is in more than one file. |
| `dry_run` | boolean |  |
| `errors` | array of string |  |
| `from_sidecars` | integer | Photos that took their marks and edit from their own sidecar. |
| `moved` | array of array | State carried (or that would be) from the old path to the new one (library-relative). |
| `unknown` | array of string | Photos with edits or marks that are missing and were never seen moving. |


### keywords

`emba keywords --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `photos` | array of PhotoMeta |  |


### mark

`emba mark --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `photos` | array of MarkedOut | Each photo's marks after (or, on a dry run, as they would be). |


### completions

`emba completions --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `script` | string |  |
| `shell` | string |  |


### index

`emba index --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `backend` | string |  |
| `clips` | integer | Clips indexed by what's in them this run (frames sampled and embedded; needs ffmpeg). |
| `embedded` | integer |  |
| `seconds` | number |  |
| `tags` | array of TagsOut | --tag: each file's tags with their probability. |
| `taste` | TasteOut or null (may be absent) | The taste model, when it was (re)trained this run. |


### exports-reorg

`emba exports-reorg --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `day_renames` | array of MoveOut | With --name-days: library day folders renamed after their shoot. |
| `dry_run` | boolean |  |
| `failed` | integer |  |
| `left` | array of string | Left where they are (no date / not photos). |
| `moved` | integer |  |
| `moves` | array of MoveOut | Every file that moves (or would). |
| `relinked` | integer or null (may be absent) |  |
| `shoots` | array of ShootOut |  |
| `undo_log` | string or null (may be absent) |  |


### watch

`emba watch --json`: one object per line. One line of `watch --json`.

Besides `schema` and `event`:

| field | type | |
|---|---|---|
| `card` | string or null (may be absent) |  |
| `copied` | integer or null (may be absent) |  |
| `error` | string or null (may be absent) |  |
| `event` | string | "waiting", "card", "imported" or "error". |


### tether

`emba tether --json`: one object per line. One line of `tether --json`: "ready" (where the camera or phone connects, `message` the source:
"ftp", "usb", "phone"; never the password or pairing code), "received", "filed", "segment", "usb",
"phone" (pairings, refusals, stalled shots), "error".

Besides `schema` and `event`:

| field | type | |
|---|---|---|
| `days` | array of string or null (may be absent) |  |
| `event` | string |  |
| `file` | string or null (may be absent) |  |
| `filed` | integer or null (may be absent) |  |
| `host` | string or null (may be absent) |  |
| `message` | string or null (may be absent) |  |
| `port` | integer or null (may be absent) |  |
| `user` | string or null (may be absent) |  |


### phone-status

`emba phone status --json`: one object. `phone status`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `enabled` | boolean | Tethering is switched on in Settings. |
| `pairing_until_ms` | number or null (may be absent) | A pairing code is shown until then (milliseconds since 1970); the code itself only from `phone pair`. |
| `phones` | array of PairedPhone |  |
| `port` | integer | The port phones send to. |
| `source` | TetherSource | The source tethering uses (Settings). |


### phone-pair

`emba phone pair --json`: one object. `phone pair`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `code` | string or null (may be absent) | The 6-digit code to type in Shutterdrop (null in a dry run). |
| `dry_run` | boolean |  |
| `receiver_on` | boolean | The receiver taking it: Phone is the source and tethering is on (else run `emba tether --source phone`). |
| `until_ms` | number or null (may be absent) | It works until then (milliseconds since 1970), once. |


### phone-forget

`emba phone forget --json`: one object. `phone forget`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `forgotten` | array of PairedPhone |  |


### mobile-status

`emba mobile status --json`: one object. Settings › Phone and `emba mobile status`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `cert` | MobileCert or null (may be absent) | The certificate on disk. |
| `devices` | array of MobileDevice |  |
| `forget_pending` | array of MobileForgetPending | Computers forgotten here whose Cloudflare cleanup (tunnel, names) hasn't gone through yet: retried when the app starts and every 10 minutes while it runs. Empty almost always. |
| `host` | string or null (may be absent) | The host of `url` (None until the install id is made, when first switched on or paired). |
| `lan_url` | string or null (may be absent) | This network's address `https://<install-id>.emba.<zone>:<port>`. |
| `on` | boolean |  |
| `pairing` | MobilePairingShown or null (may be absent) |  |
| `port` | integer |  |
| `reach` | Reach | On this network, anywhere, or both. |
| `runtime` | MobileRuntime or null (may be absent) | The app's own state (None: the app isn't running it, CLI only). |
| `staging` | boolean |  |
| `tunnel_url` | string or null (may be absent) | The tunnel's address `https://emba-<install-id>.<zone>`. |
| `url` | string or null (may be absent) | What phones are given (the QR code): the tunnel's address in tunnel mode, and in Automatic unless only this network's is serving. |


### mobile-on

`emba mobile on --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `lan_url` | string or null (may be absent) | This network's address, when it's served. |
| `mode` | Reach | `auto`, `tunnel` or `lan`. |
| `on` | boolean |  |
| `tunnel_url` | string or null (may be absent) | The tunnel's address, when it runs. |
| `url` | string | What phones are given (the tunnel's address in tunnel and automatic modes). |


### mobile-off

`emba mobile off --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `lan_url` | string or null (may be absent) | This network's address, when it's served. |
| `mode` | Reach | `auto`, `tunnel` or `lan`. |
| `on` | boolean |  |
| `tunnel_url` | string or null (may be absent) | The tunnel's address, when it runs. |
| `url` | string | What phones are given (the tunnel's address in tunnel and automatic modes). |


### mobile-pair

`emba mobile pair --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `code` | string or null (may be absent) | The code to type if the camera can't scan ("7KQ2M-X9D4R"). |
| `dry_run` | boolean |  |
| `until_ms` | number or null (may be absent) |  |
| `url` | string or null (may be absent) | The address in the QR code (`https://<name>/pair#code=…`); null with --dry-run. |


### mobile-qr

`emba mobile qr --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `pairing` | boolean |  |
| `url` | string | What the QR code holds: the pairing address while a code is shown, else the library's address. |


### mobile-revoke

`emba mobile revoke --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `revoked` | array of MobileDevice |  |


### mobile-forget

`emba mobile forget --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `done` | MobileForgotten or null (may be absent) | What was done; null with --dry-run. |
| `dry_run` | boolean |  |
| `install_id` | string or null (may be absent) | The install id forgotten (or that would be); null: none was ever made. |
| `pending` | array of MobileForgetPending | Earlier forgets whose Cloudflare part is still waiting for the DNS broker (tried again first). |
| `phones` | array of MobileDevice | The phones that are (or would be) revoked. |


### setup-export

`emba setup export --json`: one object. `setup export`, `setup import`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `file` | string | The setup file. |
| `lens_profiles` | integer |  |
| `looks` | boolean |  |
| `notes` | array of string | Anything left out, in words. |
| `published` | integer | Which gallery photo each photo became. |
| `settings` | array of string | Preferences carried, or changed here. |
| `watermarks` | integer |  |


### setup-import

`emba setup import --json`: one object. `setup export`, `setup import`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `file` | string | The setup file. |
| `lens_profiles` | integer |  |
| `looks` | boolean |  |
| `notes` | array of string | Anything left out, in words. |
| `published` | integer | Which gallery photo each photo became. |
| `settings` | array of string | Preferences carried, or changed here. |
| `watermarks` | integer |  |


### watermark-list

`emba watermark list --json`: one object. `watermark list`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `folder` | string | Where Emba keeps its copies of watermark pictures. |
| `watermarks` | array of SavedWatermark | In order (numbered from 1 by `list`, `set`, `remove`); later ones are drawn over earlier ones. |


### export

`emba export --json`: one object. `export`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `failed` | integer |  |
| `folder` | string |  |
| `results` | array of ExportedOut |  |
| `skipped` | integer |  |
| `watermarks` | array of string | The names of the watermarks laid (empty with `--no-watermark` or none on). |
| `written` | integer |  |


### watermark-add

`emba watermark add --json`: one object. `watermark add`, `watermark set`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `number` | integer | Its number in the list. |
| `watermark` | SavedWatermark | The watermark added or changed (in a dry run: as it would be; a picture not copied yet). |
| `watermarks` | array of SavedWatermark | Every watermark after the change (unchanged in a dry run). |


### watermark-set

`emba watermark set --json`: one object. `watermark add`, `watermark set`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `number` | integer | Its number in the list. |
| `watermark` | SavedWatermark | The watermark added or changed (in a dry run: as it would be; a picture not copied yet). |
| `watermarks` | array of SavedWatermark | Every watermark after the change (unchanged in a dry run). |


### watermark-remove

`emba watermark remove --json`: one object. `watermark remove`, `watermark clear`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `removed` | array of SavedWatermark | What was (or would be) removed. |
| `watermarks` | array of SavedWatermark | Every watermark left. |


### watermark-clear

`emba watermark clear --json`: one object. `watermark remove`, `watermark clear`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `removed` | array of SavedWatermark | What was (or would be) removed. |
| `watermarks` | array of SavedWatermark | Every watermark left. |


### segment-list

`emba segment list --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `day` | string |  |
| `segments` | array of SegmentOut |  |


### segment-rename

`emba segment rename --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `from` | string |  |
| `to` | string |  |


### config

`emba config --json`: one object. `config`: the settings file and its contents, with secrets left out (J14-12).

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `path` | string |  |
| `settings` | any | The settings as saved, minus the tether password and sync keys ("(hidden)"). |


### sync-status

`emba sync status --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `device_id` | string |  |
| `device_name` | string |  |
| `on_network` | array of PeerOut | Main libraries answering on this network right now. |
| `paired` | array of PeerOut | Paired computers (their keys are never shown). |
| `role` | string | "main", "travel" or "none". |


### sync-role

`emba sync role --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `marks_libraries` | array of string | Main only: library folders marked as the main library's (or that would be). |
| `role` | string |  |
| `was` | string |  |


### sync-serve

`emba sync serve --json`: one object per line. `sync serve --json`, one per line: "listening" (with the pairing code), then the server's events.

Besides `schema` and `event`:

| field | type | |
|---|---|---|
| `code` | string or null (may be absent) |  |
| `detail` | any (may be absent) | The server's own event (pairing, receiving…), as the app gets it. |
| `event` | string |  |
| `port` | integer or null (may be absent) |  |


### sync-pair

`emba sync pair --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `addr` | string |  |
| `paired_with` | string |  |


### sync-push

`emba sync push --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `bytes_sent` | integer |  |
| `failed` | array of FailedFile |  |
| `freed` | FreedOut or null (may be absent) |  |
| `kept_main` | array of array | Values the main library kept because its change was newer: (path, kind). |
| `main` | string |  |
| `on_main` | integer | Files the main library now has (sent this time or already there). |
| `remaining` | integer | Not tried because the send stopped. |
| `sent` | integer |  |
| `setup` | SetupReply or null (may be absent) | What the main library took in of this computer's settings, watermarks, gallery records and collections (null: they didn't arrive). |
| `stopped` | string or null (may be absent) |  |
| `then` | string or null (may be absent) | What was freed here afterwards ("free", "recent", "keep" or null when nothing was chosen). |
| `total` | integer |  |


### components

`emba components --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `components` | array of any | Each component as the Settings sheet shows it (id, title, installed, latest, size, action, note, problem…). |
| `install` | InstallOut or null (may be absent) | With --install: what happened. |
| `nvidia` | boolean |  |


### info

`emba info --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `files` | array of FileInfo |  |
| `folders` | array of FolderInfo | For each folder given: the lenses its photos were shot with. |


### lens-add-profile

`emba lens add-profile --json`: one object. `lens add-profile`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `added` | ProfileFileOut | The file added (in a dry run: where it would go). |
| `already` | boolean | The same file was already there: nothing copied. |
| `dry_run` | boolean |  |


### lens-profiles

`emba lens profiles --json`: one object. `lens profiles`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `files` | array of ProfileFileOut | In order (numbered from 1 by `profiles` and `remove-profile`). |
| `folder` | string | Where Emba keeps them. |


### lens-remove-profile

`emba lens remove-profile --json`: one object. `lens remove-profile`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `files` | array of ProfileFileOut | Every file left. |
| `removed` | ProfileFileOut |  |


### tools-list

`emba tools list --json`: one object. `tools list --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `tools` | array of any | Each tool: id, source (null: not installed), command, name, version, hardware, cant_run_here; or for tools Emba can install: id, name, installed false, summary. |


### tools-describe

`emba tools describe --json`: one object. `tools describe --json`: the tool's own describe document (docs/tools/contract.md §1) under `describe`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `describe` | any |  |


### tools-install

`emba tools install --json`: one object per line. One line of `tools install --json`: "progress" (stage, message, or the models' download), then "end".

Besides `schema` and `event`:

| field | type | |
|---|---|---|
| `bytes` | integer or null (may be absent) |  |
| `event` | string |  |
| `installed` | string or null (may be absent) | end: the installed tool's command. |
| `message` | string or null (may be absent) |  |
| `stage` | string or null (may be absent) |  |
| `total_bytes` | integer or null (may be absent) |  |


### tools-run

`emba tools run --json`: one object per line. `tools run` lines: the tool contract's own events, passed through as the tool prints them
(docs/tools/contract.md §2: `start`, `progress`, `result`, `error`, `end`).

Besides `schema` and `event`:

| field | type | |
|---|---|---|
| `event` | string |  |


### tools-check

`emba tools check --json`: one object. `tools check --json`: the conformance report.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `check` | any |  |


### publish-nexxara-signin

`emba publish nexxara signin --json`: one object per line. `publish nexxara signin` lines: `code` (`userCode`, `verificationUri`, `verificationUriComplete`,
`expiresIn`), then `signed_in` (`account`).

Besides `schema` and `event`:

| field | type | |
|---|---|---|
| `account` | any (may be absent) |  |
| `event` | string |  |
| `userCode` | string or null (may be absent) |  |
| `verificationUriComplete` | string or null (may be absent) |  |


### publish-nexxara-signout

`emba publish nexxara signout --json`: one object. `publish nexxara signout`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `server` | string |  |
| `signed_out` | boolean |  |


### publish-nexxara-status

`emba publish nexxara status --json`: one object. `publish nexxara status`: the server and the account signed in (null: not signed in).

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `account` | any (may be absent) | `{ "email", "name", "stored": "keychain" | "file" }` or null. |
| `server` | string |  |


### publish-nexxara-destinations

`emba publish nexxara destinations --json`: one object. `publish nexxara destinations`: the galleries you may upload to, and the companies you may
create galleries in (`create-edition --company`).

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `companies` | array of Company | `{ "id" (null: no company, an event of your own), "name" }` each. |
| `destinations` | array of any | `{ "id", "group", "subgroup", "name", "date", "protected" }` each. |


### publish-nexxara-create-edition

`emba publish nexxara create-edition --json`: one object. `publish nexxara create-edition --json`: the gallery (created, or the existing one with the same
company, event and gallery names), or with `--dry-run` what would be asked for and whether it
already exists.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `company` | Company |  |
| `dry_run` | boolean |  |
| `edition` | CreatedEdition or null (may be absent) | The gallery (null with --dry-run). |
| `existing` | any (may be absent) | A gallery you can already upload to with these names (`destinations`' shape), if any. |
| `request` | NewEdition |  |
| `server` | string |  |
| `url` | string or null (may be absent) | The gallery's page, when it's among your destinations. |


### publish-nexxara-edition-watermark

`emba publish nexxara edition-watermark --json`: one object. `publish nexxara edition-watermark --json`: what was sent (an SVG goes as a PNG drawn from it)
and, unless `--dry-run`, the watermark as Nexxara stored it.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `bytes` | integer |  |
| `content_type` | string |  |
| `dry_run` | boolean |  |
| `edition` | string |  |
| `file` | string |  |
| `opacity` | number |  |
| `position` | string |  |
| `rasterised` | boolean | The file was an SVG, drawn as a PNG (Nexxara's overlay doesn't draw SVG). |
| `server` | string |  |
| `watermark` | WatermarkSet or null (may be absent) |  |


### publish-nexxara-upload

`emba publish nexxara upload --json`: one object per line. `publish nexxara upload` lines: `plan` (with `--replace` or `--dry-run`: `plan`, the gallery's
photos matched to yours, each new, replace or skip, and their counts; with `--dry-run` the only
line), `progress` (`progress`: done, total, failed, stage…) then `end` (`report`: sent,
replaced, duplicates, failed, results per photo, job id, url).

Besides `schema` and `event`:

| field | type | |
|---|---|---|
| `event` | string |  |
| `plan` | PublishPlan or null (may be absent) |  |
| `progress` | any (may be absent) |  |
| `report` | any (may be absent) |  |


### publish-nexxara-match

`emba publish nexxara match --json`: one object. Your photos matched to a gallery's (contract v1.2): each one new, replace (its file changed
since it went: a new edit) or skip (that file is there already), how it was matched, and the
counts. `upload --replace|--dry-run`'s `plan` line, and `publish nexxara match`'s answer.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `counts` | Counts |  |
| `dry_run` | boolean |  |
| `edition` | string |  |
| `gallery_photos` | integer | Photos in the gallery now. |
| `items` | array of Item |  |
| `recorded` | integer | Matches remembered for `upload --replace` (`match` without --dry-run, and `upload` for the photos it skips). |
| `replace` | boolean | Changed photos go as replacements (`--replace`; `match` plans as if). |
| `server` | string |  |


### publish-nexxara-jobs

`emba publish nexxara jobs --json`: one object. `publish nexxara jobs`: uploads that didn't finish.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `jobs` | array of any |  |


### publish-nexxara-live

`emba publish nexxara live --json`: one object per line. One line of `publish nexxara live --json`, besides `tether`'s own lines (`ready`, `received`,
`filed`…): `plan` (the gallery, what's sent and shared; with `--dry-run` the only line),
`frame` (a frame's state changed: waiting, held, queued, sending, sent, failed, with why), `problem`
(sending stopped: signed out, no access, storage full), `stopped` (the job id to `upload --resume`).

Besides `schema` and `event`:

| field | type | |
|---|---|---|
| `dry_run` | boolean or null (may be absent) |  |
| `event` | string |  |
| `frame` | LiveFrame or null (may be absent) |  |
| `job` | string or null (may be absent) |  |
| `plan` | any (may be absent) |  |
| `problem` | string or null (may be absent) |  |


### places-status

`emba places status --json`: one object. `places status --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `attribution` | string |  |
| `installed` | boolean |  |
| `places` | integer |  |
| `version` | string or null (may be absent) |  |


### places-lookup

`emba places lookup --json`: one object. `places lookup --json` and `places find --json`: the place, or null when there's none.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `place` | Place or null (may be absent) |  |


### places-find

`emba places find --json`: one object. `places lookup --json` and `places find --json`: the place, or null when there's none.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `place` | Place or null (may be absent) |  |


### places-list

`emba places list --json`: one object. `places list --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `library` | string |  |
| `located` | array of Located | The shots with a location. |
| `names` | boolean | Place names are installed (else every `place` is null). |
| `shots` | integer | Shots in the library. |


### places-tag

`emba places tag --json`: one object. `places tag --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `kept` | integer | Photos that kept the place they had (set by you, Lightroom or another app). |
| `no_gps` | integer |  |
| `no_place_near` | integer |  |
| `photos` | array of Tagging |  |
| `tagged` | integer | Photos tagged (or, on a dry run, that would be). |


### people-setup

`emba people setup --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `commercial` | boolean or null (may be absent) |  |
| `dry_run` | boolean |  |
| `enabled` | boolean |  |
| `model` | string or null (may be absent) | The identity model People uses ("ArcFace", "SFace"). |


### people-index

`emba people index --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `backend` | string |  |
| `faces` | integer |  |
| `model` | string or null (may be absent) |  |
| `note` | string or null (may be absent) |  |
| `persons` | integer |  |
| `photos` | integer |  |
| `reembedded` | integer |  |


### people-list

`emba people list --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `people` | array of PersonOut |  |


### people-name

`emba people name --json`: one object. `name`, `merge`, `forget`: who changed (or would).

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `all` | boolean | forget --all. |
| `dry_run` | boolean |  |
| `faces` | integer or null (may be absent) | forget: faces removed (or that would be). |
| `name` | string or null (may be absent) |  |
| `others` | array of integer | merge: the people folded into `person`; forget: who was forgotten. |
| `person` | integer or null (may be absent) | The person kept or changed. |


### people-merge

`emba people merge --json`: one object. `name`, `merge`, `forget`: who changed (or would).

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `all` | boolean | forget --all. |
| `dry_run` | boolean |  |
| `faces` | integer or null (may be absent) | forget: faces removed (or that would be). |
| `name` | string or null (may be absent) |  |
| `others` | array of integer | merge: the people folded into `person`; forget: who was forgotten. |
| `person` | integer or null (may be absent) | The person kept or changed. |


### people-forget

`emba people forget --json`: one object. `name`, `merge`, `forget`: who changed (or would).

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `all` | boolean | forget --all. |
| `dry_run` | boolean |  |
| `faces` | integer or null (may be absent) | forget: faces removed (or that would be). |
| `name` | string or null (may be absent) |  |
| `others` | array of integer | merge: the people folded into `person`; forget: who was forgotten. |
| `person` | integer or null (may be absent) | The person kept or changed. |


### xmp

`emba xmp --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `created` | integer |  |
| `dry_run` | boolean |  |
| `failed` | array of SkippedOut | Photos whose sidecar couldn't be read or written. |
| `in_lightroom` | integer | Photos getting a new sidecar that Lightroom's catalog already has (save their metadata there first). |
| `sidecars` | array of SidecarOut | Each sidecar created or updated (or that would be): the photo-relative path and what changed. |
| `skipped` | array of SkippedOut | Photos left alone and why. |
| `updated` | integer |  |


### lightroom-import

`emba lightroom import --json`: one object. 

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `catalog` | string |  |
| `changes` | array of ChangeOut | Values taken from Lightroom (or that would be): photo (library-relative), kind (flag, stars, label, keywords, iptc), Emba's value before, Lightroom's. |
| `collections` | array of CollectionOut |  |
| `dry_run` | boolean |  |
| `folders` | array of FolderOut | Each catalog folder and the library folder its photos were found in (null: none found). |
| `kept` | array of ChangeOut | Values Emba changed after Lightroom last touched the photo: kept as they are. |
| `library` | string |  |
| `matched` | integer |  |
| `not_in_library` | array of string | Catalog photos the library doesn't have (Lightroom's paths). Nothing is copied: import them first. |
| `notes` | array of string | Parts of the catalog that couldn't be read (left out, the rest imported). |
| `photos` | integer | Photos in the catalog (virtual copies aside), and of those found in the library. |
| `read_a_copy` | boolean | Lightroom had the catalog open, so a private copy was read. |
| `unknown_labels` | array of string | Lightroom label names Emba doesn't use (a custom label set): left out. |
| `virtual_copies` | integer |  |


### edit

`emba edit --json`: one object. `edit --json`: each photo's starting develop settings.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `photos` | array of EditRow |  |


### editors

`emba editors --json`: one object. `editors --json`: the editors installed here.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `editors` | array of Installed |  |


### look

`emba look --json`: one object. `look --json`: each frame as it looks now.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dir` | string | The folder the previews were written to. |
| `frames` | array of LookFrame |  |
| `needs_look` | array of string | With --check: the frames whose check failed (a face may be missed, or a keep-out is off), the only ones that need a human look. |


### suggest-edit

`emba suggest-edit --json`: one object. `suggest-edit --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `by` | string | "agent" (--params) or "auto" (--auto alone). |
| `check` | Check or null (may be absent) | The keep-out check of the look on this photo, after the fix (null with --no-check). |
| `dry_run` | boolean |  |
| `file` | string |  |
| `fixed` | array of Fixed | What the fix did (on by default; --no-fix): keep-outs added round heads the check found changing, or grown where one was too small; centres and radii in the cropped output. |
| `keepouts` | array of Ellipse | The look's face keep-outs in the cropped output now, for convenience (stored in the upright photo: `look.mask.keepouts`; `mask.faces` an agent sends are moved there). |
| `look` | Look | The look stored (or that would be, with --dry-run): the colour/subject half of the edit. |
| `people` | array of PersonOut | In a mask that follows the people: who the lift follows, and why (the subjects and their partners lifted, the crowd left in the falloff), at a point on each in the cropped output. Override with `--params '{"people":[{"at":[x,y],"role":"subject|partner|crowd"}]}'`. |
| `reason` | string |  |


### suggest-studio

`emba suggest-studio --json`: one object. `suggest-studio --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `cropped` | integer | Of those, how many with a crop. |
| `dry_run` | boolean |  |
| `failed` | integer |  |
| `photos` | array of StudioRow |  |
| `suggested` | integer |  |


### looks-list

`emba looks list --json`: one object. `looks list --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `file` | string | Where yours are kept. |
| `looks` | array of LookInfo | Built-in first, then yours (favourites first). |


### looks-apply

`emba looks apply --json`: one object. `looks apply --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `amount` | number | Percent of the look's change (100: as made). |
| `done` | array of LookRow |  |
| `dry_run` | boolean |  |
| `failed` | array of LookFailed | Photos it couldn't be made on, with why. |
| `look` | string |  |
| `needs_look` | array of string | The photos whose check isn't ok (a face may be missed, the lift misses part of someone): the ones to look at. |


### looks-save

`emba looks save --json`: one object. `looks save|rename|delete|favourite --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `deleted` | string or null (may be absent) | The name deleted, if any. |
| `dry_run` | boolean |  |
| `look` | LookInfo or null (may be absent) | The look as it is now (null once deleted). |


### looks-rename

`emba looks rename --json`: one object. `looks save|rename|delete|favourite --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `deleted` | string or null (may be absent) | The name deleted, if any. |
| `dry_run` | boolean |  |
| `look` | LookInfo or null (may be absent) | The look as it is now (null once deleted). |


### looks-delete

`emba looks delete --json`: one object. `looks save|rename|delete|favourite --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `deleted` | string or null (may be absent) | The name deleted, if any. |
| `dry_run` | boolean |  |
| `look` | LookInfo or null (may be absent) | The look as it is now (null once deleted). |


### looks-favourite

`emba looks favourite --json`: one object. `looks save|rename|delete|favourite --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `deleted` | string or null (may be absent) | The name deleted, if any. |
| `dry_run` | boolean |  |
| `look` | LookInfo or null (may be absent) | The look as it is now (null once deleted). |


### render

`emba render --json`: one object. `render --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `check` | Check or null (may be absent) | The keep-out check (with --suggested, or --check). |
| `colour` | Colour | The colour the raw was drawn in (--colour). |
| `denoised` | Method or null (may be absent) | How the raw was denoised (--denoise). |
| `file` | string |  |
| `gain_map` | boolean | The file carries an HDR gain map (--hdr, and the photo has light above white to show). |
| `glossy` | Report or null (may be absent) | What the studio finish did, and how its edges measure (--glossy). |
| `height` | integer |  |
| `keepouts` | array of Ellipse | The face keep-outs in the rendered frame's coordinates. |
| `out` | string |  |
| `stats` | Stats |  |
| `suggested` | boolean | Rendered with the photo's suggestion applied. |
| `width` | integer |  |


### migrate-keepouts

`emba migrate-keepouts --json`: one object. `migrate-keepouts --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `done` | array of DoneRow | Edits whose output-frame keep-outs were moved into the upright photo (or would be). |
| `dry_run` | boolean |  |


### suggestions

`emba suggestions --json`: one object. `suggestions --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `suggestions` | array of SuggestionRow |  |


### apply-suggestion

`emba apply-suggestion --json`: one object. `apply-suggestion --json` and `dismiss-suggestion --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `done` | array of DoneRow | Applied (or dismissed), with what changed in words. |
| `dry_run` | boolean |  |
| `skipped` | array of SkippedRow | Left alone, with why (stale, none). |


### dismiss-suggestion

`emba dismiss-suggestion --json`: one object. `apply-suggestion --json` and `dismiss-suggestion --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `done` | array of DoneRow | Applied (or dismissed), with what changed in words. |
| `dry_run` | boolean |  |
| `skipped` | array of SkippedRow | Left alone, with why (stale, none). |


### subjects

`emba subjects --json`: one object. `subjects --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `dry_run` | boolean |  |
| `file` | string |  |
| `set` | boolean | They were set by this run (or would be, with --dry-run). |
| `subjects` | array of Subject | The owner's subjects in the cropped output now (x, y fractions; r a share of its long edge). |


### open-in

`emba open-in --json`: one object. `open-in --json`.

Besides `schema` and `command`:

| field | type | |
|---|---|---|
| `editor` | Editor |  |
| `opened` | array of string |  |

