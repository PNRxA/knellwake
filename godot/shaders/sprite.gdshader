shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// 32x32 px cards of drawn pixels, anchored in the world and snapped to the pixel grid: one texel is one pixel of the screen.
// INSTANCE_CUSTOM = frame, ramp, level offset, group (+0.25 dusk-proof, +0.5 own light). COLOR.r = sway amount, .g = phase, .b mirror, .a depth bias
uniform sampler2D atlas : filter_nearest, repeat_disable;
uniform float tick = 0.0;
varying flat vec4 cu; varying vec2 px;
void vertex() {
	vec3 w = MODEL_MATRIX[3].xyz; w.y *= YS;
	vec3 v = (VIEW_MATRIX * vec4(w, 1.0)).xyz;
	vec2 c = floor(v.xy * PPM + 0.5);
	float s = sin(tick * 0.16 + COLOR.g * 6.283 + w.x * 0.35 + w.z * 0.2);
	c.x += COLOR.r > 0.0 ? floor(s * COLOR.r + 0.5) : 0.0;
	vec2 q = VERTEX.xy * 32.0;                 // -16..16
	px = vec2(COLOR.b > 0.5 ? 16.0 - q.x : 16.0 + q.x, 16.0 - q.y);
	VERTEX = vec3((c + q) / PPM, v.z + COLOR.a);
	NORMAL = vec3(0.0, 0.6, 0.8); cu = INSTANCE_CUSTOM;
}
void fragment() {
	ivec2 cell = ivec2(int(cu.x) % 16, int(cu.x) / 16) * 32;
	vec4 t = texelFetch(atlas, cell + clamp(ivec2(floor(px)), ivec2(0), ivec2(31)), 0);
	if (t.a < 0.5) discard;
	float r = t.r * 255.0; if (r > 254.0) r = cu.y;
	float g = floor(cu.w); float fl = floor(fract(cu.w) * 4.0 + 0.1);
	NORMAL = normalize(NORMAL); ROUGHNESS = 1.0;
	if (on_rim(VERTEX, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;
	ALBEDO = pack(g, 0.0, r, t.g * 255.0 / 32.0 + cu.z, fl);
}
