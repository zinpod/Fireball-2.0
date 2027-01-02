// The light from every direction around the camera, as the last seconds showed it (`surround.rs`).
// Parts are adapted from other projects under GPL-3.0-or-later: LICENSE-NOTICES.md.
#define CX 64
#define CY 36
#define CELLS (CX * CY)
#define PX 160
#define PY 90
cbuffer Set : register(b0) {
    // The camera: its axes in the world (it looks along -back), its near plane, half the picture's
    // width and height at a distance of one, where it is; seconds since the last frame.
    float3 right; float near_plane;
    float3 up; float half_x;
    float3 back; float half_y;
    float3 eye; float dt;
    // The picture's size; of the light around, what reflections get without a direction, and with one.
    uint width; uint height; float undirected; float share;
    // The title's own sky kept; the least of the far light; the slow mean's part; the light of ours
    // that comes back (`once` of the estimate).
    float sky_kept; float far_least; float hold_by; float once;
    // The off-screen light's weight among what is on the screen. Which ray of a texel this frame takes.
    // Flags: 1 the camera is known, 2 the stencil is there, 4 the map of what stands still is.
    float beyond; uint turn; uint flags;
    // How much of the light around cars keep at night; from the camera the map goes by to this one.
    float night; float3 slip;
};
Texture2D<float> depth : register(t0);
// A word a ray of the reflections: the normal it is mirrored at in the lower 24 bits; all ones: no ray.
Texture2D<uint> rays : register(t1);
// The title's stencil: its bit 0x40 is of all a vehicle is made of.
Texture2D<uint2> stencil : register(t2);
// The scene's 3D map (`rtproxy.rs`): its header, a bit for each cell, then the same of what stands still.
ByteAddressBuffer map : register(t3);
RWStructuredBuffer<float4> cells : register(u1);
RWStructuredBuffer<float4> points : register(u2);
RWByteAddressBuffer memory : register(u3);
// As `ambient.rs` lays the cells out.
#define SHARES (2 * CELLS + 1)
#define OUTDOORS (SHARES + 25 * CELLS)
#define HELD (OUTDOORS + 1)
#define READY (OUTDOORS + 13)
#define POINTS_READY (PX * PY * 3)
// The memory, in elements of 16 bytes. The camera the picture was last resolved with: right and the near
// plane, up and half the width, back and half the height, where it is and whether it is known;
#define VIEW 0
// from where the directions are seen (w: whether anything is);
#define HOME 4
// how much brighter the picture got since (EV), how far the rays' normals are believed;
#define STATE 5
// whole numbers: the sum of changes and how many, rays, and those whose normal faces the eye.
#define TALLY 6
// How many of them got brighter and darker; where the camera was a frame ago.
#define AGREE 7
#define WAS_AT 8
#define FINE 16
#define OLD (FINE + SIDES * SIDES)
// Two each: the light and how sure it is; the light less what we added to it, and how far off it is.
#define COARSE 16
#define PATCHES (OLD + SIDES * SIDES)
// The light a surface gets by its normal, from all of them.
#define GLOW (PATCHES + 2 * COARSE * COARSE)
// How far off the picture is, as 1/z, four in an element; less than 0 where a vehicle is.
#define DX 320
#define DY 180
#define DISTANCES (GLOW + COARSE * COARSE)
static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);
// Past this (metres) all is sky.
#define SKY 999.0
// By its bits: the compiler may take `isnan` for false.
bool bad(float3 c) { return any((asuint(c) & 0x7f800000u) == 0x7f800000u); }
float4 load(uint i) { return asfloat(memory.Load4(i * 16)); }
void store(uint i, float4 v) { memory.Store4(i * 16, asuint(v)); }

