//! Draws the world with wgpu: two shadow layers, one lit pass, then an upscale to the window.
mod surface;
mod texture;

use crate::asset::{MAX_BONES, Model, Surface, Vertex};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::camera::rh::{proj::directx as proj, view};
use glam::{Mat4, Vec3, Vec4};
use wgpu::util::DeviceExt;

const WORLD_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The height given to water where there is none.
const DRY: f32 = -1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// World resolution relative to the window. The interface is never scaled.
    pub scale: f32,
    pub shadow_size: u32,
    pub samples: u32,
    pub near_shadows: f32,
    pub far_shadows: f32,
    /// The size of the picture of the banks that water throws back, relative to the world's. At 0 it is not drawn and
    /// water shows only the sky.
    pub mirror: f32,
    /// Frames for which that picture is kept before it is drawn again.
    pub mirror_age: u32,
    /// How many of the nearest flames light what is about them, at most `LAMPS`.
    pub lamps: usize,
}
/// As many as the shader has room for.
const LAMPS: usize = 6;
/// Frames in a row over this many seconds each are slow.
const SLOW: f32 = 1.0 / 28.0;
/// How many slow frames, less the quick ones between them, lower the quality by a step.
const PATIENCE: f32 = 90.0;
impl Quality {
    /// A phone, or a browser that has only WebGL2.
    pub const PHONE: Self = Quality {
        scale: 0.7,
        shadow_size: 1024,
        samples: 4,
        near_shadows: 9.0,
        far_shadows: 70.0,
        mirror: 0.22,
        mirror_age: 3,
        lamps: 3,
    };
    /// A browser with WebGPU on a large screen.
    pub const BROWSER: Self = Quality {
        scale: 0.7,
        shadow_size: 1024,
        samples: 4,
        near_shadows: 9.0,
        far_shadows: 70.0,
        mirror: 0.3,
        mirror_age: 2,
        lamps: 4,
    };
    pub const DESKTOP: Self = Quality {
        scale: 1.0,
        shadow_size: 2048,
        samples: 4,
        near_shadows: 12.0,
        far_shadows: 110.0,
        mirror: 0.5,
        mirror_age: 1,
        lamps: LAMPS,
    };

    /// Where to begin. `short_side` is that of the window in points, not pixels.
    pub fn start(browser: bool, webgl: bool, short_side: f32) -> Self {
        match browser {
            false => Self::DESKTOP,
            true if webgl || short_side < 600.0 => Self::PHONE,
            true => Self::BROWSER,
        }
    }

