#include <metal_stdlib>
using namespace metal;

// Positions are in logical points. The drawable maps those to Retina pixels.
struct Instance {
    float4 box;
    float4 clip;
    float4 tint;
    float4 screen; // width, height, corner radius, unused
};
struct Varying {
    float4 position [[position]];
    float2 uv;
    float2 local;
    float2 halfSize;
    float radius;
    float4 tint;
};
vertex Varying vertex_main(uint id [[vertex_id]], uint i [[instance_id]],
                           constant Instance *items [[buffer(0)]]) {
    constant Instance &q = items[i];
    const float2 corners[6] = { float2(0,0), float2(1,0), float2(0,1),
                                 float2(0,1), float2(1,0), float2(1,1) };
    float2 p = q.clip.xy + q.clip.zw * corners[id];
    Varying v;
    v.position = float4((p / q.screen.xy - 0.5) * float2(2.0,-2.0), 0, 1);
    v.uv = (p - q.box.xy) / q.box.zw;
    v.halfSize = q.box.zw * 0.5;
    v.local = p - q.box.xy - v.halfSize;
    v.radius = min(q.screen.z, min(v.halfSize.x,v.halfSize.y));
    v.tint = q.tint;
    return v;
}
fragment float4 fragment_main(Varying v [[stage_in]], texture2d<float> picture [[texture(0)]]) {
    constexpr sampler linearSampler(filter::linear, address::clamp_to_edge);
    float4 texel = picture.sample(linearSampler,v.uv);
    float coverage = 1.0;
    if (v.radius > 0.0) {
        float2 d = abs(v.local) - v.halfSize + v.radius;
        float sdf = length(max(d, float2(0.0))) + min(max(d.x,d.y),0.0) - v.radius;
        coverage = saturate(0.5 - sdf / max(0.001, fwidth(sdf)));
    }
    return texel * float4(v.tint.rgb,1.0) * (v.tint.a * coverage);
}
