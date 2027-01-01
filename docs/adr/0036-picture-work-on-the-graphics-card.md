# 0036. Long picture sums run on the graphics card through wgpu, with a processor twin

Accepted, 2027-01-01

## Context

The studio finish took about 100 seconds of processor time a photo while the graphics card waited between AI models. Most
of it was three sums made on every pixel of a 33-megapixel picture: whose each pixel is, its light and skin, and the
colours the finished edges are checked by. CLAUDE.md asks for the card first.

## Decision

- `src/compute` runs WGSL programs through **wgpu** (DirectX or Vulkan on Windows, Metal on a Mac, Vulkan on Linux), which
  the Edit view's shaders are written in already. ONNX Runtime, which runs the AI, was the other way: it is there, but such
  a sum is hundreds of its small steps, each over the whole memory.
- **Every program has a Rust twin** that says why each line is there. It runs where there is no card (WSL has none for
  wgpu), or the card fails, and the log says so. A test holds the two within 1/255, on Mesa's software card in CI.
- **In strips** of two million pixels, two under way at a time: the AI models keep most of the card's memory.
- What is left on the processor was made cheaper without changing a bit: blurs, largest-nearby and distance maps a row at
  a time, the backdrop's surface fitted by rows, the AI's helper threads no longer spinning while the card works.

`EMBA_COMPUTE=cpu` keeps it on the processor.

Tried and left out: a second copy of the cut-out network. Two gave a look in 278 ms instead of 416, but each takes 5 GB
of the card's memory, and with three the card crawled. Another memory allocator changed nothing.

## Consequences

- On an RTX 4070 Ti with another program using it, the finish after the cut-outs went from 11.3 to 5.7 seconds at 33
  megapixels; no value was off by more than 0.1 of 255.
- A change to one of these sums is made twice, in Rust and in WGSL; the test fails when one is forgotten.
- Exports from WSL use the processor for this; the Windows build uses the card.
