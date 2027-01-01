
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'emba' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'emba'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'emba' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Import a card (auto-detected if SOURCE is omitted) or any folder. --photos/--videos and the RAW/JPEG/sidecar switches apply to this run only; --save remembers them as the app''s settings')
            [CompletionResult]::new('organize', 'organize', [CompletionResultType]::ParameterValue, 'Move an existing folder (e.g. an old DCIM dump) into the dated library layout. Duplicates already in the library are left where they are and reported')
            [CompletionResult]::new('merge', 'merge', [CompletionResultType]::ParameterValue, 'Merge old camera dumps (100MSDCF, DCIM…) into the library, exports beside it, keeping a Lightroom Classic catalog pointing at everything that moves')
            [CompletionResult]::new('cull', 'cull', [CompletionResultType]::ParameterValue, 'Find stacks (bursts, brackets), blurry frames, misfires, closed eyes and soft faces in a folder; suggest picks (suggestions only: your own flags, stars and labels are listed beside them)')
            [CompletionResult]::new('coverage', 'coverage', [CompletionResultType]::ParameterValue, 'Who must appear in a shoot and who has no sharp, eyes-open keeper yet (People''s names, the cull''s eyes and focus, your picks). DAY is a library day folder; without --names, its saved list')
            [CompletionResult]::new('stack', 'stack', [CompletionResultType]::ParameterValue, 'Stack photos by hand (the first, or --top, stands for them); they leave any stack they were in')
            [CompletionResult]::new('unstack', 'unstack', [CompletionResultType]::ParameterValue, 'Take photos out of their stacks (yours, a burst, a tool''s); they stay out of automatic stacks')
            [CompletionResult]::new('clocks', 'clocks', [CompletionResultType]::ParameterValue, 'Camera clocks: line up a second body from one moment both saw, so bursts and culling work across cameras')
            [CompletionResult]::new('profile', 'profile', [CompletionResultType]::ParameterValue, 'Your culling profile (the taste model suggestions follow): show it, reset it, save it to a file or use one from another computer or a second shooter. One file, no account')
            [CompletionResult]::new('dust', 'dust', [CompletionResultType]::ParameterValue, 'Find sensor dust: per camera body, specks that stay put across a day''s photos (smooth areas only). DIR is a day folder or a library (every day in it). Results are cached in the library''s .emba')
            [CompletionResult]::new('picks', 'picks', [CompletionResultType]::ParameterValue, 'Trace exports back to their originals (your picks), report per shoot / per day, and save the export record the taste model learns from')
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Search the library as the app''s search box does: "sharp picks of Anna at the beach, 85mm, 2025" is read into filters (people, flags, stars, labels, dates, camera, focal length, sharp) and words, found in names, keywords, captions, places and text in the picture, then by what the pictures look like (the AI, when installed)')
            [CompletionResult]::new('similar', 'similar', [CompletionResultType]::ParameterValue, 'Shots that look like a photo, or with --duplicates near-duplicates across the library (alike and taken close together), each group with the one to keep')
            [CompletionResult]::new('collections', 'collections', [CompletionResultType]::ParameterValue, 'Collections: saved queries over flags, stars, labels, dates, camera, lens, text, people, and hand-picked lists (Lightroom''s collections arrive as those)')
            [CompletionResult]::new('duplicates', 'duplicates', [CompletionResultType]::ParameterValue, 'The same photo in several places: exact copies (by content) across the library, every other catalogued library that''s plugged in, and the folders or cards given; with --near, also look-alikes taken close together in the library (needs the AI index). Shows only: nothing is ever deleted')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'What the library was shot with and what was kept: cameras, lenses and focal lengths by photo count, each with its keep rate (picks among flagged photos). From the catalog; reads no photo')
            [CompletionResult]::new('catalog', 'catalog', [CompletionResultType]::ParameterValue, 'Refresh the library''s catalog (kept off the drive, for browsing it unplugged), or with --offline list the libraries that aren''t plugged in')
            [CompletionResult]::new('reattach', 'reattach', [CompletionResultType]::ParameterValue, 'Find photos moved or renamed outside Emba (Finder, Explorer) and carry their edits, marks, faces and the rest to where they are now. Exact matches by content only; the app and `catalog` do this by themselves')
            [CompletionResult]::new('keywords', 'keywords', [CompletionResultType]::ParameterValue, 'Keywords (hierarchical: "Places|Sydney") and IPTC fields of photos, written to their Lightroom sidecars')
            [CompletionResult]::new('mark', 'mark', [CompletionResultType]::ParameterValue, 'Set your own marks on photos (what P/X, 0–5 and the colour keys do in the app): a flag, stars, a colour label. The cull''s suggestions are never marks; this is how a script acts on them')
            [CompletionResult]::new('completions', 'completions', [CompletionResultType]::ParameterValue, 'Print a shell completion script (bash, zsh, fish, powershell) to stdout, e.g. `emba completions zsh > ~/.zfunc/_emba`')
            [CompletionResult]::new('index', 'index', [CompletionResultType]::ParameterValue, 'Local AI: embed the library (SigLIP 2), learn your taste from your exports and flags, tag photos')
            [CompletionResult]::new('exports-reorg', 'exports-reorg', [CompletionResultType]::ParameterValue, 'File exports as {year}/{date} {Shoot}/… (dates from the photos) and optionally name library days after the shoots exported from them. Lightroom is kept in sync')
            [CompletionResult]::new('watch', 'watch', [CompletionResultType]::ParameterValue, 'Wait for a camera card in the terminal and offer to import it (what the tray does)')
            [CompletionResult]::new('tether', 'tether', [CompletionResultType]::ParameterValue, 'Receive shots as you take them and file them like a card import, from the source chosen in Settings (or --source): the camera''s FTP transfer (Wi-Fi, LAN, USB-LAN), a camera plugged in over USB (Windows, macOS), or a phone running Shutterdrop (pair it with `emba phone pair`)')
            [CompletionResult]::new('phone', 'phone', [CompletionResultType]::ParameterValue, 'Phones as a tether source (Shutterdrop on iOS or Android): pairing and the paired phones')
            [CompletionResult]::new('mobile', 'mobile', [CompletionResultType]::ParameterValue, 'The phone library: the library on a phone on the same network, to browse and share (Settings ▸ Phone)')
            [CompletionResult]::new('segment', 'segment', [CompletionResultType]::ParameterValue, 'A day''s segments: numbered sub-folders ("01 Ceremony", "02") started while tethered, named now or later')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export photos (or the picks under a folder) to JPEGs in a folder, as the Export sheet does: each with its edit, at a size, with your watermarks that are on (unless --no-watermark). Never changes the photos or their edits')
            [CompletionResult]::new('setup', 'setup', [CompletionResultType]::ParameterValue, 'Moving a library to another computer: take along what Emba keeps outside it (which gallery photo each photo became, watermarks, lens profiles, looks, preferences). Never passwords or sign-ins')
            [CompletionResult]::new('watermark', 'watermark', [CompletionResultType]::ParameterValue, 'Your watermarks: set once (PNG, JPEG or SVG logos, or a line of text, each in its corner), laid by Export and Publish while on')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Show the saved settings and where they live (passwords and keys left out)')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Main library ⇄ travel machine over the home network (see `emba sync --help`)')
            [CompletionResult]::new('components', 'components', [CompletionResultType]::ParameterValue, 'Check for (and with --install, fetch) the latest ffmpeg, AI runtime (CUDA on NVIDIA), AI model, lens profiles, face and People models and uv. Without --install nothing changes')
            [CompletionResult]::new('lens', 'lens', [CompletionResultType]::ParameterValue, 'Your lens profiles: Adobe .lcp files from a lens maker, for lenses the lens database doesn''t know. A matching one corrects before the file''s own data and the lens database')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Show what emba reads from files: kind, shot time and where it came from, the lens and its correction; for a folder, the lenses its photos were shot with')
            [CompletionResult]::new('tools', 'tools', [CompletionResultType]::ParameterValue, 'External tools that follow Emba''s tool contract (clean-backdrop, …): list, describe, install, run, check')
            [CompletionResult]::new('publish', 'publish', [CompletionResultType]::ParameterValue, 'Publish photos to a website: Nexxara galleries (sign in, list galleries, upload picks with their metadata)')
            [CompletionResult]::new('places', 'places', [CompletionResultType]::ParameterValue, 'Where photos were taken: place names from GPS, offline (GeoNames), and tagging photos with them')
            [CompletionResult]::new('people', 'people', [CompletionResultType]::ParameterValue, 'People: faces recognised and grouped into persons, all on this computer (see `emba people --help`)')
            [CompletionResult]::new('xmp', 'xmp', [CompletionResultType]::ParameterValue, 'Write your flags and edits into the XMP sidecars Lightroom Classic reads (a library or a folder in one)')
            [CompletionResult]::new('lightroom', 'lightroom', [CompletionResultType]::ParameterValue, 'Lightroom Classic: bring a catalog''s folders, collections, flags, stars, labels, keywords and captions into a Emba library (the catalog is only read, never changed)')
            [CompletionResult]::new('edit', 'edit', [CompletionResultType]::ParameterValue, 'The develop settings a photo starts from: Emba''s edit, else Lightroom''s basic tone, white balance and crop read back from its sidecar (saved as Emba''s only once you edit). Reads only')
            [CompletionResult]::new('looks', 'looks', [CompletionResultType]::ParameterValue, 'Edit''s looks (the Looks panel): list them, apply one to photos at an amount, save an edit as a look of yours, rename, delete or favour yours')
            [CompletionResult]::new('look', 'look', [CompletionResultType]::ParameterValue, 'Editing as an agent: small previews of photos as they look now (their edit, cropped) in a temporary folder, with each frame''s crop, subjects (the owner''s marks, else detected faces, mapped into the cropped frame), exposure stats and any suggestion. Reads only')
            [CompletionResult]::new('suggest-edit', 'suggest-edit', [CompletionResultType]::ParameterValue, 'Store a suggested edit for a photo: the colour and subject half (exposure, white balance, blacks, highlight roll-off, purple/skin, vibrance, the subject mask, pop, sheen, mist and halation), never its crop. The owner applies or dismisses it in the library')
            [CompletionResult]::new('suggest-studio', 'suggest-studio', [CompletionResultType]::ParameterValue, 'Suggest the studio finish for photos of a person before a backdrop, each with a crop where the frame has room to spare: closer when they''re small in it, the camera''s shape kept, never into them. A photo the owner has cropped keeps that crop. The finished pictures are made now and kept, so the library shows them at once; the owner applies or dismisses each there. An earlier suggestion for a photo is replaced')
            [CompletionResult]::new('render', 'render', [CompletionResultType]::ParameterValue, 'Render a photo with its edit (or, with --suggested, its suggestion applied) to a JPEG, to check it')
            [CompletionResult]::new('migrate-keepouts', 'migrate-keepouts', [CompletionResultType]::ParameterValue, 'Move face keep-outs saved in the cropped output''s coordinates (edits before stream AUTOFACE) into the upright photo, through each edit''s own crop, straighten and turns: the picture is unchanged, and a later turn or crop keeps them on the faces. Reading an edit does this in memory already; this writes it')
            [CompletionResult]::new('migrate-name', 'migrate-name', [CompletionResultType]::ParameterValue, 'The product''s old name, once: a library''s state folder moved to `.emba` and its sidecars'' Emba properties moved to the new XMP namespace (only those; every other byte stays). Without a LIBRARY, this computer''s settings, data, caches, logs and keychain entries, then the libraries in Settings. The app and a release CLI do this by themselves at start')
            [CompletionResult]::new('suggestions', 'suggestions', [CompletionResultType]::ParameterValue, 'The suggested edits in a day folder (stale ones said: the crop changed since). Reads only')
            [CompletionResult]::new('apply-suggestion', 'apply-suggestion', [CompletionResultType]::ParameterValue, 'Apply suggested edits: each merged into its photo''s edit (the owner''s crop kept), as one change')
            [CompletionResult]::new('dismiss-suggestion', 'dismiss-suggestion', [CompletionResultType]::ParameterValue, 'Forget suggested edits')
            [CompletionResult]::new('subjects', 'subjects', [CompletionResultType]::ParameterValue, 'The subjects marked by hand on a photo (in its cropped frame), or set them with --set. They win over detected faces for look and suggest-edit --auto')
            [CompletionResult]::new('editors', 'editors', [CompletionResultType]::ParameterValue, 'The photo editors Emba can hand photos to (Lightroom Classic, LightCraft) and where they are installed')
            [CompletionResult]::new('open-in', 'open-in', [CompletionResultType]::ParameterValue, 'Open photos in Lightroom Classic or LightCraft, when installed')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;import' {
            [CompletionResult]::new('--photos', '--photos', [CompletionResultType]::ParameterName, 'Photo library folder for this run (--save keeps it as the app''s)')
            [CompletionResult]::new('--videos', '--videos', [CompletionResultType]::ParameterName, 'Video library folder for this run (--save keeps it as the app''s)')
            [CompletionResult]::new('--video-event', '--video-event', [CompletionResultType]::ParameterName, 'Name the new video day folders after the event, e.g. "Beach Wedding - Byron Bay" → 2026/2026-11-21 Beach Wedding - Byron Bay. Prefix "YYYY-MM-DD=" to name one day only (repeatable). Photos keep plain dated folders')
            [CompletionResult]::new('--no-photos', '--no-photos', [CompletionResultType]::ParameterName, 'Skip photos this time')
            [CompletionResult]::new('--no-videos', '--no-videos', [CompletionResultType]::ParameterName, 'Skip videos this time')
            [CompletionResult]::new('--raw-only', '--raw-only', [CompletionResultType]::ParameterName, 'RAW only: leave camera JPEGs that have a RAW twin')
            [CompletionResult]::new('--jpeg', '--jpeg', [CompletionResultType]::ParameterName, 'Keep camera JPEGs next to RAWs')
            [CompletionResult]::new('--no-sidecars', '--no-sidecars', [CompletionResultType]::ParameterName, 'Don''t copy Sony video XML sidecars')
            [CompletionResult]::new('--save', '--save', [CompletionResultType]::ParameterName, 'Remember --photos, --videos and the RAW/JPEG/sidecar switches as the app''s settings')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would happen; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?" (needed without a terminal when Settings asks to confirm)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?" (needed without a terminal when Settings asks to confirm)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;organize' {
            [CompletionResult]::new('--photos', '--photos', [CompletionResultType]::ParameterName, 'Photo library folder for this run (--save keeps it as the app''s)')
            [CompletionResult]::new('--videos', '--videos', [CompletionResultType]::ParameterName, 'Video library folder for this run (--save keeps it as the app''s)')
            [CompletionResult]::new('--video-event', '--video-event', [CompletionResultType]::ParameterName, 'Name the new video day folders after the event, e.g. "Beach Wedding - Byron Bay" → 2026/2026-11-21 Beach Wedding - Byron Bay. Prefix "YYYY-MM-DD=" to name one day only (repeatable). Photos keep plain dated folders')
            [CompletionResult]::new('--recursive', '--recursive', [CompletionResultType]::ParameterName, 'Also take files from subfolders (off by default so curated folders stay put)')
            [CompletionResult]::new('--no-photos', '--no-photos', [CompletionResultType]::ParameterName, 'Skip photos this time')
            [CompletionResult]::new('--no-videos', '--no-videos', [CompletionResultType]::ParameterName, 'Skip videos this time')
            [CompletionResult]::new('--raw-only', '--raw-only', [CompletionResultType]::ParameterName, 'RAW only: leave camera JPEGs that have a RAW twin')
            [CompletionResult]::new('--jpeg', '--jpeg', [CompletionResultType]::ParameterName, 'Keep camera JPEGs next to RAWs')
            [CompletionResult]::new('--no-sidecars', '--no-sidecars', [CompletionResultType]::ParameterName, 'Don''t copy Sony video XML sidecars')
            [CompletionResult]::new('--save', '--save', [CompletionResultType]::ParameterName, 'Remember --photos, --videos and the RAW/JPEG/sidecar switches as the app''s settings')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would move; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would move; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;merge' {
            [CompletionResult]::new('--scan', '--scan', [CompletionResultType]::ParameterName, 'Search these folders for camera dumps (e.g. --scan D:\Photos --scan F:\Photos)')
            [CompletionResult]::new('--dump', '--dump', [CompletionResultType]::ParameterName, 'Add a specific dump folder')
            [CompletionResult]::new('--named', '--named', [CompletionResultType]::ParameterName, 'Folders of originals that aren''t camera dumps (e.g. phone shots in "Sam"); their day folders keep the folder''s name')
            [CompletionResult]::new('--exports-from', '--exports-from', [CompletionResultType]::ParameterName, 'Folders of exports to move under the exports folder as they are')
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'Library for originals (default: <first --scan>\Library)')
            [CompletionResult]::new('--exports', '--exports', [CompletionResultType]::ParameterName, 'Folder for exports (default: next to the library, \Exports)')
            [CompletionResult]::new('--lightroom', '--lightroom', [CompletionResultType]::ParameterName, 'Lightroom Classic catalog (.lrcat) to keep in sync')
            [CompletionResult]::new('--undo', '--undo', [CompletionResultType]::ParameterName, 'Undo a merge using its log')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'List every planned move')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show the plan; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show the plan; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;cull' {
            [CompletionResult]::new('--no-faces', '--no-faces', [CompletionResultType]::ParameterName, 'Skip the face checks (closed eyes, soft faces)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;coverage' {
            [CompletionResult]::new('--names', '--names', [CompletionResultType]::ParameterName, 'The names, comma-separated or one per line ("Ann, Ben, Grandma")')
            [CompletionResult]::new('--save', '--save', [CompletionResultType]::ParameterName, 'Keep --names as the day''s list')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'With --save: check the names, keep nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'With --save: check the names, keep nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;stack' {
            [CompletionResult]::new('--top', '--top', [CompletionResultType]::ParameterName, 'The photo that stands for the stack (default: the first)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be stacked; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be stacked; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;unstack' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be unstacked; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be unstacked; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;clocks' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the one the first photo is in, else the photo library in Settings)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List each body''s offset')
            [CompletionResult]::new('match', 'match', [CompletionResultType]::ParameterValue, 'REFERENCE and OTHER show the same moment from two bodies: OTHER''s body clock is moved to match')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Forget every offset (each camera''s times as it wrote them). Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;clocks;list' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the one the first photo is in, else the photo library in Settings)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;clocks;match' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the one the first photo is in, else the photo library in Settings)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Work out the offset; keep nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Work out the offset; keep nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;clocks;reset' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the one the first photo is in, else the photo library in Settings)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be forgotten; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be forgotten; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;clocks;help' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List each body''s offset')
            [CompletionResult]::new('match', 'match', [CompletionResultType]::ParameterValue, 'REFERENCE and OTHER show the same moment from two bodies: OTHER''s body clock is moved to match')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Forget every offset (each camera''s times as it wrote them). Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;clocks;help;list' {
            break
        }
        'emba;clocks;help;match' {
            break
        }
        'emba;clocks;help;reset' {
            break
        }
        'emba;clocks;help;help' {
            break
        }
        'emba;profile' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show the profile: its file, what it learned from, whether it''s learning')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Forget what it learned: it learns again only from picks made from now on. Asks first')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Save the profile to FILE')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Use the profile in FILE instead of this library''s (it stays as it is until learning is switched on). Asks first')
            [CompletionResult]::new('learn', 'learn', [CompletionResultType]::ParameterValue, 'Learn from this library''s picks (on) or keep the profile as it is (off)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;profile;show' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;profile;reset' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be forgotten; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be forgotten; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;profile;export' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Check there''s a profile to save; write nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Check there''s a profile to save; write nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;profile;import' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Check the file; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Check the file; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;profile;learn' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;profile;help' {
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show the profile: its file, what it learned from, whether it''s learning')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Forget what it learned: it learns again only from picks made from now on. Asks first')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Save the profile to FILE')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Use the profile in FILE instead of this library''s (it stays as it is until learning is switched on). Asks first')
            [CompletionResult]::new('learn', 'learn', [CompletionResultType]::ParameterValue, 'Learn from this library''s picks (on) or keep the profile as it is (off)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;profile;help;show' {
            break
        }
        'emba;profile;help;reset' {
            break
        }
        'emba;profile;help;export' {
            break
        }
        'emba;profile;help;import' {
            break
        }
        'emba;profile;help;learn' {
            break
        }
        'emba;profile;help;help' {
            break
        }
        'emba;dust' {
            [CompletionResult]::new('--state', '--state', [CompletionResultType]::ParameterName, 'Keep the cache in this folder instead of the library''s .emba')
            [CompletionResult]::new('--sheet', '--sheet', [CompletionResultType]::ParameterName, 'Write an HTML sheet of every speck before and after removal into DIR (saves nothing)')
            [CompletionResult]::new('--no-save', '--no-save', [CompletionResultType]::ParameterName, 'Write no cache')
            [CompletionResult]::new('--remove', '--remove', [CompletionResultType]::ParameterName, 'Take the dust out: save each photo''s spots in its edit (spots placed by hand stay). Asks first')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'With --remove: say how many spots would go into which photos; change no edit')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'With --remove: say how many spots would go into which photos; change no edit')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'With --remove: don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'With --remove: don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;picks' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The photo library')
            [CompletionResult]::new('--exports', '--exports', [CompletionResultType]::ParameterName, 'The exports folder')
            [CompletionResult]::new('--out', '--out', [CompletionResultType]::ParameterName, 'Also write the full match list as JSON to this file')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Report only; don''t save the export record')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Report only; don''t save the export record')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;search' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'At most this many results')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;similar' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'At most this many results')
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--window', '--window', [CompletionResultType]::ParameterName, 'Duplicates: compare shots taken at most this many seconds apart')
            [CompletionResult]::new('--min', '--min', [CompletionResultType]::ParameterName, 'Duplicates: how alike (cosine, 0–1)')
            [CompletionResult]::new('--duplicates', '--duplicates', [CompletionResultType]::ParameterName, 'Near-duplicates across the library instead of shots like FILE')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;collections' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List saved collections')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Save a collection (replaces one of the same name)')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'The shots in a collection (by name or id), or in an unsaved query')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Delete a collection (by name or id)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;collections;list' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;collections;add' {
            [CompletionResult]::new('--flag', '--flag', [CompletionResultType]::ParameterName, 'Flag: pick, reject or none (repeat for any of them)')
            [CompletionResult]::new('--stars', '--stars', [CompletionResultType]::ParameterName, 'At least this many stars (1–5)')
            [CompletionResult]::new('--label', '--label', [CompletionResultType]::ParameterName, 'Colour label (repeat for any of them)')
            [CompletionResult]::new('--from', '--from', [CompletionResultType]::ParameterName, 'Shot on or after (YYYY-MM-DD)')
            [CompletionResult]::new('--to', '--to', [CompletionResultType]::ParameterName, 'Shot on or before (YYYY-MM-DD)')
            [CompletionResult]::new('--camera', '--camera', [CompletionResultType]::ParameterName, 'Camera model (repeat for any of them)')
            [CompletionResult]::new('--lens', '--lens', [CompletionResultType]::ParameterName, 'Lens name (repeat for any of them; "Unknown lens" for photos without one)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Part of the folder name')
            [CompletionResult]::new('--keyword', '--keyword', [CompletionResultType]::ParameterName, 'Keywords, any of them (a parent takes its children: "Places" matches "Places|Sydney")')
            [CompletionResult]::new('--words', '--words', [CompletionResultType]::ParameterName, 'Words to find in day/segment names, file names, keywords, captions, places and text in the picture')
            [CompletionResult]::new('--text', '--text', [CompletionResultType]::ParameterName, 'A phrase the picture should look like ("kids on the beach"; the AI)')
            [CompletionResult]::new('--person', '--person', [CompletionResultType]::ParameterName, 'A person, by number (`people list`) or name; everyone named must be in the photo')
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--sharp', '--sharp', [CompletionResultType]::ParameterName, 'Only photos the cull found sharp')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would be saved; save nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would be saved; save nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;collections;show' {
            [CompletionResult]::new('--flag', '--flag', [CompletionResultType]::ParameterName, 'Flag: pick, reject or none (repeat for any of them)')
            [CompletionResult]::new('--stars', '--stars', [CompletionResultType]::ParameterName, 'At least this many stars (1–5)')
            [CompletionResult]::new('--label', '--label', [CompletionResultType]::ParameterName, 'Colour label (repeat for any of them)')
            [CompletionResult]::new('--from', '--from', [CompletionResultType]::ParameterName, 'Shot on or after (YYYY-MM-DD)')
            [CompletionResult]::new('--to', '--to', [CompletionResultType]::ParameterName, 'Shot on or before (YYYY-MM-DD)')
            [CompletionResult]::new('--camera', '--camera', [CompletionResultType]::ParameterName, 'Camera model (repeat for any of them)')
            [CompletionResult]::new('--lens', '--lens', [CompletionResultType]::ParameterName, 'Lens name (repeat for any of them; "Unknown lens" for photos without one)')
            [CompletionResult]::new('--folder', '--folder', [CompletionResultType]::ParameterName, 'Part of the folder name')
            [CompletionResult]::new('--keyword', '--keyword', [CompletionResultType]::ParameterName, 'Keywords, any of them (a parent takes its children: "Places" matches "Places|Sydney")')
            [CompletionResult]::new('--words', '--words', [CompletionResultType]::ParameterName, 'Words to find in day/segment names, file names, keywords, captions, places and text in the picture')
            [CompletionResult]::new('--text', '--text', [CompletionResultType]::ParameterName, 'A phrase the picture should look like ("kids on the beach"; the AI)')
            [CompletionResult]::new('--person', '--person', [CompletionResultType]::ParameterName, 'A person, by number (`people list`) or name; everyone named must be in the photo')
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--sharp', '--sharp', [CompletionResultType]::ParameterName, 'Only photos the cull found sharp')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;collections;remove' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say which would go; delete nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say which would go; delete nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;collections;help' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List saved collections')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Save a collection (replaces one of the same name)')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'The shots in a collection (by name or id), or in an unsaved query')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Delete a collection (by name or id)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;collections;help;list' {
            break
        }
        'emba;collections;help;add' {
            break
        }
        'emba;collections;help;show' {
            break
        }
        'emba;collections;help;remove' {
            break
        }
        'emba;collections;help;help' {
            break
        }
        'emba;duplicates' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--near', '--near', [CompletionResultType]::ParameterName, 'Also look-alikes taken close together (needs the AI index)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;stats' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;catalog' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--offline', '--offline', [CompletionResultType]::ParameterName, 'List the catalogued libraries that aren''t plugged in, instead')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;reattach' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the saved photo library)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would be reattached; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would be reattached; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;keywords' {
            [CompletionResult]::new('--add', '--add', [CompletionResultType]::ParameterName, 'Add this keyword (repeatable; "Places|Sydney" for a hierarchy)')
            [CompletionResult]::new('--remove', '--remove', [CompletionResultType]::ParameterName, 'Remove this keyword (repeatable; any case)')
            [CompletionResult]::new('--title', '--title', [CompletionResultType]::ParameterName, 'IPTC title ("" clears it)')
            [CompletionResult]::new('--caption', '--caption', [CompletionResultType]::ParameterName, 'Caption / description ("" clears it)')
            [CompletionResult]::new('--headline', '--headline', [CompletionResultType]::ParameterName, 'Headline ("" clears it)')
            [CompletionResult]::new('--creator', '--creator', [CompletionResultType]::ParameterName, 'Creator ("" clears it)')
            [CompletionResult]::new('--copyright', '--copyright', [CompletionResultType]::ParameterName, 'Copyright notice ("" clears it)')
            [CompletionResult]::new('--location', '--location', [CompletionResultType]::ParameterName, 'Sublocation (IPTC Location; "" clears it)')
            [CompletionResult]::new('--city', '--city', [CompletionResultType]::ParameterName, 'City ("" clears it)')
            [CompletionResult]::new('--state', '--state', [CompletionResultType]::ParameterName, 'State or province ("" clears it)')
            [CompletionResult]::new('--country', '--country', [CompletionResultType]::ParameterName, 'Country ("" clears it)')
            [CompletionResult]::new('--country-code', '--country-code', [CompletionResultType]::ParameterName, 'ISO country code ("AU")')
            [CompletionResult]::new('--clear', '--clear', [CompletionResultType]::ParameterName, 'Remove every keyword first')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what each photo would have; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what each photo would have; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;mark' {
            [CompletionResult]::new('--flag', '--flag', [CompletionResultType]::ParameterName, 'pick, reject or none (clears it)')
            [CompletionResult]::new('--stars', '--stars', [CompletionResultType]::ParameterName, '0 (clears) to 5 stars')
            [CompletionResult]::new('--label', '--label', [CompletionResultType]::ParameterName, 'Red, Yellow, Green, Blue, Purple or none (clears it)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;completions' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;index' {
            [CompletionResult]::new('--exports', '--exports', [CompletionResultType]::ParameterName, 'Exports folder: your exported photos are your picks')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Embed at most this many new shots this run')
            [CompletionResult]::new('--tag', '--tag', [CompletionResultType]::ParameterName, 'Print tags for these files afterwards')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;exports-reorg' {
            [CompletionResult]::new('--exports', '--exports', [CompletionResultType]::ParameterName, 'The exports folder')
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The photo library')
            [CompletionResult]::new('--lightroom', '--lightroom', [CompletionResultType]::ParameterName, 'Lightroom Classic catalog (.lrcat) to keep in sync')
            [CompletionResult]::new('--name-days', '--name-days', [CompletionResultType]::ParameterName, 'Also rename unnamed library day folders after their shoot ("2025-06-06 Afro Kiz Festival")')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'List every planned move')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show the plan; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show the plan; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;watch' {
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Import each new card without asking')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Import each new card without asking')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tether' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Port for the camera to connect to (saved; default 2121)')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Receive from this source this time (`"source"` under `tether` in the settings does it for good)')
            [CompletionResult]::new('--show-password', '--show-password', [CompletionResultType]::ParameterName, 'Print the FTP password (shown by default only on a terminal, never in --json)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'emba;phone' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'The paired phones (name, when each last sent a shot), the port, and whether a code is shown')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Show a pairing code for Shutterdrop (6 digits, once, for 5 minutes); the receiver that''s running (Emba with Phone chosen, or `emba tether --source phone`) accepts it')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget a paired phone (by name or id), or every one with --all: its shots are refused until it pairs again. Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;phone;status' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;phone;pair' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would happen; show no code')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would happen; show no code')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;phone;forget' {
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Every paired phone')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say which phones would be forgotten; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say which phones would be forgotten; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;phone;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'The paired phones (name, when each last sent a shot), the port, and whether a code is shown')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Show a pairing code for Shutterdrop (6 digits, once, for 5 minutes); the receiver that''s running (Emba with Phone chosen, or `emba tether --source phone`) accepts it')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget a paired phone (by name or id), or every one with --all: its shots are refused until it pairs again. Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;phone;help;status' {
            break
        }
        'emba;phone;help;pair' {
            break
        }
        'emba;phone;help;forget' {
            break
        }
        'emba;phone;help;help' {
            break
        }
        'emba;mobile' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'On or off, its address, the certificate, what the app reports and the paired phones')
            [CompletionResult]::new('on', 'on', [CompletionResultType]::ParameterValue, 'Serve the library to paired phones (the app does, while it''s open)')
            [CompletionResult]::new('off', 'off', [CompletionResultType]::ParameterValue, 'Stop serving it (paired phones stay paired)')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Show a pairing QR code and code (once, for 10 minutes)')
            [CompletionResult]::new('qr', 'qr', [CompletionResultType]::ParameterValue, 'The QR code: the pairing address while a code is shown, else the library''s address')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget this computer: switch the phone library off, remove its tunnel and names at Cloudflare (through the DNS broker), revoke every paired phone, delete its keychain entries, certificate and ACME accounts, and make a new address for next time. Asks first')
            [CompletionResult]::new('revoke', 'revoke', [CompletionResultType]::ParameterValue, 'Revoke a paired phone (by name or id), or every one with --all. Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;mobile;status' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;mobile;on' {
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'How phones reach it: `auto` (the tunnel''s address, which works anywhere, also with WARP; this network''s while the tunnel isn''t up), `tunnel` (anywhere only, through Cloudflare) or `lan` (this network only). Unchanged when not given')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;mobile;off' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;mobile;pair' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would happen; show no code')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would happen; show no code')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;mobile;qr' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;mobile;forget' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be removed; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be removed; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;mobile;revoke' {
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Every paired phone')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say which phones would be revoked; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say which phones would be revoked; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;mobile;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'On or off, its address, the certificate, what the app reports and the paired phones')
            [CompletionResult]::new('on', 'on', [CompletionResultType]::ParameterValue, 'Serve the library to paired phones (the app does, while it''s open)')
            [CompletionResult]::new('off', 'off', [CompletionResultType]::ParameterValue, 'Stop serving it (paired phones stay paired)')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Show a pairing QR code and code (once, for 10 minutes)')
            [CompletionResult]::new('qr', 'qr', [CompletionResultType]::ParameterValue, 'The QR code: the pairing address while a code is shown, else the library''s address')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget this computer: switch the phone library off, remove its tunnel and names at Cloudflare (through the DNS broker), revoke every paired phone, delete its keychain entries, certificate and ACME accounts, and make a new address for next time. Asks first')
            [CompletionResult]::new('revoke', 'revoke', [CompletionResultType]::ParameterValue, 'Revoke a paired phone (by name or id), or every one with --all. Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;mobile;help;status' {
            break
        }
        'emba;mobile;help;on' {
            break
        }
        'emba;mobile;help;off' {
            break
        }
        'emba;mobile;help;pair' {
            break
        }
        'emba;mobile;help;qr' {
            break
        }
        'emba;mobile;help;forget' {
            break
        }
        'emba;mobile;help;revoke' {
            break
        }
        'emba;mobile;help;help' {
            break
        }
        'emba;segment' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List a day''s segments')
            [CompletionResult]::new('rename', 'rename', [CompletionResultType]::ParameterValue, 'Name (or rename) segment NUMBER of a day: "02" → "02 Portraits - Botanic Garden". Lightroom is kept in sync')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;segment;list' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;segment;rename' {
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'Its name ("Portraits")')
            [CompletionResult]::new('--place', '--place', [CompletionResultType]::ParameterName, 'Its place ("Botanic Garden")')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show the new folder name; rename nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show the new folder name; rename nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;segment;help' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List a day''s segments')
            [CompletionResult]::new('rename', 'rename', [CompletionResultType]::ParameterValue, 'Name (or rename) segment NUMBER of a day: "02" → "02 Portraits - Botanic Garden". Lightroom is kept in sync')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;segment;help;list' {
            break
        }
        'emba;segment;help;rename' {
            break
        }
        'emba;segment;help;help' {
            break
        }
        'emba;export' {
            [CompletionResult]::new('--picks', '--picks', [CompletionResultType]::ParameterName, 'Also the photos picked under this folder (a day, a segment or a library)')
            [CompletionResult]::new('--out', '--out', [CompletionResultType]::ParameterName, 'The folder the JPEGs go to (made if missing)')
            [CompletionResult]::new('--size', '--size', [CompletionResultType]::ParameterName, 'full, web (2560 px), sharing (2048) or a long edge in pixels')
            [CompletionResult]::new('--quality', '--quality', [CompletionResultType]::ParameterName, 'JPEG quality, 30 to 100')
            [CompletionResult]::new('--skin-from', '--skin-from', [CompletionResultType]::ParameterName, 'Well lit photos of the same person to take their skin from, so every photo has the same skin')
            [CompletionResult]::new('--sharpen', '--sharpen', [CompletionResultType]::ParameterName, 'A light sharpen for screens after resizing')
            [CompletionResult]::new('--no-watermark', '--no-watermark', [CompletionResultType]::ParameterName, 'Leave your watermarks off')
            [CompletionResult]::new('--replace', '--replace', [CompletionResultType]::ParameterName, 'Replace a file of the same name (default: keep both, `photo-2.jpg`)')
            [CompletionResult]::new('--skip-existing', '--skip-existing', [CompletionResultType]::ParameterName, 'Leave a file of the same name alone and skip that photo')
            [CompletionResult]::new('--glossy', '--glossy', [CompletionResultType]::ParameterName, 'With the studio finish (`emba render --glossy`), denoised with RawNIND: a person before a clean backdrop, in their own skin. The edges are measured, and any to look at is said')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be written; write nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be written; write nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;setup' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'On the computer the library is leaving: write its setup into the library (`.emba/setup.json`), so it goes along when the folder is copied')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'On the computer it arrives at: bring the setup in. Its preferences replace this computer''s; watermarks, lens profiles and gallery records are added. Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;setup;export' {
            [CompletionResult]::new('--out', '--out', [CompletionResultType]::ParameterName, 'Write it here instead')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would go; write nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would go; write nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;setup;import' {
            [CompletionResult]::new('--from', '--from', [CompletionResultType]::ParameterName, 'Read it from here instead')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;setup;help' {
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'On the computer the library is leaving: write its setup into the library (`.emba/setup.json`), so it goes along when the folder is copied')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'On the computer it arrives at: bring the setup in. Its preferences replace this computer''s; watermarks, lens profiles and gallery records are added. Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;setup;help;export' {
            break
        }
        'emba;setup;help;import' {
            break
        }
        'emba;setup;help;help' {
            break
        }
        'emba;watermark' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Your watermarks (numbered), whether each is on, and where Emba keeps its copies')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a watermark: a PNG (its transparency kept), JPEG or SVG (drawn sharp at each export''s size), copied into Emba''s data folder so deleting the original doesn''t lose it; or --text. It''s on (laid on every export and publish) unless --off')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Switch a watermark (by name or number) on or off, or change how it looks')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove a watermark (by name or number). Asks first')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove every watermark (exports and publishing go without). Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;watermark;list' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;watermark;add' {
            [CompletionResult]::new('--text', '--text', [CompletionResultType]::ParameterName, 'A line of text instead of a picture ("© Ana Silva 2026")')
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'What to call it (default: the file''s name, or the text)')
            [CompletionResult]::new('--corner', '--corner', [CompletionResultType]::ParameterName, 'Where it sits: bottom-right (default), bottom-left, top-left, top-right or centre')
            [CompletionResult]::new('--size', '--size', [CompletionResultType]::ParameterName, 'Its width as a share of the photo''s width, 0.02 to 0.6 (default 0.15)')
            [CompletionResult]::new('--opacity', '--opacity', [CompletionResultType]::ParameterName, '0.05 to 1 (default 0.8)')
            [CompletionResult]::new('--shadow', '--shadow', [CompletionResultType]::ParameterName, 'A soft shadow under it, so it reads on light and dark parts')
            [CompletionResult]::new('--no-shadow', '--no-shadow', [CompletionResultType]::ParameterName, 'No shadow')
            [CompletionResult]::new('--off', '--off', [CompletionResultType]::ParameterName, 'Keep it, but off until switched on')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be added; copy and change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be added; copy and change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;watermark;set' {
            [CompletionResult]::new('--corner', '--corner', [CompletionResultType]::ParameterName, 'Where it sits: bottom-right (default), bottom-left, top-left, top-right or centre')
            [CompletionResult]::new('--size', '--size', [CompletionResultType]::ParameterName, 'Its width as a share of the photo''s width, 0.02 to 0.6 (default 0.15)')
            [CompletionResult]::new('--opacity', '--opacity', [CompletionResultType]::ParameterName, '0.05 to 1 (default 0.8)')
            [CompletionResult]::new('--on', '--on', [CompletionResultType]::ParameterName, 'Lay it on exports and publishing')
            [CompletionResult]::new('--off', '--off', [CompletionResultType]::ParameterName, 'Keep it, but don''t lay it')
            [CompletionResult]::new('--shadow', '--shadow', [CompletionResultType]::ParameterName, 'A soft shadow under it, so it reads on light and dark parts')
            [CompletionResult]::new('--no-shadow', '--no-shadow', [CompletionResultType]::ParameterName, 'No shadow')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;watermark;remove' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be removed; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be removed; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;watermark;clear' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be removed; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be removed; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;watermark;help' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Your watermarks (numbered), whether each is on, and where Emba keeps its copies')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a watermark: a PNG (its transparency kept), JPEG or SVG (drawn sharp at each export''s size), copied into Emba''s data folder so deleting the original doesn''t lose it; or --text. It''s on (laid on every export and publish) unless --off')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Switch a watermark (by name or number) on or off, or change how it looks')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove a watermark (by name or number). Asks first')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove every watermark (exports and publishing go without). Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;watermark;help;list' {
            break
        }
        'emba;watermark;help;add' {
            break
        }
        'emba;watermark;help;set' {
            break
        }
        'emba;watermark;help;remove' {
            break
        }
        'emba;watermark;help;clear' {
            break
        }
        'emba;watermark;help;help' {
            break
        }
        'emba;config' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;sync' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show this computer''s role, its main library / travel machines, and main libraries on the network')
            [CompletionResult]::new('role', 'role', [CompletionResultType]::ParameterValue, 'Make this computer the main library (others send to it) or a travel machine, or neither')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Main library: serve travel machines (and show a pairing code) until Ctrl+C')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Travel machine: pair with a main library using the code it shows')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Travel machine: send everything new to the main library, then (if you say so) free the space')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;sync;status' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;sync;role' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'emba;sync;serve' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;sync;pair' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;sync;push' {
            [CompletionResult]::new('--then', '--then', [CompletionResultType]::ParameterName, 'Then free this machine''s verified copies: free, recent, or keep. Without it, a terminal is asked; with no terminal nothing is freed')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'emba;sync;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show this computer''s role, its main library / travel machines, and main libraries on the network')
            [CompletionResult]::new('role', 'role', [CompletionResultType]::ParameterValue, 'Make this computer the main library (others send to it) or a travel machine, or neither')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Main library: serve travel machines (and show a pairing code) until Ctrl+C')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Travel machine: pair with a main library using the code it shows')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Travel machine: send everything new to the main library, then (if you say so) free the space')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;sync;help;status' {
            break
        }
        'emba;sync;help;role' {
            break
        }
        'emba;sync;help;serve' {
            break
        }
        'emba;sync;help;pair' {
            break
        }
        'emba;sync;help;push' {
            break
        }
        'emba;sync;help;help' {
            break
        }
        'emba;components' {
            [CompletionResult]::new('--only', '--only', [CompletionResultType]::ParameterName, 'Only this component (an id from the list: ffmpeg, ai-runtime, ai-model, lensfun, face-models, …)')
            [CompletionResult]::new('--install', '--install', [CompletionResultType]::ParameterName, 'Download and install what''s missing or out of date')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;lens' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add-profile', 'add-profile', [CompletionResultType]::ParameterValue, 'Add a lens profile (an Adobe .lcp, as lens makers ship them), copied into Emba''s data folder. It''s used for photos taken with that lens: a raw profile when developing from raw, a JPEG one for what the camera rendered')
            [CompletionResult]::new('profiles', 'profiles', [CompletionResultType]::ParameterValue, 'Your lens profiles (numbered), what each covers, and where Emba keeps them')
            [CompletionResult]::new('remove-profile', 'remove-profile', [CompletionResultType]::ParameterValue, 'Remove a lens profile file (by number or file name). Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;lens;add-profile' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Check it and say what would be added; copy nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Check it and say what would be added; copy nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;lens;profiles' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;lens;remove-profile' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be removed; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be removed; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;lens;help' {
            [CompletionResult]::new('add-profile', 'add-profile', [CompletionResultType]::ParameterValue, 'Add a lens profile (an Adobe .lcp, as lens makers ship them), copied into Emba''s data folder. It''s used for photos taken with that lens: a raw profile when developing from raw, a JPEG one for what the camera rendered')
            [CompletionResult]::new('profiles', 'profiles', [CompletionResultType]::ParameterValue, 'Your lens profiles (numbered), what each covers, and where Emba keeps them')
            [CompletionResult]::new('remove-profile', 'remove-profile', [CompletionResultType]::ParameterValue, 'Remove a lens profile file (by number or file name). Asks first')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;lens;help;add-profile' {
            break
        }
        'emba;lens;help;profiles' {
            break
        }
        'emba;lens;help;remove-profile' {
            break
        }
        'emba;lens;help;help' {
            break
        }
        'emba;info' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tools' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Tools that can run here, and the ones Emba can install')
            [CompletionResult]::new('describe', 'describe', [CompletionResultType]::ParameterValue, 'What a tool takes, its parameters and presets, and what hardware it can use here')
            [CompletionResult]::new('install', 'install', [CompletionResultType]::ParameterValue, 'Install (or update) a known tool through the uv component, then download its models')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Run a tool over photos; outputs are new files next to them, recorded against their originals')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'The tool contract''s conformance check: describe, a preview, a run, a cancel')
            [CompletionResult]::new('fake', 'fake', [CompletionResultType]::ParameterValue, 'Emba''s own test tool (follows the contract; for tests)')
            [CompletionResult]::new('fake-masks', 'fake-masks', [CompletionResultType]::ParameterValue, 'A stand-in for the person cut-out worker (`masks::fake`; for tests)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;tools;list' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tools;describe' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tools;install' {
            [CompletionResult]::new('--from', '--from', [CompletionResultType]::ParameterName, 'Install from this local checkout or git URL instead of the pinned revision')
            [CompletionResult]::new('--no-prepare', '--no-prepare', [CompletionResultType]::ParameterName, 'Don''t download the tool''s models now (the first run will)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tools;run' {
            [CompletionResult]::new('--params', '--params', [CompletionResultType]::ParameterName, 'Parameters as a JSON object file')
            [CompletionResult]::new('--set', '--set', [CompletionResultType]::ParameterName, 'One parameter: --set lift=80 (repeatable; over --params and --preset)')
            [CompletionResult]::new('--preset', '--preset', [CompletionResultType]::ParameterName, 'Start from one of the tool''s presets')
            [CompletionResult]::new('--out', '--out', [CompletionResultType]::ParameterName, 'Write outputs into this folder instead of next to the inputs')
            [CompletionResult]::new('--preview', '--preview', [CompletionResultType]::ParameterName, 'A small output in a temporary folder, for a before/after look')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tools;check' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tools;fake' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tools;fake-masks' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;tools;help' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Tools that can run here, and the ones Emba can install')
            [CompletionResult]::new('describe', 'describe', [CompletionResultType]::ParameterValue, 'What a tool takes, its parameters and presets, and what hardware it can use here')
            [CompletionResult]::new('install', 'install', [CompletionResultType]::ParameterValue, 'Install (or update) a known tool through the uv component, then download its models')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Run a tool over photos; outputs are new files next to them, recorded against their originals')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'The tool contract''s conformance check: describe, a preview, a run, a cancel')
            [CompletionResult]::new('fake', 'fake', [CompletionResultType]::ParameterValue, 'Emba''s own test tool (follows the contract; for tests)')
            [CompletionResult]::new('fake-masks', 'fake-masks', [CompletionResultType]::ParameterValue, 'A stand-in for the person cut-out worker (`masks::fake`; for tests)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;tools;help;list' {
            break
        }
        'emba;tools;help;describe' {
            break
        }
        'emba;tools;help;install' {
            break
        }
        'emba;tools;help;run' {
            break
        }
        'emba;tools;help;check' {
            break
        }
        'emba;tools;help;fake' {
            break
        }
        'emba;tools;help;fake-masks' {
            break
        }
        'emba;tools;help;help' {
            break
        }
        'emba;publish' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('nexxara', 'nexxara', [CompletionResultType]::ParameterValue, 'Nexxara: event galleries (https://nexxara.media unless --server or Settings say otherwise)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;publish;nexxara' {
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('signin', 'signin', [CompletionResultType]::ParameterValue, 'Sign in: shows a code to approve on Nexxara (opens it in the browser); the token goes in the keychain')
            [CompletionResult]::new('signout', 'signout', [CompletionResultType]::ParameterValue, 'Forget the sign-in on this computer (revoke it in your Nexxara profile''s Connected apps)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Who you''re signed in as')
            [CompletionResult]::new('destinations', 'destinations', [CompletionResultType]::ParameterValue, 'The galleries (company › event › edition) you can upload to, and the companies you can create galleries in')
            [CompletionResult]::new('create-edition', 'create-edition', [CompletionResultType]::ParameterValue, 'Create a gallery (and its event, if the company has none by that name) to upload to. Asking again with the same company, event and gallery names gives back the same gallery')
            [CompletionResult]::new('edition-watermark', 'edition-watermark', [CompletionResultType]::ParameterValue, 'Set a gallery''s own watermark, drawn by Nexxara on what it serves (PNG, JPEG, WebP; an SVG is drawn as a PNG first)')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload photos (or the picks under a folder) to a gallery, with the metadata you allow. Resumable. With --replace, photos already in the gallery (by Emba''s record of what it sent, else by file name) whose file changed (a new edit) take over their gallery photo instead of arriving as new ones; unchanged ones are skipped')
            [CompletionResult]::new('match', 'match', [CompletionResultType]::ParameterValue, 'Match local photos to the photos already in a gallery (Emba''s record of what it sent, else the file name: DSC01019.ARW went as DSC01019.jpg) and remember the matches, so `upload --replace` knows which gallery photo each one is. Says, per photo, whether it changed since (replace) or not (skip)')
            [CompletionResult]::new('jobs', 'jobs', [CompletionResultType]::ParameterValue, 'Uploads that didn''t finish (to --resume)')
            [CompletionResult]::new('live', 'live', [CompletionResultType]::ParameterValue, 'Publish while tethering: receive shots as `tether` does and send each frame you pick (in Emba or with `mark --flag pick`) to a gallery. A frame not picked never goes, and nothing sent is taken back. Uses the job, retries and resume of `upload`: what''s left when you stop resumes with `upload --resume`')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;publish;nexxara;signin' {
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('--no-browser', '--no-browser', [CompletionResultType]::ParameterName, 'Only print the address; don''t open a browser')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;signout' {
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;status' {
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;destinations' {
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;create-edition' {
            [CompletionResult]::new('--company', '--company', [CompletionResultType]::ParameterName, 'The company: its id or name (from `destinations`), or "none" for an event of your own. Without it, your one company if you have exactly one')
            [CompletionResult]::new('--event', '--event', [CompletionResultType]::ParameterName, 'The event''s name (reused if the company has one by that name)')
            [CompletionResult]::new('--event-id', '--event-id', [CompletionResultType]::ParameterName, 'An existing event''s id instead of its name')
            [CompletionResult]::new('--edition', '--edition', [CompletionResultType]::ParameterName, 'The gallery''s name ("Day 1")')
            [CompletionResult]::new('--starts', '--starts', [CompletionResultType]::ParameterName, 'Its first day (YYYY-MM-DD or an ISO date-time; default today)')
            [CompletionResult]::new('--ends', '--ends', [CompletionResultType]::ParameterName, 'Its last day (default: the first)')
            [CompletionResult]::new('--timezone', '--timezone', [CompletionResultType]::ParameterName, 'The gallery''s timezone for capture times (IANA, e.g. Australia/Sydney)')
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be created (and whether it exists already); create nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be created (and whether it exists already); create nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask before creating (needed without a terminal)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask before creating (needed without a terminal)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;edition-watermark' {
            [CompletionResult]::new('--edition', '--edition', [CompletionResultType]::ParameterName, 'The gallery''s id (from `destinations` or `create-edition`)')
            [CompletionResult]::new('--position', '--position', [CompletionResultType]::ParameterName, 'Where it goes')
            [CompletionResult]::new('--opacity', '--opacity', [CompletionResultType]::ParameterName, '0 (invisible) to 1')
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Check the picture and say what would be sent; send nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Check the picture and say what would be sent; send nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;upload' {
            [CompletionResult]::new('--edition', '--edition', [CompletionResultType]::ParameterName, 'The gallery''s id (from `destinations`)')
            [CompletionResult]::new('--picks', '--picks', [CompletionResultType]::ParameterName, 'Also the photos picked under this folder (a day, a segment or a library)')
            [CompletionResult]::new('--send', '--send', [CompletionResultType]::ParameterName, 'What goes: original (as it is; a RAW as its JPEG, else rendered), full (rendered with its edit), web (2560 px)')
            [CompletionResult]::new('--resume', '--resume', [CompletionResultType]::ParameterName, 'Carry on with an interrupted upload (its id from `jobs` or the end of the run)')
            [CompletionResult]::new('--bracket', '--bracket', [CompletionResultType]::ParameterName, 'Put every photo in this bracket in the gallery (photos named in --brackets go in theirs)')
            [CompletionResult]::new('--brackets', '--brackets', [CompletionResultType]::ParameterName, 'A JSON object of file → bracket name (or {"name", "key", "order"}) deciding each photo''s bracket; its files are uploaded too. Relative paths are from the manifest''s folder')
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('--no-time', '--no-time', [CompletionResultType]::ParameterName, 'Don''t send the capture time')
            [CompletionResult]::new('--no-keywords', '--no-keywords', [CompletionResultType]::ParameterName, 'Don''t send keywords')
            [CompletionResult]::new('--share-names', '--share-names', [CompletionResultType]::ParameterName, 'Send the names of the people in each photo (People; off unless asked for)')
            [CompletionResult]::new('--no-quality', '--no-quality', [CompletionResultType]::ParameterName, 'Don''t send quality scores')
            [CompletionResult]::new('--no-faces', '--no-faces', [CompletionResultType]::ParameterName, 'Don''t send face counts and boxes')
            [CompletionResult]::new('--no-captions', '--no-captions', [CompletionResultType]::ParameterName, 'Don''t send titles and captions')
            [CompletionResult]::new('--no-ai', '--no-ai', [CompletionResultType]::ParameterName, 'Don''t let Nexxara''s AI describe what Emba didn''t send')
            [CompletionResult]::new('--watermark', '--watermark', [CompletionResultType]::ParameterName, 'Lay your watermarks that are on (`emba watermark list`) on the JPEGs Emba renders (full, web; an original goes as it is)')
            [CompletionResult]::new('--replace', '--replace', [CompletionResultType]::ParameterName, 'Send a changed photo already in the gallery as a replacement: it keeps its place, id, brackets (unless --bracket/--brackets name one: it moves there) and downloads')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Read the gallery and say what would go (new, replace, skip); send nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Read the gallery and say what would go (new, replace, skip); send nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;match' {
            [CompletionResult]::new('--edition', '--edition', [CompletionResultType]::ParameterName, 'The gallery''s id (from `destinations`)')
            [CompletionResult]::new('--picks', '--picks', [CompletionResultType]::ParameterName, 'The photos picked under this folder (a day, a segment or a library)')
            [CompletionResult]::new('--send', '--send', [CompletionResultType]::ParameterName, 'How they''re sent (as for `upload`: it decides whether a photo changed)')
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('--watermark', '--watermark', [CompletionResultType]::ParameterName, 'They''re sent with your watermarks (as `upload --watermark`)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what matches; remember nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what matches; remember nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;jobs' {
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;publish;nexxara;live' {
            [CompletionResult]::new('--edition', '--edition', [CompletionResultType]::ParameterName, 'The gallery''s id (from `destinations`)')
            [CompletionResult]::new('--send', '--send', [CompletionResultType]::ParameterName, 'What goes: original (as it is; a RAW as its JPEG, else rendered), full (rendered with its edit), web (2560 px)')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Receive from this source this time (as `tether --source`)')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Port for the camera to connect to (as `tether --port`)')
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Nexxara''s address (default: Settings, else production)')
            [CompletionResult]::new('--no-time', '--no-time', [CompletionResultType]::ParameterName, 'Don''t send the capture time')
            [CompletionResult]::new('--no-keywords', '--no-keywords', [CompletionResultType]::ParameterName, 'Don''t send keywords')
            [CompletionResult]::new('--share-names', '--share-names', [CompletionResultType]::ParameterName, 'Send the names of the people in each photo (People; off unless asked for)')
            [CompletionResult]::new('--no-quality', '--no-quality', [CompletionResultType]::ParameterName, 'Don''t send quality scores')
            [CompletionResult]::new('--no-faces', '--no-faces', [CompletionResultType]::ParameterName, 'Don''t send face counts and boxes')
            [CompletionResult]::new('--no-captions', '--no-captions', [CompletionResultType]::ParameterName, 'Don''t send titles and captions')
            [CompletionResult]::new('--no-ai', '--no-ai', [CompletionResultType]::ParameterName, 'Don''t let Nexxara''s AI describe what Emba didn''t send')
            [CompletionResult]::new('--watermark', '--watermark', [CompletionResultType]::ParameterName, 'Lay your watermarks that are on (`emba watermark list`) on the JPEGs Emba renders (full, web; an original goes as it is)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Check the sign-in and the gallery and say what would happen; receive and send nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Check the sign-in and the gallery and say what would happen; receive and send nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask before publishing to the gallery (needed without a terminal)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask before publishing to the gallery (needed without a terminal)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'emba;publish;nexxara;help' {
            [CompletionResult]::new('signin', 'signin', [CompletionResultType]::ParameterValue, 'Sign in: shows a code to approve on Nexxara (opens it in the browser); the token goes in the keychain')
            [CompletionResult]::new('signout', 'signout', [CompletionResultType]::ParameterValue, 'Forget the sign-in on this computer (revoke it in your Nexxara profile''s Connected apps)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Who you''re signed in as')
            [CompletionResult]::new('destinations', 'destinations', [CompletionResultType]::ParameterValue, 'The galleries (company › event › edition) you can upload to, and the companies you can create galleries in')
            [CompletionResult]::new('create-edition', 'create-edition', [CompletionResultType]::ParameterValue, 'Create a gallery (and its event, if the company has none by that name) to upload to. Asking again with the same company, event and gallery names gives back the same gallery')
            [CompletionResult]::new('edition-watermark', 'edition-watermark', [CompletionResultType]::ParameterValue, 'Set a gallery''s own watermark, drawn by Nexxara on what it serves (PNG, JPEG, WebP; an SVG is drawn as a PNG first)')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload photos (or the picks under a folder) to a gallery, with the metadata you allow. Resumable. With --replace, photos already in the gallery (by Emba''s record of what it sent, else by file name) whose file changed (a new edit) take over their gallery photo instead of arriving as new ones; unchanged ones are skipped')
            [CompletionResult]::new('match', 'match', [CompletionResultType]::ParameterValue, 'Match local photos to the photos already in a gallery (Emba''s record of what it sent, else the file name: DSC01019.ARW went as DSC01019.jpg) and remember the matches, so `upload --replace` knows which gallery photo each one is. Says, per photo, whether it changed since (replace) or not (skip)')
            [CompletionResult]::new('jobs', 'jobs', [CompletionResultType]::ParameterValue, 'Uploads that didn''t finish (to --resume)')
            [CompletionResult]::new('live', 'live', [CompletionResultType]::ParameterValue, 'Publish while tethering: receive shots as `tether` does and send each frame you pick (in Emba or with `mark --flag pick`) to a gallery. A frame not picked never goes, and nothing sent is taken back. Uses the job, retries and resume of `upload`: what''s left when you stop resumes with `upload --resume`')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;publish;nexxara;help;signin' {
            break
        }
        'emba;publish;nexxara;help;signout' {
            break
        }
        'emba;publish;nexxara;help;status' {
            break
        }
        'emba;publish;nexxara;help;destinations' {
            break
        }
        'emba;publish;nexxara;help;create-edition' {
            break
        }
        'emba;publish;nexxara;help;edition-watermark' {
            break
        }
        'emba;publish;nexxara;help;upload' {
            break
        }
        'emba;publish;nexxara;help;match' {
            break
        }
        'emba;publish;nexxara;help;jobs' {
            break
        }
        'emba;publish;nexxara;help;live' {
            break
        }
        'emba;publish;nexxara;help;help' {
            break
        }
        'emba;publish;help' {
            [CompletionResult]::new('nexxara', 'nexxara', [CompletionResultType]::ParameterValue, 'Nexxara: event galleries (https://nexxara.media unless --server or Settings say otherwise)')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;publish;help;nexxara' {
            [CompletionResult]::new('signin', 'signin', [CompletionResultType]::ParameterValue, 'Sign in: shows a code to approve on Nexxara (opens it in the browser); the token goes in the keychain')
            [CompletionResult]::new('signout', 'signout', [CompletionResultType]::ParameterValue, 'Forget the sign-in on this computer (revoke it in your Nexxara profile''s Connected apps)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Who you''re signed in as')
            [CompletionResult]::new('destinations', 'destinations', [CompletionResultType]::ParameterValue, 'The galleries (company › event › edition) you can upload to, and the companies you can create galleries in')
            [CompletionResult]::new('create-edition', 'create-edition', [CompletionResultType]::ParameterValue, 'Create a gallery (and its event, if the company has none by that name) to upload to. Asking again with the same company, event and gallery names gives back the same gallery')
            [CompletionResult]::new('edition-watermark', 'edition-watermark', [CompletionResultType]::ParameterValue, 'Set a gallery''s own watermark, drawn by Nexxara on what it serves (PNG, JPEG, WebP; an SVG is drawn as a PNG first)')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload photos (or the picks under a folder) to a gallery, with the metadata you allow. Resumable. With --replace, photos already in the gallery (by Emba''s record of what it sent, else by file name) whose file changed (a new edit) take over their gallery photo instead of arriving as new ones; unchanged ones are skipped')
            [CompletionResult]::new('match', 'match', [CompletionResultType]::ParameterValue, 'Match local photos to the photos already in a gallery (Emba''s record of what it sent, else the file name: DSC01019.ARW went as DSC01019.jpg) and remember the matches, so `upload --replace` knows which gallery photo each one is. Says, per photo, whether it changed since (replace) or not (skip)')
            [CompletionResult]::new('jobs', 'jobs', [CompletionResultType]::ParameterValue, 'Uploads that didn''t finish (to --resume)')
            [CompletionResult]::new('live', 'live', [CompletionResultType]::ParameterValue, 'Publish while tethering: receive shots as `tether` does and send each frame you pick (in Emba or with `mark --flag pick`) to a gallery. A frame not picked never goes, and nothing sent is taken back. Uses the job, retries and resume of `upload`: what''s left when you stop resumes with `upload --resume`')
            break
        }
        'emba;publish;help;nexxara;signin' {
            break
        }
        'emba;publish;help;nexxara;signout' {
            break
        }
        'emba;publish;help;nexxara;status' {
            break
        }
        'emba;publish;help;nexxara;destinations' {
            break
        }
        'emba;publish;help;nexxara;create-edition' {
            break
        }
        'emba;publish;help;nexxara;edition-watermark' {
            break
        }
        'emba;publish;help;nexxara;upload' {
            break
        }
        'emba;publish;help;nexxara;match' {
            break
        }
        'emba;publish;help;nexxara;jobs' {
            break
        }
        'emba;publish;help;nexxara;live' {
            break
        }
        'emba;publish;help;help' {
            break
        }
        'emba;places' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Whether place names are installed, which version and how many places')
            [CompletionResult]::new('lookup', 'lookup', [CompletionResultType]::ParameterValue, 'The place nearest a latitude and longitude (decimal degrees; south and west negative)')
            [CompletionResult]::new('find', 'find', [CompletionResultType]::ParameterValue, 'A place by name ("Lisbon", "São Paulo"): the most populous of that name')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Shots with a location and the place nearest each (from the library''s catalog)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Write each photo''s place (City, State, Country, Country Code) into the library and its Lightroom sidecar, from its GPS. A place you, Lightroom or another app set is never replaced')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;places;status' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;places;lookup' {
            [CompletionResult]::new('--km', '--km', [CompletionResultType]::ParameterName, 'Only places this close, km')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;places;find' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;places;list' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The library (default: the photo library in Settings)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;places;tag' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be tagged; write nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be tagged; write nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;places;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Whether place names are installed, which version and how many places')
            [CompletionResult]::new('lookup', 'lookup', [CompletionResultType]::ParameterValue, 'The place nearest a latitude and longitude (decimal degrees; south and west negative)')
            [CompletionResult]::new('find', 'find', [CompletionResultType]::ParameterValue, 'A place by name ("Lisbon", "São Paulo"): the most populous of that name')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Shots with a location and the place nearest each (from the library''s catalog)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Write each photo''s place (City, State, Country, Country Code) into the library and its Lightroom sidecar, from its GPS. A place you, Lightroom or another app set is never replaced')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;places;help;status' {
            break
        }
        'emba;places;help;lookup' {
            break
        }
        'emba;places;help;find' {
            break
        }
        'emba;places;help;list' {
            break
        }
        'emba;places;help;tag' {
            break
        }
        'emba;places;help;help' {
            break
        }
        'emba;people' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('setup', 'setup', [CompletionResultType]::ParameterValue, 'Switch People on (answering whether you use emba for paid or commercial work: "no" uses ArcFace, whose licence is non-commercial research use; "yes" uses SFace) or off')
            [CompletionResult]::new('index', 'index', [CompletionResultType]::ParameterValue, 'Find and group the faces in photos not looked at yet (the app does this in the background)')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List the people found, most photographed first')
            [CompletionResult]::new('name', 'name', [CompletionResultType]::ParameterValue, 'Name a person (by number from `list`, or their current name); an empty name clears it')
            [CompletionResult]::new('merge', 'merge', [CompletionResultType]::ParameterValue, 'Merge people who are the same person into the first one named')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget one person (their name, grouping and faces), or with --all every face, vector, crop and name of the library')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;people;setup' {
            [CompletionResult]::new('--commercial', '--commercial', [CompletionResultType]::ParameterName, 'Do you use emba for paid or commercial work?')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Accept ArcFace''s licence terms without asking (they''re printed either way)')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Accept ArcFace''s licence terms without asking (they''re printed either way)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;people;index' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'At most this many photos this run')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;people;list' {
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Also list hidden people')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;people;name' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The photo library (default: the saved one)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;people;merge' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The photo library (default: the saved one)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would change; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;people;forget' {
            [CompletionResult]::new('--library', '--library', [CompletionResultType]::ParameterName, 'The photo library (default: the saved one)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Every face, vector, crop and name of the library (and People off)')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would be forgotten; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would be forgotten; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;people;help' {
            [CompletionResult]::new('setup', 'setup', [CompletionResultType]::ParameterValue, 'Switch People on (answering whether you use emba for paid or commercial work: "no" uses ArcFace, whose licence is non-commercial research use; "yes" uses SFace) or off')
            [CompletionResult]::new('index', 'index', [CompletionResultType]::ParameterValue, 'Find and group the faces in photos not looked at yet (the app does this in the background)')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List the people found, most photographed first')
            [CompletionResult]::new('name', 'name', [CompletionResultType]::ParameterValue, 'Name a person (by number from `list`, or their current name); an empty name clears it')
            [CompletionResult]::new('merge', 'merge', [CompletionResultType]::ParameterValue, 'Merge people who are the same person into the first one named')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget one person (their name, grouping and faces), or with --all every face, vector, crop and name of the library')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;people;help;setup' {
            break
        }
        'emba;people;help;index' {
            break
        }
        'emba;people;help;list' {
            break
        }
        'emba;people;help;name' {
            break
        }
        'emba;people;help;merge' {
            break
        }
        'emba;people;help;forget' {
            break
        }
        'emba;people;help;help' {
            break
        }
        'emba;xmp' {
            [CompletionResult]::new('--ai-tags', '--ai-tags', [CompletionResultType]::ParameterName, 'Also write AI tags as keywords under "emba" (default: the saved setting)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'List exactly which sidecars would be created or changed; write nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'List exactly which sidecars would be created or changed; write nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;lightroom' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Read a Lightroom Classic catalog (.lrcat) and give its photos'' marks, keywords, captions and collections to the same photos in a Emba library. Photos are found where they are (or by their folders under the library); none is moved or copied. A mark changed in Emba after Lightroom''s last change to that photo is kept, and said so. The catalog is opened read-only; while Lightroom has it open, a copy is read')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;lightroom;import' {
            [CompletionResult]::new('--into', '--into', [CompletionResultType]::ParameterName, 'The library the photos are in (default: the photo library in Settings)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Report what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Report what would change; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask "are you sure?"')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;lightroom;help' {
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Read a Lightroom Classic catalog (.lrcat) and give its photos'' marks, keywords, captions and collections to the same photos in a Emba library. Photos are found where they are (or by their folders under the library); none is moved or copied. A mark changed in Emba after Lightroom''s last change to that photo is kept, and said so. The catalog is opened read-only; while Lightroom has it open, a copy is read')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;lightroom;help;import' {
            break
        }
        'emba;lightroom;help;help' {
            break
        }
        'emba;edit' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;looks' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Every look: built-in (Club, Club soft, Natural) and yours, with what each does')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply a look to photos, one at a time: made per photo when it follows the people (who is lifted, faces kept out and fixed, the keep-out and lift checks), else its sliders set. The crop and angle stay. One saved change per photo (Edit''s history has it)')
            [CompletionResult]::new('save', 'save', [CompletionResultType]::ParameterValue, 'Save a photo''s edit as a look of yours (a look of that name is replaced)')
            [CompletionResult]::new('rename', 'rename', [CompletionResultType]::ParameterValue, 'Rename a look of yours')
            [CompletionResult]::new('delete', 'delete', [CompletionResultType]::ParameterValue, 'Delete a look of yours. Asks first')
            [CompletionResult]::new('favourite', 'favourite', [CompletionResultType]::ParameterValue, 'Mark a look of yours a favourite (listed first), or --off')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;looks;list' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;looks;apply' {
            [CompletionResult]::new('--amount', '--amount', [CompletionResultType]::ParameterName, 'How much of the look''s change from each photo''s edit, percent: 0 to 200 (100: as made)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what each photo would get, with its check; save nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what each photo would get, with its check; save nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;looks;save' {
            [CompletionResult]::new('--from', '--from', [CompletionResultType]::ParameterName, 'The photo whose edit it takes')
            [CompletionResult]::new('--tools', '--tools', [CompletionResultType]::ParameterName, 'What it carries, comma-separated: profile, light (with Presence: Pop, Sheen, Mist, Halation), colour, lens, mask (a subject mask following the people makes it per-photo)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be saved; save nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be saved; save nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;looks;rename' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'n')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'dry-run')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;looks;delete' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'n')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'dry-run')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;looks;favourite' {
            [CompletionResult]::new('--off', '--off', [CompletionResultType]::ParameterName, 'off')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'n')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'dry-run')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;looks;help' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Every look: built-in (Club, Club soft, Natural) and yours, with what each does')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply a look to photos, one at a time: made per photo when it follows the people (who is lifted, faces kept out and fixed, the keep-out and lift checks), else its sliders set. The crop and angle stay. One saved change per photo (Edit''s history has it)')
            [CompletionResult]::new('save', 'save', [CompletionResultType]::ParameterValue, 'Save a photo''s edit as a look of yours (a look of that name is replaced)')
            [CompletionResult]::new('rename', 'rename', [CompletionResultType]::ParameterValue, 'Rename a look of yours')
            [CompletionResult]::new('delete', 'delete', [CompletionResultType]::ParameterValue, 'Delete a look of yours. Asks first')
            [CompletionResult]::new('favourite', 'favourite', [CompletionResultType]::ParameterValue, 'Mark a look of yours a favourite (listed first), or --off')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;looks;help;list' {
            break
        }
        'emba;looks;help;apply' {
            break
        }
        'emba;looks;help;save' {
            break
        }
        'emba;looks;help;rename' {
            break
        }
        'emba;looks;help;delete' {
            break
        }
        'emba;looks;help;favourite' {
            break
        }
        'emba;looks;help;help' {
            break
        }
        'emba;look' {
            [CompletionResult]::new('--size', '--size', [CompletionResultType]::ParameterName, 'Long edge of each preview, px')
            [CompletionResult]::new('--out', '--out', [CompletionResultType]::ParameterName, 'Write the previews here instead of a new temporary folder')
            [CompletionResult]::new('--picks', '--picks', [CompletionResultType]::ParameterName, 'Only your picks')
            [CompletionResult]::new('--check', '--check', [CompletionResultType]::ParameterName, 'Check each frame''s face keep-outs (what the owner would see: the suggestion, else the edit): Pop and Sheen on and off, the change on the faces found and the people. Lists only the frames that need a human look')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;suggest-edit' {
            [CompletionResult]::new('--params', '--params', [CompletionResultType]::ParameterName, 'The look as JSON: only the fields you change, in the develop sliders'' units, e.g. ''{"exposure":1.1,"blacks":-40,"rolloff":60,"purple_sat":-25,"skin_lum":12,"mask":{"ellipses":[{"cx":0.55,"cy":0.47,"rx":0.26,"ry":0.32}],"ev":1.4},"pop":20,"mist":40}''. Face keep-outs as "keepouts" (the whole list, in the cropped frame, like the JSON''s "keepouts"); who a people mask lifts as "people" ([{"at":[x,y],"role":"subject|partner|crowd"}])')
            [CompletionResult]::new('--style', '--style', [CompletionResultType]::ParameterName, 'The look --auto makes: natural (corrects, the colour tamed) or club (lean into the darkness, the people lifted and popped, a black mist''s glow, a warm halation round the lights, colour as shot: premium club photos) or club-soft (the club look held back) or golden-hour (sunset through a Black Pro-Mist: no added mist, contrast and blacks given back, skin brought to the skin line; into the sun or sun behind you, told per frame) or golden-into-sun / golden-sun-behind (the same, the light chosen; the names of the Looks). With a people lift the check also runs the lift check (hard edges, holes, split skin: "check.lift")')
            [CompletionResult]::new('--reason', '--reason', [CompletionResultType]::ParameterName, 'Why, in a few words (shown to the owner). --auto gives its own when left out')
            [CompletionResult]::new('--auto', '--auto', [CompletionResultType]::ParameterName, 'Compute it from the faces (or marked subjects) and the frame''s stats; --params then refines it')
            [CompletionResult]::new('--no-check', '--no-check', [CompletionResultType]::ParameterName, 'Skip the face keep-out check (Pop and Sheen on and off over the faces and people found), the lift check and its fix')
            [CompletionResult]::new('--no-fix', '--no-fix', [CompletionResultType]::ParameterName, 'Check only: don''t add keep-outs round the heads the check finds changing (or grow those too small). The fix is on by default and reported as "fixed"')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show the look that would be stored; store nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show the look that would be stored; store nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;suggest-studio' {
            [CompletionResult]::new('--skin-from', '--skin-from', [CompletionResultType]::ParameterName, 'Well lit photos of the same person to take their skin from, so every photo has the same skin')
            [CompletionResult]::new('--cache', '--cache', [CompletionResultType]::ParameterName, 'Keep the finished pictures in this cache folder (another installation''s `emba` cache on this computer)')
            [CompletionResult]::new('--no-crop', '--no-crop', [CompletionResultType]::ParameterName, 'Only the finish: suggest no crops')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Make and keep the pictures and say what would be suggested; store no suggestion')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Make and keep the pictures and say what would be suggested; store no suggestion')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;render' {
            [CompletionResult]::new('--out', '--out', [CompletionResultType]::ParameterName, 'The JPEG to write')
            [CompletionResult]::new('--size', '--size', [CompletionResultType]::ParameterName, 'Long edge, px')
            [CompletionResult]::new('--denoise', '--denoise', [CompletionResultType]::ParameterName, 'Take the noise out of the raw''s sensor data first: rawnind (the best; the raw-denoise component) or builtin (no download). Only this render: the photo''s edit isn''t changed')
            [CompletionResult]::new('--denoise-amount', '--denoise-amount', [CompletionResultType]::ParameterName, 'How much of the noise to take out, 0-100')
            [CompletionResult]::new('--detail', '--detail', [CompletionResultType]::ParameterName, 'How far to strengthen fine detail (hair, lashes, cloth) once the noise is out, 0-100. Smooth skin is left alone')
            [CompletionResult]::new('--colour', '--colour', [CompletionResultType]::ParameterName, 'The raw''s colour: camera (matched to the camera''s own picture) or adobe-color (Lightroom''s default, from the Adobe files on this computer)')
            [CompletionResult]::new('--skin-from', '--skin-from', [CompletionResultType]::ParameterName, 'Well lit photos of the same person to take their skin from, as the camera drew it: every photo finished with them gets the same skin. Without it each keeps its own, however dark the frame is')
            [CompletionResult]::new('--suggested', '--suggested', [CompletionResultType]::ParameterName, 'With the photo''s suggested edit applied')
            [CompletionResult]::new('--camera-picture', '--camera-picture', [CompletionResultType]::ParameterName, 'Start from the camera''s own JPEG instead of developing the raw''s sensor data (to compare; Settings `develop_from_raw` sets the default)')
            [CompletionResult]::new('--check', '--check', [CompletionResultType]::ParameterName, 'Also check the face keep-outs (always with --suggested)')
            [CompletionResult]::new('--hdr', '--hdr', [CompletionResultType]::ParameterName, 'Write an HDR JPEG (ADR 0029): the SDR picture with a gain map, so HDR screens show the raw''s lights above white (at the edit''s HDR amount). A photo with nothing above white, or not developed from its raw, stays a plain JPEG')
            [CompletionResult]::new('--glossy', '--glossy', [CompletionResultType]::ParameterName, 'The studio finish, for a person before a backdrop: a clean set, even light with the face at a set brightness, shine held back, one skin tone. In Adobe Color, from a raw. The edges are measured, and a halo, a colour fringe or a cut edge is said')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'emba;migrate-keepouts' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would move; write nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would move; write nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;migrate-name' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would move; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would move; change nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;suggestions' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;apply-suggestion' {
            [CompletionResult]::new('--day', '--day', [CompletionResultType]::ParameterName, 'Every suggestion in this day folder')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would change; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;dismiss-suggestion' {
            [CompletionResult]::new('--day', '--day', [CompletionResultType]::ParameterName, 'Every suggestion in this day folder')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Say what would be forgotten; forget nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Say what would be forgotten; forget nothing')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;subjects' {
            [CompletionResult]::new('--set', '--set', [CompletionResultType]::ParameterName, 'The subjects as JSON, ''[{"x":0.4,"y":0.5,"r":0.1}]'' (''[]'' clears)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Show what would be set; change nothing')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would be set; change nothing')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Don''t ask')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;editors' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'emba;open-in' {
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print the result as JSON (docs/cli/json.md); messages go to stderr')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'emba;help' {
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Import a card (auto-detected if SOURCE is omitted) or any folder. --photos/--videos and the RAW/JPEG/sidecar switches apply to this run only; --save remembers them as the app''s settings')
            [CompletionResult]::new('organize', 'organize', [CompletionResultType]::ParameterValue, 'Move an existing folder (e.g. an old DCIM dump) into the dated library layout. Duplicates already in the library are left where they are and reported')
            [CompletionResult]::new('merge', 'merge', [CompletionResultType]::ParameterValue, 'Merge old camera dumps (100MSDCF, DCIM…) into the library, exports beside it, keeping a Lightroom Classic catalog pointing at everything that moves')
            [CompletionResult]::new('cull', 'cull', [CompletionResultType]::ParameterValue, 'Find stacks (bursts, brackets), blurry frames, misfires, closed eyes and soft faces in a folder; suggest picks (suggestions only: your own flags, stars and labels are listed beside them)')
            [CompletionResult]::new('coverage', 'coverage', [CompletionResultType]::ParameterValue, 'Who must appear in a shoot and who has no sharp, eyes-open keeper yet (People''s names, the cull''s eyes and focus, your picks). DAY is a library day folder; without --names, its saved list')
            [CompletionResult]::new('stack', 'stack', [CompletionResultType]::ParameterValue, 'Stack photos by hand (the first, or --top, stands for them); they leave any stack they were in')
            [CompletionResult]::new('unstack', 'unstack', [CompletionResultType]::ParameterValue, 'Take photos out of their stacks (yours, a burst, a tool''s); they stay out of automatic stacks')
            [CompletionResult]::new('clocks', 'clocks', [CompletionResultType]::ParameterValue, 'Camera clocks: line up a second body from one moment both saw, so bursts and culling work across cameras')
            [CompletionResult]::new('profile', 'profile', [CompletionResultType]::ParameterValue, 'Your culling profile (the taste model suggestions follow): show it, reset it, save it to a file or use one from another computer or a second shooter. One file, no account')
            [CompletionResult]::new('dust', 'dust', [CompletionResultType]::ParameterValue, 'Find sensor dust: per camera body, specks that stay put across a day''s photos (smooth areas only). DIR is a day folder or a library (every day in it). Results are cached in the library''s .emba')
            [CompletionResult]::new('picks', 'picks', [CompletionResultType]::ParameterValue, 'Trace exports back to their originals (your picks), report per shoot / per day, and save the export record the taste model learns from')
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Search the library as the app''s search box does: "sharp picks of Anna at the beach, 85mm, 2025" is read into filters (people, flags, stars, labels, dates, camera, focal length, sharp) and words, found in names, keywords, captions, places and text in the picture, then by what the pictures look like (the AI, when installed)')
            [CompletionResult]::new('similar', 'similar', [CompletionResultType]::ParameterValue, 'Shots that look like a photo, or with --duplicates near-duplicates across the library (alike and taken close together), each group with the one to keep')
            [CompletionResult]::new('collections', 'collections', [CompletionResultType]::ParameterValue, 'Collections: saved queries over flags, stars, labels, dates, camera, lens, text, people, and hand-picked lists (Lightroom''s collections arrive as those)')
            [CompletionResult]::new('duplicates', 'duplicates', [CompletionResultType]::ParameterValue, 'The same photo in several places: exact copies (by content) across the library, every other catalogued library that''s plugged in, and the folders or cards given; with --near, also look-alikes taken close together in the library (needs the AI index). Shows only: nothing is ever deleted')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'What the library was shot with and what was kept: cameras, lenses and focal lengths by photo count, each with its keep rate (picks among flagged photos). From the catalog; reads no photo')
            [CompletionResult]::new('catalog', 'catalog', [CompletionResultType]::ParameterValue, 'Refresh the library''s catalog (kept off the drive, for browsing it unplugged), or with --offline list the libraries that aren''t plugged in')
            [CompletionResult]::new('reattach', 'reattach', [CompletionResultType]::ParameterValue, 'Find photos moved or renamed outside Emba (Finder, Explorer) and carry their edits, marks, faces and the rest to where they are now. Exact matches by content only; the app and `catalog` do this by themselves')
            [CompletionResult]::new('keywords', 'keywords', [CompletionResultType]::ParameterValue, 'Keywords (hierarchical: "Places|Sydney") and IPTC fields of photos, written to their Lightroom sidecars')
            [CompletionResult]::new('mark', 'mark', [CompletionResultType]::ParameterValue, 'Set your own marks on photos (what P/X, 0–5 and the colour keys do in the app): a flag, stars, a colour label. The cull''s suggestions are never marks; this is how a script acts on them')
            [CompletionResult]::new('completions', 'completions', [CompletionResultType]::ParameterValue, 'Print a shell completion script (bash, zsh, fish, powershell) to stdout, e.g. `emba completions zsh > ~/.zfunc/_emba`')
            [CompletionResult]::new('index', 'index', [CompletionResultType]::ParameterValue, 'Local AI: embed the library (SigLIP 2), learn your taste from your exports and flags, tag photos')
            [CompletionResult]::new('exports-reorg', 'exports-reorg', [CompletionResultType]::ParameterValue, 'File exports as {year}/{date} {Shoot}/… (dates from the photos) and optionally name library days after the shoots exported from them. Lightroom is kept in sync')
            [CompletionResult]::new('watch', 'watch', [CompletionResultType]::ParameterValue, 'Wait for a camera card in the terminal and offer to import it (what the tray does)')
            [CompletionResult]::new('tether', 'tether', [CompletionResultType]::ParameterValue, 'Receive shots as you take them and file them like a card import, from the source chosen in Settings (or --source): the camera''s FTP transfer (Wi-Fi, LAN, USB-LAN), a camera plugged in over USB (Windows, macOS), or a phone running Shutterdrop (pair it with `emba phone pair`)')
            [CompletionResult]::new('phone', 'phone', [CompletionResultType]::ParameterValue, 'Phones as a tether source (Shutterdrop on iOS or Android): pairing and the paired phones')
            [CompletionResult]::new('mobile', 'mobile', [CompletionResultType]::ParameterValue, 'The phone library: the library on a phone on the same network, to browse and share (Settings ▸ Phone)')
            [CompletionResult]::new('segment', 'segment', [CompletionResultType]::ParameterValue, 'A day''s segments: numbered sub-folders ("01 Ceremony", "02") started while tethered, named now or later')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export photos (or the picks under a folder) to JPEGs in a folder, as the Export sheet does: each with its edit, at a size, with your watermarks that are on (unless --no-watermark). Never changes the photos or their edits')
            [CompletionResult]::new('setup', 'setup', [CompletionResultType]::ParameterValue, 'Moving a library to another computer: take along what Emba keeps outside it (which gallery photo each photo became, watermarks, lens profiles, looks, preferences). Never passwords or sign-ins')
            [CompletionResult]::new('watermark', 'watermark', [CompletionResultType]::ParameterValue, 'Your watermarks: set once (PNG, JPEG or SVG logos, or a line of text, each in its corner), laid by Export and Publish while on')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'Show the saved settings and where they live (passwords and keys left out)')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Main library ⇄ travel machine over the home network (see `emba sync --help`)')
            [CompletionResult]::new('components', 'components', [CompletionResultType]::ParameterValue, 'Check for (and with --install, fetch) the latest ffmpeg, AI runtime (CUDA on NVIDIA), AI model, lens profiles, face and People models and uv. Without --install nothing changes')
            [CompletionResult]::new('lens', 'lens', [CompletionResultType]::ParameterValue, 'Your lens profiles: Adobe .lcp files from a lens maker, for lenses the lens database doesn''t know. A matching one corrects before the file''s own data and the lens database')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Show what emba reads from files: kind, shot time and where it came from, the lens and its correction; for a folder, the lenses its photos were shot with')
            [CompletionResult]::new('tools', 'tools', [CompletionResultType]::ParameterValue, 'External tools that follow Emba''s tool contract (clean-backdrop, …): list, describe, install, run, check')
            [CompletionResult]::new('publish', 'publish', [CompletionResultType]::ParameterValue, 'Publish photos to a website: Nexxara galleries (sign in, list galleries, upload picks with their metadata)')
            [CompletionResult]::new('places', 'places', [CompletionResultType]::ParameterValue, 'Where photos were taken: place names from GPS, offline (GeoNames), and tagging photos with them')
            [CompletionResult]::new('people', 'people', [CompletionResultType]::ParameterValue, 'People: faces recognised and grouped into persons, all on this computer (see `emba people --help`)')
            [CompletionResult]::new('xmp', 'xmp', [CompletionResultType]::ParameterValue, 'Write your flags and edits into the XMP sidecars Lightroom Classic reads (a library or a folder in one)')
            [CompletionResult]::new('lightroom', 'lightroom', [CompletionResultType]::ParameterValue, 'Lightroom Classic: bring a catalog''s folders, collections, flags, stars, labels, keywords and captions into a Emba library (the catalog is only read, never changed)')
            [CompletionResult]::new('edit', 'edit', [CompletionResultType]::ParameterValue, 'The develop settings a photo starts from: Emba''s edit, else Lightroom''s basic tone, white balance and crop read back from its sidecar (saved as Emba''s only once you edit). Reads only')
            [CompletionResult]::new('looks', 'looks', [CompletionResultType]::ParameterValue, 'Edit''s looks (the Looks panel): list them, apply one to photos at an amount, save an edit as a look of yours, rename, delete or favour yours')
            [CompletionResult]::new('look', 'look', [CompletionResultType]::ParameterValue, 'Editing as an agent: small previews of photos as they look now (their edit, cropped) in a temporary folder, with each frame''s crop, subjects (the owner''s marks, else detected faces, mapped into the cropped frame), exposure stats and any suggestion. Reads only')
            [CompletionResult]::new('suggest-edit', 'suggest-edit', [CompletionResultType]::ParameterValue, 'Store a suggested edit for a photo: the colour and subject half (exposure, white balance, blacks, highlight roll-off, purple/skin, vibrance, the subject mask, pop, sheen, mist and halation), never its crop. The owner applies or dismisses it in the library')
            [CompletionResult]::new('suggest-studio', 'suggest-studio', [CompletionResultType]::ParameterValue, 'Suggest the studio finish for photos of a person before a backdrop, each with a crop where the frame has room to spare: closer when they''re small in it, the camera''s shape kept, never into them. A photo the owner has cropped keeps that crop. The finished pictures are made now and kept, so the library shows them at once; the owner applies or dismisses each there. An earlier suggestion for a photo is replaced')
            [CompletionResult]::new('render', 'render', [CompletionResultType]::ParameterValue, 'Render a photo with its edit (or, with --suggested, its suggestion applied) to a JPEG, to check it')
            [CompletionResult]::new('migrate-keepouts', 'migrate-keepouts', [CompletionResultType]::ParameterValue, 'Move face keep-outs saved in the cropped output''s coordinates (edits before stream AUTOFACE) into the upright photo, through each edit''s own crop, straighten and turns: the picture is unchanged, and a later turn or crop keeps them on the faces. Reading an edit does this in memory already; this writes it')
            [CompletionResult]::new('migrate-name', 'migrate-name', [CompletionResultType]::ParameterValue, 'The product''s old name, once: a library''s state folder moved to `.emba` and its sidecars'' Emba properties moved to the new XMP namespace (only those; every other byte stays). Without a LIBRARY, this computer''s settings, data, caches, logs and keychain entries, then the libraries in Settings. The app and a release CLI do this by themselves at start')
            [CompletionResult]::new('suggestions', 'suggestions', [CompletionResultType]::ParameterValue, 'The suggested edits in a day folder (stale ones said: the crop changed since). Reads only')
            [CompletionResult]::new('apply-suggestion', 'apply-suggestion', [CompletionResultType]::ParameterValue, 'Apply suggested edits: each merged into its photo''s edit (the owner''s crop kept), as one change')
            [CompletionResult]::new('dismiss-suggestion', 'dismiss-suggestion', [CompletionResultType]::ParameterValue, 'Forget suggested edits')
            [CompletionResult]::new('subjects', 'subjects', [CompletionResultType]::ParameterValue, 'The subjects marked by hand on a photo (in its cropped frame), or set them with --set. They win over detected faces for look and suggest-edit --auto')
            [CompletionResult]::new('editors', 'editors', [CompletionResultType]::ParameterValue, 'The photo editors Emba can hand photos to (Lightroom Classic, LightCraft) and where they are installed')
            [CompletionResult]::new('open-in', 'open-in', [CompletionResultType]::ParameterValue, 'Open photos in Lightroom Classic or LightCraft, when installed')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'emba;help;import' {
            break
        }
        'emba;help;organize' {
            break
        }
        'emba;help;merge' {
            break
        }
        'emba;help;cull' {
            break
        }
        'emba;help;coverage' {
            break
        }
        'emba;help;stack' {
            break
        }
        'emba;help;unstack' {
            break
        }
        'emba;help;clocks' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List each body''s offset')
            [CompletionResult]::new('match', 'match', [CompletionResultType]::ParameterValue, 'REFERENCE and OTHER show the same moment from two bodies: OTHER''s body clock is moved to match')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Forget every offset (each camera''s times as it wrote them). Asks first')
            break
        }
        'emba;help;clocks;list' {
            break
        }
        'emba;help;clocks;match' {
            break
        }
        'emba;help;clocks;reset' {
            break
        }
        'emba;help;profile' {
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'Show the profile: its file, what it learned from, whether it''s learning')
            [CompletionResult]::new('reset', 'reset', [CompletionResultType]::ParameterValue, 'Forget what it learned: it learns again only from picks made from now on. Asks first')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Save the profile to FILE')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Use the profile in FILE instead of this library''s (it stays as it is until learning is switched on). Asks first')
            [CompletionResult]::new('learn', 'learn', [CompletionResultType]::ParameterValue, 'Learn from this library''s picks (on) or keep the profile as it is (off)')
            break
        }
        'emba;help;profile;show' {
            break
        }
        'emba;help;profile;reset' {
            break
        }
        'emba;help;profile;export' {
            break
        }
        'emba;help;profile;import' {
            break
        }
        'emba;help;profile;learn' {
            break
        }
        'emba;help;dust' {
            break
        }
        'emba;help;picks' {
            break
        }
        'emba;help;search' {
            break
        }
        'emba;help;similar' {
            break
        }
        'emba;help;collections' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List saved collections')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Save a collection (replaces one of the same name)')
            [CompletionResult]::new('show', 'show', [CompletionResultType]::ParameterValue, 'The shots in a collection (by name or id), or in an unsaved query')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Delete a collection (by name or id)')
            break
        }
        'emba;help;collections;list' {
            break
        }
        'emba;help;collections;add' {
            break
        }
        'emba;help;collections;show' {
            break
        }
        'emba;help;collections;remove' {
            break
        }
        'emba;help;duplicates' {
            break
        }
        'emba;help;stats' {
            break
        }
        'emba;help;catalog' {
            break
        }
        'emba;help;reattach' {
            break
        }
        'emba;help;keywords' {
            break
        }
        'emba;help;mark' {
            break
        }
        'emba;help;completions' {
            break
        }
        'emba;help;index' {
            break
        }
        'emba;help;exports-reorg' {
            break
        }
        'emba;help;watch' {
            break
        }
        'emba;help;tether' {
            break
        }
        'emba;help;phone' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'The paired phones (name, when each last sent a shot), the port, and whether a code is shown')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Show a pairing code for Shutterdrop (6 digits, once, for 5 minutes); the receiver that''s running (Emba with Phone chosen, or `emba tether --source phone`) accepts it')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget a paired phone (by name or id), or every one with --all: its shots are refused until it pairs again. Asks first')
            break
        }
        'emba;help;phone;status' {
            break
        }
        'emba;help;phone;pair' {
            break
        }
        'emba;help;phone;forget' {
            break
        }
        'emba;help;mobile' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'On or off, its address, the certificate, what the app reports and the paired phones')
            [CompletionResult]::new('on', 'on', [CompletionResultType]::ParameterValue, 'Serve the library to paired phones (the app does, while it''s open)')
            [CompletionResult]::new('off', 'off', [CompletionResultType]::ParameterValue, 'Stop serving it (paired phones stay paired)')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Show a pairing QR code and code (once, for 10 minutes)')
            [CompletionResult]::new('qr', 'qr', [CompletionResultType]::ParameterValue, 'The QR code: the pairing address while a code is shown, else the library''s address')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget this computer: switch the phone library off, remove its tunnel and names at Cloudflare (through the DNS broker), revoke every paired phone, delete its keychain entries, certificate and ACME accounts, and make a new address for next time. Asks first')
            [CompletionResult]::new('revoke', 'revoke', [CompletionResultType]::ParameterValue, 'Revoke a paired phone (by name or id), or every one with --all. Asks first')
            break
        }
        'emba;help;mobile;status' {
            break
        }
        'emba;help;mobile;on' {
            break
        }
        'emba;help;mobile;off' {
            break
        }
        'emba;help;mobile;pair' {
            break
        }
        'emba;help;mobile;qr' {
            break
        }
        'emba;help;mobile;forget' {
            break
        }
        'emba;help;mobile;revoke' {
            break
        }
        'emba;help;segment' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List a day''s segments')
            [CompletionResult]::new('rename', 'rename', [CompletionResultType]::ParameterValue, 'Name (or rename) segment NUMBER of a day: "02" → "02 Portraits - Botanic Garden". Lightroom is kept in sync')
            break
        }
        'emba;help;segment;list' {
            break
        }
        'emba;help;segment;rename' {
            break
        }
        'emba;help;export' {
            break
        }
        'emba;help;setup' {
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'On the computer the library is leaving: write its setup into the library (`.emba/setup.json`), so it goes along when the folder is copied')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'On the computer it arrives at: bring the setup in. Its preferences replace this computer''s; watermarks, lens profiles and gallery records are added. Asks first')
            break
        }
        'emba;help;setup;export' {
            break
        }
        'emba;help;setup;import' {
            break
        }
        'emba;help;watermark' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Your watermarks (numbered), whether each is on, and where Emba keeps its copies')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Add a watermark: a PNG (its transparency kept), JPEG or SVG (drawn sharp at each export''s size), copied into Emba''s data folder so deleting the original doesn''t lose it; or --text. It''s on (laid on every export and publish) unless --off')
            [CompletionResult]::new('set', 'set', [CompletionResultType]::ParameterValue, 'Switch a watermark (by name or number) on or off, or change how it looks')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove a watermark (by name or number). Asks first')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove every watermark (exports and publishing go without). Asks first')
            break
        }
        'emba;help;watermark;list' {
            break
        }
        'emba;help;watermark;add' {
            break
        }
        'emba;help;watermark;set' {
            break
        }
        'emba;help;watermark;remove' {
            break
        }
        'emba;help;watermark;clear' {
            break
        }
        'emba;help;config' {
            break
        }
        'emba;help;sync' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show this computer''s role, its main library / travel machines, and main libraries on the network')
            [CompletionResult]::new('role', 'role', [CompletionResultType]::ParameterValue, 'Make this computer the main library (others send to it) or a travel machine, or neither')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Main library: serve travel machines (and show a pairing code) until Ctrl+C')
            [CompletionResult]::new('pair', 'pair', [CompletionResultType]::ParameterValue, 'Travel machine: pair with a main library using the code it shows')
            [CompletionResult]::new('push', 'push', [CompletionResultType]::ParameterValue, 'Travel machine: send everything new to the main library, then (if you say so) free the space')
            break
        }
        'emba;help;sync;status' {
            break
        }
        'emba;help;sync;role' {
            break
        }
        'emba;help;sync;serve' {
            break
        }
        'emba;help;sync;pair' {
            break
        }
        'emba;help;sync;push' {
            break
        }
        'emba;help;components' {
            break
        }
        'emba;help;lens' {
            [CompletionResult]::new('add-profile', 'add-profile', [CompletionResultType]::ParameterValue, 'Add a lens profile (an Adobe .lcp, as lens makers ship them), copied into Emba''s data folder. It''s used for photos taken with that lens: a raw profile when developing from raw, a JPEG one for what the camera rendered')
            [CompletionResult]::new('profiles', 'profiles', [CompletionResultType]::ParameterValue, 'Your lens profiles (numbered), what each covers, and where Emba keeps them')
            [CompletionResult]::new('remove-profile', 'remove-profile', [CompletionResultType]::ParameterValue, 'Remove a lens profile file (by number or file name). Asks first')
            break
        }
        'emba;help;lens;add-profile' {
            break
        }
        'emba;help;lens;profiles' {
            break
        }
        'emba;help;lens;remove-profile' {
            break
        }
        'emba;help;info' {
            break
        }
        'emba;help;tools' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Tools that can run here, and the ones Emba can install')
            [CompletionResult]::new('describe', 'describe', [CompletionResultType]::ParameterValue, 'What a tool takes, its parameters and presets, and what hardware it can use here')
            [CompletionResult]::new('install', 'install', [CompletionResultType]::ParameterValue, 'Install (or update) a known tool through the uv component, then download its models')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Run a tool over photos; outputs are new files next to them, recorded against their originals')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'The tool contract''s conformance check: describe, a preview, a run, a cancel')
            [CompletionResult]::new('fake', 'fake', [CompletionResultType]::ParameterValue, 'Emba''s own test tool (follows the contract; for tests)')
            [CompletionResult]::new('fake-masks', 'fake-masks', [CompletionResultType]::ParameterValue, 'A stand-in for the person cut-out worker (`masks::fake`; for tests)')
            break
        }
        'emba;help;tools;list' {
            break
        }
        'emba;help;tools;describe' {
            break
        }
        'emba;help;tools;install' {
            break
        }
        'emba;help;tools;run' {
            break
        }
        'emba;help;tools;check' {
            break
        }
        'emba;help;tools;fake' {
            break
        }
        'emba;help;tools;fake-masks' {
            break
        }
        'emba;help;publish' {
            [CompletionResult]::new('nexxara', 'nexxara', [CompletionResultType]::ParameterValue, 'Nexxara: event galleries (https://nexxara.media unless --server or Settings say otherwise)')
            break
        }
        'emba;help;publish;nexxara' {
            [CompletionResult]::new('signin', 'signin', [CompletionResultType]::ParameterValue, 'Sign in: shows a code to approve on Nexxara (opens it in the browser); the token goes in the keychain')
            [CompletionResult]::new('signout', 'signout', [CompletionResultType]::ParameterValue, 'Forget the sign-in on this computer (revoke it in your Nexxara profile''s Connected apps)')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Who you''re signed in as')
            [CompletionResult]::new('destinations', 'destinations', [CompletionResultType]::ParameterValue, 'The galleries (company › event › edition) you can upload to, and the companies you can create galleries in')
            [CompletionResult]::new('create-edition', 'create-edition', [CompletionResultType]::ParameterValue, 'Create a gallery (and its event, if the company has none by that name) to upload to. Asking again with the same company, event and gallery names gives back the same gallery')
            [CompletionResult]::new('edition-watermark', 'edition-watermark', [CompletionResultType]::ParameterValue, 'Set a gallery''s own watermark, drawn by Nexxara on what it serves (PNG, JPEG, WebP; an SVG is drawn as a PNG first)')
            [CompletionResult]::new('upload', 'upload', [CompletionResultType]::ParameterValue, 'Upload photos (or the picks under a folder) to a gallery, with the metadata you allow. Resumable. With --replace, photos already in the gallery (by Emba''s record of what it sent, else by file name) whose file changed (a new edit) take over their gallery photo instead of arriving as new ones; unchanged ones are skipped')
            [CompletionResult]::new('match', 'match', [CompletionResultType]::ParameterValue, 'Match local photos to the photos already in a gallery (Emba''s record of what it sent, else the file name: DSC01019.ARW went as DSC01019.jpg) and remember the matches, so `upload --replace` knows which gallery photo each one is. Says, per photo, whether it changed since (replace) or not (skip)')
            [CompletionResult]::new('jobs', 'jobs', [CompletionResultType]::ParameterValue, 'Uploads that didn''t finish (to --resume)')
            [CompletionResult]::new('live', 'live', [CompletionResultType]::ParameterValue, 'Publish while tethering: receive shots as `tether` does and send each frame you pick (in Emba or with `mark --flag pick`) to a gallery. A frame not picked never goes, and nothing sent is taken back. Uses the job, retries and resume of `upload`: what''s left when you stop resumes with `upload --resume`')
            break
        }
        'emba;help;publish;nexxara;signin' {
            break
        }
        'emba;help;publish;nexxara;signout' {
            break
        }
        'emba;help;publish;nexxara;status' {
            break
        }
        'emba;help;publish;nexxara;destinations' {
            break
        }
        'emba;help;publish;nexxara;create-edition' {
            break
        }
        'emba;help;publish;nexxara;edition-watermark' {
            break
        }
        'emba;help;publish;nexxara;upload' {
            break
        }
        'emba;help;publish;nexxara;match' {
            break
        }
        'emba;help;publish;nexxara;jobs' {
            break
        }
        'emba;help;publish;nexxara;live' {
            break
        }
        'emba;help;places' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Whether place names are installed, which version and how many places')
            [CompletionResult]::new('lookup', 'lookup', [CompletionResultType]::ParameterValue, 'The place nearest a latitude and longitude (decimal degrees; south and west negative)')
            [CompletionResult]::new('find', 'find', [CompletionResultType]::ParameterValue, 'A place by name ("Lisbon", "São Paulo"): the most populous of that name')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Shots with a location and the place nearest each (from the library''s catalog)')
            [CompletionResult]::new('tag', 'tag', [CompletionResultType]::ParameterValue, 'Write each photo''s place (City, State, Country, Country Code) into the library and its Lightroom sidecar, from its GPS. A place you, Lightroom or another app set is never replaced')
            break
        }
        'emba;help;places;status' {
            break
        }
        'emba;help;places;lookup' {
            break
        }
        'emba;help;places;find' {
            break
        }
        'emba;help;places;list' {
            break
        }
        'emba;help;places;tag' {
            break
        }
        'emba;help;people' {
            [CompletionResult]::new('setup', 'setup', [CompletionResultType]::ParameterValue, 'Switch People on (answering whether you use emba for paid or commercial work: "no" uses ArcFace, whose licence is non-commercial research use; "yes" uses SFace) or off')
            [CompletionResult]::new('index', 'index', [CompletionResultType]::ParameterValue, 'Find and group the faces in photos not looked at yet (the app does this in the background)')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List the people found, most photographed first')
            [CompletionResult]::new('name', 'name', [CompletionResultType]::ParameterValue, 'Name a person (by number from `list`, or their current name); an empty name clears it')
            [CompletionResult]::new('merge', 'merge', [CompletionResultType]::ParameterValue, 'Merge people who are the same person into the first one named')
            [CompletionResult]::new('forget', 'forget', [CompletionResultType]::ParameterValue, 'Forget one person (their name, grouping and faces), or with --all every face, vector, crop and name of the library')
            break
        }
        'emba;help;people;setup' {
            break
        }
        'emba;help;people;index' {
            break
        }
        'emba;help;people;list' {
            break
        }
        'emba;help;people;name' {
            break
        }
        'emba;help;people;merge' {
            break
        }
        'emba;help;people;forget' {
            break
        }
        'emba;help;xmp' {
            break
        }
        'emba;help;lightroom' {
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Read a Lightroom Classic catalog (.lrcat) and give its photos'' marks, keywords, captions and collections to the same photos in a Emba library. Photos are found where they are (or by their folders under the library); none is moved or copied. A mark changed in Emba after Lightroom''s last change to that photo is kept, and said so. The catalog is opened read-only; while Lightroom has it open, a copy is read')
            break
        }
        'emba;help;lightroom;import' {
            break
        }
        'emba;help;edit' {
            break
        }
        'emba;help;looks' {
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'Every look: built-in (Club, Club soft, Natural) and yours, with what each does')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply a look to photos, one at a time: made per photo when it follows the people (who is lifted, faces kept out and fixed, the keep-out and lift checks), else its sliders set. The crop and angle stay. One saved change per photo (Edit''s history has it)')
            [CompletionResult]::new('save', 'save', [CompletionResultType]::ParameterValue, 'Save a photo''s edit as a look of yours (a look of that name is replaced)')
            [CompletionResult]::new('rename', 'rename', [CompletionResultType]::ParameterValue, 'Rename a look of yours')
            [CompletionResult]::new('delete', 'delete', [CompletionResultType]::ParameterValue, 'Delete a look of yours. Asks first')
            [CompletionResult]::new('favourite', 'favourite', [CompletionResultType]::ParameterValue, 'Mark a look of yours a favourite (listed first), or --off')
            break
        }
        'emba;help;looks;list' {
            break
        }
        'emba;help;looks;apply' {
            break
        }
        'emba;help;looks;save' {
            break
        }
        'emba;help;looks;rename' {
            break
        }
        'emba;help;looks;delete' {
            break
        }
        'emba;help;looks;favourite' {
            break
        }
        'emba;help;look' {
            break
        }
        'emba;help;suggest-edit' {
            break
        }
        'emba;help;suggest-studio' {
            break
        }
        'emba;help;render' {
            break
        }
        'emba;help;migrate-keepouts' {
            break
        }
        'emba;help;migrate-name' {
            break
        }
        'emba;help;suggestions' {
            break
        }
        'emba;help;apply-suggestion' {
            break
        }
        'emba;help;dismiss-suggestion' {
            break
        }
        'emba;help;subjects' {
            break
        }
        'emba;help;editors' {
            break
        }
        'emba;help;open-in' {
            break
        }
        'emba;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