    /// The next cheaper picture, if there is one: first water that shows only the sky, then fewer pixels.
    fn lower(self) -> Option<Self> {
        if self.mirror > 0.0 {
            Some(Self { mirror: 0.0, ..self })
        } else if self.scale > 0.6 {
            Some(Self {
                scale: self.scale * 0.8,
                lamps: self.lamps.min(3),
                ..self
            })
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    pub fov_y: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Light {
    /// Toward the sun.
    pub sun: Vec3,
    pub sun_color: Vec3,
    pub sky: Vec3,
    pub ground: Vec3,
    pub haze: f32,
    pub exposure: f32,
    /// 0 to 1: how much snow lies on what faces the sky. Leaves are bare from the first of it.
    /// -1 is the green half of the year.
    pub snow: f32,
    /// 1 by day, 0 in the dead of night: how bright the sky itself is.
    pub day: f32,
}
impl Light {
    /// The same place at another time of day: a low red sun morning and evening, a blue moon between.
    pub fn at(self, now: bb_sim::calendar::Time) -> Self {
        // Hours of sunrise and sunset by the month, near enough for the latitude.
        const RISE: [f32; 12] = [8.0, 7.2, 6.2, 5.2, 4.3, 3.8, 4.1, 4.9, 5.7, 6.5, 7.3, 8.0];
        let rise = RISE[(now.date().month - 1) as usize];
        let hour = now.minute_of_day() as f32 / 60.0;
        // Hours of daylight still to come, or behind us; below nothing the sun is down.
        let left = (hour - rise).min(24.0 - rise - hour);
        let day = ((left + 1.0) / 1.0).clamp(0.0, 1.0);
        let high = (left / 1.2).clamp(0.0, 1.0);
        let low = Vec3::new(self.sun.x, 0.16, self.sun.z).normalize();
        let evening = Light {
            sun: low,
            sun_color: Vec3::new(1.0, 0.50, 0.25) * 5.5,
            sky: Vec3::new(0.34, 0.34, 0.52),
            ground: self.ground * 0.75,
            day: 0.75,
            ..self
        };
        // Bright enough to play by: night on a stage, not night in a wood.
        let night = Light {
            sun: Vec3::new(self.sun.x, 0.62, self.sun.z).normalize(),
            sun_color: Vec3::new(0.40, 0.55, 0.95) * 1.5,
            sky: Vec3::new(0.16, 0.22, 0.40),
            ground: Vec3::new(0.10, 0.11, 0.17),
            day: 0.0,
            ..self
        };
        if day < 1.0 {
            // The sun fades out where it stands before the moon has any strength, so shadows never swing.
            let part = if day > 0.5 { evening.sun } else { night.sun };
            let strength = (day * 2.0 - 1.0).abs();
            let mut l = night.toward(evening, day);
            l.sun = part;
            l.sun_color = strength
                * if day > 0.5 {
                    evening.sun_color
                } else {
                    night.sun_color
                };
            return l;
        }
        evening.toward(self, high)
    }

    /// Part of the way from this light to another.
    fn toward(self, to: Light, t: f32) -> Light {
        Light {
            sun: self.sun.lerp(to.sun, t).normalize(),
            sun_color: self.sun_color.lerp(to.sun_color, t),
            sky: self.sky.lerp(to.sky, t),
            ground: self.ground.lerp(to.ground, t),
            haze: self.haze + (to.haze - self.haze) * t,
            exposure: self.exposure + (to.exposure - self.exposure) * t,
            snow: to.snow,
            day: self.day + (to.day - self.day) * t,
        }
    }

    /// Late October sun over the left shoulder of the opening camera.
    pub fn afternoon() -> Self {
        Light {
            sun: Vec3::new(-0.62, 0.50, 0.42).normalize(),
            sun_color: Vec3::new(1.0, 0.75, 0.46) * 8.0,
            sky: Vec3::new(0.36, 0.44, 0.60) * 1.2,
            ground: Vec3::new(0.44, 0.32, 0.20) * 1.0,
            haze: 0.0042,
            exposure: 0.72,
            snow: 0.0,
            day: 1.0,
        }
    }

    /// A higher, whiter sun over green leaves.
    pub fn spring() -> Self {
        Light {
            sun: Vec3::new(-0.58, 0.66, 0.42).normalize(),
            sun_color: Vec3::new(1.0, 0.86, 0.66) * 7.4,
            sky: Vec3::new(0.38, 0.48, 0.64) * 1.25,
            ground: Vec3::new(0.36, 0.36, 0.22),
            haze: 0.0036,
            snow: -1.0,
            ..Light::afternoon()
        }
    }

    /// Out of doors in this place and month.
    pub fn outdoors(season: crate::scene::Season, month: u32) -> Self {
        match month {
            _ if season == crate::scene::Season::Winter => Light::winter(),
            3..=8 => Light::spring(),
            _ => Light::afternoon(),
        }
    }

    /// A low, pale sun over snow.
    pub fn winter() -> Self {
        Light {
            sun: Vec3::new(-0.66, 0.34, 0.42).normalize(),
            sun_color: Vec3::new(1.0, 0.80, 0.60) * 5.2,
            sky: Vec3::new(0.42, 0.50, 0.64) * 1.15,
            ground: Vec3::new(0.40, 0.40, 0.44),
            haze: 0.009,
            exposure: 0.72,
            snow: 1.0,
            day: 1.0,
        }
    }

    /// The same sun through windows, with less of the sky and more light thrown back by walls and candles.
    pub fn indoors() -> Self {
        Light {
            sky: Vec3::new(0.42, 0.40, 0.42) * 0.7,
            ground: Vec3::new(0.50, 0.34, 0.20) * 0.8,
            haze: 0.0,
            exposure: 1.08,
            ..Light::afternoon()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FrameData {
    view_proj: Mat4,
    inv_view_proj: Mat4,
    sun_view_proj: [Mat4; 2],
    eye: Vec4,
    sun_dir: Vec4,
    sun_color: Vec4,
    sky_color: Vec4,
    ground_color: Vec4,
    shadow: Vec4,
    mirror_view_proj: Mat4,
    /// x: the height of the water, y: 1 if its mirror was drawn, z: how many lamps follow.
    water: Vec4,
    /// Where the nearest flames are, and in `w` how brightly they shine.
    lamps: [Vec4; LAMPS],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Instance {
    pub transform: Mat4,
    /// Colour multiplier, and in `w` how far a person has aged since they were painted, 0 to 1 (below 0: the vertex
    /// colours are the thing's own, not shade painted into the set).
    pub tint: Vec4,
}
impl Instance {
    pub fn at(transform: Mat4) -> Self {
        Instance {
            transform,
            tint: Vec4::new(1.0, 1.0, 1.0, 0.0),
        }
    }
}

struct GpuPrimitive {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
    material: usize,
    skinned: bool,
}
struct GpuMaterial {
    group: wgpu::BindGroup,
    surface: Surface,
    double_sided: bool,
}
pub struct GpuModel {
    primitives: Vec<GpuPrimitive>,
    materials: Vec<GpuMaterial>,
    min: Vec3,
    max: Vec3,
    /// The box of its water, if it has any.
    water: Option<(Vec3, Vec3)>,
    /// Its flames, each with its strength.
    lamps: Vec<Vec4>,
}
/// Instances of one model. A skinned character has its own set, because the bones differ.
pub struct Batch {
    pub model: usize,
    pub instances: Vec<Instance>,
    buffer: wgpu::Buffer,
    bones: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    /// Replaces vertices of a primitive with expressive ones, for this character only.
    faces: Vec<(usize, wgpu::Buffer)>,
    pub visible: bool,
}

pub struct Target {
    pub width: u32,
    pub height: u32,
    msaa: Option<wgpu::TextureView>,
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    group: wgpu::BindGroup,
    /// The banks as water sees them: colour, depth, and the world's bindings with that colour among them.
    mirror: Option<(wgpu::TextureView, wgpu::TextureView)>,
    world: wgpu::BindGroup,
}

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub quality: Quality,
    shared: Shared,
    /// The world as seen from below the water.
    mirror_frame: (wgpu::Buffer, wgpu::BindGroup),
    mirror: wgpu::RenderPipeline,
    /// For the shadow passes, which cannot read the map they write.
    sun_frames: [(wgpu::Buffer, wgpu::BindGroup); 2],
    shadow_layers: [wgpu::TextureView; 2],
    material_layout: wgpu::BindGroupLayout,
    bone_layout: wgpu::BindGroupLayout,
    blit_layout: wgpu::BindGroupLayout,
    rest_bones: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    /// `[skinned][double sided]`
    world: [[wgpu::RenderPipeline; 2]; 2],
    /// `[skinned]`
    shadow: [wgpu::RenderPipeline; 2],
    sky: wgpu::RenderPipeline,
    blit: wgpu::RenderPipeline,
    target: Target,
    pub models: Vec<GpuModel>,
    pub batches: Vec<Batch>,
    white: wgpu::TextureView,
    flat: wgpu::TextureView,
    pub drawn_triangles: u64,
    pub draw_calls: u32,
    /// The view the mirror was last drawn from, and how many frames ago.
    mirrored: Option<(Mat4, u32)>,
    /// Slow frames of late, less the quick ones; below 0, frames still to wait before counting again.
    slow: f32,
    /// Of the window, in pixels.
    size: (u32, u32),
}

/// What every world pass binds first.
struct Shared {
    layout: wgpu::BindGroupLayout,
    frame: wgpu::Buffer,
    shadows: wgpu::TextureView,
    compare: wgpu::Sampler,
    layers: wgpu::TextureView,
    sampler: wgpu::Sampler,
    smooth: wgpu::Sampler,
}
impl Shared {
    fn group(
        &self,
        device: &wgpu::Device,
        frame: &wgpu::Buffer,
        mirror: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        use wgpu::BindingResource::{Sampler, TextureView};
        bind(
            device,
            &self.layout,
            vec![
                frame.as_entire_binding(),
                TextureView(&self.shadows),
                Sampler(&self.compare),
                TextureView(&self.layers),
                Sampler(&self.sampler),
                TextureView(mirror),
                Sampler(&self.smooth),
            ],
        )
    }
}

fn uniform(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}
fn image(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}
/// Metres beyond which nobody asks after a flame.
const LAMP_RANGE: f32 = 40.0;

/// Where a model burns: one lamp for flames that stand together, the brighter the larger they are.
fn flames(m: &Model) -> Vec<Vec4> {
    let mut found: Vec<(Vec3, Vec3)> = Vec::new();
    let points = m
        .primitives
        .iter()
        .filter(|p| m.materials[p.material].name == "flame")
        .flat_map(|p| &p.vertices)
        .map(|v| Vec3::from(v.position));
    for p in points {
        match found
            .iter_mut()
            .find(|(min, max)| (*min - 0.45).cmple(p).all() && (*max + 0.45).cmpge(p).all())
        {
            Some((min, max)) => (*min, *max) = (min.min(p), max.max(p)),
            None => found.push((p, p)),
        }
    }
    found
        .iter()
        .map(|(min, max)| ((*min + *max) / 2.0).extend((0.25 + 3.5 * (*max - *min).max_element()).min(1.4)))
        .collect()
}

fn sampling(binding: u32, kind: wgpu::SamplerBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(kind),
        count: None,
    }
}
fn bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    resources: Vec<wgpu::BindingResource>,
) -> wgpu::BindGroup {
    let entries: Vec<_> = resources
        .into_iter()
        .enumerate()
        .map(|(i, resource)| wgpu::BindGroupEntry {
            binding: i as u32,
            resource,
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &entries,
    })
}

/// Puts `new` in the first free slot, or at the end, and returns where.
fn reuse<T>(slots: &mut Vec<T>, free: impl Fn(&T) -> bool, new: T) -> usize {
    match slots.iter().position(free) {
        Some(i) => {
            slots[i] = new;
            i
        }
        None => {
            slots.push(new);
            slots.len() - 1
        }
    }
}

impl Renderer {
    /// `output` is the format of the view later given to [`Renderer::render`].
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        output: wgpu::TextureFormat,
        size: (u32, u32),
        quality: Quality,
    ) -> Self {
        use wgpu::{SamplerBindingType as S, ShaderStages as St, TextureViewDimension as Dim};
        let layout = |label, entries: &[_]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        let both = St::VERTEX_FRAGMENT;
        let shadow_image = wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: St::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                view_dimension: Dim::D2Array,
                multisampled: false,
            },
            count: None,
        };
        let frame_layout = layout(
            "frame",
            &[
                uniform(0, both),
                shadow_image,
                sampling(2, S::Comparison),
                wgpu::BindGroupLayoutEntry {
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: Dim::D2Array,
                        multisampled: false,
                    },
                    ..image(3)
                },
                sampling(4, S::Filtering),
                image(5),
                sampling(6, S::Filtering),
            ],
        );
        let sun_layout = layout("sun", &[uniform(0, both)]);
        let material_layout = layout(
            "material",
            &[
                uniform(0, both),
                image(1),
                image(2),
                image(3),
                sampling(4, S::Filtering),
            ],
        );
        let bone_layout = layout("bones", &[uniform(0, St::VERTEX)]);
        let blit_layout = layout("blit", &[image(0), sampling(1, S::Filtering)]);

        let buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let frame = buffer("frame", size_of::<FrameData>() as u64);
        let map = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shadows"),
            size: wgpu::Extent3d {
                width: quality.shadow_size,
                height: quality.shadow_size,
                depth_or_array_layers: 2,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let all = map.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(Dim::D2Array),
            ..Default::default()
        });
        let shadow_layers = [0, 1].map(|i| {
            map.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(Dim::D2),
                base_array_layer: i,
                array_layer_count: Some(1),
                ..Default::default()
            })
        });
        let linear = wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        };
        let compare = device.create_sampler(&wgpu::SamplerDescriptor {
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..linear.clone()
        });
        let smooth = device.create_sampler(&linear);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 4,
            ..linear
        });
        let white = texture::solid(&device, &queue, [255; 4]);
        let flat = texture::solid(&device, &queue, [128, 128, 255, 255]);
        let layers: Vec<_> = surface::LAYERS
            .iter()
            .map(|jpeg| {
                let i = image::load_from_memory(jpeg)
                    .expect("a picture built into the game")
                    .into_rgba8();
                crate::asset::Image {
                    width: i.width(),
                    height: i.height(),
                    rgba: i.into_raw(),
                }
            })
            .collect();
        let shared = Shared {
            layout: frame_layout,
            frame,
            shadows: all,
            compare,
            layers: texture::stack(&device, &queue, &layers),
            sampler: sampler.clone(),
            smooth: smooth.clone(),
        };
        let below = buffer("mirror", size_of::<FrameData>() as u64);
        let mirror_frame = (below.clone(), shared.group(&device, &below, &white));
        let sun_frames = ["sun near", "sun far"].map(|l| {
            let b = buffer(l, size_of::<FrameData>() as u64);
            let g = bind(&device, &sun_layout, vec![b.as_entire_binding()]);
            (b, g)
        });
        let rest = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("rest bones"),
            contents: cast_slice(&[Mat4::IDENTITY; MAX_BONES]),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let rest_bones = bind(&device, &bone_layout, vec![rest.as_entire_binding()]);

        let shader = device.create_shader_module(wgpu::include_wgsl!("world.wgsl"));
        let blit_shader = device.create_shader_module(wgpu::include_wgsl!("blit.wgsl"));
        let pipes = Pipes {
            device: &device,
            shader: &shader,
        };
        let world_layout = pipes.layout(&[&shared.layout, &material_layout, &bone_layout]);
        let shadow_layout = pipes.layout(&[&sun_layout, &material_layout, &bone_layout]);
        let n = quality.samples;
        let world = ["vs_static", "vs_skinned"].map(|vs| {
            [Some(wgpu::Face::Back), None]
                .map(|cull| pipes.build(&world_layout, vs, Some("fs_main"), true, cull, n))
        });
        let shadow = ["vs_shadow_static", "vs_shadow_skinned"]
            .map(|vs| pipes.build(&shadow_layout, vs, None, true, None, 1));
        let mirror = pipes.build(&world_layout, "vs_static", Some("fs_mirror"), true, None, 1);
        let sky = pipes.build(
            &pipes.layout(&[&shared.layout]),
            "vs_sky",
            Some("fs_sky"),
            false,
            None,
            n,
        );
        let blit = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("blit"),
            layout: Some(&pipes.layout(&[&blit_layout])),
            vertex: wgpu::VertexState {
                module: &blit_shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &blit_shader,
                entry_point: Some(if output.has_srgb_suffix() {
                    "fs"
                } else {
                    "fs_encode"
                }),
                compilation_options: Default::default(),
                targets: &[Some(output.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let target = Target::new(&device, &blit_layout, &shared, &white, size, quality);
        Renderer {
            quality,
            shared,
            mirror_frame,
            mirror,
            sun_frames,
            shadow_layers,
            material_layout,
            bone_layout,
            blit_layout,
            rest_bones,
            sampler,
            world,
            shadow,
            sky,
            blit,
            target,
            models: vec![],
            batches: vec![],
            white,
            flat,
            drawn_triangles: 0,
            draw_calls: 0,
            mirrored: None,
            slow: 0.0,
            size,
            device,
            queue,
        }
    }

    pub fn resize(&mut self, size: (u32, u32)) {
        self.size = size;
        self.mirrored = None;
        self.target = Target::new(
            &self.device,
            &self.blit_layout,
            &self.shared,
            &self.white,
            size,
            self.quality,
        );
    }

    /// Told how long the last frame took, gives up some of the picture where the machine cannot keep pace.
    pub fn pace(&mut self, seconds: f32) {
        // A single long stop is loading, or another window, and says nothing of the drawing.
        if seconds > 0.2 {
            return;
        }
        self.slow = match () {
            _ if self.slow < 0.0 => self.slow + 1.0,
            _ if seconds > SLOW => self.slow + 1.0,
            _ => (self.slow - 1.0).max(0.0),
        };
        if self.slow >= PATIENCE {
            // The new picture gets a longer trial than the first: no flickering from level to level.
            self.slow = -2.0 * PATIENCE;
            if let Some(q) = self.quality.lower() {
                log::info!("slow frames: {q:?}");
                self.quality = q;
                self.resize(self.size);
            }
        }
    }

    pub fn add_model(&mut self, m: &Model) -> usize {
        // An image is colour if any material uses it as such; other maps hold plain numbers.
        let views: Vec<_> = (0..m.images.len())
            .map(|i| {
                let color = m.materials.iter().any(|x| x.albedo == Some(i));
                texture::upload(&self.device, &self.queue, &m.images[i], color)
            })
            .collect();
        let pick = |i: Option<usize>, or| i.map_or(or, |i: usize| &views[i]);
        let materials = m
            .materials
            .iter()
            .map(|x| {
                let cloth = ["cloth", "wool", "velvet", "linen"]
                    .iter()
                    .any(|c| x.name.contains(c));
                let finish = surface::finish(&x.name);
                let name = surface::plain(&x.name);
                let data = [
                    Vec4::from(x.base),
                    Vec3::from(x.emissive).extend(x.cutoff),
                    Vec4::new(
                        x.metallic,
                        x.roughness,
                        match x.surface {
                            Surface::Water => 1.0,
                            _ if ["leaf", "leaves", "canopy"].iter().any(|n| x.name.contains(n)) => 2.0,
                            _ if x.name.ends_with("_skin") => 3.0,
                            _ if ["_hair", "_beard", "_lashes"].iter().any(|n| x.name.ends_with(n)) => 4.0,
                            _ if x.name.ends_with("_eyes") => 5.0,
                            _ if ["window", "glass", "glow_window"].contains(&name) => 6.0,
                            _ if surface::PAINTED.contains(&name) => 7.0,
                            _ if x.name.starts_with("wet_") => 8.0,
                            _ if x.name == "flame" => 9.0,
                            _ if x.name == "smoke" => 10.0,
                            _ => 0.0,
                        },
                        cloth as u32 as f32,
                    ),
                    finish.grain,
                    finish.wear,
                    Vec4::new(surface::motion(&x.name), 0.0, 0.0, 0.0),
                ];
                let buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&x.name),
                    contents: cast_slice(&data),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
                let group = bind(
                    &self.device,
                    &self.material_layout,
                    vec![
                        buffer.as_entire_binding(),
                        wgpu::BindingResource::TextureView(pick(x.albedo, &self.white)),
                        wgpu::BindingResource::TextureView(pick(x.normal, &self.flat)),
                        wgpu::BindingResource::TextureView(pick(x.metal_rough, &self.white)),
                        wgpu::BindingResource::Sampler(&self.sampler),
                    ],
                );
                GpuMaterial {
                    group,
                    surface: x.surface,
                    double_sided: x.double_sided,
                }
            })
            .collect();
        let primitives = m
            .primitives
            .iter()
            .map(|p| GpuPrimitive {
                vertices: self.vertex_buffer(&p.vertices),
                indices: self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: cast_slice(&p.indices),
                    usage: wgpu::BufferUsages::INDEX,
                }),
                count: p.indices.len() as u32,
                material: p.material,
                skinned: p.skinned,
            })
            .collect();
        let model = GpuModel {
            primitives,
            materials,
            min: m.min,
            max: m.max,
            lamps: flames(m),
            water: m
                .primitives
                .iter()
                .filter(|p| m.materials[p.material].surface == Surface::Water)
                .flat_map(|p| &p.vertices)
                .map(|v| Vec3::from(v.position))
                .fold(None, |b, p| {
                    let (min, max): (Vec3, Vec3) = b.unwrap_or((p, p));
                    Some((min.min(p), max.max(p)))
                }),
        };
        reuse(&mut self.models, |old| old.primitives.is_empty(), model)
    }

    fn vertex_buffer(&self, v: &[Vertex]) -> wgpu::Buffer {
        self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: cast_slice(v),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        })
    }

    pub fn add_batch(&mut self, model: usize, instances: Vec<Instance>, skinned: bool) -> usize {
        let buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("instances"),
            contents: cast_slice(&instances),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let bones = skinned.then(|| {
            let b = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("bones"),
                contents: cast_slice(&[Mat4::IDENTITY; MAX_BONES]),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
            let g = bind(&self.device, &self.bone_layout, vec![b.as_entire_binding()]);
            (b, g)
        });
        let batch = Batch {
            model,
            instances,
            buffer,
            bones,
            faces: vec![],
            visible: true,
        };
        reuse(&mut self.batches, |old| old.instances.is_empty(), batch)
    }

    /// Frees a batch but keeps its model for others to come. The number may then be given out again.
    pub fn release(&mut self, batch: usize) {
        let b = &mut self.batches[batch];
        b.instances.clear();
        (b.bones, b.faces) = (None, vec![]);
    }

    /// Frees a batch and the model only it uses.
    pub fn remove(&mut self, batch: usize) {
        self.release(batch);
        let model = self.batches[batch].model;
        if !self
            .batches
            .iter()
            .any(|b| b.model == model && !b.instances.is_empty())
        {
            self.models[model].primitives.clear();
            self.models[model].materials.clear();
        }
    }

    /// Moves existing instances. The number of them stays the same.
    pub fn place(&mut self, batch: usize, instances: &[Instance]) {
        let b = &mut self.batches[batch];
        assert_eq!(b.instances.len(), instances.len());
        b.instances.copy_from_slice(instances);
        self.queue.write_buffer(&b.buffer, 0, cast_slice(instances));
    }
    pub fn pose(&self, batch: usize, palette: &[Mat4]) {
        if let Some((buffer, _)) = &self.batches[batch].bones {
            self.queue.write_buffer(buffer, 0, cast_slice(palette));
        }
    }
    pub fn express(&mut self, batch: usize, primitive: usize, vertices: &[Vertex]) {
        if let Some((_, b)) = self.batches[batch].faces.iter().find(|(p, _)| *p == primitive) {
            self.queue.write_buffer(b, 0, cast_slice(vertices));
        } else {
            let b = self.vertex_buffer(vertices);
            self.batches[batch].faces.push((primitive, b));
        }
    }

    pub fn render(&mut self, output: &wgpu::TextureView, camera: &Camera, light: &Light, seconds: f32) {
        let aspect = self.target.width as f32 / self.target.height as f32;
        let view = view::look_at_mat4(camera.eye, camera.target, Vec3::Y);
        let view_proj = proj::perspective(camera.fov_y, aspect, 0.08, 1500.0) * view;
        let q = self.quality;
        let forward = (camera.target - camera.eye).normalize();
        let sun_view_proj = [q.near_shadows, q.far_shadows].map(|range| {
            sun_matrix(
                light.sun,
                camera.eye + forward * range * 0.5,
                range * 0.75,
                q.shadow_size,
            )
        });
        // The first water in sight gives the height of the mirror. No place has two rivers.
        let river = self
            .batches
            .iter()
            .filter(|b| b.visible && !b.instances.is_empty())
            .find_map(|b| {
                let (min, max) = self.models[b.model].water?;
                let at = b.instances[0].transform;
                Some((at.transform_point3(max).y, in_view(&(view_proj * at), min, max)))
            });
        let level = river.map_or(DRY, |(y, _)| y);
        let seen = river.is_some_and(|(y, seen)| seen && camera.eye.y > y);
        let mut mirror = self.target.mirror.as_ref().filter(|_| seen);
        let mirror_view_proj = view_proj
            * Mat4::from_translation(Vec3::Y * 2.0 * level)
            * Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0));
        // An older picture still lies right on the water, because it is looked up from the view it was drawn from.
        let kept = self
            .mirrored
            .filter(|(_, age)| mirror.is_some() && age + 1 < q.mirror_age);
        self.mirrored = match kept {
            Some((from, age)) => Some((from, age + 1)),
            None => mirror.map(|_| (mirror_view_proj, 0)),
        };
        let mirrored = self.mirrored.is_some();
        let mirror_view_proj = self.mirrored.map_or(mirror_view_proj, |(from, _)| from);
        mirror = mirror.filter(|_| kept.is_none());
        let (lamps, count) = self.nearest_lamps(camera.eye + forward * 3.0, light.day);
        let data = FrameData {
            view_proj,
            inv_view_proj: view_proj.inverse(),
            sun_view_proj,
            eye: camera.eye.extend(seconds),
            sun_dir: light.sun.extend(0.0),
            sun_color: light.sun_color.extend(light.exposure),
            sky_color: light.sky.extend(light.haze),
            ground_color: light.ground.extend(light.day),
            shadow: Vec4::new(
                1.0 / q.shadow_size as f32,
                q.near_shadows,
                q.far_shadows,
                light.snow,
            ),
            mirror_view_proj,
            water: Vec4::new(level, mirrored as u32 as f32, count as f32, 0.0),
            lamps,
        };
        self.queue.write_buffer(&self.shared.frame, 0, bytes_of(&data));
        if mirror.is_some() {
            let below = FrameData {
                view_proj: mirror_view_proj,
                ..data
            };
            self.queue.write_buffer(&self.mirror_frame.0, 0, bytes_of(&below));
        }
        for (m, (buffer, _)) in sun_view_proj.iter().zip(&self.sun_frames) {
            self.queue.write_buffer(
                buffer,
                0,
                bytes_of(&FrameData {
                    view_proj: *m,
                    ..data
                }),
            );
        }

        let (mut triangles, mut calls) = (0, 0);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        for (i, layer) in self.shadow_layers.iter().enumerate() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(depth_attachment(layer, wgpu::StoreOp::Store)),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.sun_frames[i].1, &[]);
            let drawn = self.draw(&mut pass, &sun_view_proj[i], Pass::Shadow);
            (triangles, calls) = (triangles + drawn.0, calls + drawn.1);
        }
        if let Some((color, depth)) = mirror {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mirror"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(depth_attachment(depth, wgpu::StoreOp::Discard)),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.mirror_frame.1, &[]);
            let drawn = self.draw(&mut pass, &mirror_view_proj, Pass::Mirror);
            (triangles, calls) = (triangles + drawn.0, calls + drawn.1);
        }
        {
            let clear = wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            };
            let t = &self.target;
            // On a tiled GPU the multisampled image never leaves the tile.
            let color = match &t.msaa {
                Some(m) => wgpu::RenderPassColorAttachment {
                    view: m,
                    depth_slice: None,
                    resolve_target: Some(&t.color),
                    ops: wgpu::Operations {
                        store: wgpu::StoreOp::Discard,
                        ..clear
                    },
                },
                None => wgpu::RenderPassColorAttachment {
                    view: &t.color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: clear,
                },
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("world"),
                color_attachments: &[Some(color)],
                depth_stencil_attachment: Some(depth_attachment(&t.depth, wgpu::StoreOp::Discard)),
                ..Default::default()
            });
            pass.set_bind_group(0, &t.world, &[]);
            let drawn = self.draw(&mut pass, &view_proj, Pass::World);
            (triangles, calls) = (triangles + drawn.0, calls + drawn.1);
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blit"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.blit);
            pass.set_bind_group(0, &self.target.group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        self.drawn_triangles = triangles;
        self.draw_calls = calls;
    }

    /// The flames nearest to a point. The farthest of them grows as it comes nearer, so that none is lit at a stroke.
    fn nearest_lamps(&self, to: Vec3, day: f32) -> ([Vec4; LAMPS], usize) {
        let mut all: Vec<(f32, Vec4)> = self
            .batches
            .iter()
            .filter(|b| b.visible)
            .flat_map(|b| {
                let lamps = &self.models[b.model].lamps;
                b.instances.iter().flat_map(move |i| {
                    lamps
                        .iter()
                        .map(|l| i.transform.transform_point3(l.truncate()).extend(l.w))
                })
            })
            .map(|l| (l.truncate().distance(to), l))
            .filter(|(d, _)| *d < LAMP_RANGE)
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let count = self.quality.lamps.min(LAMPS);
        let end = all.get(count).map_or(LAMP_RANGE, |l| l.0);
        let mut near = [Vec4::ZERO; LAMPS];
        for (n, (d, l)) in near.iter_mut().zip(all.iter().take(count)) {
            // By day a flame is hardly seen beside the sun.
            *n = l
                .truncate()
                .extend(l.w * ((end - d) / 2.5).clamp(0.0, 1.0) * (1.0 - 0.88 * day));
        }
        (near, all.len().min(count))
    }

    /// Returns the triangles and the calls it took.
    fn draw(&self, pass: &mut wgpu::RenderPass, view_proj: &Mat4, kind: Pass) -> (u64, u32) {
        let (mut triangles, mut calls) = (0, 0);
        for b in self
            .batches
            .iter()
            .filter(|b| b.visible && !b.instances.is_empty())
            // People stand too far from the water's edge to be missed in it.
            .filter(|b| kind != Pass::Mirror || b.bones.is_none())
        {
            let model = &self.models[b.model];
            // Nor would a basket or a sack be.
            if kind == Pass::Mirror && (model.max - model.min).length() < 3.0 {
                continue;
            }
            // Animated limbs reach outside the resting box, so give people some room.
            let room = if b.bones.is_some() { 0.6 } else { 0.0 };
            let seen: Vec<bool> = b
                .instances
                .iter()
                .map(|i| in_view(&(*view_proj * i.transform), model.min - room, model.max + room))
                .collect();
            if !seen.contains(&true) {
                continue;
            }
            pass.set_vertex_buffer(1, b.buffer.slice(..));
            for (at, p) in model.primitives.iter().enumerate() {
                let m = &model.materials[p.material];
                if kind != Pass::World && m.surface == Surface::Water {
                    continue;
                }
                let skinned = p.skinned && b.bones.is_some();
                pass.set_pipeline(match kind {
                    Pass::Shadow => &self.shadow[skinned as usize],
                    Pass::Mirror => &self.mirror,
                    Pass::World => &self.world[skinned as usize][m.double_sided as usize],
                });
                pass.set_bind_group(1, &m.group, &[]);
                pass.set_bind_group(
                    2,
                    b.bones
                        .as_ref()
                        .filter(|_| skinned)
                        .map_or(&self.rest_bones, |(_, g)| g),
                    &[],
                );
                let vertices = b
                    .faces
                    .iter()
                    .find(|(i, _)| *i == at)
                    .map_or(&p.vertices, |(_, v)| v);
                pass.set_vertex_buffer(0, vertices.slice(..));
                pass.set_index_buffer(p.indices.slice(..), wgpu::IndexFormat::Uint32);
                // Draw runs of neighbouring visible instances together.
                let mut start = 0;
                while start < seen.len() {
                    if !seen[start] {
                        start += 1;
                        continue;
                    }
                    let end = seen[start..]
                        .iter()
                        .position(|s| !s)
                        .map_or(seen.len(), |n| start + n);
                    pass.draw_indexed(0..p.count, 0, start as u32..end as u32);
                    triangles += p.count as u64 / 3 * (end - start) as u64;
                    calls += 1;
                    start = end;
                }
            }
        }
        (triangles, calls)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Pass {
    Shadow,
    Mirror,
    World,
}

fn depth_attachment(
    view: &wgpu::TextureView,
    store: wgpu::StoreOp,
) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Clear(1.0),
            store,
        }),
        stencil_ops: None,
    }
}

