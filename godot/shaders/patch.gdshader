shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
// Something that lies on the ground and belongs to it: spilt must, charred stubble, a furrow. Written as ground, so it takes light, shade and reflections.
// INSTANCE: kind 0 must (wet), 1 char, 2 furrow. size = half extents in metres; grow 0..1 how far it has come; gone 0..1 dries up
instance uniform float kind = 0.0; instance uniform vec2 size = vec2(1.0); instance uniform float grow = 1.0; instance uniform float gone = 0.0; instance uniform float hot = 0.0; instance uniform float seed = 0.0;
uniform float must_ramp = 1.0; uniform float char_ramp = 1.0; uniform float earth_ramp = 1.0; uniform float ember_ramp = 1.0; uniform float tick = 0.0;
varying vec2 q; varying vec2 g;
float vn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash1(i), hash1(i + vec2(1, 0)), f.x), mix(hash1(i + vec2(0, 1)), hash1(i + vec2(1, 1)), f.x), f.y); }
void vertex() {
	vec3 w = (MODEL_MATRIX * vec4(VERTEX.x * 2.0 * size.x, 0.0, VERTEX.z * 2.0 * size.y, 1.0)).xyz; q = VERTEX.xz * 2.0 * size; g = w.xz * vec2(PPM, PPM * SP);
	w.y *= YS; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; VERTEX.z += 0.006 + 0.004 * kind; NORMAL = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
}
void light() { if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += vec3(step(0.5, ATTENUATION)); }
void fragment() {
	vec2 p = floor(g) / PPM * vec2(1.0, 1.0 / SP); float n = vn(p * 2.3 + seed) * 0.65 + vn(p * 6.1 + seed) * 0.35, fine = vn(p * 11.0 + seed); float ramp, lv, wet = 0.0, fl = 0.0;
	if (kind < 0.5) {
		float d = grow * (1.0 - gone * 0.8) - length(q / size) * 1.12 - (n - 0.5) * 0.55; if (d < 0.0) discard;
		ramp = must_ramp; wet = 2.0; lv = d < 0.05 ? 1.6 : (d > 0.20 && fine > 0.62 ? 4.6 : (n > 0.52 ? 3.4 : 2.7)); if (d > 0.12 && hash1(floor(g / vec2(7.0, 3.0)) + floor(tick / 5.0)) > 0.95) lv = 6.0;
	} else if (kind < 1.5) {
		vec2 a = abs(q) / size; float d = grow - mix(max(a.x, a.y), length(a) * 0.80, 0.6) * 1.55 - (n - 0.5) * 1.5; if (d < 0.0 || fine < gone) discard;
		ramp = char_ramp; lv = fine > 0.66 ? 3.8 : (n > 0.5 ? 2.2 : 1.4); if (hot > 0.0 && fine > 1.0 - hot * 0.42 && hash1(floor(g / 2.0) + floor(tick / 3.0)) > 0.4) { ramp = ember_ramp; lv = 3.0 + 2.5 * hot; fl = 2.0; }
	} else {
		// q.y runs along the furrow; clods thrown up on both sides, dark wet earth in the cuts of the seven teeth
		float x = q.x / size.x + (n - 0.5) * 0.16; float a = (q.y / size.y * 0.5 + 0.5); if (a > grow || abs(x) > 0.94 + (fine - 0.5) * 0.3 || fine < gone * 1.1) discard;
		float cut = abs(fract(x * 3.5 + 0.5) - 0.5) * 2.0; ramp = earth_ramp; lv = abs(x) > 0.80 ? (fine > 0.45 ? 4.6 : 2.6) : (cut < 0.40 ? 0.9 : (cut > 0.75 ? 3.8 : 2.4)); if (n > 0.72) lv += 0.8;
		if (hot > 0.0 && cut < 0.42 && fine > 1.05 - hot * 0.6) { ramp = ember_ramp; lv = 2.6 + 3.0 * hot; fl = 2.0; }
	}
	NORMAL = normalize(NORMAL); ROUGHNESS = 1.0;
	if (fl > 0.5) { EMISSION = pack(22.0, 0.0, ramp, lv, 2.0); ALBEDO = vec3(0.0); } else { EMISSION = pack(0.0, 0.0, ramp, lv, wet * 4.0); ALBEDO = vec3(0.0, 0.0, 1.0); }
}
