//! Picture sums on the graphics card, for work that does the same long sum on every pixel. A step is a WGSL program
//! ([`Program`]) that stands beside its Rust twin; the twin is what a computer without a card runs, and a test holds the
//! two together (on Mesa's software card where there is no other). Everything goes through in strips, so a photo takes
//! little of the card's memory while the AI models hold most of it.
//!
//! `EMBA_COMPUTE=cpu` keeps it all on the processor; `soft` allows a software card (tests).

use anyhow::{Context, Result, anyhow, bail};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// What every program may use: the light and colour sums of `backdrop`, and the camera profile.
const COMMON: &str = include_str!("common.wgsl");

/// Pixels that go through at once.
pub(crate) const STRIP: usize = 2 << 20;

struct Card {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

/// The card, found once. None: there is none to use, and why is in the log.
fn card() -> Option<&'static Card> {
    static CARD: OnceLock<Option<Card>> = OnceLock::new();
    CARD.get_or_init(|| match find() {
        Ok(c) => c,
        Err(e) => {
            tracing::info!("picture work runs on the processor: {e:#}");
            None
        }
    })
    .as_ref()
}

fn find() -> Result<Option<Card>> {
    let want = std::env::var("EMBA_COMPUTE").unwrap_or_default();
    if want == "cpu" {
        return Ok(None);
    }
    let soft = want == "soft" || cfg!(test);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .context("no graphics card answers")?;
    let info = adapter.get_info();
    if info.device_type == wgpu::DeviceType::Cpu && !soft {
        bail!("{} only pretends to be a graphics card", info.name);
    }
    let limits = wgpu::Limits { max_storage_buffers_per_shader_stage: 8, ..wgpu::Limits::default() };
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("emba"),
        required_limits: limits,
        ..Default::default()
    }))
    .with_context(|| format!("{} gives no device", info.name))?;
    tracing::info!("picture work runs on {} ({})", info.name, info.backend);
    Ok(Some(Card { device, queue }))
}

/// Whether picture work can go to the card.
pub fn available() -> bool {
    card().is_some()
}

/// A camera profile (`rawdev::adobe::Look`) as the programs take it.
pub(crate) struct Profile {
    pub(crate) to_wide: [[f32; 3]; 3],
    pub(crate) to_srgb: [[f32; 3]; 3],
    pub(crate) exposure: f32,
    /// The hue, saturation and value tables in their order: those before `exposure` first ([`Self::before`] of them).
    pub(crate) tables: Vec<Table>,
    pub(crate) before: usize,
    pub(crate) curve: Vec<f32>,
}

pub(crate) struct Table {
    pub(crate) size: [usize; 3],
    pub(crate) srgb_value: bool,
    pub(crate) data: Vec<[f32; 3]>,
}

impl Profile {
    /// One list of numbers: both matrices, the exposure, where things are, then the things. `common.wgsl` reads it.
    fn packed(&self) -> Vec<f32> {
        const HEAD: usize = 24;
        let mut head: Vec<f32> = self.to_wide.iter().chain(&self.to_srgb).flatten().copied().collect();
        head.extend([self.exposure, self.tables.len() as f32, self.before as f32, self.curve.len() as f32]);
        head.resize(HEAD, 0.0);
        let (mut of, mut all) = (vec![], self.curve.clone());
        let start = HEAD + 5 * self.tables.len();
        for t in &self.tables {
            of.extend([(start + all.len()) as f32, t.size[0] as f32, t.size[1] as f32, t.size[2] as f32, t.srgb_value as u8 as f32]);
            all.extend(t.data.iter().flatten());
        }
        head.extend(of);
        head.extend(all);
        head
    }
}

/// Numbers a program is given by name: in WGSL they are `k.name`.
pub(crate) type Named<'a> = &'a [(&'a str, f32)];

/// Pictures smaller than the photo, of which a strip takes only the rows it needs. In WGSL, `at1(n, u, v)` or
/// `at3(n, u, v)` of the n-th, as `Map::at` does it.
pub(crate) struct Maps<'a>(pub(crate) Vec<(usize, usize, usize, &'a [f32])>);

impl<'a> Maps<'a> {
    /// (`v`: `w`×`h` of `N` values each.)
    pub(crate) fn add<const N: usize>(&mut self, w: usize, h: usize, v: &'a [[f32; N]]) {
        self.0.push((w, h, N, v.as_flattened()));
    }

    /// What rows `from..to` (shares of the height) need: the numbers, and for each picture its width, height, first row
    /// and where it starts.
    fn rows(&self, from: f32, to: f32) -> (Vec<f32>, Vec<u32>) {
        let (mut all, mut of) = (vec![], vec![]);
        for (w, h, n, v) in &self.0 {
            let top = ((from * *h as f32 - 1.5).max(0.0) as usize).min(h - 1);
            let end = ((to * *h as f32 + 2.0) as usize).clamp(top + 1, *h);
            of.extend([*w as u32, *h as u32, top as u32, all.len() as u32]);
            all.extend_from_slice(&v[top * w * n..end * w * n]);
        }
        (all, of)
    }
}

