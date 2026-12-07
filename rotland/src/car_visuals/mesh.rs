use engine::render::GpuMesh;
use glam::Vec3;
use pack::PackVertex;

use super::markers::CarMarkers;

/// Box corners in CCW order as seen from outside the face (see test at the bottom).
const BOX_FACES: [([f32; 3], [[f32; 3]; 4]); 6] = [
    ([1.0, 0.0, 0.0], [[1.0, -1.0, 1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0]]),
    ([-1.0, 0.0, 0.0], [[-1.0, -1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, 1.0], [-1.0, 1.0, -1.0]]),
    ([0.0, 1.0, 0.0], [[-1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0]]),
    ([0.0, -1.0, 0.0], [[-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, -1.0, 1.0], [-1.0, -1.0, 1.0]]),
    ([0.0, 0.0, 1.0], [[-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]]),
    ([0.0, 0.0, -1.0], [[1.0, -1.0, -1.0], [-1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [1.0, 1.0, -1.0]]),
];

fn push_tri(out: &mut Vec<PackVertex>, p0: Vec3, p1: Vec3, p2: Vec3, color: [u8; 4]) {
    let n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
    for p in [p0, p1, p2] {
        out.push(PackVertex { position: p.to_array(), normal: n.to_array(), color, bone: 0, _pad: [0; 3] });
    }
}

/// Pushes a box centred at `center` with half-size `half`, CCW outward, flat shaded.
fn push_box(out: &mut Vec<PackVertex>, center: Vec3, half: Vec3, color: [u8; 4]) {
    for (_, corners) in BOX_FACES {
        let at = |c: [f32; 3]| center + Vec3::new(c[0] * half.x, c[1] * half.y, c[2] * half.z);
        let v = [at(corners[0]), at(corners[1]), at(corners[2]), at(corners[3])];
        push_tri(out, v[0], v[1], v[2], color);
        push_tri(out, v[0], v[2], v[3], color);
    }
}

/// Pushes a unit octahedron: vertices on the axes, one octant per triangle, CCW outward.
fn push_octahedron(out: &mut Vec<PackVertex>, center: Vec3, scale: f32, color: [u8; 4]) {
    let axis = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, 0.0, -1.0),
    ];
    for sx in [0usize, 1] {
        for sy in [2usize, 3] {
            for sz in [4usize, 5] {
                let a = axis[sx] * scale + center;
                let b = axis[sy] * scale + center;
                let c = axis[sz] * scale + center;
                // Flip b/c when the winding would face inward
                let normal = (b - a).cross(c - a);
                let face_normal = axis[sx] + axis[sy] + axis[sz];
                if normal.dot(face_normal) >= 0.0 {
                    push_tri(out, a, b, c, color);
                } else {
                    push_tri(out, a, c, b, color);
                }
            }
        }
    }
}

/// Self-lit glow colours for the emissive car meshes (`alpha < 255` => self-lit).
const WARM_WHITE: [u8; 4] = [255, 248, 214, 0];
const LED_WHITE: [u8; 4] = [245, 250, 255, 0];
const TAIL_RED: [u8; 4] = [220, 32, 24, 110];
const BRAKE_RED: [u8; 4] = [255, 28, 18, 0];
const REVERSE_WHITE: [u8; 4] = [248, 250, 255, 0];
const SMOKE_LIGHT: [u8; 4] = [168, 172, 178, 255];
const SMOKE_DARK: [u8; 4] = [42, 40, 42, 255];
const EMBER_ORANGE: [u8; 4] = [255, 130, 30, 0];

/// Emissive meshes for the car's lamps and the smoke/ember effect, built once at start.
pub struct CarEmissiveMeshes {
    pub headlights: GpuMesh,
    pub taillights: GpuMesh,
    pub brakelights: GpuMesh,
    pub reverselights: GpuMesh,
    pub smoke_light: GpuMesh,
    pub smoke_dark: GpuMesh,
    pub ember: GpuMesh,
}

impl CarEmissiveMeshes {
    pub fn new(device: &wgpu::Device, markers: &CarMarkers) -> Self {
        let mut head = Vec::new();
        for hl in [markers.headlight_l, markers.headlight_r] {
            // Sits ~2.5 mm proud of the white lens face — zero z-fighting
            push_box(&mut head, hl + Vec3::new(0.0, 0.0, -0.015), Vec3::new(0.112, 0.066, 0.008), WARM_WHITE);
        }
        // 4 roof LED lightbar pods, a bit proud of the rack glass
        for x in [-0.36, -0.12, 0.12, 0.36] {
            push_box(&mut head, Vec3::new(x, markers.lightbar.y, markers.lightbar.z - 0.033), Vec3::new(0.092, 0.028, 0.006), LED_WHITE);
        }
        let mut tail = Vec::new();
        for tl in [markers.taillight_l, markers.taillight_r] {
            push_box(&mut tail, tl + Vec3::new(0.0, 0.08, 0.022), Vec3::new(0.052, 0.082, 0.005), TAIL_RED);
        }
        let mut brake = Vec::new();
        for tl in [markers.taillight_l, markers.taillight_r] {
            push_box(&mut brake, tl + Vec3::new(0.0, 0.08, 0.025), Vec3::new(0.056, 0.085, 0.006), BRAKE_RED);
        }
        let mut rev = Vec::new();
        for tl in [markers.taillight_l, markers.taillight_r] {
            push_box(&mut rev, tl + Vec3::new(0.0, -0.13, 0.022), Vec3::new(0.052, 0.036, 0.005), REVERSE_WHITE);
        }
        let unit = |device: &wgpu::Device, label: &str, color: [u8; 4]| {
            let mut v = Vec::new();
            push_octahedron(&mut v, Vec3::ZERO, 1.0, color);
            GpuMesh::new(device, label, &v)
        };
        Self {
            headlights: GpuMesh::new(device, "car headlights", &head),
            taillights: GpuMesh::new(device, "car taillights", &tail),
            brakelights: GpuMesh::new(device, "car brake lights", &brake),
            reverselights: GpuMesh::new(device, "car reverse lights", &rev),
            smoke_light: unit(device, "car smoke light", SMOKE_LIGHT),
            smoke_dark: unit(device, "car smoke dark", SMOKE_DARK),
            ember: unit(device, "car ember", EMBER_ORANGE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ccw_check(verts: &[PackVertex]) {
        for tri in verts.as_chunks::<3>().0 {
            let p0 = Vec3::from(tri[0].position);
            let p1 = Vec3::from(tri[1].position);
            let p2 = Vec3::from(tri[2].position);
            let n = Vec3::from(tri[0].normal);
            assert!(
                (p1 - p0).cross(p2 - p0).dot(n) > 0.0,
                "triangle must be wound CCW outward, got normal {n:?}"
            );
        }
    }

    #[test]
    fn box_triangles_are_ccw_outward() {
        for center in [Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0)] {
            for half in [Vec3::new(0.1, 0.05, 0.008), Vec3::new(1.0, 1.0, 1.0)] {
                let mut v = Vec::new();
                push_box(&mut v, center, half, LED_WHITE);
                ccw_check(&v);
            }
        }
    }

    #[test]
    fn octahedron_triangles_are_ccw_outward() {
        for scale in [0.045, 1.0] {
            let mut v = Vec::new();
            push_octahedron(&mut v, Vec3::new(0.5, -1.0, 2.0), scale, SMOKE_DARK);
            ccw_check(&v);
        }
    }
}