static float3 R, U, B, E;
static float2 H;
bool kept_view() {
    float4 a = load(VIEW), b = load(VIEW + 1), c = load(VIEW + 2), d = load(VIEW + 3);
    R = a.xyz; U = b.xyz; B = c.xyz; E = d.xyz; H = float2(b.w, c.w);
    return d.w > 0.0;
}
// Between the camera's axes (x right, y up, z away) and the world's.
float3 to_view(float3 v) { return float3(dot(v, R), dot(v, U), -dot(v, B)); }
float3 to_world(float3 v) { return v.x * R + v.y * U - v.z * B; }
// The title's normals: 12 bits a number, an octahedron.
float3 unfold(float2 e) {
    float3 n = float3(e, 1.0 - abs(e.x) - abs(e.y));
    float t = saturate(-n.z);
    n.x -= n.x >= 0.0 ? t : -t;
    n.y -= n.y >= 0.0 ? t : -t;
    return normalize(n);
}
// A direction's place in the octahedron, from 0 to 1.
float2 folded(float3 d) {
    d /= abs(d.x) + abs(d.y) + abs(d.z);
    float2 e = d.z >= 0.0 ? d.xy : (1.0 - abs(d.yx)) * float2(d.x >= 0.0 ? 1.0 : -1.0, d.y >= 0.0 ? 1.0 : -1.0);
    return e * 0.5 + 0.5;
}
// The element of a place that may lie a step over the edge, where the octahedron goes on mirrored.
uint element(int2 q, int sides) {
    if (q.x < 0 || q.x >= sides) { q.x = clamp(q.x, 0, sides - 1); q.y = sides - 1 - q.y; }
    if (q.y < 0 || q.y >= sides) { q.y = clamp(q.y, 0, sides - 1); q.x = sides - 1 - q.x; }
    return uint(q.y * sides + q.x);
}
// One direction: its light, and in one word how far off it is, how sure it is and what part of its light
// is not ours.
struct Seen { float3 light; float away; float sure; float own; };
#define STEP_OF_SURE (1.0 / 2047.0)
Seen read_at(uint i) {
    uint4 v = memory.Load4(i * 16);
    Seen s;
    s.light = asfloat(v.xyz);
    s.away = f16tof32(v.w);
    s.sure = float((v.w >> 16) & 2047u) * STEP_OF_SURE;
    s.own = float(v.w >> 27) / 31.0;
    return s;
}
void write_at(uint i, Seen s) {
    uint w = (f32tof16(clamp(s.away, 0.0, 60000.0)) & 0xffffu) | uint(saturate(s.sure) * 2047.0) << 16 | uint(saturate(s.own) * 31.0 + 0.5) << 27;
    memory.Store4(i * 16, uint4(asuint(s.light), w));
}
// Something hides what is this much farther off than it is; what is nearer than `nearest` does not
// count beside what is not.
#define HIDES 1.12
Seen sent_from(uint from, float3 d, float nearest) {
    float2 at = folded(d) * SIDES - 0.5;
    int2 first = int2(floor(at));
    float2 f = at - float2(first);
    Seen s;
    s.light = 0.0; s.away = 0.0; s.sure = 0.0; s.own = 0.0;
    float lit = 0.0, count = 0.0;
    for (int k = 0; k < 4; k++) {
        Seen o = read_at(from + element(first + int2(k & 1, k >> 1), SIDES));
        float w = ((k & 1) ? f.x : 1.0 - f.x) * ((k >> 1) ? f.y : 1.0 - f.y) + 1e-5;
        if (o.away < nearest) w *= 1e-3;
        // (Where nobody has looked: what is beside it.)
        s.light += w * (o.sure + 1e-3) * o.light;
        s.own += w * (o.sure + 1e-3) * o.own;
        lit += w * (o.sure + 1e-3);
        s.sure += w * o.sure;
        s.away += w * o.away;
        count += w;
    }
    s.light /= lit; s.own /= lit; s.sure /= count; s.away /= count;
    return s;
}
float away_at(uint from, float3 d) {
    int2 q = min(int2(folded(d) * SIDES), SIDES - 1);
    return f16tof32(memory.Load((from + uint(q.y * SIDES + q.x)) * 16 + 12));
}
// What a ray meets: along it until it is behind what was seen in that direction, then between the last
// two steps (`t`: how far that is). A ray that begins behind it can end only once it was before it.
Seen along_ray(uint map, float3 from, float3 way, inout float t) {
    float before = 0.0;
    bool open = length(from) <= away_at(map, from) * 1.05 + 0.05, ends = false;
    [loop] for (uint i = 0; i < 20; i++) {
        float3 q = from + way * t;
        bool behind = length(q) > away_at(map, q) * 1.05 + 0.05;
        ends = behind && open;
        if (ends) break;
        open = open || !behind;
        before = t;
        t *= 1.4;
    }
    if (ends) {
        [loop] for (uint j = 0; j < 4; j++) {
            float middle = 0.5 * (before + t);
            float3 q = from + way * middle;
            if (length(q) > away_at(map, q) * 1.05 + 0.05) t = middle; else before = middle;
        }
    }
    // (Of a ray that never came out from behind nothing is known: it is where it began.)
    float3 at = from + way * (open ? t : 0.0);
    return sent_from(map, at, ends || !open ? length(at) / HIDES - 0.1 : 0.0);
}
// How far off the picture is at a place of it (0 to 1), as 1/z.
float signed_at(float2 uv) {
    uint2 q = min(uint2(saturate(uv) * float2(DX, DY)), uint2(DX - 1, DY - 1));
    return asfloat(memory.Load(DISTANCES * 16 + (q.y * DX + q.x) * 4));
}
float inverse_at(float2 uv) { return abs(signed_at(uv)); }

