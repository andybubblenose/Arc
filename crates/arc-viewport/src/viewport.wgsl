struct Camera {
    view_projection: mat4x4<f32>,
    viewport_size: vec2<f32>,
    edge_width_pixels: f32,
    _padding: f32,
};
@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(0) var surface_depth: texture_depth_2d;
struct Input {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
};
struct Output {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) line_start: vec2<f32>,
    @location(3) line_end: vec2<f32>,
};
struct EdgeInput {
    @location(0) start: vec3<f32>,
    @location(1) end: vec3<f32>,
    @location(2) color: vec3<f32>,
};
@vertex fn vs_main(v: Input) -> Output {
    var result: Output;
    result.position = camera.view_projection * vec4<f32>(v.position, 1.0);
    result.normal = v.normal;
    result.color = v.color;
    result.line_start = vec2<f32>(0.0);
    result.line_end = vec2<f32>(0.0);
    return result;
}
@vertex fn vs_edge(v: EdgeInput, @builtin(vertex_index) vertex_index: u32) -> Output {
    let start_clip = camera.view_projection * vec4<f32>(v.start, 1.0);
    let end_clip = camera.view_projection * vec4<f32>(v.end, 1.0);
    let start_ndc = start_clip.xy / start_clip.w;
    let end_ndc = end_clip.xy / end_clip.w;
    let start_screen = (vec2<f32>(start_ndc.x, -start_ndc.y) * 0.5 + 0.5) * camera.viewport_size;
    let end_screen = (vec2<f32>(end_ndc.x, -end_ndc.y) * 0.5 + 0.5) * camera.viewport_size;
    let delta_pixels = end_screen - start_screen;
    let tangent = delta_pixels / max(length(delta_pixels), 0.0001);
    let normal = vec2<f32>(-tangent.y, tangent.x);

    var is_end = false;
    var side = -1.0;
    switch vertex_index {
        case 1u: { side = 1.0; }
        case 2u: { is_end = true; side = 1.0; }
        case 4u: { is_end = true; side = 1.0; }
        case 5u: { is_end = true; }
        default: {}
    }
    var clip = select(start_clip, end_clip, is_end);
    let cap_direction = select(-tangent, tangent, is_end);
    let raster_margin = 1.0;
    let offset_pixels = (normal * side + cap_direction)
        * (camera.edge_width_pixels * 0.5 + raster_margin);
    let offset_ndc = vec2<f32>(
        offset_pixels.x * 2.0 / camera.viewport_size.x,
        -offset_pixels.y * 2.0 / camera.viewport_size.y,
    );
    clip = vec4<f32>(
        clip.xy + offset_ndc * clip.w,
        clip.z,
        clip.w,
    );

    var result: Output;
    result.position = clip;
    result.normal = vec3<f32>(0.0);
    result.color = v.color;
    result.line_start = start_screen;
    result.line_end = end_screen;
    return result;
}
@fragment fn fs_main(v: Output, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let n = normalize(v.normal) * select(-1.0, 1.0, front);
    let light = normalize(vec3<f32>(-0.4, -0.6, 1.0));
    let intensity = 0.62 + 0.38 * max(dot(n, light), 0.0);
    return vec4<f32>(v.color * intensity, 1.0);
}
@fragment fn fs_hidden() -> @location(0) vec4<f32> { return vec4<f32>(1.0, 1.0, 1.0, 1.0); }
@fragment fn fs_line(v: Output) -> @location(0) vec4<f32> { return vec4<f32>(v.color, 1.0); }
fn edge_coverage(v: Output) -> f32 {
    let segment = v.line_end - v.line_start;
    let segment_length_squared = max(dot(segment, segment), 0.0001);
    let along = clamp(dot(v.position.xy - v.line_start, segment) / segment_length_squared, 0.0, 1.0);
    let distance = length(v.position.xy - (v.line_start + segment * along));
    let half_width = camera.edge_width_pixels * 0.5;
    return 1.0 - smoothstep(max(half_width - 0.75, 0.0), half_width + 0.75, distance);
}
@fragment fn fs_edge_wire(v: Output) -> @location(0) vec4<f32> {
    let coverage = edge_coverage(v);
    if coverage <= 0.001 { discard; }
    return vec4<f32>(v.color, coverage);
}
@fragment fn fs_edge_visible(v: Output) -> @location(0) vec4<f32> {
    let coverage = edge_coverage(v);
    if coverage <= 0.001 { discard; }

    let dimensions = vec2<i32>(textureDimensions(surface_depth));
    let center = vec2<i32>(floor(v.position.xy));
    var nearest_surface = 1.0;
    for (var y = -2; y <= 2; y += 1) {
        for (var x = -2; x <= 2; x += 1) {
            let sample_position = clamp(center + vec2<i32>(x, y), vec2<i32>(0), dimensions - 1);
            nearest_surface = min(nearest_surface, textureLoad(surface_depth, sample_position, 0));
        }
    }
    let tolerance = max(1e-6, fwidth(v.position.z) * 0.25);
    if v.position.z > nearest_surface + tolerance { discard; }
    return vec4<f32>(v.color, coverage);
}
