# 0034. The product is Emba; what Shotseer or Siftshot left on disk moves once

- Status: accepted (owner's decision, 2026-12-13)
- Date: 2026-12-13
- Amends: 0031 (a second old name), 0005 (the XMP namespace), 0025 (the phone library's names)

## Context

The product was called Siftshot until 2026-12-05 (ADR 0031), then Shotseer. The owner chose **Emba**: "ember" as
an Australian says it, the warm glow of what's still worth keeping. Checked on 2026-12-13: no live software
trademark on EMBA (the live US registration is for paper packaging machines, class 7; others are dead or for
leather goods); the `emba` crate and npm package are free; the GitHub accounts `emba` and `emba-app` are taken
(dormant); `emba.app` and `emba.dev` are parked for sale, `emba.com` and `emba.com.au` are registered.
The open-source firmware analyser EMBA (github.com/e-m-b-a/emba) shares the name and its command; the owner
accepted that (another field, and it usually runs from its own folder).

## Decision

1. **The same script, one more name.** `scripts/rename-to-emba.py` replaces `rename-to-shotseer.py`: every spelling
   of either old name becomes `emba` with its case (`EMBA_*`, `Emba`, `emba`), file names follow, and it is
   idempotent (run it again after merging a branch from before the rename, then `cargo xtask gen`). The names
   differ in length now, so lines change length; nothing depended on that.
2. **Identifiers the project owns.** `io.github.emba` and `emba.github.io` would name a GitHub account that isn't
   the project's, so the bundle id is `com.isaacrowntree.emba` (and `.e2e`, `.volumes`… under it) and Emba's own XMP
   namespace is `https://isaacrowntree.com/emba/ns/1.0/` (the tools schema's `$id` under `/emba/tools/`). The site
   is isaacrowntree.com/emba/.
3. **Both old names migrate** (`old_name::OLD`, newest first): a library's `.shotseer` or `.siftshot` → `.emba`
   (only one old folder and no `.emba`, else reported, never merged); sidecars' `shotseer:` and `siftshot:`
   properties → `emba:`, a property under several names keeping the newest; this computer's `shotseer`/`siftshot`
   folders → `emba` (the newer moves, the older is left and said), logs `Shotseer`/`Siftshot` → `Emba`, keychain
   services "Shotseer" and "Siftshot" → "Emba" (a new marker, `renamed-to-emba`, so a computer that moved from
   Siftshot moves again), the build Mac's `~/.shotseer-signing` or `~/.siftshot-signing` → `~/.emba-signing`.
4. ADR 0031 stays as written (the history of the first rename); every other ADR is rewritten to the new name.

## Consequences

- The DNS broker becomes `emba-dns-broker` at `emba-dns.zackdesign.biz`, naming `<id>.emba.<zone>` and tunnels
  `emba-<id>`, with `x-emba-*` headers. It is a new Worker: deploy it by hand before a build that uses it ships,
  then retire `shotseer-dns-broker` once no install calls it. Phones pair again at the new address.
- macOS asks again for what it granted the old bundle id (cards, local network); WebView storage starts empty.
- The GitHub repository is renamed by hand (GitHub redirects the old URL); the site moves with it.
