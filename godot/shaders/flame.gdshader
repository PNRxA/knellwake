shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// Tall drawn flame: INSTANCE_CUSTOM = height px, half width px, seed, ramp ; COLOR.r = level offset/8 ; COLOR.g = life 0..1 (eaten from below)
uniform float tick = 0.0;
varying flat vec4 cu; varying flat vec4 co; varying vec2 p;
void vertex() {
	vec3 w = MODEL_MATRIX[3].xyz; w.y *= YS; vec3 v = (VIEW_MATRIX * vec4(w, 1.0)).xyz; vec2 c = floor(v.xy * PPM + 0.5);
	cu = INSTANCE_CUSTOM; co = COLOR; if (warns_n > 0 && warned(MODEL_MATRIX[3].xz)) { cu.x *= 0.55; cu.y *= 0.8; if (fract(cu.z * 7.31) < 0.4) cu.x = 0.0; }      // fire burns low and thin where a blow is about to fall
	vec2 half_ = vec2(ceil(cu.y * 2.2), cu.x);
	p = vec2(VERTEX.x * 2.0 * half_.x, (VERTEX.y + 0.5) * half_.y); VERTEX = vec3((c + p) / PPM, v.z + 0.22); NORMAL = vec3(0.0, 0.0, 1.0);
}
void fragment() {
	if (on_rim(VERTEX, INV_VIEW_MATRIX)) discard;
	if (cu.x < 1.0) discard; vec2 q = floor(p) + 0.5; float y = q.y / cu.x; float f = floor(tick * 0.5) * 0.9 + cu.z * 6.0;
	float c = (sin(y * 4.4 - f) * 0.36 + sin(y * 8.8 - f * 2.0 + cu.z) * 0.16) * y * cu.y * 2.0;
	float w = cu.y * clamp(y * 6.0 + 0.55, 0.0, 1.0) * pow(max(1.0 - y, 0.0), 0.75) * (1.0 + 0.22 * sin(y * 11.0 - f * 2.0));
	float d = 1.0 - abs(q.x - c) / max(w, 0.01); if (d < 0.0) discard;
	if (co.g > 0.0 && y < co.g * 1.1 + 0.12 * sin(q.x * 0.9 + cu.z * 9.0)) discard;
	float v = d * 1.2 * (1.25 - y * 0.95); float l = v > 0.78 ? 6.5 : (v > 0.52 ? 5.3 : (v > 0.30 ? 3.7 : (v > 0.13 ? 2.5 : 1.3)));
	NORMAL = vec3(0.0, 0.0, 1.0); ALBEDO = pack(11.0, 0.0, cu.w, l + co.r * 8.0 - 4.0, 2.0);
}
