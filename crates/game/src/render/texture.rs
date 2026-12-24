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
    let levels = image.width.max(image.height).ilog2() + 1;
    let size = |level: u32| wgpu::Extent3d {
        width: (image.width >> level).max(1),
        height: (image.height >> level).max(1),
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: size(0),
        mip_level_count: levels,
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
    });
    let to_linear: Vec<f32> = (0..256)
        .map(|v| (v as f32 / 255.0).powf(if color { 2.2 } else { 1.0 }))
        .collect();
    let mut data = std::borrow::Cow::Borrowed(&image.rgba);
    for level in 0..levels {
        let s = size(level);
        if level > 0 {
            data = std::borrow::Cow::Owned(halve(&data, size(level - 1), s, &to_linear, color));
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                mip_level: level,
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
    texture.create_view(&Default::default())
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
