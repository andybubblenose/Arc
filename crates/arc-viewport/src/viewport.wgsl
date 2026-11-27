struct Camera { view_projection: mat4x4<f32> };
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
@vertex fn vs_main(v: Input) -> Output {
    var result: Output;
    result.position = camera.view_projection * vec4<f32>(v.position, 1.0);
    result.normal = v.normal;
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
