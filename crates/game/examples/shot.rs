//! Renders GLB files offscreen: `shot out.png WIDTHxHEIGHT eyeX,eyeY,eyeZ targetX,Y,Z fov [clip@time] file.glb[@x,y,z,yaw]...`
use bb_game::{anim::Pose, asset::Model, render::*};
use glam::{Mat4, Vec3};

fn vector(s: &str) -> Vec<f32> {
    s.split(',').map(|v| v.parse().expect("a number")).collect()
}

fn main() {
    env_logger::init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (w, h) = args[1].split_once('x').expect("WIDTHxHEIGHT");
    let size: (u32, u32) = (w.parse().unwrap(), h.parse().unwrap());
    let (eye, target) = (
        Vec3::from_slice(&vector(&args[2])),
        Vec3::from_slice(&vector(&args[3])),
    );
    let fov: f32 = args[4].parse().unwrap();

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&Default::default())).expect("a graphics adapter");
    println!("{:?}", adapter.get_info().name);
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut r = Renderer::new(device, queue, format, size, Quality::DESKTOP);

    let mut clip: Option<(String, f32)> = None;
    for a in &args[5..] {
        if !a.contains(".glb") {
            let (name, t) = a.split_once('@').expect("clip@time");
            clip = Some((name.into(), t.parse().unwrap()));
            continue;
        }
        let (path, at) = a.split_once('@').unwrap_or((a, "0,0,0,0"));
        let v = vector(at);
        let m = Model::parse(&std::fs::read(path).unwrap()).unwrap();
        let tris: usize = m.primitives.iter().map(|p| p.indices.len() / 3).sum();
        println!(
            "{path}: {tris} triangles, {} bones, {:?} to {:?}",
            m.joints.len(),
            m.min,
            m.max
        );
        println!(
            "  clips {:?}",
            m.clips.iter().map(|c| (&c.name, c.duration)).collect::<Vec<_>>()
        );
        let id = r.add_model(&m);
        let place = Mat4::from_translation(Vec3::from_slice(&v)) * Mat4::from_rotation_y(v[3].to_radians());
        let b = r.add_batch(id, vec![Instance::at(place)], !m.joints.is_empty());
        let mut pose = Pose::rest(&m);
        if let Some((c, t)) = clip.as_ref().and_then(|(n, t)| Some((m.clip(n)?, *t))) {
            pose.blend(c, t, true, 1.0);
        }
        r.pose(b, &pose.palette(&m));
    }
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
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let camera = Camera {
        eye,
        target,
        fov_y: fov.to_radians(),
    };
    r.render(
        &texture.create_view(&Default::default()),
        &camera,
        &Light::afternoon(),
        1.0,
    );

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
    image::save_buffer(&args[0], &rows, size.0, size.1, image::ColorType::Rgba8).unwrap();
}
