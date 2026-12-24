//! Draws without a window, for the developer's pictures.
#![allow(dead_code)]
use bb_game::render::*;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// `HOUR=21.5` sets the hour of an October day.
fn light() -> Light {
    match std::env::var("HOUR").ok().and_then(|h| h.parse::<f32>().ok()) {
        Some(h) => {
            let now = bb_sim::calendar::Time::at(1462, 10, 14, 0, 0).plus_minutes((h * 60.0) as i64);
            season().at(now)
        }
        None => season(),
    }
}

/// `SEASON=winter`, `SEASON=spring` and `SEASON=indoors` change the light.
fn season() -> Light {
    match std::env::var("SEASON").as_deref() {
        Ok("winter") => Light::winter(),
        Ok("indoors") => Light::indoors(),
        Ok("spring") => Light::spring(),
        // The afternoon without leaves, for a plain wall.
        Ok("bare") => Light {
            snow: 0.01,
            ..Light::afternoon()
        },
        _ => Light::afternoon(),
    }
}

pub fn renderer(size: (u32, u32)) -> Renderer {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&Default::default())).expect("a graphics adapter");
    println!("{:?}", adapter.get_info().name);
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let quality = match std::env::var("QUALITY").as_deref() {
        Ok("phone") => Quality::PHONE,
        Ok("browser") => Quality::BROWSER,
        _ => Quality::DESKTOP,
    };
    Renderer::new(device, queue, FORMAT, size, quality)
}

pub fn save(r: &mut Renderer, size: (u32, u32), camera: &Camera, seconds: f32, path: &str) {
    save_lit(r, size, camera, &light(), seconds, path);
}

pub fn save_lit(
    r: &mut Renderer,
    size: (u32, u32),
    camera: &Camera,
    light: &Light,
    seconds: f32,
    path: &str,
) {
    let texture = r.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    r.render(&texture.create_view(&Default::default()), camera, light, seconds);
    let stride = (size.0 * 4).next_multiple_of(256);
    let buffer = r.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (stride * size.1) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut e = r.device.create_command_encoder(&Default::default());
    e.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        texture.size(),
    );
    r.queue.submit([e.finish()]);
    buffer.map_async(wgpu::MapMode::Read, .., |r| r.unwrap());
    r.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let data = buffer.get_mapped_range(..).unwrap();
    let rows: Vec<u8> = data
        .chunks(stride as usize)
        .flat_map(|row| row[..size.0 as usize * 4].to_vec())
        .collect();
    image::save_buffer(path, &rows, size.0, size.1, image::ColorType::Rgba8).unwrap();
}