/// An orthographic view from the sun. It moves in whole texels, so shadow edges do not crawl as the camera moves.
fn sun_matrix(sun: Vec3, center: Vec3, radius: f32, size: u32) -> Mat4 {
    let view = view::look_at_mat4(Vec3::ZERO, -sun, Vec3::Y);
    let texel = 2.0 * radius / size as f32;
    let c = view.transform_point3(center);
    let (x, y) = ((c.x / texel).round() * texel, (c.y / texel).round() * texel);
    let reach = radius + 80.0;
    proj::orthographic(
        x - radius,
        x + radius,
        y - radius,
        y + radius,
        -c.z - reach,
        -c.z + reach,
    ) * view
}

fn in_view(m: &Mat4, min: Vec3, max: Vec3) -> bool {
    let corners: [Vec4; 8] = std::array::from_fn(|i| {
        let pick = |bit: usize, a: f32, b: f32| if i & bit == 0 { a } else { b };
        *m * Vec4::new(
            pick(1, min.x, max.x),
            pick(2, min.y, max.y),
            pick(4, min.z, max.z),
            1.0,
        )
    });
    let outside = |f: fn(&Vec4) -> bool| corners.iter().all(f);
    !(outside(|c| c.x < -c.w)
        || outside(|c| c.x > c.w)
        || outside(|c| c.y < -c.w)
        || outside(|c| c.y > c.w)
        || outside(|c| c.z < 0.0)
        || outside(|c| c.z > c.w))
}

