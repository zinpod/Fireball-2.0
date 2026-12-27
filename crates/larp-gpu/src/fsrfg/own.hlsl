// Fireball's own frame generation (`fsrfg/own.rs`): a picture between the last two, from the
// later one's depth and motion vectors. Passes in order: CLEAR, SPLAT, SETTLE, FILL, STILL, SHOW.
cbuffer Set : register(b0) {
    // The later camera's axes (right, up, forward) in the earlier one's; w: its place there.
    float4 row_x; float4 row_y; float4 row_z;
    float2 tangent; float2 planes;
    float2 size; float2 jitter;
    float2 scale; float2 vectors_size;
    float2 picture; uint inverted; uint over;
    // How far the picture lies back from the later one: 0 there, 1 at the earlier one.
    float back;
};
Texture2D<float> depth : register(t0);
Texture2D<float2> vectors : register(t1);
// The later picture and the earlier one; `shown`: the later with the title's interface in it.
Texture2D<float4> now : register(t2);
Texture2D<float4> then : register(t3);
Texture2D<float4> shown : register(t4);
Texture2D<float4> field : register(t5);
Texture2D<float4> filled : register(t6);
Texture2D<float> still : register(t7);
// One over the nearest surface's distance, as bits: in the picture made, and in the earlier frame.
RWTexture2D<uint> middle : register(u0);
RWTexture2D<uint> before : register(u1);
RWTexture2D<float4> field_out : register(u2);
RWTexture2D<float4> filled_out : register(u3);
RWTexture2D<float> still_out : register(u4);
RWTexture2D<float4> made : register(u5);
SamplerState smooth : register(s0);

float distance_of(float given) {
    float d = inverted ? given : 1.0 - given;
    return planes.x * planes.y / (max(d, 0.0) * (planes.y - planes.x) + planes.x);
}

struct Surface {
    // To where it was, in parts of the picture.
    float2 motion;
    // Its distance now and then.
    float now_at, then_at;
};

Surface point_of(uint2 at) {
    Surface p;
    float2 middle_of = (float2(at) + 0.5) / size;
    uint2 texel = min(uint2(middle_of * vectors_size), uint2(vectors_size) - 1);
    p.motion = vectors[texel] * scale;
    float z = distance_of(depth[at]);
    p.now_at = z;
    p.then_at = z;
    // The sky.
    if (z > 0.5 * planes.y) return p;
    float2 uv = middle_of - jitter / size;
    float3 v = float3((uv.x * 2.0 - 1.0) * tangent.x, (1.0 - uv.y * 2.0) * tangent.y, 1.0) * z;
    // As `prior.rs`: what goes with the camera is at `with`, what stands still at `with + way`, and
    // the vector says which part of `way` the surface made.
    float3 with = float3(dot(row_x.xyz, v), dot(row_y.xyz, v), dot(row_z.xyz, v));
    float3 way = float3(row_x.w, row_y.w, row_z.w);
    float2 there = uv + p.motion;
    float2 seen = float2((there.x * 2.0 - 1.0) * tangent.x, (1.0 - there.y * 2.0) * tangent.y);
    float2 a = way.xy - seen * way.z;
    float2 b = seen * with.z - with.xy;
    float2 texels = a / max(with.z, planes.x) / tangent * size * 0.5;
    float moved = dot(texels, texels);
    float part = clamp(dot(a, b) / max(dot(a, a), 1e-12), 0.0, 2.0);
    part = lerp(1.0, part, moved / (moved + 0.25));
    p.then_at = max(with.z + part * way.z, planes.x);
    return p;
}

// How much of a surface's vector lies between the later picture and the one made. It goes evenly in
// the world, and so not on the screen when it comes nearer: a road that runs out from under the
// camera is farther along its vector half way.
float share_back(float now_at, float then_at) { return back * then_at / lerp(now_at, then_at, back); }