#ifdef SEE
// The picture's camera and how far off everything in it is, for the passes that come where neither is.
[numthreads(8, 8, 1)]
void see(uint3 at : SV_DispatchThreadID) {
    if (all(at.xy == 0)) {
        store(VIEW, float4(right, near_plane));
        store(VIEW + 1, float4(up, half_x));
        store(VIEW + 2, float4(back, half_y));
        store(VIEW + 3, float4(eye, float(flags & 1u)));
    }
    if (at.x >= DX / 4 || at.y >= DY) return;
    float2 size = float2(width, height);
    float4 d, vehicle = 1.0;
    for (uint i = 0; i < 4; i++) {
        int2 p = int2((float2(at.x * 4 + i, at.y) + 0.5) * size / float2(DX, DY));
        p = clamp(p, int2(0, 0), int2(size) - 1);
        d[i] = depth.Load(int3(p, 0));
        if (flags & 2u) vehicle[i] = (stencil.Load(int3(p, 0)).g & 0x40u) != 0u ? -1.0 : 1.0;
    }
    memory.Store4((DISTANCES + at.y * (DX / 4) + at.x) * 16, asuint(vehicle * max(d, 1e-7) / max(near_plane, 1e-3)));
}
#endif

#ifdef BEYOND
// What is around and not in the picture, as more cells for `gather`: where each patch of directions is,
// and the light it sends, less what we put there.
[numthreads(64, 1, 1)]
void beyond_it(uint3 at : SV_DispatchThreadID) {
    if (at.x >= COARSE * COARSE) return;
    uint to = READY + 2 * (CELLS + at.x);
    float4 place = 0.0, light = 0.0;
    float4 a = load(PATCHES + 2 * at.x), b = load(PATCHES + 2 * at.x + 1), home = load(HOME);
    if (kept_view() && home.w > 0.0 && a.w > 0.0 && b.w > 0.0) {
        float3 way = unfold((float2(at.x % COARSE, at.x / COARSE) + 0.5) / COARSE * 2.0 - 1.0);
        float off = min(b.w, 1000.0);
        float3 v = to_view(way * off + home.xyz - E);
        float2 ndc = v.xy / max(v.z, 1e-3) / H;
        // What the picture shows counts there alone.
        float out_of_it = v.z > 1e-3 ? smoothstep(0.95, 1.15, max(abs(ndc.x), abs(ndc.y))) : 1.0;
        // A cell of the picture covers `4 H.x H.y / CELLS` of a sphere, a patch of these its part of it all.
        float covers = (12.566371 / (COARSE * COARSE)) / (4.0 * H.x * H.y / CELLS);
        place = float4(v, min(off * off, 100.0) * covers * a.w * out_of_it * beyond);
        light.rgb = b.rgb * min(1.0, cells[HELD].a / max(dot(b.rgb, LUMA), 1e-9));
        if (bad(place.xyz) || bad(place.www) || bad(light.rgb)) { place = 0.0; light = 0.0; }
    }
    cells[to] = place;
    cells[to + 1] = light;
}
#endif