struct Pipes<'a> {
    device: &'a wgpu::Device,
    shader: &'a wgpu::ShaderModule,
}
impl Pipes<'_> {
    fn layout(&self, groups: &[&wgpu::BindGroupLayout]) -> wgpu::PipelineLayout {
        let groups: Vec<_> = groups.iter().map(|g| Some(*g)).collect();
        self.device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &groups,
                immediate_size: 0,
            })
    }
    /// Without a colour entry point this makes a shadow pipeline.
    fn build(
        &self,
        layout: &wgpu::PipelineLayout,
        vs: &str,
        fs: Option<&str>,
        mesh: bool,
        cull_mode: Option<wgpu::Face>,
        count: u32,
    ) -> wgpu::RenderPipeline {
        let vertex = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x2, 4 => Unorm8x4, 5 => Uint8x4, 6 => Unorm8x4];
        let instance = wgpu::vertex_attr_array![7 => Float32x4, 8 => Float32x4, 9 => Float32x4, 10 => Float32x4, 11 => Float32x4];
        let buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &vertex,
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Instance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &instance,
            }),
        ];
        let color = [Some(WORLD_FORMAT.into())];
        self.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: self.shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: if mesh { &buffers } else { &[] },
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(mesh),
                    depth_compare: Some(if mesh {
                        wgpu::CompareFunction::Less
                    } else {
                        wgpu::CompareFunction::LessEqual
                    }),
                    stencil: Default::default(),
                    bias: if fs.is_none() {
                        wgpu::DepthBiasState {
                            constant: 2,
                            slope_scale: 2.0,
                            clamp: 0.0,
                        }
                    } else {
                        Default::default()
                    },
                }),
                multisample: wgpu::MultisampleState {
                    count,
                    alpha_to_coverage_enabled: mesh && fs.is_some() && count > 1,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: self.shader,
                    entry_point: Some(fs.unwrap_or("fs_shadow")),
                    compilation_options: Default::default(),
                    targets: if fs.is_some() { &color } else { &[] },
                }),
                multiview_mask: None,
                cache: None,
            })
    }
}