// The same number worked out by another program may differ in its last bits.
#define SAME 256u
uint nearness(float z) { return asuint(1.0 / z); }

// The four texels round `at`, and how much of each a texel put there covers.
void round_about(float2 at, out int2 first, out float4 share) {
    float2 q = at - 0.5;
    first = int2(floor(q));
    float2 f = q - float2(first);
    share = float4((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);
}
bool inside(int2 at) { return all(at >= 0) && at.x < int(size.x) && at.y < int(size.y); }

#ifdef CLEAR
[numthreads(8, 8, 1)]
void main(uint3 at : SV_DispatchThreadID) {
    middle[at.xy] = 0;
    before[at.xy] = 0;
}
#endif

#ifdef SPLAT
[numthreads(8, 8, 1)]
void main(uint3 at : SV_DispatchThreadID) {
    if (!inside(int2(at.xy))) return;
    Surface p = point_of(at.xy);
    uint nearest_to = nearness(lerp(p.now_at, p.then_at, back)), earlier = nearness(p.then_at);
    int2 first;
    float4 share;
    round_about(float2(at.xy) + 0.5 + p.motion * share_back(p.now_at, p.then_at) * size, first, share);
    int i;
    for (i = 0; i < 4; i++) {
        int2 to = first + int2(i & 1, i >> 1);
        if (share[i] > 0.05 && inside(to)) InterlockedMax(middle[to], nearest_to);
    }
    round_about(float2(at.xy) + 0.5 + p.motion * size, first, share);
    for (i = 0; i < 4; i++) {
        int2 to = first + int2(i & 1, i >> 1);
        if (share[i] > 0.05 && inside(to)) InterlockedMax(before[to], earlier);
    }
}
#endif

#ifdef SETTLE
// `field` is of half floats.
#define FARTHEST 65000.0
// The nearest surface's vector and distances, where SPLAT put one.
[numthreads(8, 8, 1)]
void main(uint3 at : SV_DispatchThreadID) {
    if (!inside(int2(at.xy))) return;
    Surface p = point_of(at.xy);
    uint nearest_to = nearness(lerp(p.now_at, p.then_at, back));
    int2 first;
    float4 share;
    round_about(float2(at.xy) + 0.5 + p.motion * share_back(p.now_at, p.then_at) * size, first, share);
    for (int i = 0; i < 4; i++) {
        int2 to = first + int2(i & 1, i >> 1);
        if (share[i] > 0.05 && inside(to) && middle[to] <= nearest_to + SAME) field_out[to] = float4(p.motion, min(p.now_at, FARTHEST), min(p.then_at, FARTHEST));
    }
}
#endif

#ifdef FILL
// How far a texel with no surface looks for one, each way.
static const int STEPS[14] = { 1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128 };
static const int2 WAYS[8] = { int2(1, 0), int2(-1, 0), int2(0, 1), int2(0, -1), int2(1, 1), int2(-1, 1), int2(1, -1), int2(-1, -1) };
bool covered_then(int2 at, float z) {
    at = clamp(at, int2(0, 0), int2(size) - 1);
    uint n = before[at];
    return n != 0 && 1.0 / asfloat(n) < z * 0.98 - 0.05;
}
bool covered_now(int2 at, float z) {
    at = clamp(at, int2(0, 0), int2(size) - 1);
    return distance_of(depth[at]) < z * 0.98 - 0.05;
}
// Where a point that stands still, now at `middle_of` and `z` away, was: its vector and distance then.
float3 still_world(float2 middle_of, float z) {
    float2 uv = middle_of - jitter / size;
    float3 v = float3((uv.x * 2.0 - 1.0) * tangent.x, (1.0 - uv.y * 2.0) * tangent.y, 1.0) * z;
    float3 c = float3(dot(row_x.xyz, v) + row_x.w, dot(row_y.xyz, v) + row_y.w, dot(row_z.xyz, v) + row_z.w);
    float far = max(c.z, planes.x);
    float2 seen = c.xy / far / tangent;
    return float3(float2(seen.x + 1.0, 1.0 - seen.y) * 0.5 - uv, far);
}
// The surface that has the vector and distances `g` at the texel `q`, carried on to `p`.
#define BASE 8
float4 carried_on(float4 g, int2 q, int2 p) {
    // The sky.
    if (g.z > 0.5 * planes.y) return g;
    float part = share_back(g.z, g.w);
    float2 middle_of = (float2(q) + 0.5) / size - g.xy * part;
    int2 c = clamp(int2(floor(middle_of * size)), int2(0, 0), int2(size) - 1);
    float one = 1.0 / distance_of(depth[c]);
    // The depth there is another surface's: nothing is known of how this one goes on.
    if (abs(one * g.z - 1.0) > 0.05) return g;
    // Over a flat surface one over the distance changes evenly.
    int2 inward = int2(c.x * 2 < int(size.x) ? BASE : -BASE, c.y * 2 < int(size.y) ? BASE : -BASE);
    float2 change = float2(1.0 / distance_of(depth[c + int2(inward.x, 0)]), 1.0 / distance_of(depth[c + int2(0, inward.y)])) - one;
    change = abs(change) < 0.3 * one ? change / float2(inward) : 0.0;
    float2 here = (float2(p) + 0.5) / size;
    float3 at_c = still_world((float2(c) + 0.5) / size, 1.0 / one);
    float2 off = (at_c.xy - g.xy) * size;
    // What moves by itself keeps its vector.
    bool stands = dot(off, off) < 1.0;
    float z = g.z;
    [unroll] for (int n = 0; n < 5; n++) {
        float2 to = here - g.xy * part;
        z = 1.0 / clamp(one + dot(change, to * size - float2(c) - 0.5), 0.4 * one, 2.5 * one);
        if (stands) {
            float3 m = still_world(to, z);
            g.xy = m.xy;
            g.w = m.z;
            part = share_back(z, m.z);
        }
    }
    if (!stands) g.w *= z / g.z;
    g.z = z;
    return g;
}
// The vector of each texel of the picture made; its `share_back`, below 0 where its surface was not
// to be seen then; and whether it is to be seen now.
[numthreads(8, 8, 1)]
void main(uint3 at : SV_DispatchThreadID) {
    int2 p = int2(at.xy);
    if (!inside(p)) return;
    float4 f = float4(0, 0, planes.y, planes.y);
    if (middle[p] != 0) {
        f = field[p];
    } else {
        // What comes out from behind something, or in at the picture's edge, goes on from what lies
        // there: of the surfaces round about, each carried on to here, the farthest.
        float farthest = 0.0, away = 0.0;
        [loop] for (int w = 0; w < 8; w++) {
            [loop] for (int k = 0; k < 14; k++) {
                int2 q = p + WAYS[w] * STEPS[k];
                if (!inside(q)) break;
                if (middle[q] == 0) continue;
                float4 g = carried_on(field[q], q, p);
                float steps = float(STEPS[k]);
                // Of one surface found twice, the nearer place.
                if (farthest == 0.0 || g.z > farthest * 1.1 || (g.z > farthest * 0.9 && steps < away)) {
                    farthest = g.z;
                    away = steps;
                    f = g;
                }
                break;
            }
        }
    }
    float part = share_back(f.z, f.w);
    float2 to_then = f.xy * (1.0 - part) * size, to_now = f.xy * part * size;
    bool hidden_then = false, hidden_now = false;
    for (int i = 0; i < 4; i++) {
        float2 corner = float2(p) + float2(i & 1, i >> 1);
        hidden_then = hidden_then || covered_then(int2(floor(corner + to_then)), f.w);
        hidden_now = hidden_now || covered_now(int2(floor(corner - to_now)), f.z);
    }
    filled_out[p] = float4(f.xy, hidden_then ? -part : part, hidden_now ? 0.0 : 1.0);
}
#endif

float light(float3 c) {
    float l = dot(max(c, 0.0), float3(0.2126, 0.7152, 0.0722));
    // A picture of high range goes beyond 1.
    return l > 1.0 ? 2.0 - 1.0 / l : l;
}
float2 texel_at(float2 uv) { return (floor(uv * size) + 0.5) / size; }
bool on_screen(float2 uv) { return all(uv > 0.0) && all(uv < 1.0); }

#ifdef STILL
// What keeps its place on the screen though the surface under it moves: the shadow of the car the
// camera follows, an interface in the picture. There the two pictures agree where they stand and
// not along the vectors.
[numthreads(8, 8, 1)]
void main(uint3 at : SV_DispatchThreadID) {
    float w, h;
    still_out.GetDimensions(w, h);
    if (at.x >= uint(w) || at.y >= uint(h)) return;
    float2 uv = (float2(at.xy) + 0.5) / float2(w, h);
    float4 f = filled.SampleLevel(smooth, texel_at(uv), 0);
    float2 to_then = f.xy * (1.0 - abs(f.z)), to_now = f.xy * abs(f.z);
    bool then_seen = f.z > 0.0 && on_screen(uv + to_then), now_seen = f.w > 0.5 && on_screen(uv - to_now);
    float along = 0.0, stand = 0.0;
    for (int i = 0; i < 5; i++) {
        float2 d = i == 4 ? 0.0 : (float2(i & 1, i >> 1) * 2.0 - 1.0) * 4.0 / float2(1920.0, 1080.0);
        float there = light(then.SampleLevel(smooth, uv + d, 0).rgb), here = light(now.SampleLevel(smooth, uv + d, 0).rgb);
        float a = light(then.SampleLevel(smooth, uv + d + to_then, 0).rgb), b = light(now.SampleLevel(smooth, uv + d - to_now, 0).rgb);
        stand += abs(there - here);
        along += then_seen == now_seen ? abs(a - b) : abs((then_seen ? a : b) - 0.5 * (there + here));
    }
    still_out[at.xy] = saturate((along * 0.2 - 1.5 * stand * 0.2 - 0.02) / 0.04);
}
#endif

#ifdef SHOW
[numthreads(8, 8, 1)]
void main(uint3 at : SV_DispatchThreadID) {
    if (at.x >= uint(picture.x) || at.y >= uint(picture.y)) return;
    float2 uv = (float2(at.xy) + 0.5) / picture;
    float3 f = filled.SampleLevel(smooth, texel_at(uv), 0).xyz;
    float2 to_then = f.xy * (1.0 - abs(f.z)), to_now = f.xy * abs(f.z);
    // Half seen counts as hidden: the edge of what covers it is blurred over a texel.
    bool seen_then = all(filled.GatherBlue(smooth, uv) > 0.0);
    bool seen_now = filled.SampleLevel(smooth, uv, 0).w > 0.999;
    float then_share = seen_then && on_screen(uv + to_then) ? 1.0 : 0.0;
    float now_share = seen_now && on_screen(uv - to_now) ? 1.0 : 0.0;
    // Of the two, the nearer in time counts for more.
    float part = then_share == now_share ? 1.0 - back : now_share;
    float3 c = lerp(then.SampleLevel(smooth, uv + to_then, 0).rgb, now.SampleLevel(smooth, uv - to_now, 0).rgb, part);
    float stands = still.SampleLevel(smooth, uv, 0);
    float4 here = now[at.xy];
    if (stands > 0.0) c = lerp(c, lerp(here.rgb, then[at.xy].rgb, back), stands);
    if (over) {
        // The interface over the later picture stays as it is.
        float4 with = shown[at.xy];
        float3 d = abs(with.rgb - here.rgb);
        c = lerp(c, with.rgb, saturate(max(d.r, max(d.g, d.b)) * 16.0 - 0.1));
    }
    made[at.xy] = float4(c, 1.0);
}
#endif