/// A WGSL program run on every pixel: its `steps` one after the other, after what all programs share. All but the last
/// run on the strip's margins as well, and leave what the next needs in `tmp`.
pub(crate) struct Program {
    name: &'static str,
    source: &'static str,
    steps: &'static [&'static str],
    made: Mutex<Option<std::sync::Arc<Made>>>,
}

struct Made {
    layout: wgpu::BindGroupLayout,
    steps: Vec<wgpu::ComputePipeline>,
}

/// What a program takes: `px` has `per` numbers a pixel (`src`), `tmp` has `between`, its answer `out` (`dst`) has
/// `gives`, and `tally` counts.
pub(crate) struct Job<'a> {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) per: usize,
    pub(crate) between: usize,
    pub(crate) gives: usize,
    /// Rows above and below a strip that it looks at (fewer at the picture's edge).
    pub(crate) margin: usize,
    pub(crate) numbers: Named<'a>,
    pub(crate) maps: &'a Maps<'a>,
    /// For those that draw (`look`).
    pub(crate) profile: Option<&'a Profile>,
}

/// A strip's buffers on the card. Two take turns: while one is worked on, the other is filled or read.
struct Slot {
    numbers: Vec<f32>,
    input: wgpu::Buffer,
    between: wgpu::Buffer,
    output: wgpu::Buffer,
    tally: wgpu::Buffer,
    back: wgpu::Buffer,
    /// The strip under way: its first pixel and bytes, and what says when it is done.
    busy: Option<(usize, u64, wgpu::SubmissionIndex)>,
}

fn bytes(v: &[f32]) -> &[u8] {
    // SAFETY: f32 has no padding and any of its bytes can be read as u8; the length is that of the same memory.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) }
}