impl Target {
    fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        shared: &Shared,
        white: &wgpu::TextureView,
        size: (u32, u32),
        q: Quality,
    ) -> Self {
        let [width, height] = [size.0, size.1].map(|s| ((s as f32 * q.scale) as u32).max(1));
        let part = |of: f32| wgpu::Extent3d {
            width: ((width as f32 * of) as u32).max(1),
            height: ((height as f32 * of) as u32).max(1),
            depth_or_array_layers: 1,
        };
        let make = |format, samples, usage, of| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("world image"),
                    size: part(of),
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&Default::default())
        };
        let none = wgpu::TextureUsages::empty();
        let read = wgpu::TextureUsages::TEXTURE_BINDING;
        let color = make(WORLD_FORMAT, 1, read, 1.0);
        let mirror = (q.mirror > 0.0).then(|| {
            (
                make(WORLD_FORMAT, 1, read, q.mirror),
                make(DEPTH, 1, none, q.mirror),
            )
        });
        let world = shared.group(device, &shared.frame, mirror.as_ref().map_or(white, |m| &m.0));
        let group = bind(
            device,
            layout,
            vec![
                wgpu::BindingResource::TextureView(&color),
                wgpu::BindingResource::Sampler(&shared.smooth),
            ],
        );
        Target {
            width,
            height,
            msaa: (q.samples > 1).then(|| make(WORLD_FORMAT, q.samples, none, 1.0)),
            depth: make(DEPTH, q.samples, none, 1.0),
            color,
            group,
            mirror,
            world,
        }
    }
}

