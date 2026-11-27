struct Camera {
    view_projection: mat4x4<f32>,
    viewport_size: vec2<f32>,
    edge_width_pixels: f32,
    edge_depth_bias: f32,
};
@group(0) @binding(0) var<uniform> camera: Camera;
struct Input {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
};
struct Output {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
};
struct EdgeInput {
    @location(0) start: vec3<f32>,
    @location(1) end: vec3<f32>,
    @location(2) endpoint: f32,
    @location(3) side: f32,
    @location(4) color: vec3<f32>,
};
@vertex fn vs_main(v: Input) -> Output {
    var result: Output;
    result.position = camera.view_projection * vec4<f32>(v.position, 1.0);
    result.normal = v.normal;
    result.color = v.color;
    return result;
}
@vertex fn vs_edge(v: EdgeInput) -> Output {
    let start_clip = camera.view_projection * vec4<f32>(v.start, 1.0);
    let end_clip = camera.view_projection * vec4<f32>(v.end, 1.0);
    let start_ndc = start_clip.xy / start_clip.w;
    let end_ndc = end_clip.xy / end_clip.w;
    let delta_pixels = (end_ndc - start_ndc) * camera.viewport_size * 0.5;
    let tangent = delta_pixels / max(length(delta_pixels), 0.0001);
    let normal = vec2<f32>(-tangent.y, tangent.x);
    let is_end = v.endpoint > 0.5;
    var clip = select(start_clip, end_clip, is_end);
    let cap_direction = select(-tangent, tangent, is_end);
    let offset_pixels = (normal * v.side + cap_direction) * camera.edge_width_pixels * 0.5;
    clip = vec4<f32>(
        clip.xy + offset_pixels * 2.0 / camera.viewport_size * clip.w,
        clip.z - camera.edge_depth_bias * clip.w,
        clip.w,
    );

    var result: Output;
    result.position = clip;
    result.normal = vec3<f32>(0.0);
    result.color = v.color;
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
