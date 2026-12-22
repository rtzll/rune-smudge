//! Draw the moving type into a high-resolution ink mask. Project it onto the
//! plastic in a second pass.
use crate::{Bottle, Gesture, Tool, geometry, label::ATLAS};
use bytemuck::{Pod, Zeroable};
use rune::compose::{Compositor, DeviceKey, Frame};
use rune::wgpu as gpu;

// These layouts match the vertex attributes in ink.wgsl and Params in bottle.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Glyph {
    rect: [f32; 4],
    tile: [f32; 4],
    rotation: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    viewport: [f32; 2],
    scale: f32,
    linear_output: f32,
    brush: [f32; 2],
    mending: f32,
    cap_pressed: f32,
    rotation: [f32; 2],
    canvas: [f32; 2],
}

#[derive(Default)]
pub struct Scene {
    gpu: Option<Resources>,
    active: bool,
    instances: Vec<Glyph>,
}

struct Resources {
    key: DeviceKey,
    format: gpu::TextureFormat,
    ink: gpu::TextureView,
    letters: gpu::Buffer,
    params: gpu::Buffer,
    print: gpu::RenderPipeline,
    print_group: gpu::BindGroup,
    scene: gpu::RenderPipeline,
    scene_group: gpu::BindGroup,
}

impl Resources {
    fn new(f: &Frame<'_, Bottle>) -> Self {
        let device = f.device;
        let texture = |width, height, usage| gpu::TextureDescriptor {
            label: None,
            size: gpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: gpu::TextureDimension::D2,
            format: gpu::TextureFormat::R8Unorm,
            usage: gpu::TextureUsages::TEXTURE_BINDING | usage,
            view_formats: &[],
        };
        let atlas_texture = device.create_texture(&texture(
            ATLAS as u32,
            ATLAS as u32,
            gpu::TextureUsages::COPY_DST,
        ));
        f.queue.write_texture(
            gpu::TexelCopyTextureInfo {
                texture: &atlas_texture,
                mip_level: 0,
                origin: gpu::Origin3d::ZERO,
                aspect: gpu::TextureAspect::All,
            },
            &f.rt.state.print.pixels,
            gpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ATLAS as u32),
                rows_per_image: Some(ATLAS as u32),
            },
            gpu::Extent3d {
                width: ATLAS as u32,
                height: ATLAS as u32,
                depth_or_array_layers: 1,
            },
        );
        let atlas = atlas_texture.create_view(&Default::default());
        let ink = device
            .create_texture(&texture(
                geometry::SIZE[0] as u32 * 2,
                geometry::SIZE[1] as u32 * 2,
                gpu::TextureUsages::RENDER_ATTACHMENT,
            ))
            .create_view(&Default::default());
        let buffer = |size, usage| {
            device.create_buffer(&gpu::BufferDescriptor {
                label: None,
                size,
                usage: gpu::BufferUsages::COPY_DST | usage,
                mapped_at_creation: false,
            })
        };
        let letters = buffer(
            f.rt.state.print.letters.len() as u64 * size_of::<Glyph>() as u64,
            gpu::BufferUsages::VERTEX,
        );
        let params = buffer(size_of::<Params>() as u64, gpu::BufferUsages::UNIFORM);
        let sampler = device.create_sampler(&gpu::SamplerDescriptor {
            mag_filter: gpu::FilterMode::Linear,
            min_filter: gpu::FilterMode::Linear,
            ..Default::default()
        });
        // Rune's native Metal backend needs explicit layouts. The ink vertex
        // shader also reads the atlas dimensions when it computes each UV.
        let pipeline = |source: &'static str,
                        format,
                        buffers: &[Option<gpu::VertexBufferLayout<'_>>],
                        blend,
                        view: &gpu::TextureView,
                        uniforms: bool| {
            let count = if uniforms { 3 } else { 2 };
            let bindings = device.create_bind_group_layout(&gpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[
                    gpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: gpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: gpu::BindingType::Texture {
                            sample_type: gpu::TextureSampleType::Float { filterable: true },
                            view_dimension: gpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    gpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: gpu::ShaderStages::FRAGMENT,
                        ty: gpu::BindingType::Sampler(gpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    gpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: gpu::ShaderStages::FRAGMENT,
                        ty: gpu::BindingType::Buffer {
                            ty: gpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ][..count],
            });
            let layout = device.create_pipeline_layout(&gpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&bindings)],
                immediate_size: 0,
            });
            let shader = device.create_shader_module(gpu::ShaderModuleDescriptor {
                label: None,
                source: gpu::ShaderSource::Wgsl(source.into()),
            });
            let pipe = device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&layout),
                vertex: gpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    buffers,
                    compilation_options: Default::default(),
                },
                fragment: Some(gpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    targets: &[Some(gpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: gpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            });
            let entries = [
                gpu::BindGroupEntry {
                    binding: 0,
                    resource: gpu::BindingResource::TextureView(view),
                },
                gpu::BindGroupEntry {
                    binding: 1,
                    resource: gpu::BindingResource::Sampler(&sampler),
                },
                gpu::BindGroupEntry {
                    binding: 2,
                    resource: params.as_entire_binding(),
                },
            ];
            let group = device.create_bind_group(&gpu::BindGroupDescriptor {
                label: None,
                layout: &bindings,
                entries: &entries[..count],
            });
            (pipe, group)
        };
        let (print, print_group) = pipeline(
            include_str!("ink.wgsl"),
            gpu::TextureFormat::R8Unorm,
            &[Some(gpu::VertexBufferLayout {
                array_stride: size_of::<Glyph>() as u64,
                step_mode: gpu::VertexStepMode::Instance,
                attributes: &gpu::vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x2],
            })],
            Some(gpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            &atlas,
            false,
        );
        let (scene, scene_group) =
            pipeline(include_str!("bottle.wgsl"), f.format, &[], None, &ink, true);
        Self {
            key: f.device_key(),
            format: f.format,
            ink,
            letters,
            params,
            print,
            print_group,
            scene,
            scene_group,
        }
    }
}