#[cfg(test)]
mod hours {
    use super::Light;
    use bb_sim::calendar::Time;

    /// The opening keeps its afternoon, night is dark, and no minute makes the light jump.
    #[test]
    fn the_light_follows_the_hour() {
        let noon = Light::afternoon();
        let at = |h, m| noon.at(Time::at(1462, 10, 14, h, m));
        assert_eq!(at(15, 30).sun_color, noon.sun_color);
        assert!(at(21, 43).day < 0.01 && at(21, 43).sun_color.length() < noon.sun_color.length() * 0.3);
        let start = Time::at(1462, 10, 14, 0, 0);
        for m in 0..24 * 60 {
            let (a, b) = (noon.at(start.plus_minutes(m)), noon.at(start.plus_minutes(m + 1)));
            assert!((a.sun_color - b.sun_color).length() < 0.4, "a jump at minute {m}");
            assert!((a.sky - b.sky).length() < 0.05, "a jump at minute {m}");
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_machine_gives_up_reflections_first_and_then_pixels_but_never_without_end() {
        let start = Quality::start(true, true, 1080.0);
        assert_eq!(
            start,
            Quality::PHONE,
            "WebGL2 begins with the cheap picture on any screen"
        );
        assert_eq!(Quality::start(true, false, 390.0), Quality::PHONE);
        assert_eq!(Quality::start(true, false, 900.0), Quality::BROWSER);
        let first = start.lower().unwrap();
        assert_eq!((first.mirror, first.scale), (0.0, start.scale));
        let mut last = first;
        let steps = std::iter::from_fn(|| {
            last = last.lower()?;
            Some(last)
        });
        assert!(steps.take(10).count() < 4);
        assert!(last.scale >= 0.5, "still legible");
    }
}
