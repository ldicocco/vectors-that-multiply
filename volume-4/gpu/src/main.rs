//! A point cloud is moved on the graphics card, by a matrix and by a motor.
//!
//! Run with: `cargo run --release` in `volume-4/gpu/`.

use std::error::Error;
use std::time::Instant;

use bladeworks::random::Random;
use bladeworks::rigid::Motor;
use bladeworks::space::{Bivector3, Rotor3, Vector3};
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{BufferUsages, ComputePipeline, Device, Queue};

// ANCHOR: motion
/// The motion in the layout that the shader expects.
fn motion_bytes(motor: Motor) -> Vec<u8> {
    let [s, yz, zx, xy, t, a, b, c] = motor.coefficients();
    let rows = motor.to_matrix();
    let numbers = rows.into_iter().chain([[yz, zx, xy, s], [a, b, c, t]]);
    let single: Vec<f32> = numbers.flatten().map(|x| x as f32).collect();
    bytemuck::cast_slice(&single).to_vec()
}
// ANCHOR_END: motion

/// A graphics card, and the shader compiled for it.
struct Card {
    device: Device,
    queue: Queue,
    shader: wgpu::ShaderModule,
}

impl Card {
    async fn find() -> Result<(Self, String), Box<dyn Error>> {
        let descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        let instance = wgpu::Instance::new(descriptor);
        let options = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        };
        let adapter = instance.request_adapter(&options).await?;
        let descriptor = wgpu::DeviceDescriptor {
            required_limits: adapter.limits(),
            ..Default::default()
        };
        let (device, queue) = adapter.request_device(&descriptor).await?;
        let shader = device.create_shader_module(wgpu::include_wgsl!("move.wgsl"));
        let card = Self {
            device,
            queue,
            shader,
        };
        Ok((card, adapter.get_info().name))
    }

    fn pipeline(&self, entry: &str) -> ComputePipeline {
        let descriptor = wgpu::ComputePipelineDescriptor {
            label: Some(entry),
            layout: None,
            module: &self.shader,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        };
        self.device.create_compute_pipeline(&descriptor)
    }

    // ANCHOR: run
    /// Sends the points to the card, moves them `repeats` times, and reads the result.
    fn run(
        &self,
        pipeline: &ComputePipeline,
        motion: Motor,
        points: &[[f32; 4]],
        repeats: u32,
    ) -> Result<Vec<[f32; 4]>, Box<dyn Error>> {
        let buffer = |contents: &[u8], usage| {
            let descriptor = BufferInitDescriptor {
                label: None,
                contents,
                usage,
            };
            self.device.create_buffer_init(&descriptor)
        };
        let bytes = bytemuck::cast_slice(points);
        let motion = buffer(&motion_bytes(motion), BufferUsages::UNIFORM);
        let before = buffer(bytes, BufferUsages::STORAGE);
        let empty = |usage| {
            let descriptor = wgpu::BufferDescriptor {
                label: None,
                size: bytes.len() as u64,
                usage,
                mapped_at_creation: false,
            };
            self.device.create_buffer(&descriptor)
        };
        let after = empty(BufferUsages::STORAGE | BufferUsages::COPY_SRC);
        let result = empty(BufferUsages::MAP_READ | BufferUsages::COPY_DST);

        let entries: Vec<_> = (0..)
            .zip([&motion, &before, &after])
            .map(|(binding, buffer)| wgpu::BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            })
            .collect();
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &entries,
        });

        let mut encoder = self.device.create_command_encoder(&Default::default());
        for _ in 0..repeats {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            // One group of the shader handles 64 points.
            let groups = u32::try_from(points.len().div_ceil(64))?;
            pass.dispatch_workgroups(groups, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&after, 0, &result, 0, bytes.len() as u64);
        self.queue.submit([encoder.finish()]);

        let slice = result.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::PollType::wait_indefinitely())?;
        let view = slice.get_mapped_range()?;
        Ok(bytemuck::cast_slice(&view).to_vec())
    }
    // ANCHOR_END: run
}

fn main() -> Result<(), Box<dyn Error>> {
    let (card, name) = pollster::block_on(Card::find())?;
    println!("graphics card: {name}");
    let turn = Rotor3::exp(Bivector3::new(0.01, -0.02, 100_f64.to_radians()));
    let motion = Motor::from_parts(turn, Vector3::new(12.0, 5.0, 1.7));

    let mut random = Random::new(6);
    // The largest number of groups in one call is 65,535, with 64 points in each.
    let exact: Vec<Vector3> = (0..4_000_000).map(|_| random.vector3()).collect();
    let points: Vec<[f32; 4]> = exact
        .iter()
        .map(|p| [p.x as f32, p.y as f32, p.z as f32, 1.0])
        .collect();

    for entry in ["by_matrix", "by_motor"] {
        let pipeline = card.pipeline(entry);
        // The first run pays for the start; it is not measured.
        let moved = card.run(&pipeline, motion, &points, 1)?;
        let error = exact.iter().zip(&moved).map(|(&p, &[x, y, z, _])| {
            let single = Vector3::new(x.into(), y.into(), z.into());
            (single - motion.place(p)).length()
        });
        println!("{entry}: largest error {:.0e}", error.fold(0.0, f64::max));

        // The fastest run, the middle one and the slowest, in nanoseconds for one
        // point.
        let time = |repeats: u32| -> Result<[f64; 3], Box<dyn Error>> {
            let mut times = Vec::new();
            for _ in 0..21 {
                let start = Instant::now();
                card.run(&pipeline, motion, &points, repeats)?;
                times.push(start.elapsed().as_secs_f64() * 1e9 / points.len() as f64);
            }
            times.sort_by(f64::total_cmp);
            Ok([times[0], times[10], times[20]])
        };
        let show = |name: &str, [fastest, median, slowest]: [f64; 3]| {
            println!("  {name:16} {median:7.3} ns   ({fastest:.3} to {slowest:.3})");
        };
        let (once, often) = (time(1)?, time(101)?);
        show("there and back", once);
        // A hundred additional times, compared with the middle of the short runs.
        show("only the shader", often.map(|t| (t - once[1]) / 100.0));
    }
    Ok(())
}
