// Mockups only. The same helpers as in ../common.gdshaderinc, but `pack` gives a colour at once: the engine's lights do the rest.
const float PPM = 46.0; const float YS = 1.2; const float SP = 0.64; const float CP = 0.768375; const float THROUGH = 6.0;
const vec3 SUN = vec3(-0.62, 0.62, 0.42);
uniform sampler2D look_ramps : filter_nearest, repeat_disable;
uniform int look = 1;      // 1 lantern-lit depths, 2 painted diorama, 3 illuminated woodcut
vec3 mirrored(vec3 w, float z) { return w; }
vec3 lin(vec3 o) { return mix(o / 12.92, pow((o + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), o)); }
vec3 pal(float ramp, float level) { return lin(texelFetch(look_ramps, ivec2(clamp(int(floor(level)) + 1, 1, 7), int(ramp + 0.5)), 0).rgb); }
vec3 pals(float ramp, float level) { float f = clamp(level, 0.0, 6.0); return mix(pal(ramp, floor(f)), pal(ramp, floor(f) + 1.0), fract(f)); }
vec3 pack(float cls, float sub, float ramp, float level, float flag) { return pal(ramp, clamp(level, 0.0, 6.9)) * (flag > 1.5 ? 1.5 : 0.55); }
float hash1(vec2 p) { return fract(sin(dot(floor(p), vec2(127.1, 311.7))) * 43758.5453); }
float vn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash1(i), hash1(i + vec2(1, 0)), f.x), mix(hash1(i + vec2(0, 1)), hash1(i + vec2(1, 1)), f.x), f.y); }
float fbm(vec2 p) { return vn(p) * 0.55 + vn(p * 2.1 + 7.0) * 0.28 + vn(p * 4.3 + 3.0) * 0.17; }
