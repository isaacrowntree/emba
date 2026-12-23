# 0033. Person cut-outs: BiRefNet's outline, kept to Vision's people along their limbs, as an optional component; mask sources behind one seam

- Status: accepted (owner's choice of "option 1", 2026-12-06)
- Date: 2026-12-06
- Amends: 0027 (the people lift's matte), 0003 (a component built by uv)

## Context

The club look lifts people through Vision's person segmentation (`VNGeneratePersonSegmentationRequest`,
accurate). On backlit sunset frames from 2026-12-06 it takes in palm trunks beside a raised arm (DSC01896's
"third arm", DSC01866), leaves (DSC01877), ghosts at the edges (DSC01883), drops a hand and wristband
(DSC01700) and keeps a background person (DSC01919). The owner asked whether SAM 3 would do better.

Tried on those frames (`examples/mattecompare.rs`, docs in the evaluation notes):

- **SAM 3**: gated on Hugging Face (manual approval), so not tested. Licence allows commercial use with
  trade-control terms; 848M parameters, ~3.4 GB. Its masks are binary, which the matte would have to soften.
- **SAM 2.1 tiny** (box prompts from Vision): soft, blotchy outlines; worst of the lot.
- **BiRefNet-portrait** (MIT, 220M parameters, 885 MB; what clean-backdrop already uses): crisp outlines,
  hair and hands kept; but it takes in the trunk on DSC01858 and the drink on DSC01919, since it cuts out
  the foreground, not people.
- **BiRefNet ∩ Vision grown 1.2%**: trunks gone both ways, but a sliver stays on DSC01858 and the hand on
  DSC01700 is trimmed (Vision dropped it).

Speed on an M3 Pro: Vision 40–80 ms; BiRefNet on PyTorch MPS 0.9 s (fp16), 3.4 s to load the model. Its ONNX
export is slow on a Mac (9 s on the CPU, Core ML fails), Core ML conversion is blocked by `deform_conv2d`, and
an MLX port would be weeks of work.

## Decision

- **The person mask is BiRefNet's cut-out kept to where the people are** (`masks::combine`): Vision's person
  area grown by 0.6% of the long edge, plus capsules along each body's pose limbs and head
  (`people::reach`, from the same claims the body split uses), softened; the cut-out × that gate. So a hand
  Vision dropped stays where an arm reaches it, a trunk that is neither near Vision's people nor on a limb
  goes. `matte::refine` and `people`'s body split run on the result as before. `matte::VERSION` 6,
  `people::VERSION` 4, and both caches are keyed by the source (`masks::person_tag`).
- **It is a component, "Better person cut-outs (BiRefNet)"**, macOS only (off a Mac there is no matte to
  improve): uv's managed Python 3.12, PyTorch and friends pinned in `masks::cutout::PACKAGES` and installed
  with `uv pip compile --generate-hashes` + `--require-hashes` into the component's `site/`, the model code
  vendored from clean-backdrop (`assets/masks/birefnet_torch.py`, MIT) and a JSON-lines worker
  (`assets/masks/birefnet_worker.py`), and the weights at a pinned Hugging Face revision, checked by SHA-256.
  Without it: Vision's person cut-out, as before.
- **One worker per session**: started on first use, kept loaded, stopped after 10 minutes idle; a crash
  fails that picture and the next starts a new worker; a model that won't load is not retried for 10
  minutes. Cut-outs are cached by picture content (`<cache>/emba/masks`).
- **In the app the cut-out is made in the background**: until it lands Vision's mask stands in, held in
  memory only (never written to the matte/people caches), and when it lands (or fails for good) the photo's
  entries are dropped and `matte-ready` tells the Edit view to fetch its matte again. The CLI waits for it.
- **Mask sources behind one seam** (`masks`): a `Concept` (person now; subject; face, skin, sky and water
  reserved for the face-retouch tool and auto-straighten), `Source`s in order of preference, the first that
  answers wins, a pending one marks the result provisional. New sources `register()` in front.

## Consequences

- Edited thumbnails are keyed by the edit stamp, not the matte, so a thumbnail drawn with Vision's stand-in
  isn't redrawn when the cut-out lands (until the edit changes or the cache is cleared).
- An export started before a photo's cut-out lands uses Vision's stand-in.
- A 1.1 GB download, ~1.6 GB on disk (weights, PyTorch in `site/`, uv's Python); about a second per photo on the GPU once the worker is loaded (~15 s for the first after a start: PyTorch import, model load, Metal kernels).
- Tests use a fake worker (`emba tools fake-masks`, `EMBA_TEST_MASK_WORKER`): no model in CI.
- If SAM 3 opens up (or a smaller model does better), it becomes another `Source`; nothing else changes.

## Addendum, 2026-12-24: Windows and Linux

Edits made on a Mac lifted people by their outline there and by soft ellipses everywhere else. Off a Mac the
same component id, `person-cutout`, is now three ONNX models on the AI runtime search already uses
(`masks::onnx`): no Python, no PyTorch, 1.5 GB.

- **BiRefNet-portrait's ONNX export** (fp16, MIT) draws the outline. The export that is slow on a Mac takes
  about 0.15 s on an RTX 4070 Ti (CUDA); 25 s on a CPU, in the background.
- **RTMO-m** (body pose, Apache-2.0) stands where Vision does: its bodies, looked for four ways up and each
  counted once, keep the cut-out to people. The gate is their boxes, plus the whole of any piece of the
  cut-out mostly inside them, so a skirt past its box isn't cut in a straight line. A bag or a bottle inside
  the box comes along (SAM 3 would leave the bottle out, but in the dark it also leaves out black trousers).
- **SAM 3** (SAM License) says who is who (`masks::who`): asked for "person", it draws each one's own mask, and
  `people::layout_by` gives them the outline's pixels, the rest to the nearest. It never trims the outline. A
  mask inside another is a part of that person. The half-precision export at 644 px: those at 1008 px compute in
  full precision and filled a 12 GB card. Its answer to the word "person" is built in (3 KB), which saves the
  700 MB text encoder. Where it finds no one or can't run, a body claims what is joined to it inside its box
  (`Body::whole`).
- **Edits made on a Mac** carry their roles as points. Where its two people are one here, a subject's point
  outweighs the crowd's; where its one person is two here, the one no point is on goes with whoever they
  touch most (`Layout::lifted_when`, `follow`). With Vision nothing changes, so no edit changes on a Mac.
- SAM 3 on a Mac (Core ML or MLX) could take `people::layout_by` the same way; not built or measured.
- **No stand-in while it's made**: the Edit view draws the ellipses until the cut-out lands. What leaves Emba
  waits for it (`masks::finished`).

Measured on 78 club photos against the Mac's answers (`examples/peoplecompare.rs`): outlines overlap by 0.99
at the median (mean 0.96, lowest 0.41, a motion-blurred embrace), and the people lifted by 0.93 at the median
(mean 0.85). Skeletons alone score the same: the Mac's own split cuts couples into blocks, and by eye SAM 3's is
the better of the three. Together about 0.3 s a photo on an RTX 4070 Ti with the cut-out made (0.7 s with it) and
7.5 GB of its memory, let go after ten idle minutes. DirectML wasn't measured.