fn pass<'a>(encoder: &'a mut gpu::CommandEncoder, view: &gpu::TextureView) -> gpu::RenderPass<'a> {
    encoder.begin_render_pass(&gpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(gpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: gpu::Operations {
                load: gpu::LoadOp::Clear(gpu::Color::TRANSPARENT),
                store: gpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

impl Compositor<Bottle> for Scene {
    fn animating(&self) -> bool {
        self.active
    }
    fn release_gpu(&mut self) {
        self.gpu = None;
    }
    fn render(&mut self, f: &mut Frame<'_, Bottle>) {
        if self
            .gpu
            .as_ref()
            .is_none_or(|r| r.key != f.device_key() || r.format != f.format)
        {
            self.gpu = Some(Resources::new(f));
        }
        let r = self.gpu.as_ref().unwrap();
        let rt = &mut *f.rt;
        let reduced = rt.system_reduced_motion();
        self.active = false;
        self.instances.clear();
        let dt = f.dt.min(0.08) as f32;
        for l in &mut rt.state.print.letters {
            self.active |= l.step(dt, reduced);
            let (sin, cos) = l.angle.sin_cos();
            self.instances.push(Glyph {
                rect: [l.pos[0], l.pos[1], l.size[0], l.size[1]],
                tile: l.uv,
                rotation: [cos, sin],
            });
        }
        let (brush, mending) = match rt.state.gesture {
            Gesture::Brush { tool, last } => (last, tool == Tool::Mend),
            _ => ([-999., -999.], false),
        };
        let linear = f.format.is_srgb()
            || matches!(
                f.format,
                gpu::TextureFormat::Rgba16Float | gpu::TextureFormat::Rgba32Float
            );
        let viewport = [f.size.0 as f32, f.size.1 as f32];
        let params = Params {
            viewport,
            scale: geometry::scale(viewport[0], viewport[1]),
            linear_output: linear as u8 as f32,
            brush,
            mending: mending as u8 as f32,
            cap_pressed: (rt.state.gesture == Gesture::Cap) as u8 as f32,
            rotation: geometry::ROTATION,
            canvas: geometry::SIZE,
        };
        f.queue
            .write_buffer(&r.params, 0, bytemuck::bytes_of(&params));
        f.queue
            .write_buffer(&r.letters, 0, bytemuck::cast_slice(&self.instances));
        {
            let mut draw = pass(f.encoder, &r.ink);
            draw.set_pipeline(&r.print);
            draw.set_bind_group(0, &r.print_group, &[]);
            draw.set_vertex_buffer(0, r.letters.slice(..));
            draw.draw(0..6, 0..self.instances.len() as u32);
        }
        let mut draw = pass(f.encoder, f.target);
        draw.set_pipeline(&r.scene);
        draw.set_bind_group(0, &r.scene_group, &[]);
        draw.draw(0..3, 0..1);
    }
}