#ifdef REMEMBER
RWTexture2D<float3> radiance : register(u0);
// How far the eye goes (metres) before all is looked at from its new place: each time blurs it a little.
#define MOVES 0.25
// Farther than this in a frame: another place.
#define JUMPS 20.0
bool moves(float4 home, out float3 from) {
    from = E - home.xyz;
    return home.w > 0.0 && dot(from, from) > MOVES * MOVES;
}
// Nearer than this (metres), and no wider than this part of the picture to either side, something may
// stand alone before all else, as the player and the player's car do: it is not what is around.
#define ALONE 8.0
#define ALONE_STEPS 26
[numthreads(64, 1, 1)]
void remember(uint3 at : SV_DispatchThreadID) {
    if (at.x >= SIDES * SIDES || cells[CELLS].a == 0.0 || !kept_view()) return;
    uint2 q = uint2(at.x % SIDES, at.x / SIDES);
    float3 way = unfold((float2(q) + 0.5) / SIDES * 2.0 - 1.0);
    float4 home = load(HOME), state = load(STATE);
    Seen was = read_at(FINE + at.x);
    float3 from;
    bool anew = home.w == 0.0 || bad(was.light);
    if (moves(home, from)) {
        // The eye is elsewhere, what is around stays where it is: what is in this direction from here.
        float moved = length(from), t = 0.1;
        was = along_ray(OLD, from, way, t);
        if (was.away < 300.0) was.away = min(t, 1000.0);
        was.sure *= exp2(-moved / clamp(0.5 * was.away, 1.0, was.away < 300.0 ? 50.0 : 2000.0));
        anew = anew || moved > JUMPS || bad(was.light);
    }
    if (anew) { was.light = 0.0; was.away = 0.0; was.sure = 0.0; was.own = 1.0; }
    was.sure = max(was.sure - max(dt / 60.0, STEP_OF_SURE), 0.0);
    float3 v = to_view(way);
    float2 ndc = v.xy / max(v.z, 1e-3) / H;
    bool found = false;
    if (v.z > 0.05 && all(abs(ndc) < 0.97)) {
        float2 uv = ndc * float2(0.5, -0.5) + 0.5, aside = 0.0;
        float near = inverse_at(uv);
        if (near * ALONE > 1.0) {
            float2 sides = -1.0, there = 0.0;
            for (int s = 0; s < 2; s++) {
                [loop] for (int x = 1; x <= ALONE_STEPS; x++) {
                    float beside = uv.x + float(s ? x : -x) / CX;
                    if (beside < 0.0 || beside > 1.0) break;
                    float other = inverse_at(float2(beside, uv.y));
                    if (other * 1.5 < near) {
                        if (s) { sides.y = beside; there.y = other; } else { sides.x = beside; there.x = other; }
                        break;
                    }
                }
            }
            if (all(sides >= 0.0)) {
                bool left = there.x > there.y;
                aside.x = (left ? sides.x : sides.y) - uv.x;
                near = left ? there.x : there.y;
            }
        }
        uint w, h;
        radiance.GetDimensions(w, h);
        float3 sum = 0.0;
        float own = 0.0, all_of_it = 0.0, count = 0.0;
        // So many rays of the texel's own solid angle, others each frame.
        float2 shift = (float2(turn & 1u, (turn >> 1) & 1u) + 0.5) * 0.5;
        for (uint n = 0; n < RAYS_EACH * RAYS_EACH; n++) {
            float3 d = to_view(unfold((float2(q) + (float2(n % RAYS_EACH, n / RAYS_EACH) + shift) / RAYS_EACH) / SIDES * 2.0 - 1.0));
            float2 to = d.xy / max(d.z, 1e-3) / H * float2(0.5, -0.5) + 0.5 + aside;
            if (d.z < 0.02 || any(to < 0.0) || any(to >= 1.0)) continue;
            float3 c = radiance[min(uint2(to * float2(w, h)), uint2(w - 1, h - 1))];
            if (bad(c)) continue;
            c = max(c, 0.0);
            c /= max(1.0, dot(c, LUMA) / 20.0);
            // Little of what is not as far off.
            float weight = exp2(-4.0 * abs(log2(max(inverse_at(to), 1e-6) / max(near, 1e-6))));
            sum += weight * c;
            count += weight;
            // What part of it is not our own, as `keep` counts it.
            float2 in_cells = to * float2(CX, CY);
            uint2 cell = min(uint2(in_cells), uint2(CX - 1, CY - 1));
            uint2 k = min(uint2((in_cells - float2(cell)) * 5.0), uint2(4, 4));
            float4 ours = cells[SHARES + (cell.y * CX + cell.x) * 25 + k.y * 5 + k.x];
            float3 less = c;
            if (once < 0.0 && ours.w > 0.0) less = max(c + once * ours.rgb, 0.3 * c);
            else if (once > 0.0 && ours.y > 0.0) less = c * saturate(ours.x);
            own += weight * dot(less, LUMA);
            all_of_it += weight * dot(c, LUMA);
        }
        if (count > 1e-4) {
            found = true;
            sum /= count;
            float off = min(1.0 / max(near * v.z, 1e-6), 1000.0);
            // (The less is known, the more the new counts.)
            float rate = lerp(1.0, 1.0 - exp2(-dt / 0.1), was.sure);
            float l = dot(was.light, LUMA), now = dot(sum, LUMA);
            if (l > 1e-5 && now > 1e-5) {
                float change = log2(now / l);
                if (was.sure > 0.9) {
                    memory.InterlockedAdd(TALLY * 16, int(round(clamp(change, -6.0, 6.0) * 256.0)));
                    memory.InterlockedAdd(TALLY * 16 + 4, 1);
                    if (abs(change) > 0.05) memory.InterlockedAdd(AGREE * 16 + (change > 0.0 ? 0 : 4), 1);
                }
                // (By the same part of the change each frame, so that what is not in the picture can follow.)
                was.light = lerp(was.light, sum * (l / now), rate) * exp2(change * rate);
            } else was.light = lerp(was.light, sum, rate);
            // (How far off it is is no matter of taste: with the old one for long, all behind that would be dark.)
            was.away = lerp(was.away, off, max(rate, smoothstep(0.03, 0.15, abs(log2(max(off, 1e-3) / max(was.away, 1e-3))))));
            was.own = lerp(was.own, all_of_it > 1e-9 ? saturate(own / all_of_it) : 1.0, rate);
            was.sure = 1.0;
        }
    }
    // The picture as a whole got brighter or darker: what is not in it did too.
    if (!found) was.light *= exp2(state.x);
    if (!found && was.sure <= 0.0) {
        // Nobody has looked there: what its patch of directions has, smoothly.
        float2 c = (float2(q) + 0.5) / SIDES * COARSE - 0.5;
        int2 first = int2(floor(c));
        float2 f = c - float2(first);
        float4 light = 0.0;
        float off = 0.0;
        for (int k = 0; k < 4; k++) {
            uint i = PATCHES + 2 * element(first + int2(k & 1, k >> 1), COARSE);
            float w = ((k & 1) ? f.x : 1.0 - f.x) * ((k >> 1) ? f.y : 1.0 - f.y) + 1e-5;
            float there = load(i + 1).w;
            if (there <= 0.0) continue;
            light += w * float4(load(i).rgb, 1.0);
            off += w * there;
        }
        if (light.w > 0.0) { was.light = light.rgb / light.w; was.away = off / light.w; }
        was.own = 1.0;
        was.sure = 0.0;
    }
    if (bad(was.light) || bad(was.away.xxx)) { was.light = 0.0; was.away = 0.0; was.sure = 0.0; }
    write_at(FINE + at.x, was);
}

