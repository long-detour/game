// A car that has been in a crash. Its physics moves a coarse grid of points (see bend.rs); this
// takes the fine metal along. All in the car's own frame, metres.
import bevy_pbr::render::mesh_functions;

/// How far a point has moved, and how much the metal round it is squeezed or torn, 0 to 1.
struct Bent { low: vec4<f32>, high: vec4<f32>, moved: array<vec4<f32>> }
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage, read> bent: Bent;

const GRID: vec3<u32> = vec3<u32>(5u, 3u, 9u);
const POINTS: u32 = GRID.x * GRID.y * GRID.z;

struct Metal { position: vec3<f32>, normal: vec3<f32>, colour: vec4<f32> }

fn moved(car: u32, at: vec3<f32>) -> vec4<f32> {
    let last = vec3<f32>(GRID - 1u);
    let g = clamp((at - bent.low.xyz) / (bent.high.xyz - bent.low.xyz), vec3<f32>(0.0), vec3<f32>(1.0)) * last;
    let i = min(vec3<u32>(g), GRID - 2u);
    let f = g - vec3<f32>(i);
    let first = car * POINTS + i.x + GRID.x * (i.y + GRID.y * i.z);
    let up = GRID.x;
    let on = GRID.x * GRID.y;
    let near = mix(mix(bent.moved[first], bent.moved[first + 1u], f.x), mix(bent.moved[first + up], bent.moved[first + up + 1u], f.x), f.y);
    let far = mix(mix(bent.moved[first + on], bent.moved[first + on + 1u], f.x), mix(bent.moved[first + on + up], bent.moved[first + on + up + 1u], f.x), f.y);
    return mix(near, far, f.z);
}

/// Where the metal at `at` is now. Squeezed sheet creases, always in the same places.
fn place(car: u32, at: vec3<f32>) -> vec3<f32> {
    let m = moved(car, at);
    let crease = vec3<f32>(
        sin(dot(at, vec3<f32>(9.0, 31.0, 23.0))),
        sin(dot(at, vec3<f32>(27.0, -12.0, 34.0))),
        sin(dot(at, vec3<f32>(-31.0, 25.0, 14.0))),
    ) + 0.5 * vec3<f32>(
        sin(dot(at, vec3<f32>(-52.0, 21.0, 47.0))),
        sin(dot(at, vec3<f32>(44.0, 39.0, -55.0))),
        sin(dot(at, vec3<f32>(19.0, -58.0, 41.0))),
    );
    return at + m.xyz + crease * m.w * 0.022;
}

/// `offset` is where this part sits on its car: bumpers are made round their own middle.
fn bend(instance: u32, position: vec3<f32>, normal: vec3<f32>, colour: vec4<f32>) -> Metal {
    // 0 for a whole car. Else the car's number from 1, and which bumper it is: 1 front, 2 rear.
    let tag = mesh_functions::get_tag(instance);
    if (tag == 0u) { return Metal(position, normal, colour); }
    let car = (tag & 255u) - 1u;
    let bumper = tag >> 8u;
    let offset = select(vec3<f32>(0.0), vec3<f32>(0.0, select(bent.low.w, bent.high.w, bumper == 2u), select(bent.low.z, bent.high.z, bumper == 2u)), bumper > 0u);
    let at = position + offset;
    let here = place(car, at);
    // How the sheet turns, from two spots beside it on the sheet.
    const STEP: f32 = 0.012;
    let aside = normalize(cross(normal, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(normal.y) > 0.8)));
    let along = cross(normal, aside);
    let turned = cross(place(car, at + aside * STEP) - here, place(car, at + along * STEP) - here);
    // Folded over itself it has no side any more: keep the old one.
    let n = select(normal, normalize(turned), dot(turned, turned) > 1e-14);
    let worn = clamp(moved(car, at).w * 1.4, 0.0, 1.0);
    return Metal(here - offset, n, vec4<f32>(colour.rgb * (1.0 - 0.5 * worn), colour.a));
}
