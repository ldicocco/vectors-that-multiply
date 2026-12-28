// Moves all points by one motion, given as a matrix or as a motor.

// ANCHOR: bindings
struct Motion {
    // Three rows of the matrix.
    rows: array<vec4<f32>, 3>,
    // The motor q + p I, each part as (e23, e31, e12, 1).
    turn: vec4<f32>,
    shift: vec4<f32>,
}

@group(0) @binding(0) var<uniform> motion: Motion;
@group(0) @binding(1) var<storage, read> before: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> after: array<vec4<f32>>;
// ANCHOR_END: bindings

// ANCHOR: matrix
@compute @workgroup_size(64)
fn by_matrix(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&before) {
        return;
    }
    let p = before[id.x];
    let r = motion.rows;
    after[id.x] = vec4(dot(r[0], p), dot(r[1], p), dot(r[2], p), p.w);
}
// ANCHOR_END: matrix

// ANCHOR: motor
@compute @workgroup_size(64)
fn by_motor(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&before) {
        return;
    }
    let p = before[id.x];
    let b = motion.turn.xyz;
    let s = motion.turn.w;
    let c = motion.shift.xyz;
    let t = motion.shift.w;
    // q x q̃, with the bivector of q as the vector b; then the shift of the origin.
    let turned = p.xyz + 2.0 * cross(b, cross(b, p.xyz) - s * p.xyz);
    let origin = 2.0 * (s * c - t * b + cross(c, b));
    after[id.x] = vec4(turned + origin * p.w, p.w);
}
// ANCHOR_END: motor
