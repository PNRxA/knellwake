shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled, skip_vertex_transform, fog_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// Plants: drawn cards like those of sprite.gdshader, but thousands of them, standing still in the world and moved by the wind.
// INSTANCE_CUSTOM = cell, ramp, level offset, class (0 = part of the floor, 23 = crown). COLOR.r = sway, .g = phase, .b mirror, .a sub / 128
uniform sampler2D atlas : filter_nearest, repeat_disable;
uniform vec4 box[128];          // what is drawn of each cell: x0 y0 x1 y1 in pixels, so that a leaf does not cost a whole card
uniform float tick = 0.0;
uniform vec4 gust = vec4(0.0);  // direction x z, strength 0..1, how far its front has come
uniform vec4 cut[8];            // who must stay in sight: x z, radius in metres, height of the middle
uniform int cuts = 0;
uniform sampler2D burnt : filter_nearest, repeat_disable;   // one texel per metre: 0 whole, 1 charred
uniform vec4 rect = vec4(0.0, 0.0, 1.0, 1.0); uniform float char_ramp = 0.0;
varying flat vec4 cu; varying flat float sub; varying vec2 px; varying flat vec3 at; varying vec2 scr;
void vertex() {
	vec3 w = MODEL_MATRIX[3].xyz; vec3 g = w; w.y *= YS; vec3 v = (VIEW_MATRIX * vec4(w, 1.0)).xyz; vec2 c = floor(v.xy * PPM + 0.5);
	// a slow swell runs over the land from west to east; tips answer a little late
	float swell = sin(tick * 0.10 - g.x * 0.42 - g.z * 0.25) * 0.5 + 0.5, s = sin(tick * 0.27 + COLOR.g * 6.283);
	float a = COLOR.r * 8.0; float lean = a > 0.0 ? s * a * 0.45 + swell * a * 0.8 : 0.0;
	if (gust.z > 0.0 && a > 0.0) { float d = dot(g.xz, gust.xy) - gust.w; float k = gust.z * smoothstep(1.5, -1.0, d); lean = mix(lean, gust.x * (a * 2.2 + 1.5) + s * 1.4, k); c.y += floor(-abs(gust.x) * k * a * 0.5 - gust.y * k * a * 0.9 + 0.5); }
	if (INSTANCE_CUSTOM.w > 0.5) {      // a crown moves as a whole, the more the higher; in a gust it bows and shakes
		float k = gust.z * (0.75 + 0.25 * sin(tick * 0.9 + g.x * 0.5)); lean += (swell - 0.5) * g.y * 1.1 + gust.x * k * g.y * 3.6; c.y -= floor(k * max(g.y - 1.4, 0.0) * 1.3 + gust.y * k * g.y * 1.6 + 0.5);
	}
	c.x += floor(lean + 0.5);
	vec4 b = box[int(INSTANCE_CUSTOM.x + 0.5)]; vec2 q = mix(b.xy, b.zw, vec2(VERTEX.x + 0.5, 0.5 - VERTEX.y)); px = q;
	vec2 o = vec2(COLOR.b > 0.5 ? 16.0 - q.x : q.x - 16.0, 16.0 - q.y);
	scr = c + o; VERTEX = vec3(scr / PPM, v.z); NORMAL = vec3(0.0, 0.6, 0.8); cu = INSTANCE_CUSTOM;
	if (cu.w < 0.5 && texelFetch(burnt, ivec2(floor(g.xz - rect.xy + (vec2(COLOR.g, fract(COLOR.g * 7.3)) - 0.5) * 0.5)), 0).r > 0.5) { cu.y = char_ramp; cu.z -= 1.0; if (COLOR.g > 0.45) VERTEX = vec3(0.0); }
	sub = floor(COLOR.a * 128.0 + 0.5); at = vec3(v.xy, v.z);
}
void light() { if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += vec3(step(0.5, ATTENUATION)); }
void fragment() {
	int n = int(cu.x + 0.5); vec4 t = texelFetch(atlas, ivec2(n % 16, n / 16) * 32 + clamp(ivec2(floor(px)), ivec2(0), ivec2(31)), 0);
	if (t.a < 0.5 || on_rim(VERTEX, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;      // (also a crown: the line of a warning is seen through the leaves)
	bool crown = cu.w > 0.5;
	if (crown) for (int i = 0; i < cuts; i++) {       // the crown opens over whoever stands behind it, with a ragged rim
		vec3 h = (VIEW_MATRIX * vec4(cut[i].x, cut[i].w * YS, cut[i].y, 1.0)).xyz; if (at.z < h.z + 0.25) continue;
		float d = length((scr / PPM - h.xy) * vec2(1.0, 0.92)) / cut[i].z; if (d < 0.86 || (d < 1.0 && ((int(scr.x) + int(scr.y)) & 1) == 0) || (d < 1.12 && (int(scr.x) & 1) + (int(scr.y) & 1) == 0)) discard;
	}
	float r = t.r * 255.0; if (r > 254.0) r = cu.y; NORMAL = normalize(NORMAL); ROUGHNESS = 1.0;
	EMISSION = pack(cu.w, crown ? sub : 0.0, r, t.g * 255.0 / 32.0 + cu.z, 0.0); ALBEDO = vec3(0.0, 0.0, crown ? 0.0 : 1.0);
}
