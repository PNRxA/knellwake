shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled;
#include "common.gdshaderinc"
instance uniform float cls = 1.0; instance uniform float sub = 0.0; instance uniform float flash = 0.0; instance uniform float flag = 1.0; instance uniform float over = -1.0; instance uniform float fade = 0.0;
instance uniform float flip = 0.0; uniform float ice_ramp = 0.0; instance uniform float cloak = -1.0; instance uniform float through = 0.0; uniform float r_out; uniform float r_in; uniform float r_trim; uniform float r_white;
varying vec3 wn; varying vec2 wpx;
void vertex() {
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; w.y *= YS; if (flip > 0.5) w = mirrored(w, flip - 1000.0); VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; VERTEX.z += through * THROUGH;
	wpx = (mat3(VIEW_MATRIX) * w).xy * PPM; wn = normalize(mat3(MODEL_MATRIX) * NORMAL); NORMAL = mat3(VIEW_MATRIX) * wn;
}
void fragment() {
	if (abs(fade) > 1.5) { ivec2 q = ivec2(floor(wpx)); if (((q.x + q.y) & 1) == 0) discard; } else if (fade != 0.0 && hash1(wpx / 2.0) < abs(fade)) discard;
	if (through > 0.5) { ivec2 q = ivec2(floor(wpx)); if (((q.x + q.y) & 1) == 0) discard; }
	vec3 n = normalize(wn); vec3 v = vec3(0.0, SP, CP); bool inside = dot(n, v) < 0.0; if (inside) n = -n;
	// torn hem: long uneven points
	float u = UV.x; float tooth = abs(fract(u * 5.0 + 0.2) - 0.5) * 2.0; float h2 = hash1(vec2(floor(u * 5.0 + 0.2), 4.0));
	if (UV.y > 0.99 - 0.20 * tooth * (0.4 + h2)) discard;
	float l = 2.6 + 2.9 * dot(n, normalize(SUN)); float r = cloak >= 0.0 ? cloak : r_out;
	if (inside) { if (cloak < 0.0) r = r_in; l -= cloak < 0.0 ? 0.4 : 1.7; }
	if (UV.y > 0.93 - 0.20 * tooth * (0.4 + h2)) l -= 0.9;
	if (flip > 0.5) { r = ice_ramp; l = clamp(l * 0.6 - 0.4, 0.4, 3.4); }
	if (flash > 0.45) { r = r_white; l = 4.0; }
	ALBEDO = pack(cls, sub, over >= 0.0 ? over : r, l, flag); NORMAL = normalize(NORMAL);
}