impl Program {
    pub(crate) const fn new(name: &'static str, source: &'static str, steps: &'static [&'static str]) -> Program {
        Program { name, source, steps, made: Mutex::new(None) }
    }

    fn text(&self, numbers: Named) -> String {
        let k: String = numbers.iter().map(|(n, _)| format!("  {n}: f32,\n")).collect();
        let own = "  w: u32,\n  h: u32,\n  top: u32,\n  count: u32,\n  above: u32,\n  all: u32,\n";
        format!("struct Numbers {{\n{own}{k}}}\n{COMMON}\n{}", self.source)
    }

    fn ready(&self, c: &Card, numbers: Named) -> Result<std::sync::Arc<Made>> {
        let mut made = self.made.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(p) = made.as_ref() {
            return Ok(p.clone());
        }
        let t = std::time::Instant::now();
        let scope = c.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = c.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(self.name),
            source: wgpu::ShaderSource::Wgsl(self.text(numbers).into()),
        });
        // As `common.wgsl` numbers them.
        let entry = |i: u32| wgpu::BindGroupLayoutEntry {
            binding: i,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: if i == 0 { wgpu::BufferBindingType::Uniform } else { wgpu::BufferBindingType::Storage { read_only: i < 5 } },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let entries: Vec<_> = (0..8).map(entry).collect();
        let layout = c.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(self.name), entries: &entries });
        let whole = c.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(self.name),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let step = |name: &&'static str| {
            c.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(name),
                layout: Some(&whole),
                module: &module,
                entry_point: Some(name),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let steps = self.steps.iter().map(step).collect();
        if let Some(e) = pollster::block_on(scope.pop()) {
            bail!("the {} program isn't taken: {e}", self.name);
        }
        tracing::debug!("the {} program is ready on the card in {} ms", self.name, t.elapsed().as_millis());
        Ok(made.insert(std::sync::Arc::new(Made { layout, steps })).clone())
    }

    /// Runs it on a whole picture. `src` fills numbers (`per` for each pixel from the first given), `dst` takes the answer
    /// (`gives` each) in order. Gives the two counts. An error leaves the picture to the program's twin.
    pub(crate) fn run(&self, job: &Job, src: impl Fn(usize, &mut [f32]), mut dst: impl FnMut(usize, &[f32])) -> Result<[u32; 2]> {
        let c = card().context("there is no card")?;
        let p = self.ready(c, job.numbers)?;
        let scopes = || [wgpu::ErrorFilter::Validation, wgpu::ErrorFilter::OutOfMemory].map(|f| c.device.push_error_scope(f));
        let clear = |[a, b]: [wgpu::ErrorScopeGuard; 2]| -> Result<()> {
            for s in [b, a] {
                if let Some(e) = pollster::block_on(s.pop()) {
                    bail!("the card refused the {} program: {e}", self.name);
                }
            }
            Ok(())
        };
        use wgpu::BufferUsages as U;
        let buffer = |size: usize, usage: U| {
            let size = size.max(16).next_multiple_of(16) as u64;
            c.device.create_buffer(&wgpu::BufferDescriptor { label: Some(self.name), size, usage, mapped_at_creation: false })
        };
        let filled = |data: &[u8], usage: U| {
            let b = buffer(data.len(), usage | U::COPY_DST);
            c.queue.write_buffer(&b, 0, data);
            b
        };
        let (w, h) = (job.w, job.h);
        let rows = (STRIP / w).clamp(1, h);
        let most = (rows + 2 * job.margin).min(h) * w;
        let scope = scopes();
        let profile = filled(bytes(&job.profile.map(Profile::packed).unwrap_or_default()), U::STORAGE | U::COPY_DST);
        let mut slots: Vec<Slot> = (0..h.div_ceil(rows).min(2))
            .map(|_| Slot {
                numbers: vec![0.0; most * job.per],
                input: buffer(most * job.per * 4, U::STORAGE | U::COPY_DST),
                between: buffer(most * job.between * 4, U::STORAGE),
                output: buffer(rows * w * job.gives * 4, U::STORAGE | U::COPY_SRC),
                tally: buffer(16, U::STORAGE | U::COPY_SRC | U::COPY_DST),
                back: buffer(rows * w * job.gives * 4 + 16, U::MAP_READ | U::COPY_DST),
                busy: None,
            })
            .collect();
        clear(scope)?;
        let mut counts = [0u32; 2];
        let mut collect = |slot: &mut Slot| -> Result<()> {
            let Some((first, size, index)) = slot.busy.take() else { return Ok(()) };
            let (tx, rx) = std::sync::mpsc::channel();
            let of = slot.back.slice(0..16 + size);
            of.map_async(wgpu::MapMode::Read, move |r| drop(tx.send(r)));
            let wait = wgpu::PollType::Wait { submission_index: Some(index), timeout: Some(Duration::from_secs(60)) };
            c.device.poll(wait).context("the card doesn't answer")?;
            rx.recv().context("the card went away")?.context("the card's answer can't be read")?;
            {
                let seen = of.get_mapped_range().map_err(|e| anyhow!("{e}"))?;
                let word = |i: usize| u32::from_le_bytes(std::array::from_fn(|b| seen[4 * i + b]));
                (0..2).for_each(|i| counts[i] += word(i));
                // SAFETY: any four bytes are an f32; only the part that is aligned and whole is taken, which is checked.
                let (a, v, b) = unsafe { seen[16..].align_to::<f32>() };
                if !a.is_empty() || !b.is_empty() {
                    bail!("the card's answer isn't aligned");
                }
                dst(first, v);
            }
            slot.back.unmap();
            Ok(())
        };
        for (turn, top) in (0..h).step_by(rows).enumerate() {
            let many = slots.len();
            let slot = &mut slots[turn % many];
            collect(slot)?;
            let n = rows.min(h - top);
            let above = job.margin.min(top);
            let all = (above + n + job.margin.min(h - top - n)) * w;
            let scope = scopes();
            let px = &mut slot.numbers[..all * job.per];
            src((top - above) * w, px);
            c.queue.write_buffer(&slot.input, 0, bytes(px));
            let (maps, of) = job.maps.rows((top - above) as f32 / h as f32, (top - above + all / w) as f32 / h as f32);
            let maps = filled(bytes(&maps), U::STORAGE);
            let of: Vec<u8> = of.iter().flat_map(|v| v.to_le_bytes()).collect();
            let of = filled(&of, U::STORAGE);
            let mut k: Vec<u8> = [w, h, top, n * w, above, all].iter().flat_map(|v| (*v as u32).to_le_bytes()).collect();
            k.extend(job.numbers.iter().flat_map(|(_, v)| v.to_le_bytes()));
            k.resize(k.len().next_multiple_of(16), 0);
            let k = filled(&k, U::UNIFORM);
            c.queue.write_buffer(&slot.tally, 0, &[0; 16]);
            let given = [&k, &slot.input, &maps, &of, &profile, &slot.output, &slot.tally, &slot.between];
            let entries: Vec<_> = given
                .iter()
                .enumerate()
                .map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() })
                .collect();
            let group =
                c.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(self.name), layout: &p.layout, entries: &entries });
            let mut e = c.device.create_command_encoder(&Default::default());
            for (i, step) in p.steps.iter().enumerate() {
                let mut pass = e.begin_compute_pass(&Default::default());
                pass.set_pipeline(step);
                pass.set_bind_group(0, &group, &[]);
                let count = if i + 1 == p.steps.len() { n * w } else { all };
                pass.dispatch_workgroups(count.div_ceil(64) as u32, 1, 1);
            }
            let size = (n * w * job.gives * 4) as u64;
            e.copy_buffer_to_buffer(&slot.output, 0, &slot.back, 16, size);
            e.copy_buffer_to_buffer(&slot.tally, 0, &slot.back, 0, 16);
            slot.busy = Some((top * w, size, c.queue.submit([e.finish()])));
            clear(scope)?;
        }
        let turn = h.div_ceil(rows);
        let many = slots.len();
        for i in 0..many {
            collect(&mut slots[(turn + i) % many])?;
        }
        Ok(counts)
    }
}