// All that for the next frame, which may look at it from elsewhere.
[numthreads(64, 1, 1)]
void surround(uint3 at : SV_DispatchThreadID) {
    if (at.x >= SIDES * SIDES) return;
    memory.Store4((OLD + at.x) * 16, memory.Load4((FINE + at.x) * 16));
}

// The patches of directions, and what the frame as a whole showed.
[numthreads(64, 1, 1)]
void settle(uint3 at : SV_DispatchThreadID) {
    if (at.x >= COARSE * COARSE || cells[CELLS].a == 0.0 || !kept_view()) return;
    if (at.x == 0) {
        float3 from;
        float4 home = load(HOME), state = load(STATE);
        if (home.w == 0.0 || moves(home, from)) store(HOME, float4(E, 1.0));
        int2 tally = asint(memory.Load2(TALLY * 16));
        uint2 agree = memory.Load2(AGREE * 16);
        float4 last = load(WAS_AT);
        float3 went = E - last.xyz;
        // Only where nearly all of it changed one way, and seen from one place: the road before a car's
        // lamps gets brighter in every frame, and what is behind the car does not.
        bool all_of_it = tally.y >= 32 && float(max(agree.x, agree.y)) >= 0.8 * float(tally.y) && last.w > 0.0 && dot(went, went) < 0.01;
        // At the rate the picture's own directions follow: in all it is the change.
        state.x = all_of_it ? clamp(float(tally.x) / 256.0 / float(tally.y), -6.0, 6.0) * (1.0 - exp2(-dt / 0.1)) : 0.0;
        store(STATE, state);
        memory.Store2(TALLY * 16, uint2(0, 0));
        memory.Store2(AGREE * 16, uint2(0, 0));
        store(WAS_AT, float4(E, 1.0));
    }
    uint2 patch_at = uint2(at.x % COARSE, at.x / COARSE);
    uint each = SIDES / COARSE;
    float4 light = 0.0;
    float3 less = 0.0;
    float off = 0.0;
    for (uint i = 0; i < each * each; i++) {
        uint2 q = patch_at * each + uint2(i % each, i / each);
        Seen s = read_at(FINE + q.y * SIDES + q.x);
        light += s.sure * float4(s.light, 1.0);
        less += s.sure * s.own * s.light;
        off += s.sure * log2(max(s.away, 0.01));
    }
    float4 a = 0.0, b = 0.0;
    if (light.w > 0.02) {
        a = float4(light.rgb / light.w, light.w / float(each * each));
        b = float4(less / light.w, exp2(off / light.w));
    } else {
        // Nobody has looked there: as what is beside it, and the farther from that the more like the whole.
        float count = 0.0;
        for (int k = 0; k < 4; k++) {
            uint n = PATCHES + 2 * element(int2(patch_at) + int2(k == 0 ? -1 : k == 1 ? 1 : 0, k == 2 ? -1 : k == 3 ? 1 : 0), COARSE);
            float4 first = load(n), second = load(n + 1);
            // (What was seen before what was made up.)
            float w = second.w > 0.0 ? (first.w > 0.0 ? 1.0 : 0.25) : 0.0;
            a.rgb += w * first.rgb;
            b += w * second;
            count += w;
        }
        if (count > 0.0) {
            b /= count;
            // (A sky goes on as a sky.)
            a.rgb = lerp(a.rgb / count, cells[CELLS].rgb, b.w < 300.0 ? 0.03 : 0.0);
        }
    }
    if (bad(a.rgb) || bad(b.rgb) || bad(b.www)) { a = 0.0; b = 0.0; }
    store(PATCHES + 2 * at.x, a);
    store(PATCHES + 2 * at.x + 1, b);
}
#endif

