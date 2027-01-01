# 0035. Looks stand on a shared platform: general fixes in `backdrop`, `rawdev`, `lens` and `masks`; a look holds only its taste

- Status: accepted (owner's rule, 2026-12-31)
- Date: 2026-12-31
- Amends: 0023 (raw development), 0028 (looks)

## Context

The studio finish (`emba render --glossy`) grew in one file. Most of it wasn't about being glossy: telling whose each
pixel is on an edge, cleaning a paper backdrop, measuring a person's skin, checking the finished edges. Every other look
needs those as much, and got none of them. Two older tools of the owner's (clean-backdrop, color-grade-ai) held more
fixes of the same general kind.

## Decision

- What any photo could need is the platform's, with no taste in it:
  - `rawdev`: denoise, demosaic, the camera's and Adobe's colour; `lens`: the lens corrected before anything is cut out;
    `masks`: the cut-outs.
  - `backdrop::matte`: the cut-out put right by colour, each pixel's share of the person and of the backdrop, and the
    person's own light on an edge without the backdrop's or the lens's colour (`persons_part`).
  - `backdrop::close`: the outline looked at again from close by. BiRefNet sees a whole photo at 1024 px, where a hand is
    forty: fingers run together and a clear heel or a loose lace is lost. The same model looks at squares a third of the
    photo wide along the outline, some ten of them, a second or two in all on the graphics card. A look moves the outline
    only near where it was; one that contradicts what is sure is left out; and nothing the first cut-out was sure of is given
    up unless it has the backdrop's colour. Needs the cut-out component; on a Mac, where the model runs in a worker, the
    first outline stays for now.
  - `backdrop::set`: the backdrop as a clean set. How clean is the caller's: `Clean { shadows, falloff, ground }`.
  - `backdrop::skin`: a person's own skin, measured. `backdrop::check`: the finished edges, measured.
  - What is thin has its own colour: a nail's tip, or a strip of skin beside a dress, is too narrow to hold any pixel surely
    inside the outline, and used to take its neighbour's. A painted nail the cut-out left out of a hand is given back.
  - What the cut-out had right stays: colour takes from it only where the photo has no edge.
  - `backdrop::skin::Shape`: how alive lit skin looks (shade, shine, how its colour turns between them, the face against
    the body). It measures; the limits are the look's, from the owner's own finished portraits.
- A look is what's left: how light the face is, how rich the skin, how far colours on the person pop, shine, eyes, lips.
- A move changes no pixel: finished photos are compared byte for byte before and after.

## Skin in the glossy look

Lit skin isn't one colour: its shade is deep and red, its light pale and golden. The first version evened light and colour
out, and next to the owner's own edits read as matte. So light on skin is left as it fell, its colour turns with it, and
the body stands a little behind the face. Where an arm caught more light than the face it comes down behind it; with no
face seen, and a head more than a stop darker than the body (hair), the body sets the light.

On a coloured set the floor lights the underside of a leg in its own colour. That is told from red cloth and nails by its
soft edge (`backdrop::skin::lit_by_floor`) and brought back to skin; the set itself, seen between fingers, is as bright as
the set and is left.

## The studio finish in an edit, and a crop with it

- `Edit::studio` is the finish and the skin it keeps to. It is the picture the tools start from, as a profile is, but not
  a `Profile`: it carries numbers, and an older Emba reading the edit must still know its profile. The lens is corrected
  in it, so the lens step is off. When it can't be made (no Adobe profile, a component missing) the render fails and says
  why; the plain picture is never shown in its place.
- It takes seconds on the graphics card, so `rawdev::studio` keeps its pictures: 3504 px, by the photo's content, for
  looking at. A full-size export develops anew.
- `develop::autocrop` is the platform's: the person's box and face from the cut-out the finish already made. Its limits
  are the owner's crops of thirty finished portraits; it crops or leaves alone the same twenty-five of them. It doesn't
  straighten.
- A suggestion may now hold a crop, which ADR 0019 kept from agents. It is beside the look, not in it: an agent's JSON is
  still refused one, and it is never laid over a crop the owner made.

## What the older tools had, and where it is

| Fix | From | In Emba |
|---|---|---|
| Shadow lift, with a strength | clean-backdrop | `Clean::shadows` |
| Texture smoothing: creases, scuffs, marks | clean-backdrop | `backdrop::set` (a smooth set is laid, not a blur) |
| Colour outliers, foreign objects: the wall or stand past the paper | clean-backdrop | `backdrop::set` |
| Thin strands kept: laces, chains, straps | clean-backdrop | `backdrop::matte`, by colour at full size |
| Shade under the feet kept | clean-backdrop | `Clean::ground` |
| A real floor (wood, tile) told from paper and left alone | clean-backdrop | **missing**: a different floor is painted over |
| On finished JPEGs, not only raws | clean-backdrop | **missing**: the studio finish needs the raw |
| Red skin turned to peach | color-grade-ai | `suggest::skin_fix`, in the golden look only |
| Purple and pink stage light tamed, green or yellow casts | color-grade-ai | `suggest::auto`, from the frame's mid-tones |
| White balance from skin, for coloured light | color-grade-ai | **missing** for stills: `auto` goes by the whole frame |
| Over- and underexposure | color-grade-ai | `suggest::auto` |
| Contrast, warmth and saturation presets | color-grade-ai | looks, not fixes |
| Matching a second camera; light changing through a clip | color-grade-ai | video; not Emba's |

## Consequences

- The three missing ones are the platform's to gain, for every look.
- A look can't quietly fix a fault for itself alone: there is a place for it.
