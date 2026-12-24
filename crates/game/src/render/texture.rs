//! Uploads textures with a full mip chain made on the CPU, which works the same on every backend.
use crate::asset::Image;

pub fn solid(device: &wgpu::Device, queue: &wgpu::Queue, rgba: [u8; 4]) -> wgpu::TextureView {
    upload(
        device,
        queue,
        &Image {
            width: 1,
            height: 1,
            rgba: rgba.to_vec(),
        },
        false,
    )
}

pub fn upload(device: &wgpu::Device, queue: &wgpu::Queue, image: &Image, color: bool) -> wgpu::TextureView {
    let texture = make(device, (image.width, image.height), 1, color);
    fill(queue, &texture, 0, image, color);
    texture.create_view(&Default::default())
}

/// Pictures of one size as the layers of one texture of plain numbers.
pub fn stack(device: &wgpu::Device, queue: &wgpu::Queue, images: &[Image]) -> wgpu::TextureView {
    let size = (images[0].width, images[0].height);
    let texture = make(device, size, images.len() as u32, false);
    for (i, image) in images.iter().enumerate() {
        fill(queue, &texture, i as u32, image, false);
    }
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

fn make(device: &wgpu::Device, size: (u32, u32), layers: u32, color: bool) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: layers,
        },
        mip_level_count: size.0.max(size.1).ilog2() + 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: if color {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn fill(queue: &wgpu::Queue, texture: &wgpu::Texture, layer: u32, image: &Image, color: bool) {
    let size = |level: u32| wgpu::Extent3d {
        width: (image.width >> level).max(1),
        height: (image.height >> level).max(1),
        depth_or_array_layers: 1,
    };
    let to_linear: Vec<f32> = (0..256)
        .map(|v| (v as f32 / 255.0).powf(if color { 2.2 } else { 1.0 }))
        .collect();
    let mut data = std::borrow::Cow::Borrowed(&image.rgba);
    for level in 0..texture.mip_level_count() {
        let s = size(level);
        if level > 0 {
            data = std::borrow::Cow::Owned(halve(&data, size(level - 1), s, &to_linear, color));
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                mip_level: level,
                origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
                ..texture.as_image_copy()
            },
            &data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(s.width * 4),
                rows_per_image: None,
            },
            s,
        );
    }
}

fn halve(src: &[u8], from: wgpu::Extent3d, to: wgpu::Extent3d, to_linear: &[f32], color: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity((to.width * to.height * 4) as usize);
    let texel = |x: u32, y: u32| {
        let i = ((y.min(from.height - 1) * from.width + x.min(from.width - 1)) * 4) as usize;
        &src[i..i + 4]
    };
    for y in 0..to.height {
        for x in 0..to.width {
            let four = [
                texel(x * 2, y * 2),
                texel(x * 2 + 1, y * 2),
                texel(x * 2, y * 2 + 1),
                texel(x * 2 + 1, y * 2 + 1),
            ];
            for c in 0..3 {
                let mean = four.iter().map(|t| to_linear[t[c] as usize]).sum::<f32>() / 4.0;
                out.push((mean.powf(if color { 1.0 / 2.2 } else { 1.0 }) * 255.0 + 0.5) as u8);
            }
            out.push((four.iter().map(|t| t[3] as u32).sum::<u32>() / 4) as u8);
        }
    }
    out
}