#ifdef REMEMBER
// What a surface gets from all around, by its normal.
[numthreads(16, 1, 1)]
void glow(uint3 at : SV_DispatchThreadID) {
    if (at.x >= COARSE * COARSE) return;
    float3 n = unfold((float2(at.x % COARSE, at.x / COARSE) + 0.5) / COARSE * 2.0 - 1.0), sum = 0.0;
    float whole = 1e-3;
    for (uint i = 0; i < COARSE * COARSE; i++) {
        float4 light = load(PATCHES + 2 * i);
        // (What nobody has looked at is a guess.)
        float w = max(dot(n, unfold((float2(i % COARSE, i / COARSE) + 0.5) / COARSE * 2.0 - 1.0)), 0.0) * max(light.w, 0.05);
        sum += w * light.rgb;
        whole += w;
    }
    store(GLOW + at.x, float4(sum / whole, 1.0));
}
#endif

#ifdef REFLECT
// Whether something that stands still is there: metres from the map's middle.
bool solid(float3 at) {
    int3 q = int3(floor(at / MAP_CELL)) + int3(MAP_X, MAP_Y, MAP_Z) / 2;
    if (any(q < 0) || q.x >= MAP_X || q.y >= MAP_Y || q.z >= MAP_Z) return false;
    // (The compiler may read before it asks, and nothing keeps a read in this buffer.)
    q = clamp(q, 0, int3(MAP_X, MAP_Y, MAP_Z) - 1);
    uint n = uint((q.z * MAP_Y + q.y) * MAP_X + q.x);
    return (map.Load(MAP_STILL + (n >> 5) * 4) >> (n & 31u) & 1u) != 0;
}
// How far a ray gets before a wall stops it (`until`: no farther).
float free_way(float3 from, float3 way, float until) {
    // Past the cells of the ray's own surface.
    float t = 1.0;
    [loop] for (uint i = 0; i < 40 && t < until; i++) {
        if (solid(from + way * t)) return t;
        t += 0.35 + 0.02 * t;
    }
    return 1e6;
}
float3 glow_of(float3 n) {
    float2 c = folded(n) * COARSE - 0.5;
    int2 first = int2(floor(c));
    float2 f = c - float2(first);
    float3 sum = 0.0;
    for (int k = 0; k < 4; k++) {
        sum += ((k & 1) ? f.x : 1.0 - f.x) * ((k >> 1) ? f.y : 1.0 - f.y) * load(GLOW + element(first + int2(k & 1, k >> 1), COARSE)).rgb;
    }
    return sum;
}
RWTexture2D<float3> reflected : register(u0);
// The mean brightness of a texel's lit neighbours, as `bound_light` of `ambient.rs` has it.
float beside(int2 p, uint w, uint h) {
    float sum = 0, n = 0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        int2 q = p + int2(x, y);
        if ((x == 0 && y == 0) || any(q < 0) || q.x >= int(w) || q.y >= int(h)) continue;
        float3 c = reflected[q];
        if (bad(c) || dot(c, LUMA) <= 0.0) continue;
        sum += dot(c, LUMA);
        n++;
    }
    return n < 3.0 ? 1e30 : sum / n;
}
// Each texel of the reflections' image: the light that was seen where its ray goes. Where that is not
// known, or the rays' normals are not to be believed, the light around without a direction, as
// `bound_light` gives it.
[numthreads(8, 8, 1)]
void reflect_what_is_around(uint3 at : SV_DispatchThreadID) {
    uint w, h;
    reflected.GetDimensions(w, h);
    if (at.x >= w || at.y >= h) return;
    float4 room = cells[CELLS];
    if (room.a == 0.0) return;
    float2 uv = (float2(at.xy) + 0.5) / float2(w, h);
    float3 found = room.rgb;
    if (points[POINTS_READY].x > 0.0) {
        uint2 q = min(uint2(uv * float2(PX, PY)), uint2(PX - 1, PY - 1));
        uint at0 = (q.y * PX + q.x) * 3;
        found = lerp(float3(points[at0].w, points[at0 + 1].w, points[at0 + 2].w), found, hold_by);
    }
    float3 far = cells[OUTDOORS].rgb * far_least;
    found = max(found * undirected, far);
    found = bad(found) ? 0.0 : max(found, 0.0);
    float3 was = reflected[at.xy];
    was = bad(was) ? 0.0 : max(was, 0.0);
    float has = dot(was, LUMA), near_it = 1.5 * beside(at.xy, w, h);
    float3 result = lerp(found, was * min(1.0, min(dot(found, LUMA), near_it) / max(has, 1e-6)), sky_kept);
    uint word = rays.Load(int3(at.xy, 0));
    float4 home = load(HOME);
    float z = 1.0 / max(inverse_at(uv), 1e-6);
    if (word != 0xffffffffu && (word & 0xffffffu) != 0u && home.w > 0.0 && z < SKY) {
        R = right; U = up; B = back; E = eye; H = float2(half_x, half_y);
        float2 ndc = uv * 2.0 - 1.0;
        float3 c = float3(ndc * float2(1.0, -1.0) * H * z, z);
        float3 v = normalize(c);
        float3 n = to_view(unfold(float2(word & 0xfffu, (word >> 12) & 0xfffu) / 2047.5 - 1.0));
        // (A few of a rough surface's may turn a little away.)
        bool faces = dot(n, v) < 0.05;
        // One in sixteen is enough to tell.
        if (all((at.xy & 3u) == 0u)) {
            memory.InterlockedAdd(TALLY * 16 + 8, 1);
            if (faces) memory.InterlockedAdd(TALLY * 16 + 12, 1);
        }
        float believed = load(STATE).y;
        if (faces && believed > 0.0) {
            float3 way = to_world(v - 2.0 * dot(v, n) * n);
            float t = 0.15 + 0.05 * z;
            float3 from = to_world(c) + E - home.xyz;
            Seen s = along_ray(FINE, from, way, t);
            // What was seen from here is not what the ray sees where a wall stands between: then the wall,
            // if that was seen, and else the light around.
            // (Where nobody has looked, above most of all, what is beside it goes on: better than no
            // direction, and with no edge between the two on a car's roof.)
            float known = s.away > 0.0 ? lerp(0.85, 1.0, saturate(2.0 * s.sure)) : 0.0;
            if (flags & 4u) {
                uint4 head = map.Load4(0);
                float3 in_map = asfloat(head.xyz) + slip + to_world(c);
                float stop = head.w != 0u && map.Load(28) != 0u ? free_way(in_map, way, min(s.away > 300.0 ? 1e3 : t, 1e3) - 1.5) : 1e6;
                if (stop < 1e5) {
                    float3 wall = from + way * stop;
                    Seen w = sent_from(FINE, wall, length(wall) / HIDES - 0.1);
                    s = w;
                    known = saturate(2.0 * w.sure) * (1.0 - smoothstep(0.1, 0.3, abs(log2(max(w.away, 1e-3) / max(length(wall), 1e-3)))));
                }
            }
            float3 light = s.light;
            float l = dot(light, LUMA);
            // A lamp that one ray of many finds is a spark, no light.
            light *= min(1.0, max(16.0 * dot(room.rgb, LUMA), 1.0) / max(l, 1e-6));
            light = max(light * share, far);
            // Where the sky is, the title's own, if its program gave this ray the sky: no brighter than
            // twice what was seen of it.
            if ((word >> 29) == 0u && has > 0.0) {
                float most = min(2.0 * max(dot(light, LUMA), dot(found, LUMA)), near_it);
                light = lerp(light, was * min(1.0, most / has), smoothstep(300.0, 900.0, s.away) * sky_kept);
            }
            if (bad(light)) light = 0.0;
            else result = lerp(result, max(light, 0.0), known * believed);
            // At night paint that mirrors the black sky still shows, as a coat that is not quite smooth, the
            // lamps around: between two of them a car was a black shape.
            bool vehicle = signed_at(uv) < 0.0;
            if (night > 0.0 && (flags & 2u) != 0u) {
                uint sw, sh;
                stencil.GetDimensions(sw, sh);
                vehicle = (stencil.Load(int3(uv * float2(sw, sh), 0)).g & 0x40u) != 0u;
            }
            if (night > 0.0 && vehicle) {
                float3 coat = glow_of(to_world(n)) * night;
                if (!bad(coat)) result = lerp(result, max(result, coat), believed);
            }
        }
    }
    reflected[at.xy] = result;
}
// Whether the rays' normals are normals: nearly all of what is seen faces the eye.
[numthreads(1, 1, 1)]
void judge() {
    uint2 tally = memory.Load2(TALLY * 16 + 8);
    if (tally.x < 64u) return;
    float4 state = load(STATE);
    state.y = saturate(state.y + (float(tally.y) >= 0.9 * float(tally.x) ? 0.1 : -0.25));
    store(STATE, state);
    memory.Store2(TALLY * 16 + 8, uint2(0, 0));
}
#endif

#ifdef MEASURED
// The light the title measures at places of its choosing, by which it lights a phone's screen among
// others: 56 bytes each, nine coefficients of three colours as halves, the first three the mean. In this pass `share` is the least of the light around a place has, `width` how
// many places there are, and up to `beyond` of it what we gave at a brighter hour counts for nothing.
RWByteAddressBuffer places : register(u4);
[numthreads(32, 1, 1)]
void measured(uint3 at : SV_DispatchThreadID) {
    float4 room = cells[CELLS];
    if (at.x >= width || room.a == 0.0 || bad(room.rgb) || any(room.rgb < 0.0)) return;
    // The first coefficient of light that is the same from everywhere: 1 / (2 sqrt(pi)) of it all.
    float3 around = room.rgb * 3.5449077;
    uint2 was = places.Load2(at.x * 56);
    float3 mean = float3(f16tof32(was.x), f16tof32(was.x >> 16), f16tof32(was.y));
    mean = float3(mean.x <= 65504.0 ? mean.x : 0.0, mean.y <= 65504.0 ? mean.y : 0.0, mean.z <= 65504.0 ? mean.z : 0.0);
    if (dot(mean, LUMA) <= dot(around, LUMA) * beyond) mean = 0.0;
    uint3 now = f32tof16(max(mean, min(around * share, 65000.0)));
    places.Store2(at.x * 56, uint2(now.x | now.y << 16, now.z | (was.y & 0xffff0000u)));
}
#endif
